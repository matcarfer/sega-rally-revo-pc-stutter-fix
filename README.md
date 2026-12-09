<p align="center"><img src="docs/icon/icon.png" width="96" alt="SEGA Rally Revo Stutter Fix"></p>

<h1 align="center">SEGA Rally Revo PC — Stutter Fix</h1>

<h2 align="center"><a href="https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases/download/v1.3.1/SegaRallyRevo-StutterFix-v1.3.1.exe">⬇ Download the patcher v1.3.1 (Windows)</a></h2>

<p align="center">
  <a href="https://cafecito.app/matcarfer">☕ Cafecito</a> · <a href="https://www.matecito.co/matcarfer">🧉 Matecito</a> · <a href="https://link.mercadopago.com.ar/matcarfer">💙 Mercado Pago</a> · <a href="https://ko-fi.com/matcarfer">☕ Ko-fi</a> · <a href="https://www.patreon.com/matcarfer">❤ Patreon</a> · <a href="https://github.com/sponsors/matcarfer">💖 GitHub Sponsors</a><br><br>
<b>Removes the constant micro-stutter of SEGA Rally Revo on PC.</b> The car and the scenery move smoothly at 60 fps again.<br>
One small .exe, no install, open source (GPL-3.0). Optional: skip the intro videos, choose the game language.
</p>

![In-race screenshot](docs/images/race.jpg)

<p align="center"><a href="https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases/download/v1.3.1/SegaRallyRevo-StutterFix-v1.3.1-linux">Linux build</a> · <a href="https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases/latest">Latest release</a> · <a href="https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases">All releases</a>
</p>

---

## How to use it

1. Copy **`SegaRallyRevo-StutterFix-v1.3.1.exe`** (the file name carries its version) into the game folder, next to `SEGA Rally.exe`.
2. Double-click it and pick an option:
   ```
   1) Install the stutter fix + skip the intro videos   (recommended)
   2) Install the stutter fix, keep the intro videos
   3) Change the game language (default: English)
   4) Restore the original files
   5) Keyboard controls (original, or arrow keys)
   ```
   Options 1 and 2 patch `SEGA Rally.exe` and `SEGA Rally_SSE1.exe` and keep a backup of each
   one as `.orig`. They also set the game's registry keys, the same ones as the `SEGA Rally.reg`
   file that comes with the game: install folder, region (`Europe`) and language (**English** by
   default, or the language already set). So no `.reg` file is needed. Option 3 changes the
   language. Windows asks for administrator permission the first time the registry is written.
3. Play as usual, with **VSync on** and a **60 Hz** (or 120 Hz) refresh rate.

### Keyboard controls (optional)

The game cannot redefine its keys. Option 5 (or `--keys arrows` / `--keys default` on the command
line) switches between two layouts. It works with or without the stutter fix and can be undone.
Not in v1.3.1: it comes with the next release (or build the patcher from source).

| Action | Original | Arrow keys |
|---|---|---|
| Accelerate / brake and reverse | A / Z | ↑ / ↓ |
| Steer left / right | , / . | ← / → |
| Handbrake | Space | Space |
| Gear up / down (manual gearbox) | S / X | A / Z |
| Change camera | left Ctrl | C |

Menus are not affected. With the arrow layout the hash of the `.exe` is not one of those in the
table below.

**To undo or change your choice:** run the patcher again. Option 4 puts the originals back.
If you used version 1.0.x, run option 1 or 2 again to update.

> On Linux (Wine / Proton / Lutris), run the `.exe` with the same Wine prefix, or use the
> Linux build: `./SegaRallyRevo-StutterFix-v1.3.1-linux "/path/to/game folder/SEGA Rally.exe"`.
> A ready-made Wine setup (DXVK, or DXVK-Sarek on GPUs without Vulkan 1.3; a resolution that
> holds 60 fps; window or fullscreen) is in [docs/linux.md](docs/linux.md).

## Which version of the game?

You need **SEGA Rally Revo PC v4.060**, the last official update.

> **Important:** the executables used to develop and test this fix are **third-party no-CD
> (cracked) v4.060 executables, not the original retail ones.** The original retail exe has not
> been tested yet, and its hashes are not in the list below. If you own the original, please run
> the patcher (it will not modify an unknown exe by default) and
> [report the hash](https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/issues) it prints.

