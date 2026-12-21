mod editor;
mod model_picker;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    llm_core::initialize();
    if args.is_empty() {
        editor::run();
        return ExitCode::SUCCESS;
    }
    if args == ["--self-test"] {
        return if llm_core::server_args("", 8192).is_err() && llm_core::profile::self_test() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    llm_core::log::info!("CLI preview started");
    let result = match args.as_slice() {
        [model] => llm_core::server_args(model, 8192),
        [model, size] => llm_core::server_args(model, size.parse().unwrap_or_default()),
        _ => Err("Usage: llm-app MODEL.gguf [CONTEXT]"),
    };
    match result {
        Ok(argv) => {
            llm_core::log::info!("Preview ready");
            println!("llama-server arguments: {argv:?}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            llm_core::log::error!("{message}");
            ExitCode::FAILURE
        }
    }
}
