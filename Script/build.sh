#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
mode=${1:-debug}
export MACOSX_DEPLOYMENT_TARGET=14.0
swiftflags=(-g)
case "$mode" in
  release) swiftflags=(-O);;
  debug) ;;
  *) exit 2;;
esac
profile=$mode
[[ $mode != debug ]] || profile=dev
cargo build --workspace --locked --profile "$profile"
[[ $(uname) == Darwin ]] || exit 0
bridge=crates/llm-mac
lib=$bridge/target/$mode
gen=macos/Sources/Generated
bundle=dist/$mode/mimiLLMConf.app
mkdir -p "$gen" "$bundle/Contents/MacOS"
cargo build --locked --manifest-path "$bridge/Cargo.toml" --profile "$profile"
"$lib/uniffi-bindgen" generate --library "$lib/libllm_mac.dylib" --language swift --out-dir "$gen" --no-format
swiftc -target "$(uname -m)-apple-macosx${MACOSX_DEPLOYMENT_TARGET}" -swift-version 6 "${swiftflags[@]}" -Xcc "-fmodule-map-file=$PWD/$gen/llm_macFFI.modulemap" \
  macos/Sources/main.swift "$gen/llm_mac.swift" "$lib/libllm_mac.a" -framework AppKit \
  -o "$bundle/Contents/MacOS/mimiLLMConf"
cp macos/Info.plist "$bundle/Contents/"
codesign --force --sign - "$bundle"
minimum=$(xcrun vtool -show-build "$bundle/Contents/MacOS/mimiLLMConf" | awk '/minos/ {print $2}')
[[ "$minimum" == "$MACOSX_DEPLOYMENT_TARGET" ]] || { echo "Unexpected macOS target: $minimum" >&2; exit 1; }
