mod editor;
mod model_picker;
use llm_core::DEFAULT_CONTEXT;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    llm_core::initialize();
    if args.is_empty() {
        editor::run();
        return ExitCode::SUCCESS;
    }
    if args == ["--self-test"] {
        return run_self_test();
    }
    llm_core::log::info!("CLI preview started");
    let result = match args.as_slice() {
        [model] => llm_core::server_args(model, DEFAULT_CONTEXT),
        [model, size] => llm_core::server_args(model, size.parse().unwrap_or_default()),
        _ => Err("Usage: llm-app MODEL.gguf [CONTEXT]".into()),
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

fn run_self_test() -> ExitCode {
    let server_args_invalid = llm_core::server_args("", DEFAULT_CONTEXT).is_err();
    let profile_ok = llm_core::profile::self_test();
    if server_args_invalid && profile_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
