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
