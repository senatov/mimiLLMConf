# mimiLLMConf

Monitor local Qwen servers on macOS, browse GGUF files and preview
`llama-server` arguments before loading a model into memory.

One **Rust / GPUI editor** targets macOS, Windows 11 and Linux. It saves one profile and runs confirmed project checks. The **command-line tool** prints
a preview on macOS, Linux and Windows. Both work without a running server
and leave your existing `local-qwen` configuration untouched.

[Quick start](#quick-start) · [Local files and logging](#local-files-and-logging) · [Build and test](https://github.com/senatov/mimiLLMConf/actions/workflows/ci.yml) · [Report an issue](https://github.com/senatov/mimiLLMConf/issues)

## Quick start

Install Rust through rustup and install the platform build tools. The repository
pins Rust 1.101.0 with Cargo, rustfmt and Clippy. Use the rustup Cargo proxy
when running Cargo commands directly. If another Cargo comes first on your
PATH, run `source Script/rust-env.sh` from the checkout in Bash or Zsh.

- macOS 14+ — Apple developer tools with the macOS SDK.
- Windows 11 — MSVC Rust toolchain, Visual Studio C++ Build Tools and Windows SDK.
- Linux — X11 or Wayland, a Vulkan driver and a desktop file portal.
  See [CI](.github/workflows/ci.yml) for Ubuntu development packages.

```sh
git clone https://github.com/senatov/mimiLLMConf.git
cd mimiLLMConf
```

### GPUI editor

```sh
cargo run --locked -p llm-app
```

#### Dashboard

The sidebar opens on **Dashboard**. The app scans for GGUF files at startup
and five seconds after each background check. It shows the file count,
combined file size and total resident memory (RSS) of verified server processes.
A dash indicates missing data.

On macOS, monitoring recognizes the local `local-qwen` launchd jobs
`local.senat.qwen.fast` (18081) and `local.senat.qwen.deep` (18082).
The app matches the job PID to a loopback `llama-server` listener before
using the local key in `~/.local/share/local-qwen/key` for `GET /props`.
It checks the returned model path and reports sleep state, context and
slots. Process CPU and RSS come from `ps`. Polling leaves sleeping models
asleep. The dashboard can stop either managed service or uninstall its GGUF after
confirmation. Uninstall stops the service and deletes the named file. Files
selected from other folders are outside this action.
Windows and Linux support file inventory and profiles only.

#### Models

Open **Models** to see filenames, paths and sizes. Click a file row to
select it or use the profile controls below.

1. Open the **Model** dropdown to select a GGUF from
   `~/.local/share/local-qwen/models` or click **Choose GGUF…** to open a file from another folder. Matching filenames
   appear with their full paths so you can distinguish them.
2. Enter the context size in tokens and review the **llama-server preview**.
3. Click **Save profile** to write `~/.mimi/mimiLLMConf/profile.plist`.

The preview on port 18083 is independent of the two running-service
profiles. Saving does not reconfigure those services. Only the selected
external path persists when you save the profile.

#### Tasks

1. Choose a trusted project folder containing `Script/check.sh`.
2. Enter **check build** and confirm the displayed command.
3. Review the exit status, log and local Qwen analysis.

The check runs in the selected project with Bash. The full log is saved in
`~/.mimi/mimiLLMConf/Logs/Checks/`. On macOS, the app sends an excerpt through
`~/.local/bin/local-qwen deep`, which can start the local 8B service on demand.
The log remains available if analysis fails. Windows and Linux can run the
check with Bash installed.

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

The editor also displays the arguments as a list, preserving spaces and quotes in paths.

The preview targets the loopback address `127.0.0.1:18083`. Generating a preview
does not start the server or load weights. Validation checks that the file exists,
has a `.gguf` extension and the context is between 512 and 131,072 tokens.
It cannot tell whether the model is valid or fits in memory.

## Development

### IntelliJ IDEA

Open this directory. Enable Shell Script and the JetBrains Rust plugin for
Cargo navigation. Select the rustup proxy directory as the Rust toolchain
location if the IDE uses a standalone Rust installation. Run the Cargo target
`llm-app` without arguments to open the editor. Passing a GGUF path selects the
CLI preview. The scripts below use Bash.

| Script action  | Terminal equivalent |
|----------------|---------------------|
| Run macOS      | `Script/run.sh`     |
| Build          | `Script/build.sh`   |
| Check          | `Script/check.sh`   |
| Package macOS  | `Script/package.sh` |
| GitHub dry run | `Script/github.sh`  |

The first build fetches GPUI 0.3.0 and [GPUI Kit](https://github.com/longbridge/gpui-kit)
1.1.0 (Apache-2.0). The model dropdown uses GPUI Component’s Select
with bundled [Lucide icons](https://lucide.dev/license).
Packaging the macOS bundle requires Python 3 to read Cargo’s executable path.
The macOS bundle targets macOS 14. The cat silhouette is embedded as SVG in the
cross-platform title bar and converted to ICNS during macOS packaging. The bar
shows the four-part application version from `VERSION` and the build date in UTC.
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

The CLI and editor share the Rust `log` facade and `flexi_logger` backend.
On macOS, follow `tail -F ~/.mimi/mimiLLMConf/Logs/mimiLLMConf.log`
or use the shortcut `/tmp/mimiLLMConf.log`. Both link to the current
plain-text file `Logs/mimiLLMConf_rCURRENT.log`. The console uses stderr.
The next launch archives the active log and retains ten previous sessions.
Size rotation at 8 MiB keeps four numbered backups, the newest as text
and three older ones as gzip. Concurrent launches fall back to stderr
while the first process owns the log lock.

## Layout

- `crates/llm-core` handles GGUF discovery, validation, server arguments,
  XML profiles, storage and logging.
- `crates/llm-app` contains the shared GPUI editor and CLI entry point.
- `macos/Info.plist` provides bundle metadata for the Rust executable.

Keep model files and API keys out of version control.

## Distribution

CI checks the portable workspace on macOS, Windows and Linux and archives
the macOS build. Local packaging uses the host architecture, ad-hoc signing
and SHA-256. These are development artifacts. Public distribution still
needs a license decision, dependency notices, Developer ID signing and
notarization for direct macOS downloads.

After pushing the intended revision to `main`, authenticate GitHub CLI and
run `Script/github.sh --draft`. You can also start **Deploy macOS draft**
from GitHub Actions. The workflow increments the fourth component in
`VERSION`, runs the checks, builds the macOS package, pushes the version
commit, and attaches the package and checksum to a draft tagged
`vMAJOR.MINOR.PATCH.BUILD`. A rerun of the same workflow reuses its reserved
version. Publishing the draft is a separate step.

macOS stores the first three components in `CFBundleShortVersionString` and
the build number in `CFBundleVersion`. The app and GitHub release show all four.
