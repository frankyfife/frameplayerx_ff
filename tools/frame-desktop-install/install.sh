#!/bin/bash
# Installs FramePlayerX from a terminal: on a Steam Frame, in Desktop Mode, or
# the PC version on a Linux PC. The website serves this file, so installing is
# one command:
#
#   curl -fsSL https://raw.githubusercontent.com/frankyfife/frameplayerx_ff/main/tools/frame-desktop-install/install.sh | bash
#
# It runs the latest release's frameplayerx-desktop-install.py, which takes
# any options:
#
#   curl -fsSL https://raw.githubusercontent.com/frankyfife/frameplayerx_ff/main/tools/frame-desktop-install/install.sh | bash -s -- --beta
#   curl -fsSL https://raw.githubusercontent.com/frankyfife/frameplayerx_ff/main/tools/frame-desktop-install/install.sh | bash -s -- --remove
set -euo pipefail

INSTALLER=https://github.com/frankyfife/frameplayerx_ff/releases/latest/download/frameplayerx-desktop-install.py

# A function called on the last line, so a download that breaks off runs nothing.
main() {
    if ! command -v python3 > /dev/null; then
        echo "This needs Python 3. Install the python3 package, then run it again." >&2
        exit 1
    fi
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    if ! curl -fsSL --retry 3 "$INSTALLER" -o "$tmp/frameplayerx-desktop-install.py"; then
        echo "Couldn't download the installer. Check the connection and try again." >&2
        exit 1
    fi
    # Input is the pipe this script came through, so questions need the terminal.
    if { : < /dev/tty; } 2> /dev/null; then
        python3 "$tmp/frameplayerx-desktop-install.py" "$@" < /dev/tty
    else
        python3 "$tmp/frameplayerx-desktop-install.py" "$@" < /dev/null
    fi
}

main "$@"
