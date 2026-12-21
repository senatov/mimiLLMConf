use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        #[cfg(target_os = "macos")]
        [] => return launch_editor(),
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
