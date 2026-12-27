//! Shared launch profile. Keep arguments separate from shell syntax.
pub mod constants;
pub mod local_qwen;
mod logging;
pub mod monitor;
pub mod profile;
pub mod project_check;
pub mod storage;
pub use log;
use std::path::Path;

pub use constants::{DEFAULT_CONTEXT, MAX_CONTEXT, MIN_CONTEXT};

pub fn server_args(model: &str, context: u32) -> Result<Vec<String>, String> {
    let path = Path::new(model);
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("gguf"))
        || !path.is_file()
    {
        return Err("Select an existing GGUF file".into());
    }
    if !(MIN_CONTEXT..=MAX_CONTEXT).contains(&context) {
        return Err(format!(
            "Context must be between {MIN_CONTEXT} and {MAX_CONTEXT} tokens"
        ));
    }
    Ok([
        "--offline",
        "--host",
        "127.0.0.1",
        "--port",
        &constants::PORT_PREVIEW.to_string(),
        "-m",
        model,
        "-c",
        &context.to_string(),
        "-np",
        "1",
        "--sleep-idle-seconds",
        "60",
    ]
    .map(String::from)
    .into())
}

/// Shared startup for the CLI and repeated GPUI callbacks.
pub fn initialize() {
    static START: std::sync::Once = std::sync::Once::new();
    START.call_once(|| {
        logging::initialize();
        if let Err(error) = storage::DatabaseRegistry::shared() {
            log::warn!("Cannot prepare database directory: {error}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_profile_and_keeps_paths_intact() {
        let path = std::env::temp_dir().join(format!("mimi test {}.gguf", std::process::id()));
        std::fs::File::create_new(&path).unwrap();
        let name = path.to_str().unwrap();
        let args = server_args(name, 8192).unwrap();
        assert_eq!(args[5..9], ["-m", name, "-c", "8192"]);
        assert!(server_args(name, 0).is_err());
        assert!(server_args(name, 131073).is_err());
        std::fs::remove_file(&path).unwrap();
        assert!(server_args(name, 8192).is_err());
    }
}
