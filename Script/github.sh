#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
repo=senatov/mimiLLMConf

case ${1:---dry-run} in
  --dry-run)
    version=$(cat VERSION)
    build=${version##*.}
    printf 'Would dispatch a draft deployment from main (next version: %s.%s)\n' "${version%.*}" "$((10#$build + 1))"
    ;;
  --draft)
    [[ -z $(git status --porcelain) ]] || { echo "Commit changes first" >&2; exit 1; }
    sha=$(git rev-parse HEAD)
    [[ $(gh api "repos/$repo/commits/main" --jq .sha) == "$sha" ]] || {
      echo "Push the intended revision to GitHub main before deploying" >&2
      exit 1
    }
    gh workflow run deploy.yml --repo "$repo" --ref main
    ;;
  *)
    echo "Usage: Script/github.sh [--dry-run|--draft]" >&2
    exit 2
    ;;
esac
