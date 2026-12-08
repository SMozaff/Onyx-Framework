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

if find crates/bins -name tauri.conf.json -o -name Tauri.toml | grep -q .; then
  echo "::error::Tauri application configuration remains under crates/bins."
  exit 1
fi

if grep -R -ni -E '(@tauri-apps|tauri-action|tauri-build|tauri-plugin|tauri\.conf|tauri-cli)' Cargo.toml crates/bins/desktop-slint crates/bins/admin-slint .github/workflows .github/dependabot.yml; then
  echo "::error::Active Slint application/build configuration still references Tauri."
  exit 1
fi

for package in tauri tauri-build tauri-plugin-dialog; do
  if cargo tree --locked --workspace -i "$package" >/dev/null 2>&1; then
    echo "::error::Tauri package remains in the active Cargo workspace graph: $package"
    cargo tree --locked --workspace -i "$package"
    exit 1
  fi
done

if grep -Eq '^name = "(tauri|tauri-build|tauri-plugin-dialog|desktop-shell|admin-shell)"
  echo "::error::Cargo.lock still contains a retired shell or Tauri package entry."
  grep -n -E '^name = "(tauri|tauri-build|tauri-plugin-dialog|desktop-shell|admin-shell)"
  exit 1
fi

echo "Slint-only cutover source and dependency checks passed."
 Cargo.lock; then
  echo "::error::Cargo.lock still contains a retired shell or Tauri package entry."
  grep -n -E '^name = "(tauri|tauri-build|tauri-plugin-dialog|desktop-shell|admin-shell)"
 Cargo.lock
  exit 1
fi

echo "Slint-only cutover source and dependency checks passed."
 Cargo.lock
  exit 1
fi

echo "Slint-only cutover source and dependency checks passed."
 Cargo.lock; then
  echo "::error::Cargo.lock still contains a retired shell or Tauri package entry."
  grep -n -E '^name = "(tauri|tauri-build|tauri-plugin-dialog|desktop-shell|admin-shell)"
 Cargo.lock
  exit 1
fi

echo "Slint-only cutover source and dependency checks passed."
