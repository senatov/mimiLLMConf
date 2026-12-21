use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [model] => llm_core::server_args(model, 8192),
        [model, size] => llm_core::server_args(model, size.parse().unwrap_or_default()),
        _ => Err("Usage: llm-app MODEL.gguf [CONTEXT]"),
    };
    match result {
        Ok(argv) => {
            println!("llama-server arguments: {argv:?}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
