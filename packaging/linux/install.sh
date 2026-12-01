#!/bin/sh
# Install Edit CBM for the current user: the program in ~/.local/bin, its
# icon, and a menu entry. Run from the unpacked folder.
set -e
cd "$(dirname "$0")"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
mkdir -p "$HOME/.local/bin" "$data/applications"
install -m 755 edit-cbm "$HOME/.local/bin/edit-cbm"
for size in 16 32 48 64 128 256 512; do
    dir="$data/icons/hicolor/${size}x${size}/apps"
    mkdir -p "$dir"
    install -m 644 "icons/edit-cbm-$size.png" "$dir/edit-cbm.png"
done
# The Pet Me fonts the characters are drawn from.
mkdir -p "$data/edit-cbm/assets/fonts"
cp -r assets/fonts/Pet-Me "$data/edit-cbm/assets/fonts/"
# The sample files, for Help > Copy Samples.
mkdir -p "$data/edit-cbm/samples"
cp samples/* "$data/edit-cbm/samples/"
sed "s|^Exec=edit-cbm|Exec=$HOME/.local/bin/edit-cbm|" edit-cbm.desktop \
    > "$data/applications/edit-cbm.desktop"
command -v update-desktop-database >/dev/null && update-desktop-database "$data/applications" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q "$data/icons/hicolor" 2>/dev/null || true
echo "Installed. Edit CBM is in your applications menu;"
echo "the program is $HOME/.local/bin/edit-cbm."
