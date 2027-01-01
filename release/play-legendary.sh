#!/bin/sh
# LEGENDARY RESORT on Linux, for Vodka Continued. "./play-legendary.sh help" says what it can do.
cd "$(dirname "$0")" || exit 1
if ! command -v python3 >/dev/null 2>&1; then
    echo "Python 3 is missing. On Fedora: sudo dnf install python3"
    exit 1
fi
python3 -B resort/linux/legendary_linux.py "$@"
result=$?
[ -t 0 ] && [ $# -eq 0 ] && { printf 'Press Enter to close. '; read -r _; }
exit $result
