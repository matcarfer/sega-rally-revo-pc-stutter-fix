#!/bin/bash
# SEGA Rally Revo in a window at the resolution setup.sh chose (Wine virtual desktop via the registry,
# X11 driver, DXVK). For fullscreen on Hyprland, use fullscreen.sh.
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
