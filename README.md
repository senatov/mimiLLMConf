# mimiLLMConf

Choose a local GGUF model, set the context size and preview the arguments
for `llama-server` before loading the model into memory.

The **macOS editor** saves one profile. The **command-line tool** prints
a preview on macOS, Linux and Windows. Both work without a running server
and leave your existing `local-qwen` configuration untouched.

[Quick start](#quick-start) · [Local files and logging](#local-files-and-logging) · [Build and test](https://github.com/senatov/mimiLLMConf/actions/workflows/ci.yml) · [Report an issue](https://github.com/senatov/mimiLLMConf/issues)

## Quick start

Install stable Rust with Cargo. For the native editor, use macOS 14 or
later with Swift 6 and the macOS SDK from Apple developer tools.

```sh
git clone https://github.com/senatov/mimiLLMConf.git
cd mimiLLMConf
```

### macOS editor

```sh
Script/run.sh
```

1. Select a model discovered in `~/.local/share/local-qwen/models` or click
   **Choose GGUF…** to open a file from another folder.
2. Enter the context size in tokens and review the **llama-server preview**.
3. Click **Save profile** to write `~/.mimi/mimiLLMConf/profile.plist`.

### Command-line preview

Replace `example.gguf` with the path to an existing model. The context
defaults to 8,192 tokens if you omit the last argument.

```sh
cargo run --locked -p llm-app -- "example.gguf" 8192
```

The CLI prints each argument separately so paths containing spaces stay intact.

```text
llama-server arguments: ["--offline", "--host", "127.0.0.1", "--port", "18083", "-m", "example.gguf", "-c", "8192", "-np", "1", "--sleep-idle-seconds", "60"]
```

The preview targets the loopback address `127.0.0.1:18083`. Neither tool
starts a server or loads weights. Validation checks that the file exists,
has a `.gguf` extension and the context is between 512 and 131,072 tokens.
It cannot tell whether the model is valid or fits in memory.

## Development

### IntelliJ IDEA

Open this directory. Enable Shell Script and the JetBrains Rust plugin for
Cargo navigation. On macOS, run the Cargo target `llm-app` without arguments
to build and open the AppKit editor via `Script/run.sh` from this checkout.
Passing a GGUF path selects the CLI preview instead.
Shell runs work independently of Rust IDE support. Install rustfmt and Clippy
for local checks. Xcode project files are unnecessary.

| Script action | Terminal equivalent |
| --- | --- |
| Run macOS | `Script/run.sh` |
| Build | `Script/build.sh` |
| Check | `Script/check.sh` |
| Package macOS | `Script/package.sh` |
| GitHub dry run | `Script/github.sh` |

The first build downloads UniFFI dependencies. Generated Swift bindings
stay out of version control. The default macOS deployment target is 14.
Debug and release bundles are under dist/debug and dist/release.

## Local files and logging

Application data lives under `~/.mimi/mimiLLMConf/`. Both the CLI and the editor
create `db/` here on startup for future databases. No database engine or
schema is required. Use `llm_core::storage::DatabaseRegistry::shared()` to
create a typed `DatabaseHolder<T>` for a file name. Each holder owns its
connection or pool only after a successful `get_or_open` call. No database
files are created at startup.

The editor imports the
previous macOS defaults if `profile.plist` is absent. Edit the UTF-8 XML
with the editor closed. Both `model` and `context` are strings. Check with
`plutil -lint ~/.mimi/mimiLLMConf/profile.plist`.

Rust and AppKit share the Rust `log` facade and `flexi_logger` backend.
On macOS, follow `tail -F ~/.mimi/mimiLLMConf/Logs/mimiLLMConf.log`
or use the shortcut `/tmp/mimiLLMConf.log`. Both link to the current
plain-text file `Logs/mimiLLMConf_rCURRENT.log`. The console uses stderr.
The next launch archives the active log and retains ten previous sessions.
Size rotation at 8 MiB keeps four numbered backups, the newest as text
and three older ones as gzip. Concurrent launches fall back to stderr
while the first process owns the log lock.

## Layout

- crates/llm-core owns validation and argument construction for all clients.
- crates/llm-app is a portable CLI.
- crates/llm-mac is an independent Cargo workspace with UniFFI and a static library.
- macos/Sources contains the Swift AppKit editor. The build invokes swiftc directly.

Windows and Linux currently have the CLI only. A future GPUI frontend can
consume llm-core without pulling in AppKit. Keep runtime management, model
metadata and evaluation logic in Rust. Never commit model files or API keys.

## Distribution

CI checks the portable workspace on macOS, Windows and Linux and archives
the macOS build. Local packaging uses the host architecture, ad-hoc signing
and SHA-256. These are development artifacts. Public distribution still
needs a license decision, dependency notices, Developer ID signing and
notarization for direct macOS downloads.

On macOS, after pushing a clean commit to main, authenticate GitHub CLI
and run `Script/github.sh --draft` to create a draft at that exact commit
in senatov/mimiLLMConf. The tag comes from CFBundleShortVersionString.
Keep the Cargo and bundle versions aligned. Review the draft separately.
No script pushes the branch or publishes a release automatically.
