# Source from the repository root so rustup reads rust-toolchain.toml.
rustc_path=$(rustup which rustc)
if command -v cygpath >/dev/null 2>&1; then
  rustc_path=$(cygpath -u "$rustc_path")
fi
export PATH="$(dirname "$rustc_path"):$PATH"
