#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
mode=${1:-debug}
export MACOSX_DEPLOYMENT_TARGET=14.0
case "$mode" in
  release|debug) ;;
  *) exit 2;;
esac
profile=$mode
[[ $mode != debug ]] || profile=dev
cargo build --workspace --locked --profile "$profile"
[[ $(uname) == Darwin ]] || exit 0
bundle=dist/$mode/mimiLLMConf.app
mkdir -p "$bundle/Contents/MacOS"
exe="$bundle/Contents/MacOS/mimiLLMConf"
cp "target/$mode/llm-app" "$exe.new"
mv -f "$exe.new" "$exe"
cp macos/Info.plist "$bundle/Contents/"
codesign --force --sign - "$bundle"
minimum=$(xcrun vtool -show-build "$bundle/Contents/MacOS/mimiLLMConf" | awk '/minos/ {print $2}')
[[ "$minimum" == "$MACOSX_DEPLOYMENT_TARGET" ]] || { echo "Unexpected macOS target: $minimum" >&2; exit 1; }
