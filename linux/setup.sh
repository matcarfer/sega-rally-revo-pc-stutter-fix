#!/bin/bash
# Builds the Linux/Wine environment used for this research from scratch (tested on Arch / Omarchy).
# Needs: wine wine-mono wine-gecko winetricks gst-plugins-{base,good,ugly} gst-libav jq bsdtar
#        (+ python-pefile python-capstone for tools/disasm.py)
# Usage: setup.sh "/path/to/game-folder-or-archive"
#   The argument is either the installed "Sega Rally Revo" folder (with "SEGA Rally.exe" v4.060)
#   or an archive containing that folder.
set -e
BASE="${SRR_BASE:-$HOME/Games/SegaRallyRevo}"
HERE="$(cd "$(dirname "$0")" && pwd)"
export WINEPREFIX="$BASE/prefix" WINEDEBUG=-all
mkdir -p "$BASE/logs"
if [ ! -d "$BASE/Sega Rally Revo" ]; then
  if [ -d "$1" ]; then cp -r "$1" "$BASE/Sega Rally Revo"; else (cd "$BASE" && bsdtar -xf "$1"); fi
fi
wineboot -i
winetricks -q dxvk
# quartz MUST stay builtin: winetricks' native quartz crashes the game
wine reg add 'HKCU\Software\Wine\DllOverrides' /v quartz /d builtin /f
wine reg add 'HKCU\Software\Wine\Drivers' /v Graphics /d x11 /f
wine reg add 'HKCU\Software\Wine\Explorer' /v Desktop /d Default /f
wine reg add 'HKCU\Software\Wine\Explorer\Desktops' /v Default /d 1920x1080 /f
mkdir -p "$WINEPREFIX/drive_c/Games"
ln -sfn "$BASE/Sega Rally Revo" "$WINEPREFIX/drive_c/Games/SegaRallyRevo"
wine regedit /S "Z:$(echo "$HERE/sega_rally.reg" | tr / '\\')"
CFG="$WINEPREFIX/drive_c/users/$USER/Documents/SEGA Rally/Saved Games"
mkdir -p "$CFG"
sed 's/$/\r/' "$HERE/config.ini" > "$CFG/config.ini"   # the game expects CRLF
cp "$HERE/run.sh" "$HERE/shot.sh" "$BASE/"; chmod +x "$BASE"/*.sh
echo "Done. Run $BASE/run.sh and press Enter to skip the intro."
