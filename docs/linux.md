# Running SEGA Rally Revo (PC v4.060) on Linux

`setup.sh` builds a Wine prefix for any GPU: it picks DXVK or DXVK-Sarek from what the GPU supports
and uses the monitor's resolution unless told otherwise. The game runs in a window (`run.sh`) or,
on Hyprland, in fullscreen (`fullscreen.sh`).

Tested on Arch Linux (Hyprland) with Wine 11.23 (pure WoW64) and Mesa 26.3, on an Intel GPU with
Vulkan 1.3 (DXVK) and on an Intel Haswell GPU with Vulkan 1.2 only (DXVK-Sarek, reduced
resolution). [Test reports](../CONTRIBUTING.md) from other GPUs are welcome.

Players who just want to play can also use Lutris, Proton or Bottles. The parts that matter
are DXVK (or DXVK-Sarek on GPUs without Vulkan 1.3), builtin `quartz`, VSync at 60 Hz, and the
patcher's intro skip (or pressing Enter at the black intro screen).

## Quick start

```bash
# Arch: wine wine-mono wine-gecko winetricks jq libarchive curl vulkan-tools xorg-xrandr
# 1. builds ~/Games/SegaRallyRevo/{Sega Rally Revo,prefix,run.sh,shot.sh}, from the game folder
#    or from an archive (.7z, .zip) that contains it
linux/setup.sh "/path/to/Sega Rally Revo.7z"
# 2. the stutter fix (also skips the intro)
cd ~/Games/SegaRallyRevo/"Sega Rally Revo" && /path/to/SegaRallyRevo-StutterFix-v1.3.1-linux --fix "SEGA Rally.exe" "SEGA Rally_SSE1.exe"
# 3. play, in a window
~/Games/SegaRallyRevo/run.sh
#    or in fullscreen (Hyprland, see "Fullscreen")
~/Games/SegaRallyRevo/fullscreen.sh
```

For arrow-key controls, add `--keys arrows` to the patcher command (after v1.3.1; see the README).

`setup.sh` options (environment variables): `SRR_BASE` (install folder), `SRR_DXVK=auto|dxvk|sarek`
and `SRR_RES=WxH` (default: the current resolution of the first monitor).

Game language: English by default (`linux/sega_rally.reg`). The Linux patcher cannot write the
Wine registry; for Spanish, for example:

```bash
export WINEPREFIX=~/Games/SegaRallyRevo/prefix
for k in 'HKLM\SOFTWARE\Wow6432Node\Sega\SEGA Rally' 'HKLM\SOFTWARE\Sega\SEGA Rally'; do
  wine reg add "$k" /v language /d Spanish /f; done
```

## What `setup.sh` does, and why

