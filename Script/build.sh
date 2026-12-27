#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
source Script/rust-env.sh
mode=${1:-debug}
export MACOSX_DEPLOYMENT_TARGET=14.0
case "$mode" in
  release|debug) ;;
  *) exit 2;;
esac
profile=$mode
[[ $mode != debug ]] || profile=dev
if [[ $(uname) != Darwin ]]; then
  cargo build --workspace --locked --profile "$profile"
  exit
fi
artifact=$(cargo build --locked -p llm-app --bin llm-app --profile "$profile" \
  --message-format=json-render-diagnostics | python3 -c '
import json
import sys

for line in sys.stdin:
    message = json.loads(line)
    if message.get("reason") == "compiler-artifact" and message.get("executable"):
        print(message["executable"])
')
[[ -f "$artifact" ]] || { echo "Cargo did not report an llm-app executable" >&2; exit 1; }
bundle=dist/$mode/mimiLLMConf.app
resources="$bundle/Contents/Resources"
mkdir -p "$bundle/Contents/MacOS" "$resources"
icon_work=$(mktemp -d)
trap 'rm -rf "$icon_work"' EXIT
iconset="$icon_work/AppIcon.iconset"
mkdir "$iconset"
icon_source="$icon_work/AppIcon.png"
sips -s format png crates/llm-app/assets/AppIcon.svg --out "$icon_source" >/dev/null
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" "$icon_source" --out "$iconset/icon_${size}x${size}.png" >/dev/null
  retina=$((size * 2))
  sips -z "$retina" "$retina" "$icon_source" --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil --convert icns --output "$resources/AppIcon.icns" "$iconset"
exe="$bundle/Contents/MacOS/mimiLLMConf"
cp "$artifact" "$exe.new"
mv -f "$exe.new" "$exe"
cp macos/Info.plist "$bundle/Contents/"
version=$(cat VERSION)
plist="$bundle/Contents/Info.plist"
plutil -replace CFBundleShortVersionString -string "${version%.*}" "$plist"
plutil -replace CFBundleVersion -string "${version##*.}" "$plist"
codesign --force --sign - "$bundle"
minimum=$(xcrun vtool -show-build "$bundle/Contents/MacOS/mimiLLMConf" | awk '/minos/ {print $2}')
[[ "$minimum" == "$MACOSX_DEPLOYMENT_TARGET" ]] || { echo "Unexpected macOS target: $minimum" >&2; exit 1; }
