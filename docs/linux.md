# Running SEGA Rally Revo (PC v4.060) on Linux, windowed at 1080p

This is the setup used for the measurements. It was tested on Arch Linux (Omarchy, Hyprland)
with:
- Wine 11.23 (pure WoW64) and DXVK (winetricks);
- Mesa 26.3 on an Intel Iris Plus 655.

Players who just want to play can also use Lutris, Proton or Bottles. The parts that matter
are DXVK, builtin `quartz`, and pressing Enter at the black intro screen.

## Quick start

```bash
# Arch: wine wine-mono wine-gecko winetricks gst-plugins-base gst-plugins-good gst-plugins-ugly gst-libav jq
linux/setup.sh "/path/to/Sega Rally Revo"   # builds ~/Games/SegaRallyRevo/{prefix,run.sh,shot.sh}
~/Games/SegaRallyRevo/run.sh                # black screen: press Enter (see "Intro")
```

## What `setup.sh` does, and why

| Step | Why |
|---|---|
| `winetricks dxvk` | D3D9 on Vulkan. |
| `DllOverrides quartz=builtin` | Microsoft's native quartz (`winetricks quartz`) crashes the game with a page fault. |
| Graphics driver `x11` | Needed for the virtual desktop. |
| 1920×1080 virtual desktop via the registry (`Explorer\Desktop=Default`, `Explorer\Desktops\Default=1920x1080`) | The game only supports exclusive fullscreen; this turns it into a window. Launching with `wine explorer /desktop=...` hung. |
| `sega_rally.reg` | The game's `installdir` key (`HKLM\SOFTWARE\Wow6432Node\Sega\SEGA Rally`). |
| `config.ini` in `C:\users\<user>\Documents\SEGA Rally\Saved Games\` | Without it, the game starts at 640×480. The provided file sets 1920×1080, 60 Hz, VSync on, and every quality setting to 0, so an integrated GPU holds a locked 60 fps. CRLF line endings. |
| GStreamer ugly + libav | WMV/ASF decoding. It is still not enough for the intro (see below). |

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

## Tools

- `run.sh [exe]`: launch the game (DXVK logs go to `~/Games/SegaRallyRevo/logs`).
- `DXVK_HUD=fps,frametimes run.sh`: fps overlay.
- `shot.sh out.png`: screenshot of the game window.
- `tools/srctl.py`: read and write the game's memory without a debugger (see TECHNICAL.md §3).
- 32-bit debugging: use `wine 'C:\windows\syswow64\winedbg.exe'`, because the 64-bit winedbg
  cannot unwind WoW64 stacks. **Do not kill it with a breakpoint set**: that crashes the game.
- Keyboard automation: use `tools/xkey.py` (XTest), not `wtype` (Wine misreads its keymap).

## Performance on the test machine

- Default settings: about 55 fps. The GPU-bound frames mask the stutter.
- Everything at 0: a locked 60 fps. **To study the stutter, the game must run at a locked
  60 fps.**