The patcher checks every file before touching it:

- **Known file** (its SHA-256 is in the list below): the patcher applies the fix and checks that
  the result is bit-for-bit identical to the version that was tested.
- **Unknown file** (the original retail exe, another no-CD exe, a DRM-free release, …): the patcher still analyses it.
  If it is compatible, the patcher says so and does **not** patch it unless you ask for it with
  `--experimental`. Please [open an issue](https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/issues)
  with the hash (`SegaRallyRevo-StutterFix-v1.3.1.exe --hash` prints it), so it can be tested and added.
- **Anything else:** the patcher refuses and changes nothing.

| File (no-CD v4.060, **not retail**) | SHA-256 before patching | after option 1 (fix + no intro) | after option 2 (fix only) |
|---|---|---|---|
| `SEGA Rally.exe` (SSE2) | `ad84ecea6ac5e86e1f1a420f07595866429bba63e7c489b40661a8032ba391d7` | `56c6f379fb21940c8bef881adb7a1b3c58b55d4c63aa641be49c783bcd5351fd` | `5cfcfaf74a8e9c81d1094805d19d86899b450165874f546c3c6c735125cd8225` |
| `SEGA Rally_SSE1.exe` | `22655a54bad6932239ade58325703bd4b5a2020376737748026443fa5aadf76e` | `5cee4bf52286bf6ddf7a1fc0003f31a6d9e28164dff5f609a81c8d1b4ee70eab` | `24849dffcb18fc117536464dbf12dc08ddfe61edbb50f112e6f84ec8d591107a` |

No game files are distributed here, only the patcher. The project does not provide, link to or
endorse any cracked executable: the hashes only identify which files were tested.

## What it fixes (the short version)

The game updates its world **62.5 times per second**, but your screen shows **60 frames per
second**, and the game never blends between updates. So roughly 7 times every second, a frame
shows either no movement or a double step. You perceive this as a constant stutter, even when
the frame counter reads a perfect 60 fps.

The patch makes the game do **exactly one update per frame shown**. Since 1.3 the renderer itself
asks for that update and waits for it before drawing, so it works the same with the game's own
Direct3D 9, with DXVK, and under Wine/Proton.

![Steps per frame, before and after](docs/images/steps_per_frame.png)

![Hitch rate per configuration](docs/images/hitches.png)

### What you get

- **No more micro-stutter:** every frame shows exactly one update. Measured on Windows with the
  game's own Direct3D 9: 100 % of frames (unpatched: about 88 %; patch 1.2: 91 %). Confirmed by
  eye in a driven race.
- **No DXVK or other tools needed** on Windows (since 1.3). It also works with DXVK and on
  Linux with Wine/Proton.
- **Smaller jumps after a hitch:** if a frame comes late, the game catches up by at most one
  update every 30 ms instead of one every 16 ms, so the jump after a hitch is about half as big.
- **Optional intro skip:** the SEGA/developer logos and the intro movie go away; the game goes
  straight to the title screen. The attract demo still plays if you wait there.
- **Optional language setting** and the game's registry keys set for you (options 1–3).
- **Safe and reversible:** the original files are kept as `.orig`, option 4 restores them, and the
  patcher refuses any exe it does not recognise.

### Trade-offs (read this)

- **The game runs 4 % slower** (60 updates per second instead of 62.5), the same as the old
  community "0.96 speed hack" workaround. Physics is unchanged: every update is still exactly
  16 ms of game time, so lap times should stay comparable; a race just takes 4 % longer in real
  time.
- **The game speed follows the frame rate.** It must hold 60 fps:
  - **If your PC drops below 60 fps, the game slows down** (45 fps = 75 % speed) instead of
    skipping. On a PC that is just barely at 60 fps, lower the graphics settings or the resolution.
  - **Above 60 fps it runs faster** (120 fps = double speed). Keep **VSync on** and the game's
    refresh rate at **60 Hz** (both are the defaults; in full screen the game switches the monitor
    to the `RefreshRate` of its `config.ini`, normally 60, even on a 144 Hz screen). In a window,
    or with G-Sync/FreeSync on a faster screen, cap it at 60 fps in the GPU driver.
