#!/bin/bash
# Builds the Linux/Wine environment for SEGA Rally Revo from scratch (tested on Arch / Omarchy).
# Needs: wine wine-mono wine-gecko winetricks jq bsdtar curl vulkan-tools xorg-xrandr
#        (+ gst-plugins-{base,good,ugly} gst-libav only to try the intro videos;
#         + python-pefile python-capstone for tools/disasm.py)
# Usage: setup.sh "/path/to/game-folder-or-archive"
#   The argument is either the installed game folder (with "SEGA Rally.exe" v4.060) or an archive
#   (.7z, .zip, ...) that contains it, under any folder name.
# Options (environment):
#   SRR_BASE=DIR      where to build everything (default ~/Games/SegaRallyRevo)
#   SRR_DXVK=auto     auto (default): DXVK if the GPU has Vulkan 1.3, otherwise DXVK-Sarek;
#                     dxvk / sarek: force one
#   SRR_RES=WxH       game resolution (default: the current resolution of the first monitor)
set -e
BASE="${SRR_BASE:-$HOME/Games/SegaRallyRevo}"
HERE="$(cd "$(dirname "$0")" && pwd)"
GAME="$BASE/Sega Rally Revo"
export WINEPREFIX="$BASE/prefix" WINEDEBUG=-all
mkdir -p "$BASE/logs"

# --- game files ----------------------------------------------------------------------------------
if [ ! -d "$GAME" ]; then
  if [ -d "$1" ]; then
    cp -r "$1" "$GAME"
  else
    tmp="$(mktemp -d "$BASE/extract.XXXX")"
    echo "Extracting $1 ..."
    bsdtar -xf "$1" -C "$tmp"
    exe="$(find "$tmp" -name 'SEGA Rally.exe' -print -quit)"
    [ -n "$exe" ] || { echo "No 'SEGA Rally.exe' in $1"; exit 1; }
    mv "$(dirname "$exe")" "$GAME"   # the archive's folder may be "Sega Rally", "Sega Rally Revo", ...
    rm -rf "$tmp"
  fi
fi

# --- Vulkan version -> DXVK or DXVK-Sarek ---------------------------------------------------------
# Highest Vulkan version among the real GPUs (CPU renderers such as llvmpipe are skipped).
vk_api() {
  vulkaninfo --summary 2>/dev/null | awk '
    /apiVersion/ { split($3, v, "."); api = v[1] * 100 + v[2] }
    /deviceType/ { if ($3 != "PHYSICAL_DEVICE_TYPE_CPU" && api > best) best = api }
    END { print best + 0 }'
}
DXVK="${SRR_DXVK:-auto}"
if [ "$DXVK" = auto ]; then
  if ! command -v vulkaninfo >/dev/null; then
    echo "vulkaninfo not found (package vulkan-tools): assuming Vulkan 1.3 and installing DXVK."
    echo "If the game then fails with 'No adapters found', re-run with SRR_DXVK=sarek."
    DXVK=dxvk
  elif [ "$(vk_api)" -ge 103 ]; then
    DXVK=dxvk
  else
    echo "This GPU has no Vulkan 1.3 (current DXVK needs it): installing DXVK-Sarek instead."
    DXVK=sarek
  fi
fi

wineboot -i
if [ "$DXVK" = sarek ]; then
  # DXVK-Sarek: DXVK 1.10.x kept up to date for GPUs without Vulkan 1.3 (e.g. Intel Haswell).
  url="$(curl -fsSL https://api.github.com/repos/pythonlover02/DXVK-Sarek/releases/latest \
        | jq -r '[.assets[].browser_download_url | select(test("dxvk-sarek-[0-9.]+\\.tar\\.gz$"))][0]')"
  tmp="$(mktemp -d)"; curl -fsSL "$url" | tar -xz -C "$tmp"
  src="$(dirname "$(find "$tmp" -path '*/x32/d3d9.dll' -print -quit)")/.."
  for d in d3d8 d3d9 d3d10core d3d11 dxgi; do
    cp "$src/x32/$d.dll" "$WINEPREFIX/drive_c/windows/syswow64/"
    cp "$src/x64/$d.dll" "$WINEPREFIX/drive_c/windows/system32/"
    wine reg add 'HKCU\Software\Wine\DllOverrides' /v "$d" /d native /f >/dev/null
  done
  rm -rf "$tmp"
  echo "Installed $(basename "$url" .tar.gz)."
else
  winetricks -q dxvk
fi

# --- resolution -----------------------------------------------------------------------------------
RES="${SRR_RES:-$(xrandr --current 2>/dev/null | awk '/\*/ { print $1; exit }')}"
[[ "$RES" =~ ^[0-9]+x[0-9]+$ ]] || RES=1920x1080
W="${RES%x*}"; H="${RES#*x}"

# --- Wine settings --------------------------------------------------------------------------------
# quartz MUST stay builtin: winetricks' native quartz crashes the game
wine reg add 'HKCU\Software\Wine\DllOverrides' /v quartz /d builtin /f
wine reg add 'HKCU\Software\Wine\Drivers' /v Graphics /d x11 /f
wine reg add 'HKCU\Software\Wine\Explorer' /v Desktop /d Default /f
wine reg add 'HKCU\Software\Wine\Explorer\Desktops' /v Default /d "$RES" /f
mkdir -p "$WINEPREFIX/drive_c/Games"
ln -sfn "$GAME" "$WINEPREFIX/drive_c/Games/SegaRallyRevo"
wine regedit /S "Z:$(echo "$HERE/sega_rally.reg" | tr / '\\')"

# --- game settings --------------------------------------------------------------------------------
CFG="$WINEPREFIX/drive_c/users/$USER/Documents/SEGA Rally/Saved Games"
mkdir -p "$CFG"
# the game expects CRLF; normalise whatever line endings the file has
sed -e "s/^HorizontalResolution=.*/HorizontalResolution=$W/" -e "s/^VerticalResolution=.*/VerticalResolution=$H/" \
    -e 's/\r*$/\r/' "$HERE/config.ini" > "$CFG/config.ini"
[ -f "$GAME/dxvk.conf" ] || cp "$HERE/dxvk.conf" "$GAME/dxvk.conf"
cp "$HERE/run.sh" "$HERE/fullscreen.sh" "$HERE/shot.sh" "$BASE/"; chmod +x "$BASE"/*.sh

echo
echo "Done: $DXVK, ${W}x${H}, every quality setting at 0 (Low)."
echo "Run $BASE/run.sh. Without the patcher's intro skip, press Enter at the black screen."
echo "If the game does not hold 60 fps (DXVK_HUD=fps,frametimes $BASE/run.sh), run setup.sh again"
echo "with a lower SRR_RES, e.g. SRR_RES=1280x720: with the stutter fix the game speed follows the fps."
echo "Hyprland: add this rule to your config. Fullscreen: $BASE/fullscreen.sh. In a window at a"
echo "monitor scale other than 1, divide the size by the scale (see linux/hyprland-rule.lua)."
echo "  o.window({ class = \"^explorer\\\\.exe\$\", title = \"^Wine Desktop\$\" }, { float = true, center = true, size = { $W, $H } })"
