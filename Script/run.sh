#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
source Script/rust-env.sh
if [[ $(uname) == Darwin ]]; then
  Script/build.sh
  exec dist/debug/mimiLLMConf.app/Contents/MacOS/mimiLLMConf "$@"
fi
exec cargo run --locked -p llm-app -- "$@"
