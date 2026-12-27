#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."

: "${GITHUB_REPOSITORY:?Run this script from the deployment workflow}"
: "${GITHUB_RUN_ID:?Missing GitHub workflow run ID}"
[[ ${GITHUB_REF:-} == refs/heads/main ]] || { echo "Deploy from main" >&2; exit 1; }

# A rerun reuses the version already committed by this workflow run.
marker="GitHub deployment run: $GITHUB_RUN_ID"
reserved=$(git log -1 --format=%H --grep="^$marker$")
if [[ -n $reserved ]]; then
  git checkout --detach "$reserved"
else
  current=$(cat VERSION)
  [[ $current =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]{0,8})$ ]] || {
    echo "Invalid application version: $current" >&2
    exit 1
  }
  printf '%s.%s\n' "${current%.*}" "$((10#${current##*.} + 1))" > VERSION
fi

version=$(cat VERSION)
tag="v$version"
file="dist/release/mimiLLMConf-macOS-$(uname -m).zip"
asset=${file##*/}
existing=$(gh release view "$tag" --repo "$GITHUB_REPOSITORY" \
  --json url,targetCommitish,isDraft,assets 2>/dev/null) || existing=
if [[ -n $existing ]]; then
  [[ -n $reserved ]] && [[ $(jq -r .targetCommitish <<<"$existing") == "$reserved" ]] || {
    echo "Release $tag already exists for a different deployment" >&2
    exit 1
  }
  if jq -e --arg asset "$asset" '[.assets[].name] | index($asset) != null and index($asset + ".sha256") != null' \
      <<<"$existing" >/dev/null; then
    printf 'Deployment already exists: %s\n' "$(jq -r .url <<<"$existing")"
    exit 0
  fi
  jq -e .isDraft <<<"$existing" >/dev/null || {
    echo "Release $tag has been published and is missing assets" >&2
    exit 1
  }
fi

if [[ -z $reserved ]] && git ls-remote --exit-code origin "refs/tags/$tag" >/dev/null; then
  echo "Tag $tag already exists" >&2
  exit 1
fi

Script/check.sh
Script/package.sh

if [[ -z $reserved ]]; then
  git add VERSION
  git -c user.name='github-actions[bot]' \
      -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
      commit -m "UPDATE: Deploy mimiLLMConf $version" -m "$marker"
  git push origin HEAD:refs/heads/main
fi

if [[ -n $existing ]]; then
  gh release upload "$tag" "$file" "$file.sha256" --clobber --repo "$GITHUB_REPOSITORY"
else
  gh release create "$tag" "$file" "$file.sha256" --draft --repo "$GITHUB_REPOSITORY" \
    --target "$(git rev-parse HEAD)" --title "mimiLLMConf $version" \
    --notes "macOS development build, ad-hoc signed. Requires local GGUF files."
fi
