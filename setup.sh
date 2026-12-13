#!/usr/bin/env bash
# Run once per machine. Safe to re-run: it skips whatever is already set up.
set -euo pipefail
cd "$(dirname "$0")"

# System packages
pkgs=()
command -v cc   >/dev/null || pkgs+=(build-essential)
command -v curl >/dev/null || pkgs+=(curl)
command -v git  >/dev/null || pkgs+=(git)
command -v gh   >/dev/null || pkgs+=(gh)
if ((${#pkgs[@]})); then
  if ! command -v apt-get >/dev/null; then
    echo "No apt here. Install these with your package manager, then re-run: ${pkgs[*]}"
    exit 1
  fi
  echo "==> Installing ${pkgs[*]}"
  sudo apt-get update
  sudo apt-get install -y "${pkgs[@]}"
fi

# Rust
if [ ! -x "$HOME/.cargo/bin/cargo" ] && ! command -v cargo >/dev/null; then
  echo "==> Installing Rust"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
fi
if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi

# Git identity, so commits work
if ! git config user.name >/dev/null; then
  read -rp "Name for your git commits: " name
  git config --global user.name "$name"
fi
if ! git config user.email >/dev/null; then
  read -rp "Email for your git commits: " email
  git config --global user.email "$email"
fi

# In this repo only: replay local work on top of what the other machine pushed
git config pull.rebase true
git config rebase.autoStash true

# GitHub login, needed for the private repo
if ! gh auth status >/dev/null 2>&1; then
  echo "==> Logging in to GitHub"
  gh auth login --hostname github.com --git-protocol https --web
fi
gh auth setup-git

echo "==> Checking that everything builds"
cargo test --quiet

echo
echo "Ready. Open a new terminal (or run: . ~/.cargo/env), then try: cargo day 01"
