use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub model: String,
    pub context: String,
}

fn path() -> Result<PathBuf> {
    Ok(crate::storage::root()
        .ok_or("Missing home directory")?
        .join("profile.plist"))
}

pub fn discover() -> Vec<String> {
    let Some(home) = std::env::home_dir() else {
        return vec![];
    };
    let mut files: Vec<_> = fs::read_dir(home.join(".local/share/local-qwen/models"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|file| file.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("gguf"))
                && path.is_file()
        })
        .filter_map(|path| path.into_os_string().into_string().ok())
        .collect();
    files.sort();
    files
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
                    context: read("context").unwrap_or_else(|| "8192".into()),
                };
                profile.write(&file)?;
                return Ok(Some(profile));
            }
        }
        Ok(None)
    }

    pub fn arguments(&self) -> std::result::Result<Vec<String>, &'static str> {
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
