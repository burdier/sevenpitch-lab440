#!/usr/bin/env bash
# Install a prebuilt Lab 440 bundle, without replacing an existing installation.
set -euo pipefail
src=${1:-"$(cd "$(dirname "$0")" && pwd)"}
case "$(uname -sm)" in
  "Linux x86_64") arch=x86_64-linux ;;
  "Linux aarch64") arch=aarch64-linux ;;
  *) echo "Unsupported Linux architecture" >&2; exit 1 ;;
esac
vst='Lab 440.vst3'
so="Contents/$arch/Lab 440.so"
clap='Lab 440.clap'
editor="$HOME/.local/lib/sevenpitch/lab440/editor"
for path in "$src/$vst/$so" "$src/$clap" "$src/editor"; do
  if [[ ! -s "$path" ]]; then echo "Missing file: $path" >&2; exit 1; fi
done
for path in "$HOME/.vst3/$vst" "$HOME/.clap/$clap" "$editor"; do
  if [[ -e "$path" || -L "$path" ]]; then
    echo "Already installed: $path. Back up and move the old installation before retrying." >&2
    exit 1
  fi
done
install -Dm755 "$src/editor" "$editor"
install -Dm755 "$src/$vst/$so" "$HOME/.vst3/$vst/$so"
install -Dm755 "$src/$clap" "$HOME/.clap/$clap"
echo 'Installed Lab 440 for this user. Rescan VST3 and CLAP instruments in your host.'
