#!/bin/sh
# Pokreni kao običan korisnik. Samo pacman traži sudo.
set -eu
cd "$(dirname "$0")"
bin="$HOME/.local/bin/padlink"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
entry="$data/applications/io.padlink.PadLink.desktop"
if [ ! -x target/release/padlink ]; then
    echo "Prvo pokreni cargo build --release --locked" >&2
    exit 1
fi
case "${1:-}" in
    --app-only) ;;
    '')
        if command -v pacman >/dev/null 2>&1; then
            . ./arch/xone-deps.sh
            if ! pacman -T "$headers" "$driver" "$firmware" >/dev/null; then
                echo "Provera i instalacija zavisnosti za Xbox Wireless Adapter"
                sudo pacman -S --needed "$headers" "$driver" "$firmware"
            fi
        else
            echo "Instaliraj xone, firmver i zaglavlja kernela pa koristi --app-only." >&2
            exit 1
        fi ;;
    *) echo "Upotreba: ./install-local.sh [--app-only]" >&2; exit 2 ;;
esac
install -Dm755 target/release/padlink "$bin"
install -Dm644 ui/padlink.svg "$data/icons/hicolor/scalable/apps/io.padlink.PadLink.svg"
install -Dm644 -t "$data/licenses/padlink" LICENSE THIRD-PARTY-NOTICES.txt
mkdir -p "$data/applications"
sed "s|^Exec=padlink|Exec=\"$bin\"|" ui/io.padlink.PadLink.desktop > "$entry"
echo "Instaliran PadLink u $bin"
