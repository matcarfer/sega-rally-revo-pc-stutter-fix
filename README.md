<p align="center"><img src="docs/icon/icon.png" width="96" alt="SEGA Rally Revo Stutter Fix"></p>

<h1 align="center">SEGA Rally Revo PC — Stutter Fix</h1>

<h2 align="center"><a href="https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases/download/v1.3.0/SegaRallyRevo-StutterFix-v1.3.0.exe">⬇ Download the patcher v1.3.0 (Windows)</a></h2>

<p align="center">
  <a href="https://cafecito.app/matcarfer">☕ Cafecito</a> · <a href="https://www.matecito.co/matcarfer">🧉 Matecito</a> · <a href="https://link.mercadopago.com.ar/matcarfer">💙 Mercado Pago</a> · <a href="https://ko-fi.com/matcarfer">☕ Ko-fi</a> · <a href="https://www.patreon.com/matcarfer">❤ Patreon</a> · <a href="https://github.com/sponsors/matcarfer">💖 GitHub Sponsors</a><br><br>
<b>Removes the constant micro-stutter of SEGA Rally Revo on PC.</b> The car and the scenery move smoothly at 60 fps again.<br>
One small .exe, no install, open source (GPL-3.0). Optional: skip the intro videos, choose the game language.
</p>

![In-race screenshot](docs/images/race.jpg)

<p align="center"><a href="https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases/download/v1.3.0/SegaRallyRevo-StutterFix-v1.3.0-linux">Linux build</a> · <a href="https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases/latest">Latest release</a> · <a href="https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases">All releases</a>
</p>

---

## How to use it

1. Copy **`SegaRallyRevo-StutterFix-v1.3.0.exe`** (the file name carries its version) into the game folder, next to `SEGA Rally.exe`.
2. Double-click it and pick an option:
   ```
   1) Install the stutter fix + skip the intro videos   (recommended)
   2) Install the stutter fix, keep the intro videos
   3) Change the game language (default: English)
   4) Restore the original files
   ```
   Options 1 and 2 patch `SEGA Rally.exe` and `SEGA Rally_SSE1.exe` and keep a backup of each
   one as `.orig`. They also set the game's registry keys, the same ones as the `SEGA Rally.reg`
   file that comes with the game: install folder, region (`Europe`) and language (**English** by
   default, or the language already set). So no `.reg` file is needed. Option 3 changes the
   language. Windows asks for administrator permission the first time the registry is written.
3. Play as usual, with **VSync on** and a **60 Hz** (or 120 Hz) refresh rate.

**To undo or change your choice:** run the patcher again. Option 4 puts the originals back.
If you used version 1.0.x, run option 1 or 2 again to update.

> On Linux (Wine / Proton / Lutris), run the `.exe` with the same Wine prefix, or use the
> Linux build: `./SegaRallyRevo-StutterFix-v1.3.0-linux "/path/to/game folder/SEGA Rally.exe"`.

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
  with the hash (`SegaRallyRevo-StutterFix-v1.3.0.exe --hash` prints it), so it can be tested and added.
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

### Good to know

- **The game runs 4 % slower** (60 updates per second instead of 62.5), the same as the old
  community "0.96 speed hack" workaround but without any external tool.
- **The game speed follows the frame rate**, so it must run at 60 fps: keep **VSync on** and the
  game's refresh rate at **60 Hz** (both are the defaults; in full screen the game switches the
  monitor to the `RefreshRate` of its `config.ini`, normally 60, even on a 144 Hz screen). In a
  window on a faster screen, cap it at 60 fps in the GPU driver.
- **Skipping the intro** removes the SEGA/developer logos and the intro movie; the game goes
  straight to the title screen. The attract demo still plays if you wait on the title screen.
- **Windows: DXVK is no longer needed** (1.3). Measured with the game's own Direct3D 9: 100 % of
  frames show exactly one update (1.2: 91 %). DXVK still works if you already use it.
- On Linux (Wine/Proton with DXVK) it is smooth.

## FAQ

**Is it safe?** The patcher is open source (this repository, GPL-3.0) and built by
[GitHub Actions](.github/workflows/release.yml) straight from this code. It only writes
`SEGA Rally.exe`, `SEGA Rally_SSE1.exe` and their `.orig` backups, plus the game's own
registry key (`HKLM\SOFTWARE\Sega\SEGA Rally`) if you choose option 3.

**Does it change anything else?** No. It changes 13 bytes of code (two jumps), adds 257 bytes of new
code at the end of the program, and enlarges one size field in the exe header (plus 2 bytes if you
skip the intro). Graphics, physics and
everything else are untouched.

**The game was still stuttering in the first race after loading.** Please tell us in an issue:
an older report described extra CPU stalls in the first race only (see
[TECHNICAL.md](TECHNICAL.md#open-questions)). That is a separate problem that this patch may
not cover.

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

Made by **[matcarfer](https://github.com/matcarfer)**, with AI-assisted reverse engineering.
Licensed under the [GNU GPL v3.0](LICENSE) (the icon too: original artwork, drawn by [`docs/icon/make_icon.py`](docs/icon/make_icon.py)). SEGA Rally is a trademark of SEGA. This project is not
affiliated with SEGA.
