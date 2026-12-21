#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $(uname) == Darwin ]] || { echo "Requires macOS" >&2; exit 1; }
Script/build.sh release
cd dist/release
codesign --verify --strict mimiLLMConf.app
mimiLLMConf.app/Contents/MacOS/mimiLLMConf --self-test
name="mimiLLMConf-macOS-$(uname -m).zip"
ditto -c -k --keepParent mimiLLMConf.app "$name"
shasum -a 256 "$name" > "$name.sha256"
shasum -a 256 -c "$name.sha256"
