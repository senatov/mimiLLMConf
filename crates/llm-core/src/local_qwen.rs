use std::{io, path::PathBuf};

use crate::constants;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Fast,
    Deep,
}

impl Preset {
    pub const ALL: [Self; 2] = [Self::Fast, Self::Deep];

    pub fn role(self) -> &'static str {
        match self {
            Self::Fast => "fast",
            Self::Deep => "deep",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Fast => "Qwen3-1.7B-Q4_K_M",
            Self::Deep => "Qwen3-8B-Q4_K_M",
        }
    }

    pub fn port(self) -> u16 {
        match self {
            Self::Fast => constants::PORT_FAST,
            Self::Deep => constants::PORT_DEEP,
        }
    }

    pub fn model_path(self) -> io::Result<PathBuf> {
        Ok(root()?.join("models").join(format!("{}.gguf", self.name())))
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn label(self) -> String {
        format!("local.senat.qwen.{}", self.role())
    }

    #[cfg(target_os = "macos")]
    pub fn stop(self) -> io::Result<()> {
        let label = self.label();
        if !job_registered(&label)? {
            return Ok(());
        }
        let removed = std::process::Command::new("/bin/launchctl")
            .args(["remove", &label])
            .status()?;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while job_registered(&label)? {
            if std::time::Instant::now() >= deadline {
                return Err(io::Error::other(format!(
                    "{label} is still registered after launchctl remove ({removed})"
                )));
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        Ok(())
    }

    #[cfg(not(target_os = "macos"))]
    pub fn stop(self) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "local-qwen service management requires macOS",
        ))
    }

    pub fn uninstall(self) -> io::Result<()> {
        let path = self.model_path()?;
        if !std::fs::symlink_metadata(&path)?.is_file() {
            return Err(io::Error::other(
                "Only a regular managed GGUF file can be uninstalled",
            ));
        }
        self.stop()?;
        std::fs::remove_file(path)
    }
}

pub(crate) fn root() -> io::Result<PathBuf> {
    Ok(std::env::home_dir()
        .ok_or_else(|| io::Error::other("Missing home directory"))?
        .join(constants::LOCAL_QWEN_DIR))
}

#[cfg(target_os = "macos")]
fn job_registered(label: &str) -> io::Result<bool> {
    let list = std::process::Command::new("/bin/launchctl")
        .arg("list")
        .output()?;
    if !list.status.success() {
        return Err(io::Error::other("Could not read the launchd service list"));
    }
    Ok(String::from_utf8_lossy(&list.stdout)
        .lines()
        .any(|line| line.split_whitespace().last() == Some(label)))
}

#[cfg(target_os = "macos")]
pub(crate) fn analyze(prompt: &str) -> io::Result<String> {
    use std::{
        io::{Seek, SeekFrom, Write},
        process::{Command, Stdio},
    };

    let helper = std::env::home_dir()
        .ok_or_else(|| io::Error::other("Missing home directory"))?
        .join(constants::LOCAL_QWEN_BIN);
    let mut input = tempfile::tempfile()?;
    input.write_all(prompt.as_bytes())?;
    input.seek(SeekFrom::Start(0))?;
    let result = Command::new(helper)
        .arg(Preset::Deep.role())
        .stdin(Stdio::from(input))
        .output()?;
    if !result.status.success() {
        return Err(io::Error::other(format!(
            "local-qwen deep failed ({})",
            result.status
        )));
    }
    let answer = String::from_utf8_lossy(&result.stdout).trim().to_owned();
    if answer.is_empty() {
        return Err(io::Error::other(
            "local-qwen deep returned an empty response",
        ));
    }
    Ok(answer)
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn analyze(_: &str) -> io::Result<String> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "local-qwen analysis requires macOS",
    ))
}