| Step | Why |
|---|---|
| `winetricks dxvk`, or DXVK-Sarek | D3D9 on Vulkan. Current DXVK needs Vulkan 1.3; without it (`vulkaninfo`), DXVK-Sarek is installed instead (see "Old GPUs"). |
| `DllOverrides quartz=builtin` | Microsoft's native quartz (`winetricks quartz`) crashes the game with a page fault. |
| Graphics driver `x11` | Needed for the virtual desktop. |
| Virtual desktop at the monitor's resolution, via the registry (`Explorer\Desktop=Default`, `Explorer\Desktops\Default=1920x1080`) | The game only supports exclusive fullscreen; this turns it into a window. Launching with `wine explorer /desktop=...` hung. |
| `sega_rally.reg` | The game's `installdir` key (`HKLM\SOFTWARE\Wow6432Node\Sega\SEGA Rally`). |
| `config.ini` in `C:\users\<user>\Documents\SEGA Rally\Saved Games\` | Without it, the game starts at 640×480. The provided file sets the same resolution, 60 Hz, VSync on, and every quality setting to 0, so an integrated GPU holds a locked 60 fps. CRLF line endings. |
| `dxvk.conf` next to the game | `dxvk.shaderCompilationMethod = "none"` for DXVK-Sarek, and the HUD line, commented out. |
| (optional) GStreamer ugly + libav | WMV/ASF decoding. It is still not enough for the intro (see below), so the patcher's intro skip is simpler. |

## Old GPUs (no Vulkan 1.3): DXVK-Sarek

DXVK 2.0 and later need Vulkan 1.3. With an older driver (for example Intel Haswell's `hasvk`,
Vulkan 1.2) the game fails with "DXVK: No adapters found". `setup.sh` detects this with
`vulkaninfo` and installs DXVK-Sarek instead. Choices **[measured on an Intel Haswell GPU]**:

| Option | Result |
|---|---|
| [DXVK-Sarek](https://github.com/pythonlover02/DXVK-Sarek) (DXVK 1.10 with later fixes, for pre-1.3 GPUs) | best: the highest frame rate, few glitches. `setup.sh` installs it. |
| DXVK 1.10.3 (`winetricks dxvk1103`) | works; last upstream release for Vulkan 1.1/1.2 (2022). |
| WineD3D (OpenGL, `DllOverrides d3d9=builtin`) | no glitches seen, but 40–60 fps where Sarek held 58–60. |
| DXVK 2.x/3.x, dxvk-gplasync | do not start (Vulkan 1.3). |

Sarek's default `dxvk.shaderCompilationMethod = "dyasync"` draws a placeholder while a shader
variant compiles; with it the game showed visual glitches on Haswell. `linux/dxvk.conf` sets
`"none"` (a short hitch the first time an effect appears instead).

## Choosing the resolution: it must hold 60 fps

With the stutter fix the game speed follows the frame rate, so **the game must hold a steady
60 fps**: below that, the whole game runs in slow motion. `setup.sh` starts at the monitor's
resolution with every quality setting at 0. Check it with the DXVK HUD:

```bash
DXVK_HUD=fps,frametimes,gpuload ~/Games/SegaRallyRevo/run.sh
```

If the frame rate drops below 60 or the GPU load stays near 100 %, run `setup.sh` again with a
lower 16:9 resolution, for example `SRR_RES=1600x900`, `1280x720`, `1152x648` or `1088x612`
(the game files are kept; the width must be a multiple of 8 for `fullscreen.sh`). Use the highest
one that holds 60 fps. The game's minimum is 640×480. Halving the resolution and scaling it with
integer scaling or FSR (gamescope) was tried: it looks much worse, and gamescope's FSR pass
cost more than it saved on an integrated GPU.

## Fullscreen

The game only supports exclusive fullscreen, which Wine cannot give under Wayland, so `run.sh`
runs it in a Wine virtual desktop (a window). On Hyprland, `fullscreen.sh` makes that fullscreen:
1. it reads the game resolution from the prefix;
2. if it is lower than the monitor's, it switches the focused monitor to a custom mode of that size
   (CVT timings at exactly 60.00 Hz, scale 1). The monitor, or a laptop panel's scaler, stretches it
   to the whole screen in hardware, at no GPU cost;
3. on Omarchy it hides the bar and gaps;
4. it runs the game, and restores the monitor (`hyprctl reload`) when the game exits.

It needs `cvt` (libxcvt) and `jq`, and the window rule of `linux/hyprland-rule.lua` with the size
set to the game resolution. Wine's Wayland driver (`winewayland`) cannot change the display mode
and crashes the game, so the X11 driver stays. Making the window fullscreen with a Hyprland rule
crashed the game when it recreated its swapchain. On other desktops, set the monitor to the game
resolution with the desktop's own display settings before starting `run.sh`.

## Intro: the game stays black

**[measured]** The game plays its boot `.wmv` files through its own DirectShow renderer, which
asks for 24-bit BGR. winegstreamer fails to negotiate that ("videoconvert: not negotiated"),
so no video object is created. As a result:
- `0x4DB660` reports "not finished" forever;
- the boot sequence loop `0x657110` spins without drawing anything.

**Fix:** press **Enter**, perhaps twice. The "any button" check `0x66B820` skips the sequence.
`tools/srctl.py` presses it automatically.

## Hyprland notes

- `xwayland:force_zero_scaling = true` makes a 1920×1080 X window take 1920×1080 real pixels.
  At scale 2 that is 960×540 logical pixels, hence the size in `linux/hyprland-rule.lua`.
- Hyprland's Lua config uses `hyprctl dispatch 'hl.dsp.focus({window = hl.get_window("address:0x...")})'`.

## Measuring the fix under Linux

`srctl.py` + `sranalyze.py` pair the frame counter with the virtual clock. That is fine for
1.0–1.2, but **with 1.3 it aliases**: about 17–20 % "0" and 17–20 % "2" frames that do not exist
(TECHNICAL.md §4). For 1.3, build a probe exe with `tools/srprobe.py build` and read its histogram
with `srctl.py` (the game must be started by `SR_EXE="SEGA Rally_probe.exe" srctl.py serve out.csv`):

```bash
python3 tools/srctl.py dump b38f54 4   # hist[0..3] at the address "srprobe.py build" prints (SSE2: 0xB38F54)
                                       # read it twice during the demo or a race and subtract
```

## Tools

- `run.sh [exe]`: launch the game (DXVK logs go to `~/Games/SegaRallyRevo/logs`).
- `fullscreen.sh [exe]`: the same, in fullscreen on Hyprland (see "Fullscreen").
- `DXVK_HUD=fps,frametimes run.sh`: fps overlay.
- `shot.sh out.png`: screenshot of the game window.
- `tools/srctl.py`: read and write the game's memory without a debugger (see TECHNICAL.md §3).
- 32-bit debugging: use `wine 'C:\windows\syswow64\winedbg.exe'`, because the 64-bit winedbg
  cannot unwind WoW64 stacks. **Do not kill it with a breakpoint set**: that crashes the game.
- Keyboard automation: use `tools/xkey.py` (XTest), not `wtype` (Wine misreads its keymap).

## Performance and the stutter

- Default settings: about 55 fps. The GPU-bound frames mask the stutter.
- Everything at 0: a locked 60 fps. **To study the stutter, the game must run at a locked
  60 fps.**
