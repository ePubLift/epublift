#!/bin/sh
# Put ePubLift, with its icon, in the applications menu of this user; no root
# needed. It points at the program in this folder: after moving the folder,
# run it again. `./add-to-menu.sh --remove` takes the entry out.
set -eu

here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
data=${XDG_DATA_HOME:-$HOME/.local/share}
# The entry's name is the window's app id: that is how a Wayland desktop finds
# the icon for the window.
entry=$data/applications/ePubLift.desktop
icon=$data/icons/hicolor/scalable/apps/ePubLift.svg

refresh() {
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$data/applications" >/dev/null 2>&1 || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -q -t -f "$data/icons/hicolor" >/dev/null 2>&1 || true
    fi
}

case ${1:-} in
--remove)
    rm -f "$entry" "$icon"
    refresh
    echo "ePubLift is out of the applications menu."
    exit 0
    ;;
"") ;;
*)
    echo "usage: $0 [--remove]" >&2
    exit 2
    ;;
esac

if [ ! -x "$here/epublift-gui" ]; then
    echo "epublift-gui is not in $here" >&2
    exit 1
fi
# The Desktop Entry rules for a quoted path: \ " ` $ escaped, each backslash
# doubled once more as in every string value, and % doubled.
exec_path=$(printf '%s' "$here/epublift-gui" |
    sed -e 's/[\\"`$]/\\&/g' -e 's/\\/\\\\/g' -e 's/%/%%/g')

mkdir -p "$(dirname -- "$entry")" "$(dirname -- "$icon")"
cp "$here/ePubLift.svg" "$icon"
cat >"$entry" <<EOF
[Desktop Entry]
Type=Application
Name=ePubLift
Exec="$exec_path"
Icon=ePubLift
Terminal=false
Categories=Office;Publishing;
Keywords=epub;ebook;kobo;
StartupWMClass=ePubLift
EOF
refresh
echo "ePubLift is in the applications menu: $entry"