- **Updates and drawing no longer overlap**, so each frame needs a little more CPU time. That is
  no problem on any PC from the last 15 years, but a very old CPU could fall below 60 fps.
- **Loading screens:** when a frame takes longer than 30 ms the game still advances, but every
  30 ms instead of every 16, so loading animations can run slower. A single long frame during
  a race can show two updates at once (it coincides with a hitch that was there anyway).
- **Antivirus:** the patcher is not code-signed and modifies an exe, so some antivirus programs
  may flag it. It is built from this source by GitHub Actions; `SHA256SUMS` is in each release.

### Not tested yet

- **Multiplayer (LAN/online):** untested. Two PCs running at different speeds (one patched, one
  not, or one below 60 fps) could get out of sync. Patch every PC and keep all at 60 fps.
- **Other executables:** only the v4.060 executables listed above. Any other build is refused,
  never broken.
- **Other setups with 1.3:** measured on Windows 11 + NVIDIA (native D3D9) and on Linux/Wine with
  an Intel Haswell iGPU (DXVK-Sarek, 99.7 % one-step frames). Windows + DXVK, AMD GPUs and
  G-Sync/FreeSync should behave the same by design, but are not measured yet.
  [Test reports](CONTRIBUTING.md) are welcome.

## FAQ

**Is it safe?** The patcher is open source (this repository, GPL-3.0) and built by
[GitHub Actions](.github/workflows/release.yml) straight from this code. It only writes
`SEGA Rally.exe`, `SEGA Rally_SSE1.exe` and their `.orig` backups, plus the game's own
registry key (`HKLM\SOFTWARE\Sega\SEGA Rally`) if you choose option 3.

**Does it change anything else?** No. It changes 13 bytes of code (two jumps), adds 257 bytes of new
code at the end of the program, and enlarges one size field in the exe header (plus 2 bytes if you
skip the intro). Graphics, physics and
everything else are untouched.

**What about restarting a race?** It works the same before and after a restart: the patch runs
in every game state, menus and loading included, and a restart only adds at most 30 ms to the
state change, hidden by the loading. Measured under Wine with the earlier patch: 99.9 % before a
pause → Restart, 99.8 % after.

**The original game only got smooth after "Restart race". Is that still needed?** An older
Windows report found extra CPU stalls (10–45 ms) in the first race after loading only, which went
away after a restart. That is a separate problem from the 62.5 Hz stutter. In the 1.3 tests on
Windows (high settings, 1440p) it did not show up: after the first half second of the race, one
frame of 21 ms in 84 seconds. If you still see it, please open an issue (see
[TECHNICAL.md](TECHNICAL.md#open-questions)). With the patch, such a stall would still show, but
with about half the catch-up jump.

## Want the details?

[**TECHNICAL.md**](TECHNICAL.md) explains the whole investigation: how the game's timing works,
how it was measured without a debugger, every failed attempt, and how the patch works down to
the instruction. [CONTRIBUTING.md](CONTRIBUTING.md) explains how to help, and [HANDOFF.md](HANDOFF.md) is the
current state of the work for whoever picks it up.

## Support the project

Free and made in spare time. If it fixed your game, a coffee helps keep it going:

<p align="center">
  <a href="https://cafecito.app/matcarfer">☕ Cafecito</a> · <a href="https://www.matecito.co/matcarfer">🧉 Matecito</a> · <a href="https://link.mercadopago.com.ar/matcarfer">💙 Mercado Pago</a> · <a href="https://ko-fi.com/matcarfer">☕ Ko-fi</a> · <a href="https://www.patreon.com/matcarfer">❤ Patreon</a> · <a href="https://github.com/sponsors/matcarfer">💖 GitHub Sponsors</a>
</p>

Bug reports and test results are just as welcome: [open an issue](https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/issues) (see [CONTRIBUTING.md](CONTRIBUTING.md)).

## Credits & license

Made by **Matías Ferrero ([matcarfer](https://github.com/matcarfer))**, with AI-assisted reverse engineering.
Licensed under the [GNU GPL v3.0](LICENSE.en) ([resumen en español](LICENSE)) (the icon too: original artwork, drawn by [`docs/icon/make_icon.py`](docs/icon/make_icon.py)). SEGA Rally is a trademark of SEGA. This project is not
affiliated with SEGA.
