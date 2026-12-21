use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    #[cfg(target_os = "macos")]
    if args.is_empty() {
        return launch_editor();
    }
    llm_core::logging::initialize();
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

#[cfg(target_os = "macos")]
fn launch_editor() -> ExitCode {
    use std::os::unix::process::CommandExt;
    use std::process::Command;

    // IntelliJ may start Cargo in the package directory instead of the workspace.
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Script/run.sh");
    let error = Command::new(script).exec();
    eprintln!("Cannot launch macOS editor via {script}: {error}");
    ExitCode::FAILURE
}
