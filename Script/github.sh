#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="/opt/homebrew/bin:/usr/local/bin:$PATH"
repo=senatov/mimiLLMConf
tag=v$(plutil -extract CFBundleShortVersionString raw macos/Info.plist)
case ${1:---dry-run} in
  --dry-run) echo "Would build and upload a draft $tag to $repo for $(git rev-parse HEAD)"; exit 0;;
  --draft) ;;
  *) echo "Usage: Script/github.sh [--dry-run|--draft]" >&2; exit 2;;
esac
[[ -z $(git status --porcelain) ]] || { echo "Commit changes first" >&2; exit 1; }
sha=$(git rev-parse HEAD)
[[ $(gh api "repos/$repo/commits/main" --jq .sha) == "$sha" ]] || { echo "HEAD must match GitHub main" >&2; exit 1; }
Script/check.sh
Script/package.sh
file="dist/release/mimiLLMConf-macOS-$(uname -m).zip"
gh release create "$tag" "$file" "$file.sha256" --draft --repo "$repo" --target "$sha" \
  --title "mimiLLMConf $tag" --notes "macOS development build, ad-hoc signed. Requires local GGUF files."
