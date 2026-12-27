//! Read-only inventory and local-qwen telemetry. No inference requests.
use std::{fs, path::Path};

use crate::constants;

#[derive(Debug, Default)]
pub struct Snapshot {
    pub files: Vec<ModelFile>,
    pub discovery_error: Option<String>,
    pub servers: Vec<Server>,
}

#[derive(Debug)]
pub struct ModelFile {
    pub path: String,
    pub bytes: Option<u64>,
}

#[derive(Debug)]
pub struct Server {
    pub name: &'static str,
    pub role: &'static str,
    pub port: u16,
    pub state: State,
    pub process: Option<Process>,
    pub context: Option<u64>,
    pub slots: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State {
    Stopped,
    Sleeping,
    Ready,
    Loading,
    Unavailable,
    Unauthorized,
    Mismatch,
}

#[derive(Debug)]
pub struct Process {
    pub pid: u32,
    pub rss: u64,
    pub cpu: f32,
}

impl Snapshot {
    pub fn collect(extra: Vec<String>) -> Self {
        let (paths, discovery_error) = match crate::profile::discover() {
            Ok(paths) => (paths, None),
            Err(error) => (Vec::new(), Some(error.to_string())),
        };
        let files = inventory(paths, extra);
        #[cfg(target_os = "macos")]
        let servers = mac::servers();
        #[cfg(not(target_os = "macos"))]
        let servers = Vec::new();
        Self {
            files,
            discovery_error,
            servers,
        }
    }
}

fn inventory(mut paths: Vec<String>, extra: Vec<String>) -> Vec<ModelFile> {
    for path in extra {
        if !path.is_empty() && !paths.contains(&path) {
            paths.push(path);
        }
    }
    paths
        .into_iter()
        .map(|path| {
            let bytes = fs::metadata(Path::new(&path))
                .ok()
                .filter(|m| m.is_file())
                .map(|m| m.len());
            ModelFile { path, bytes }
        })
        .collect()
}

#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use crate::local_qwen::{self, Preset};
    use serde::Deserialize;
    use std::{process::Command, time::Duration};

    #[derive(Deserialize)]
    struct Props {
        model_path: String,
        is_sleeping: bool,
        total_slots: Option<u64>,
        default_generation_settings: Option<Settings>,
    }
    #[derive(Deserialize)]
    struct Settings {
        n_ctx: Option<u64>,
    }

    fn output(command: &str, args: &[&str]) -> Option<String> {
        let result = Command::new(command)
            .args(args)
            .env("LC_ALL", "C")
            .output()
            .ok()?;
        result
            .status
            .success()
            .then(|| String::from_utf8_lossy(&result.stdout).into_owned())
    }

    fn listener(list: &str, pid: u32, port: u16) -> bool {
        let mut matched = false;
        let mut server = false;
        for line in list.lines() {
            if let Some(p) = line.strip_prefix('p') {
                matched = p.parse() == Ok(pid);
                server = false;
            } else if line.starts_with('c') {
                server = line == "cllama-server";
            } else if matched && server && line == format!("n127.0.0.1:{port}") {
                return true;
            }
        }
        false
    }

    fn process(pid: u32) -> Option<Process> {
        let text = output("/bin/ps", &["-p", &pid.to_string(), "-o", "rss=,%cpu="])?;
        let mut fields = text.split_whitespace();
        Some(Process {
            pid,
            rss: fields.next()?.parse::<u64>().ok()?.checked_mul(1024)?,
            cpu: fields.next()?.parse().ok()?,
        })
    }

