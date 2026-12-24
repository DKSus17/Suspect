#!/usr/bin/env bash
# Builds the launcher from this repository and installs it for this user, without administrator rights.
# Run it again after `git pull` to update. `bash launcher/linux/install.sh --remove` takes it away.
set -euo pipefail

usage() {
    echo 'Usage: bash launcher/linux/install.sh [--remove]'
    echo 'Builds the launcher and installs it for this user. Run it again to update.'
    echo '--remove takes the launcher away and keeps the game data.'
}

remove=
case $#:${1:-} in
    0:) ;;
    1:--remove) remove=1 ;;
    1:-h | 1:--help) usage; exit 0 ;;
    *) usage >&2; exit 2 ;;
esac

if [[ $EUID == 0 ]]; then
    echo 'Run this as your own user, without sudo. It installs the launcher for that user only.' >&2
    exit 1
fi

[[ ${HOME:-} == /* ]] || { echo 'HOME must be an absolute path.' >&2; exit 1; }
data=${XDG_DATA_HOME:-$HOME/.local/share}
[[ $data == /* ]] || { echo 'XDG_DATA_HOME must be an absolute path.' >&2; exit 1; }
name=victory-suspect-launcher
program=$HOME/.local/bin/$name
hicolor=$data/icons/hicolor
icon=$hicolor/256x256/apps/$name.png
entry=$data/applications/$name.desktop
# Hidden: gives the game's window (Wine's class victory-suspect.exe) a name and an icon in docks and taskbars.
window_entry=$data/applications/victory-suspect.desktop

if [[ $remove ]]; then
    rm -f -- "$program" "$icon" "$entry" "$window_entry"
    rm -rf -- "$data/com.suspect.victory.launcher"
    kept=${VICTORY_SUSPECT_HOME:-$data/VIctorySuspect}
    echo "Removed the launcher. Engine versions, saved games and caches in $kept are kept."
    exit 0
fi

here=$(dirname -- "$(readlink -f -- "${BASH_SOURCE[0]}")")
repo=$(cd -- "$here/../.." && pwd)
client="$repo/launcher-linux/src-tauri"

# The packages of README.md for this distribution.
packages() {
    local id='' like=''
    if [[ -r /etc/os-release ]]; then
        id=$(. /etc/os-release; printf '%s' "${ID:-}")
        like=$(. /etc/os-release; printf '%s' "${ID_LIKE:-}")
    fi
    case " $id $like " in
        *' cachyos '*)
            echo '  sudo pacman -Syu --needed base-devel git rust webkit2gtk-4.1 cabextract vulkan-tools xorg-xrandr umu-launcher proton-cachyos-slr'
            echo '  With rustup installed, leave out rust and run: rustup default stable && rustup update' ;;
        *' arch '*)
            echo '  sudo pacman -Syu --needed base-devel git rust webkit2gtk-4.1 cabextract vulkan-tools xorg-xrandr umu-launcher nvidia-utils lib32-nvidia-utils'
            echo '  umu-launcher and lib32-nvidia-utils are in multilib: enable it in /etc/pacman.conf first.'
            echo '  With rustup installed, leave out rust and run: rustup default stable && rustup update' ;;
        *' fedora '*)
            echo '  sudo dnf install gcc git pkgconf-pkg-config rust cargo webkit2gtk4.1-devel cabextract vulkan-tools xrandr'
            echo '  umu-launcher: https://github.com/Open-Wine-Components/umu-launcher/releases' ;;
        *' debian '* | *' ubuntu '*)
            echo '  sudo apt install build-essential git pkg-config libwebkit2gtk-4.1-dev cabextract vulkan-tools x11-xserver-utils rustup'
            echo '  rustup default stable'
            echo '  umu-launcher: https://github.com/Open-Wine-Components/umu-launcher/releases' ;;
        *) echo '  See launcher/linux/README.md.' ;;
    esac
}

need_rust=1.98
missing=()
for tool in cargo rustc cc pkg-config; do
    command -v "$tool" >/dev/null || missing+=("$tool")
done
if command -v pkg-config >/dev/null && ! pkg-config --exists webkit2gtk-4.1 2>/dev/null; then
    missing+=('the webkit2gtk-4.1 development files')
fi
if command -v rustc >/dev/null; then
    # rustup without a toolchain has a rustc that only fails. Asked in the client's folder, as the build is.
    rust=$( (cd -- "$client" && rustc --version 2>/dev/null) | sed -n 's/^rustc \([0-9]*\.[0-9]*\).*/\1/p') || rust=
    oldest=$(printf '%s\n' "$need_rust" "${rust:-0}" | sort -V | sed -n 1p)
    [[ $oldest == "$need_rust" ]] || missing+=("Rust $need_rust or newer (found: ${rust:-no toolchain})")
fi
if ((${#missing[@]})); then
    printf 'Missing: %s\n' "${missing[@]}" >&2
    echo 'Install what the launcher needs, then run this again:' >&2
    packages >&2
    exit 1
fi

# Said now, not after minutes of building.
for folder in "${program%/*}" "${icon%/*}" "${entry%/*}"; do
    if ! mkdir -p -- "$folder" 2>/dev/null || [[ ! -w $folder ]]; then
        echo "Cannot write in $folder. The launcher installs into your home folder: make it writable, then run this again." >&2
        exit 1
    fi
done

target=${CARGO_TARGET_DIR:-$repo/target/launcher-linux}
[[ $target == /* ]] || target=$PWD/$target
host=$(rustc -vV | sed -n 's/^host: //p')
echo 'Building the launcher. The first build takes a few minutes.'
(
    cd -- "$client"
    # --target keeps cargo's build.target from moving or changing the build.
    CARGO_TARGET_DIR=$target cargo build --release --locked --target "$host" --features tauri/custom-protocol
)

install -D -m 0755 -- "$target/$host/release/$name" "$program"
install -D -m 0644 -- "$client/icons/icon.png" "$icon"
# GTK trusts an existing user icon cache, which does not list the new icon.
if [[ -f $hicolor/icon-theme.cache ]]; then
    gtk-update-icon-cache -q -t -f -- "$hicolor" 2>/dev/null || touch -- "$hicolor"
fi

# A desktop entry's Exec quotes "\", `, $ and " with \, then escapes \ and % once more.
quoted=$program
for c in '\' '`' '$' '"'; do quoted=${quoted//"$c"/"\\$c"}; done
quoted=${quoted//'\'/'\\'}
quoted=${quoted//'%'/'%%'}
for e in "$entry" "$window_entry"; do
    template=$(<"$here/${e##*/}")
    printf '%s\n' "${template//@PROGRAM@/"$quoted"}" > "$e"
    chmod 0644 -- "$e"
done

# Not needed to build, but to play.
lacking=()
for tool in umu-run cabextract vulkaninfo xrandr; do
    command -v "$tool" >/dev/null || lacking+=("$tool")
done
if ((${#lacking[@]})); then
    echo "Warning: not found: ${lacking[*]}. The launcher needs them to set up and start the game:" >&2
    packages >&2
fi
case :$PATH: in
    *":$HOME/.local/bin:"* | *":$HOME/.local/bin/:"*) ;;
    *) echo "Note: $HOME/.local/bin is not in PATH. The menu entry works anyway." >&2 ;;
esac
if ! version=$("$program" --version | sed -n 's/.*"launcher": *"\([^"]*\)".*/\1/p') || [[ ! $version ]]; then
    echo "Installed $program, but it does not start here: run it in a terminal to see why." >&2
    exit 1
fi
echo "Installed version $version as $program. Start \"VIctory Suspect Launcher\" from the applications menu."
echo "At the first start, choose Versions: Add local ZIP if you were given the engine as a ZIP, or Download engine for the public one, from this project's GitHub releases."
echo "If something does not work: \"$program\" --doctor"
