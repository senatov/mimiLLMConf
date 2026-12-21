#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
check() {
  cargo fmt --manifest-path "$1" --all -- --check
  cargo clippy --locked --manifest-path "$1" --workspace --all-targets -- -D warnings
  cargo test --locked --manifest-path "$1" --workspace
}
if [[ $(uname) == Darwin ]]; then export MACOSX_DEPLOYMENT_TARGET=14.0; fi
check Cargo.toml
cargo build --locked --workspace
cargo run --locked -p llm-app -- --self-test
if [[ $(uname) == Darwin ]]; then
  Script/build.sh
  dist/debug/mimiLLMConf.app/Contents/MacOS/mimiLLMConf --self-test
fi
