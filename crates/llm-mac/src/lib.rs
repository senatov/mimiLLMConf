uniffi::setup_scaffolding!();

#[derive(uniffi::Record)]
pub struct Preview {
    pub arguments: Vec<String>,
    pub error: String,
}

#[uniffi::export]
pub fn preview(model: String, context: u32) -> Preview {
    match llm_core::server_args(&model, context) {
        Ok(arguments) => Preview {
            arguments,
            error: String::new(),
        },
        Err(message) => Preview {
            arguments: vec![],
            error: message.to_owned(),
        },
    }
}

#[derive(uniffi::Enum)]
pub enum EditorLevel {
    Verbose,
    Debug,
    Info,
    Warning,
    Error,
}

#[uniffi::export]
pub fn editor_log(level: EditorLevel, message: String) {
    use llm_core::log::{self, Level};
    llm_core::logging::initialize();
    let level = match level {
        EditorLevel::Verbose => Level::Trace,
        EditorLevel::Debug => Level::Debug,
        EditorLevel::Info => Level::Info,
        EditorLevel::Warning => Level::Warn,
        EditorLevel::Error => Level::Error,
    };
    log::log!(target: "AppKit", level, "{message}");
}
