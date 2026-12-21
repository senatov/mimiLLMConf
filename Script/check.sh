#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
check() {
  cargo fmt --manifest-path "$1" --all -- --check
  cargo clippy --locked --manifest-path "$1" --workspace --all-targets -- -D warnings
  cargo test --locked --manifest-path "$1" --workspace
}
check Cargo.toml
if [[ $(uname) == Darwin ]]; then
  check crates/llm-mac/Cargo.toml
  Script/build.sh
  dist/debug/mimiLLMConf.app/Contents/MacOS/mimiLLMConf --self-test
fi