    fn read_props(server: &mut Server, root: &Path) -> State {
        let Ok(key) = fs::read_to_string(root.join("key")) else {
            return State::Unauthorized;
        };
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .proxy(None)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_millis(constants::HTTP_TIMEOUT_MS)))
            .build()
            .into();
        let Ok(mut response) = agent
            .get(format!("http://127.0.0.1:{}/props", server.port))
            .header("Authorization", format!("Bearer {}", key.trim()))
            .call()
        else {
            return State::Unavailable;
        };
        match response.status().as_u16() {
            401 | 403 => State::Unauthorized,
            503 => State::Loading,
            200 => {
                let Ok(bytes) = response
                    .body_mut()
                    .with_config()
                    .limit(constants::HTTP_BODY_LIMIT)
                    .read_to_vec()
                else {
                    return State::Unavailable;
                };
                apply(server, root, &bytes)
            }
            _ => State::Unavailable,
        }
    }

    fn apply(server: &mut Server, root: &Path, bytes: &[u8]) -> State {
        let Ok(props) = serde_json::from_slice::<Props>(bytes) else {
            return State::Unavailable;
        };
        if Path::new(&props.model_path) != root.join("models").join(format!("{}.gguf", server.name))
        {
            return State::Mismatch;
        }
        server.slots = props.total_slots;
        server.context = props.default_generation_settings.and_then(|s| s.n_ctx);
        if props.is_sleeping {
            State::Sleeping
        } else {
            State::Ready
        }
    }

    fn endpoint(name: &'static str, role: &'static str, port: u16) -> Server {
        Server {
            name,
            role,
            port,
            state: State::Unavailable,
            process: None,
            slots: None,
            context: None,
        }
    }

    pub(super) fn servers() -> Vec<Server> {
        let Ok(root) = local_qwen::root() else {
            return vec![];
        };
        if !root.is_dir() {
            return vec![];
        }
        let jobs = output("/bin/launchctl", &["list"]);
        let mut listeners = None;
        let mut servers: Vec<_> = Preset::ALL
            .into_iter()
            .map(|model| endpoint(model.name(), model.role(), model.port()))
            .collect();
        for (model, server) in Preset::ALL.into_iter().zip(&mut servers) {
            let Some(list) = &jobs else { continue };
            let label = model.label();
            let pid = list
                .lines()
                .find(|line| line.split_whitespace().last() == Some(label.as_str()))
                .and_then(|line| line.split_whitespace().next()?.parse::<u32>().ok());
            let Some(pid) = pid else {
                server.state = State::Stopped;
                continue;
            };
            // Only pass the local credential to the expected launchd job on loopback.
            let sockets = listeners.get_or_insert_with(|| {
                output(
                    "/usr/sbin/lsof",
                    &[
                        "-nP",
                        "-a",
                        "-c",
                        "llama-server",
                        "-iTCP",
                        "-sTCP:LISTEN",
                        "-Fpcn",
                    ],
                )
                .unwrap_or_default()
            });
            if !listener(sockets, pid, server.port) {
                continue;
            }
            server.process = process(pid);
            server.state = read_props(server, &root);
        }
        servers
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn verifies_pid_name_address_and_port_together() {
            let list = "p31\ncllama-server\nn127.0.0.1:18082\np32\ncother\nn127.0.0.1:18081";
            assert!(listener(list, 31, 18082));
            assert!(!listener(list, 31, 18081));
            assert!(!listener(list, 32, 18081));
        }
        #[test]
        fn validates_model_before_reporting_state() {
            let mut s = endpoint("q", "fast", 18081);
            let root = Path::new("/test");
            let body=br#"{"model_path":"/test/models/q.gguf","is_sleeping":true,"total_slots":1,"default_generation_settings":{"n_ctx":8192}}"#;
            assert_eq!(apply(&mut s, Path::new("/other"), body), State::Mismatch);
            assert!(s.context.is_none());
            assert_eq!(apply(&mut s, root, body), State::Sleeping);
            assert_eq!(s.context, Some(8192));
            assert_eq!(apply(&mut s, root, b"{}"), State::Unavailable);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts_external_files_once_and_keeps_missing_profiles_visible() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.gguf");
        std::fs::write(&path, b"GGUF").unwrap();
        let path = path.to_string_lossy().to_string();
        let files = super::inventory(
            vec![path.clone()],
            vec![
                path,
                "".into(),
                dir.path().join("missing.gguf").to_string_lossy().into(),
            ],
        );
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].bytes, Some(4));
        assert_eq!(files[1].bytes, None);
    }
}
