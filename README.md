# SEGA Rally Revo PC — Stutter Fix

**Removes the constant micro-stutter of SEGA Rally Revo on PC.** The car and the scenery
move smoothly at 60 fps again.

![In-race screenshot](docs/images/race.jpg)

### ⬇️ [Download the patcher (Windows, single small .exe)](https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases/latest/download/SegaRallyRevo-StutterFix.exe)

[Linux build](https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases/latest/download/SegaRallyRevo-StutterFix-linux) · [All releases](https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases)

---

## How to use it

1. Copy **`SegaRallyRevo-StutterFix.exe`** into the game folder, next to `SEGA Rally.exe`.
2. Double-click it. It patches `SEGA Rally.exe` and `SEGA Rally_SSE1.exe`, and keeps a backup
   of each one as `.orig`.
3. Play as usual, with **VSync on** and a **60 Hz** (or 120 Hz) refresh rate.

**To undo:** run the patcher again and answer `y`. It puts the originals back.

> On Linux (Wine / Proton / Lutris), run the `.exe` with the same Wine prefix, or use the
> Linux build: `./SegaRallyRevo-StutterFix-linux "/path/to/game folder/SEGA Rally.exe"`.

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
  with the hash (`SegaRallyRevo-StutterFix.exe --hash` prints it), so it can be tested and added.
- **Anything else:** the patcher refuses and changes nothing.

| File (no-CD v4.060, **not retail**) | SHA-256 before patching | SHA-256 after patching |
|---|---|---|
| `SEGA Rally.exe` (SSE2) | `ad84ecea6ac5e86e1f1a420f07595866429bba63e7c489b40661a8032ba391d7` | `f01976dd8a56bf902e1d18c11b4839de06b9df384d4eecc69cdc5a341ddcc553` |
| `SEGA Rally_SSE1.exe` | `22655a54bad6932239ade58325703bd4b5a2020376737748026443fa5aadf76e` | `240b1219487f215ebda84df3d4813638488f1ee00909cbbca4765148cc89674f` |

No game files are distributed here, only the patcher. The project does not provide, link to or
endorse any cracked executable: the hashes only identify which files were tested.

## What it fixes (the short version)

The game updates its world **62.5 times per second**, but your screen shows **60 frames per
second**, and the game never blends between updates. So roughly 7 times every second, a frame
shows either no movement or a double step. You perceive this as a constant stutter, even when
the frame counter reads a perfect 60 fps.

The patch makes the game do **exactly one update per frame shown**.

![Steps per frame, before and after](docs/images/steps_per_frame.png)

![Hitch rate per configuration](docs/images/hitches.png)

### Good to know

- **The game runs 4 % slower** (60 updates per second instead of 62.5), the same as the old
  community "0.96 speed hack" workaround but without any external tool.
- **Use 60 Hz or 120 Hz.** At 75 or 144 Hz the game would run faster than intended: cap it at
  60 fps or switch the monitor to 60/120 Hz.
- **VSync must be on**, which is the game's default.
- Tested under Linux/Wine with DXVK. **Windows testing is in progress.**

## FAQ

**Is it safe?** The patcher is open source (this repository, GPL-3.0) and built by
[GitHub Actions](.github/workflows/release.yml) straight from this code. It only writes
`SEGA Rally.exe`, `SEGA Rally_SSE1.exe` and their `.orig` backups.

**Does it change anything else?** No. It changes 6 bytes of code, adds 160 bytes of new code at
the end of the program, and enlarges one size field in the exe header. Graphics, physics and
everything else are untouched.

**The game was still stuttering in the first race after loading.** Please tell us in an issue:
an older report described extra CPU stalls in the first race only (see
[TECHNICAL.md](TECHNICAL.md#open-questions)). That is a separate problem that this patch may
not cover.

## Want the details?

[**TECHNICAL.md**](TECHNICAL.md) explains the whole investigation: how the game's timing works,
how it was measured without a debugger, every failed attempt, and how the patch works down to
the instruction. [CONTRIBUTING.md](CONTRIBUTING.md) explains how to help.

## Credits & license

Made by **[matcarfer](https://github.com/matcarfer)**, with AI-assisted reverse engineering.
Licensed under the [GNU GPL v3.0](LICENSE). SEGA Rally is a trademark of SEGA. This project is not
affiliated with SEGA.
