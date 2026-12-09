#!/bin/bash
# SEGA Rally Revo in a 1920x1080 window (Wine virtual desktop via registry, X11 driver, DXVK).
# Usage: ./run.sh ["SEGA Rally.exe" | "SEGA Rally_SSE1.exe"]
BASE="${SRR_BASE:-$HOME/Games/SegaRallyRevo}"
export WINEPREFIX="$BASE/prefix"
export WINEDEBUG="${WINEDEBUG:--all}"
export DXVK_LOG_PATH="$BASE/logs"
mkdir -p "$DXVK_LOG_PATH"
cd "$BASE/Sega Rally Revo" || exit 1
# Under Wine the intro videos do not play (DirectShow fails) and the game waits for them forever:
# press Enter (maybe twice) to skip them.
exec wine "${1:-SEGA Rally.exe}"
