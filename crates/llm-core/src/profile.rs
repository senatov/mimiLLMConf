use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use crate::constants;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub model: String,
    pub context: String,
}

fn path() -> Result<PathBuf> {
    Ok(crate::storage::root()
        .ok_or("Missing home directory")?
        .join(constants::PROFILE_FILE))
}

pub fn discover() -> std::io::Result<Vec<String>> {
    let home =
        std::env::home_dir().ok_or_else(|| std::io::Error::other("Missing home directory"))?;
    discover_in(&home.join(constants::LOCAL_QWEN_DIR).join("models"))
}

fn discover_in(directory: &Path) -> std::io::Result<Vec<String>> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return if directory.try_exists()? {
                Err(error)
            } else {
                Ok(Vec::new())
            };
        }
        Err(error) => return Err(error),
    };
    let mut files = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("gguf"))
            && path.is_file()
            && let Ok(path) = path.into_os_string().into_string()
        {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

impl Profile {
    pub fn load() -> Result<Option<Self>> {
        let file = path()?;
        if file.try_exists()? {
            return Ok(Some(plist::from_file(file)?));
        }
        #[cfg(target_os = "macos")]
        {
            let read = |key| {
                let output = std::process::Command::new("/usr/bin/defaults")
                    .args(["read", "com.senatov.mimiLLMConf", key])
                    .output()
                    .ok()?;
                output.status.success().then(|| {
                    String::from_utf8_lossy(&output.stdout)
                        .trim_end()
                        .to_owned()
                })
            };
            if let Some(model) = read("model") {
                let profile = Self {
                    model,
                    context: read("context").unwrap_or_else(|| crate::DEFAULT_CONTEXT.to_string()),
                };
                profile.write(&file)?;
                return Ok(Some(profile));
            }
        }
        Ok(None)
    }

    pub fn arguments(&self) -> std::result::Result<Vec<String>, String> {
        crate::server_args(&self.model, self.context.parse().unwrap_or_default())
    }

    pub fn save(&self) -> Result<()> {
        self.arguments()?;
        self.write(&path()?)
    }

    fn write(&self, file: &Path) -> Result<()> {
        let dir = file.parent().ok_or("Missing profile directory")?;
        fs::create_dir_all(dir)?;
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        plist::to_writer_xml(&mut temp, self)?;
        temp.persist(file)?;
        Ok(())
    }
}

pub fn self_test() -> bool {
    let sample = Profile {
        model: "A & B.gguf".into(),
        context: "8192".into(),
    };
    let mut buffer = Vec::new();
    plist::to_writer_xml(&mut buffer, &sample).is_ok()
        && plist::from_bytes::<Profile>(&buffer).is_ok_and(|decoded| decoded == sample)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguishes_missing_model_directory_from_scan_failure() -> std::io::Result<()> {
        let directory = tempfile::tempdir()?;
        let models = directory.path().join("models");
        assert!(discover_in(&models)?.is_empty());
        fs::write(&models, b"not a directory")?;
        assert!(discover_in(&models).is_err());
        Ok(())
    }

    #[test]
    fn replaces_xml_preserving_string_fields() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("profile.plist");
        fs::write(&file, "old").unwrap();
        let profile = Profile {
            model: "A & B.gguf".into(),
            context: "8192".into(),
        };
        profile.write(&file).unwrap();
        assert_eq!(profile, plist::from_file::<_, Profile>(file).unwrap());
    }
}
