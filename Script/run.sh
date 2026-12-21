#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
Script/build.sh
if [[ $(uname) == Darwin ]]; then
  exec dist/debug/mimiLLMConf.app/Contents/MacOS/mimiLLMConf "$@"
fi
exec target/debug/llm-app "$@"
