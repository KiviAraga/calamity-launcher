#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

if [ ! -e "$HOME/DieWithASmile" ]; then
  ln -s "$PWD/assets" "$HOME/DieWithASmile"
fi

if command -v pacman >/dev/null; then
  for p in mpv kdialog; do
    command -v "$p" >/dev/null 2>&1 || sudo pacman -S --needed --noconfirm "$p"
  done
fi

if ! command -v cargo >/dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  source "$HOME/.cargo/env"
fi

cargo build --release
echo "Готово. Запуск: ./target/release/calamity_launcher"
