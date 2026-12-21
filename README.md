# mimiLLMConf

Local GGUF profile editor. The first macOS build discovers models in
`~/.local/share/local-qwen/models`, accepts other GGUF paths, and saves one
model and context size in an XML property list. The preview uses loopback
port 18083. It does not start a server, change local-qwen, or load weights.
File checks cover existence and extension only. Context limits are editor
bounds and do not guarantee that a model fits in memory.

## IntelliJ IDEA

Open this directory. Enable Shell Script and the JetBrains Rust plugin for
Cargo navigation. On macOS, run the Cargo target `llm-app` without arguments
to build and open the AppKit editor via `Script/run.sh` from this checkout.
Passing a GGUF path selects the CLI preview instead.
Shell runs work independently of Rust IDE support. Install current stable
Rust with Cargo, rustfmt and Clippy. On macOS use Swift 6 and the macOS SDK
from Apple developer tools. Xcode project files are unnecessary.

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
- crates/llm-app is a portable CLI. Run `cargo run --locked -p llm-app -- "/path/to/model.gguf" 8192`.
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
