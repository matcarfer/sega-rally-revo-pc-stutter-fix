#!/bin/bash
# Hyprland only: SEGA Rally Revo in fullscreen at the game's resolution, without gamescope.
# If the game resolution (SRR_RES in setup.sh) is lower than the monitor's, the monitor is switched
# to a custom mode of that size for the session: the monitor (or a laptop panel's scaler) stretches
# it to the whole screen, so it costs the GPU nothing. The monitor is restored on exit.
# Needs: hyprctl jq cvt (libxcvt), and linux/hyprland-rule.lua with size = the game resolution.
# On Omarchy the bar and gaps are hidden while the game runs.
# Usage: ./fullscreen.sh ["SEGA Rally.exe" | "SEGA Rally_SSE1.exe"]
BASE="${SRR_BASE:-$HOME/Games/SegaRallyRevo}"
HERE="$(cd "$(dirname "$0")" && pwd)"
RUN="$BASE/run.sh"; [ -x "$RUN" ] || RUN="$HERE/run.sh"
[ -n "$HYPRLAND_INSTANCE_SIGNATURE" ] || { echo "Not a Hyprland session: use run.sh."; exit 1; }

# game resolution = size of the Wine virtual desktop that setup.sh wrote
RES="$(grep -A3 '^\[Software\\\\Wine\\\\Explorer\\\\Desktops\]' "$BASE/prefix/user.reg" |
       sed -n 's/^"Default"="\([0-9]*x[0-9]*\)"/\1/p')"
[[ "$RES" =~ ^[0-9]+x[0-9]+$ ]] || { echo "No virtual desktop size in $BASE/prefix: run setup.sh."; exit 1; }
W="${RES%x*}"; H="${RES#*x}"

read -r MON MW MH < <(hyprctl monitors -j | jq -r '.[] | select(.focused) | "\(.name) \(.width) \(.height)"')
if [ "$MW" = "$W" ] && [ "$MH" = "$H" ]; then
  "$RUN" "$@"; WINEPREFIX="$BASE/prefix" wineserver -w; exit
fi

# CVT timings, with the pixel clock set for exactly 60.00 Hz: with the stutter fix the game runs
# at the refresh rate, and cvt's 59.9 Hz would make it 0.2 % slow
MODE="modeline $(cvt "$W" "$H" 60 | awk '/^Modeline/ { $1 = $2 = ""; $3 = sprintf("%.3f", $7 * $11 * 60 / 1e6); print }' | tr -s ' ' | sed 's/^ //')"
OMARCHY=0; command -v omarchy >/dev/null && OMARCHY=1
restore() {
  [ "$OMARCHY" = 1 ] && omarchy toggle fullscreen desktop off >/dev/null 2>&1
  hyprctl reload >/dev/null   # the monitor comes back from the config
}
trap restore EXIT
# Omarchy's toggle reloads Hyprland, which would undo the mode: run it first
[ "$OMARCHY" = 1 ] && { omarchy toggle fullscreen desktop on >/dev/null 2>&1; sleep 1; }
if [ -f "${XDG_CONFIG_HOME:-$HOME/.config}/hypr/hyprland.lua" ]; then
  hyprctl eval "hl.monitor({ output = \"$MON\", mode = \"$MODE\", position = \"auto\", scale = 1 })" >/dev/null
else
  hyprctl keyword monitor "$MON,$MODE,auto,1" >/dev/null
fi
sleep 1
"$RUN" "$@"
WINEPREFIX="$BASE/prefix" wineserver -w
