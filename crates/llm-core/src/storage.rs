//! Per-user application data shared by the CLI and editor.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::constants;

pub(crate) fn root() -> Option<PathBuf> {
    std::env::home_dir().map(|home| home.join(constants::APP_DATA_DIR))
}

/// Shared location for databases. Preparing it never opens a database.
#[derive(Debug)]
pub struct DatabaseRegistry {
    directory: PathBuf,
}

impl DatabaseRegistry {
    pub fn shared() -> io::Result<&'static Self> {
        static REGISTRY: std::sync::OnceLock<DatabaseRegistry> = std::sync::OnceLock::new();
        if let Some(registry) = REGISTRY.get() {
            return Ok(registry);
        }
        let root = root().ok_or_else(|| io::Error::other("missing user directory"))?;
        let registry = Self::prepare(&root)?;
        Ok(REGISTRY.get_or_init(|| registry))
    }

    fn prepare(root: &Path) -> io::Result<Self> {
        let directory = root.join("db");
        fs::create_dir_all(&directory)?;
        Ok(Self { directory })
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Accept a single file name, never a relative or absolute path.
    pub fn holder<T>(&self, name: &str) -> io::Result<DatabaseHolder<T>> {
        if Path::new(name).file_name() != Some(std::ffi::OsStr::new(name))
            || name.contains(['\\', ':', '\0'])
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid database file name",
            ));
        }
        Ok(DatabaseHolder {
            path: self.directory.join(name),
            connection: None,
        })
    }
}

/// Owns a future connection or pool without depending on a specific engine.
#[derive(Debug)]
pub struct DatabaseHolder<T> {
    path: PathBuf,
    connection: Option<T>,
}

impl<T> DatabaseHolder<T> {
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Failed opens leave the holder empty and allow a later retry.
    pub fn get_or_open<E>(
        &mut self,
        open: impl FnOnce(&Path) -> Result<T, E>,
    ) -> Result<&mut T, E> {
        if self.connection.is_none() {
            self.connection = Some(open(&self.path)?);
        }
        Ok(self.connection.as_mut().expect("connection initialized"))
    }

    pub fn close(&mut self) {
        self.connection = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_existing_database_files() -> io::Result<()> {
        let root = std::env::temp_dir().join(format!("mimi-storage-{}", std::process::id()));
        fs::create_dir(&root)?;
        let registry = DatabaseRegistry::prepare(&root)?;
        let dir = registry.directory();
        assert_eq!(dir, root.join("db"));
        assert!(fs::read_dir(dir)?.next().is_none());
        let file = dir.join("existing.db");
        fs::write(&file, "existing")?;
        assert_eq!(DatabaseRegistry::prepare(&root)?.directory(), dir);
        assert_eq!(fs::read_to_string(file)?, "existing");
        for name in [
            "",
            ".",
            "..",
            "../other",
            "/absolute",
            "sub/file",
            "C:\\other",
        ] {
            assert!(registry.holder::<String>(name).is_err());
        }
        let mut holder = registry.holder::<String>("future.db")?;
        assert_eq!(holder.path(), dir.join("future.db"));
        assert!(holder.get_or_open(|_| Err(())).is_err());
        assert_eq!(
            holder.get_or_open(|_| Ok::<_, ()>("first".into())).unwrap(),
            "first"
        );
        assert_eq!(holder.get_or_open(|_| Err(())).unwrap(), "first");
        holder.close();
        assert!(holder.get_or_open(|_| Err(())).is_err());
        assert!(!holder.path().exists());
        fs::remove_dir_all(root)
    }
}
