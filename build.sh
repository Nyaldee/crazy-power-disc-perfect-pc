#!/usr/bin/env bash
# Compile le portage pour Linux en release et prépare l'archive à partager :
#   target/Crazy.Power.Disc.Perfect.Linux.tar.gz
#   (Crazy Power Disc Perfect/crazy_power_disc_perfect et online)
# L'archive ne contient que les exécutables : chaque joueur fournit sa propre
# image CD du jeu (voir README.md).
# Il faut Rust (rustup), pkg-config et la bibliothèque du son ALSA :
#   sudo apt install pkg-config libasound2-dev
# Sous Windows, build_linux.bat lance ce script dans WSL.

set -euo pipefail
cd "$(dirname "$0")"

# Lancé par build_linux.bat, bash n'est ni interactif ni un shell de
# connexion : il ne lit pas ~/.profile ni ~/.bashrc, où rustup ajoute
# ~/.cargo/bin au PATH.
if [ -f "$HOME/.cargo/env" ]; then
    . "$HOME/.cargo/env"
fi

if ! command -v cargo >/dev/null; then
    echo "Rust est introuvable : https://rustup.rs" >&2
    exit 1
fi
if ! pkg-config --exists alsa 2>/dev/null; then
    echo "La bibliothèque du son manque : sudo apt install pkg-config libasound2-dev" >&2
    exit 1
fi

# Un dossier à part : les fichiers de Windows restent dans target/release.
TARGET=target/linux
cargo build --release --target-dir "$TARGET"

tar -czf target/Crazy.Power.Disc.Perfect.Linux.tar.gz -C "$TARGET/release" --transform 's,^,Crazy Power Disc Perfect/,' crazy_power_disc_perfect online
echo "target/Crazy.Power.Disc.Perfect.Linux.tar.gz est prêt."
