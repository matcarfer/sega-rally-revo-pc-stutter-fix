# Handoff

This file is the starting point for whoever continues the work, person or AI. Read
[TECHNICAL.md](TECHNICAL.md) first for how the game's timing works. Labels: **[MEASURED]** came
from captures, **[READ]** from the disassembly, **[HYPOTHESIS]** is unconfirmed.

## Where we are (2026-12-08, 1.3.0)

The native Direct3D 9 problem is solved by the **lockstep** patch (TECHNICAL.md §4): the render
thread requests one tick and waits for it before the state function runs.

| Setup | Result |
|---|---|
| Linux / Wine + DXVK, 1.0–1.2 | 99.6–99.9 % one-step frames **[MEASURED]** |
| Windows + DXVK, 1.2 | smooth **[user report]** |
| Windows native D3D9, 1.2 | 91.4 % one-step frames, 8.6 % with 0 steps, 54.8 steps/s **[MEASURED, srprobe.py]** |
| Windows native D3D9, **1.3 lockstep**, SSE2 | **100 %** (3612/3613), 60.0 steps/s **[MEASURED, srprobe.py]** |
| Windows native D3D9, 1.3, driven race | "perfect" **[user report, 2026-12-08]** |
| Windows native D3D9, 1.3 lockstep, SSE1 | every tick requested, ticks = frames **[MEASURED]** |
| Linux / Wine + DXVK-Sarek, **1.3**, Intel HD 4400, 1024×576 | **99.7 %** (2391/2399), 60.0 steps/s **[MEASURED, srprobe.py read via srctl.py, 2026-12-09]** |
| Linux / Wine + DXVK-Sarek, 1.2, same setup | 99.9 % (3576/3580) **[MEASURED, srprobe.py]** |
| Windows + DXVK, 1.3 | not measured yet |

Why 1.2 failed natively (H2/H3 of the old handoff, now **[MEASURED]**): the frame counter
changes when the CPU finishes a frame, and with the driver's render-ahead queue that is not a
stable point, so a tick placed "8 ms after the edge" landed on either side of the read. Note that
`srwin.py` attached at high priority with `timeBeginPeriod(1)` hid most of it (99.9 % in that
capture): measure with `srprobe.py`, without the sampler.

## Open points

- Run 1.3 on Windows + DXVK; AMD GPUs; LAN multiplayer. (Linux/Wine: done, see the table.)
- Under Wine, `srctl.py` + `sranalyze.py` show 1.3 as ~56–62 % one-step frames: that is the known
  aliasing of the frame-counter method (TECHNICAL.md §4), not a fault. Measure 1.3 with
  `srprobe.py` (docs/linux.md, "Measuring the fix under Linux").
- Measure a pause → Restart with 1.3 (by design it behaves like the first race; see TECHNICAL §4).
- High refresh rates: lockstep ticks on every frame, so 120 Hz runs at double speed. A variant
  could skip the request when less than ~12 ms passed since the last tick, but CLK is only
  refreshed by the clock thread, and back-to-back frames after a stall would then show 0 steps.
- 100 % speed still needs real interpolation in the renderer (TECHNICAL.md, open questions).
- First-race CPU stalls on Windows (TECHNICAL.md, open questions): not seen in these tests.

## Tools on Windows

- **Measure what is shown:** [`tools/srprobe.py`](tools/srprobe.py) builds a test exe with a
  histogram of steps per frame counted right before the state function; `srprobe.py read` while
  the game runs. Never ship a probe build.
- **Measure:** [`tools/srwin.py`](tools/srwin.py) (Python 3.11+, no packages). Tested on Windows 11.
  - `py tools\srwin.py sample out.csv` while the attract demo runs (wait ~40 s on the title
    screen), or during a race.
  - Then `py tools\sranalyze.py out.csv --state 20 --phase`.
  - The `--phase` histogram shows when the step ran relative to the frame-counter change.
    Compare DXVK against native D3D9.
- **Live patching:** `srwin.py write ADDR HEX` and `srwin.py dump ADDR N`. `srwin.py status` shows
  the 1.3 cave vars at `0xB38F10`: REQ, DONE, REQSEQ, DONESEQ, TAKEN, LASTT.
- **Build the patch:**
  - [`tools/srpatch.py`](tools/srpatch.py) is the readable reference (`--analyze` prints every
    derived address) and produces byte-identical output to the Rust patcher.
  - The cave source is [`tools/lockstep.s`](tools/lockstep.s). `py tools/mkcave.py` assembles it
    with keystone (`pip install keystone-engine`) and prints the templates and fixups for
    `srpatch.py` and `patcher/src/engine.rs`; `--check` verifies `srpatch.py` is current.
  - Update the tested-cave unit test and the KNOWN result hashes.
- **Rust patcher:** `cd patcher && cargo test && cargo build --release`. If linking fails with
  LNK1104 in a deep folder, set `CARGO_TARGET_DIR` to a short path.
- **Disassembly:** `tools/disasm.py START END` (`pip install pefile capstone`).
- **x32dbg:** log-only breakpoint scripts in
  [`research/x32dbg/traces/`](research/x32dbg/traces/), with their raw logs (from the first
  Windows investigation) in `research/x32dbg/logs/`.
- **Raw captures:** [`data/`](data/) (curated) and [`data/raw/`](data/raw/) (every Linux
  capture).

## Conventions for this project

- The user (matcarfer) writes in Rioplatense Spanish. Answer in Spanish, and label claims
  measured / read / hypothesis. Everything in the repository is in English.
- **Never commit game files** (`*.exe`, `*.dll`, game data). Hashes are fine. The tested exes
  are third-party no-CD (cracked) v4.060 exes, not retail; say so wherever hashes appear.
- Commits as `matcarfer <15199805+matcarfer@users.noreply.github.com>`.
- Releases: bump `patcher/Cargo.toml`, update the versioned download links in README.md, then
  tag `vX.Y.Z`. The asset names carry the version (see CONTRIBUTING.md).
- Every patched result of a KNOWN exe must match a hash tested in game. Do not publish a cave
  change without an in-game measurement.
