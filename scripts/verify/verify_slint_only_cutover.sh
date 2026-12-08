#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"

for retired in crates/bins/desktop-shell crates/bins/admin-shell; do
  if [[ -e "$retired" ]]; then
    echo "::error::Retired Tauri shell still exists: $retired"
    exit 1
  fi
done

if [[ -e deploy/docker/desktop-shell.Dockerfile ]]; then
  echo "::error::Retired Tauri desktop Dockerfile still exists."
  exit 1
fi

tauri_config="$(find crates/bins \( -name tauri.conf.json -o -name Tauri.toml \) -print -quit)"
if [[ -n "$tauri_config" ]]; then
  echo "::error::Tauri application configuration remains: $tauri_config"
  exit 1
fi

if grep -R -ni -E '(@tauri-apps|tauri-action|tauri-build|tauri-plugin|tauri\.conf|tauri-cli)' Cargo.toml crates/bins/desktop-slint crates/bins/admin-slint .github/workflows .github/dependabot.yml; then
  echo "::error::Active Slint application/build configuration still references Tauri."
  exit 1
fi

tauri_packages=(
  tauri
  tauri-build
  tauri-plugin-dialog
  tauri-runtime
  tauri-runtime-wry
  tauri-utils
  tauri-macros
  tauri-codegen
  tao
  wry
)
for package in "${tauri_packages[@]}"; do
  if cargo tree --locked --workspace -i "$package" >/dev/null 2>&1; then
    echo "::error::Tauri-family package remains in the active Cargo workspace graph: $package"
    cargo tree --locked --workspace -i "$package"
    exit 1
  fi
done

if grep -Eq '^name = "(tauri|tauri-[^"]+|tao|wry|desktop-shell|admin-shell)"$' Cargo.lock; then
  echo "::error::Cargo.lock still contains a retired shell or Tauri-family package entry."
  grep -n -E '^name = "(tauri|tauri-[^"]+|tao|wry|desktop-shell|admin-shell)"$' Cargo.lock
  exit 1
fi

echo "Slint-only cutover source and dependency checks passed."
