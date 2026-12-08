# Handoff: continuing on Windows (native Direct3D 9)

This file is the starting point for whoever continues the work, person or AI (e.g. Claude Code
on the Windows PC). Read [TECHNICAL.md](TECHNICAL.md) first for how the game's timing works.
Labels: **[MEASURED]** came from captures, **[READ]** from the disassembly, **[HYPOTHESIS]** is
unconfirmed.

## Where we are (2026-12-08)

| Setup | Result |
|---|---|
| Linux / Wine + DXVK, v1.0 and v1.1 patch | 99.6–99.9 % one-step frames, smooth by eye **[MEASURED]** |
| Windows + DXVK (`d3d9.dll` from DXVK in the game folder), patched | "works perfect, 100 %" **[user report]** |
| Windows, native D3D9 (no DXVK), patched | still stutters, but differently from the unpatched game **[user report]** |

**To confirm first:** which patcher version was used in the native D3D9 test. v1.0.x had no
`timeBeginPeriod(1)`; v1.1.0+ has it (hypothesis H1 below). `py tools\srwin.py status` shows
`INIT=1` when the v1.1 cave has run.

Interim workaround for players: the patch + DXVK on Windows.

## Hypotheses for native D3D9

The patch ticks the simulation once per rendered frame, **8 ms after it sees the frame counter
`[0x7E4188]` change**, polling with `Sleep(1)`. This assumes that the counter change happens at
a stable point of the display cycle, and that the render thread reads the simulation state at a
stable point too. DXVK paces presentation tightly, so both assumptions hold. Native D3D9 may
break them.

- **H1, timer resolution.** Without `timeBeginPeriod(1)`, `Sleep(1)` lasts up to 15.6 ms on Windows,
  so the tick lands at random phases. Wine always behaves as if it were 1 ms. Fixed in v1.1
  **[HYPOTHESIS, untested on Windows]**.
- **H2, render-ahead queue.** With native D3D9 and VSync, the driver lets the CPU queue up to 3
  frames. `Present` returns early until the queue is full, so the frame counter changes when the
  CPU finishes a frame, not when that frame is displayed. The CPU-to-display offset then varies,
  and a tick placed by time ("8 ms after the edge") can fall on either side of the moment the
  render thread reads the state, giving 0 or 2 steps. DXVK limits frame latency, which would
  explain why it works there **[HYPOTHESIS]**.
  - Quick test: force "maximum pre-rendered frames = 1" in the driver (NVIDIA: Low Latency Mode =
    On/Ultra; AMD: Anti-Lag). If that fixes it, H2 is confirmed.
- **H3, read point.** Under native D3D9, the render thread may read the simulation state at a
  different moment of its frame (for example, while blocked in `Present`) **[HYPOTHESIS]**.

## Proposed definitive fix: lockstep (no timing guesses)

Make the render thread itself trigger the tick at a fixed point of its loop, and wait for the
tick to finish before it reads the state. Every frame then sees exactly one step, whatever the
driver, the queue depth or the timer resolution.

- Render thread **[READ]**: the main state machine step at `0x590590` (SSE2) calls the state
  function with `call edx` at `0x5905BE`. The state function updates and renders, and EndScene and
  Present (`0x58C300` / `0x58C3FF`) run inside it. Then it increments the frame counter at
  `0x5905CD`. It is located by `SIG_STATE` (see `patcher/src/engine.rs`).
- Clock thread: the same hook as now (`0x592C17`, located by `SIG_CLOCK`).
- The exe imports everything needed **[READ]**:

  | Function | SSE2 IAT | SSE1 IAT |
  |---|---|---|
  | `CreateEventA` | `0x68320C` | `0x686120` |
  | `SetEvent` | `0x683214` | `0x686114` |
  | `WaitForSingleObject` | `0x683124` | `0x686200` |
  | `timeBeginPeriod` | `0x6832E4` | `0x6862E4` |

Sketch:
```
render thread, hook before "call edx" (0x5905BE), only in states that run the simulation:
    if events not created: CreateEventA x2 (auto-reset), store in the cave vars
    SetEvent(tick_request)
    WaitForSingleObject(tick_done, 20 ms)     ; timeout = never hang (loading, alt-tab)
    original: call edx

clock thread cave (replaces the 8 ms timing logic):
    WaitForSingleObject(tick_request, 30 ms)  ; timeout = watchdog tick (menus, loading)
    run one tick (jmp BACK, as now)
    after the tick's callbacks return: SetEvent(tick_done)
```

Open points:
- Where to signal `tick_done`: the clock thread loops back into the wait loop after the tick, so
  it can be set at the top of the cave, on the next entry. Or the wait could move to the next
  frame, at the cost of one frame of latency.
- Avoiding a deadlock if the clock thread is held elsewhere: the timeouts guarantee progress.
- This makes simulation and rendering serial (no overlap). That is fine for a 2007 game on
  modern CPUs.
- Measure it with `srwin.py`: steps/frame, and frame period stdev with native D3D9.
- A second route, still 96 % speed: tick from the render thread directly (call the clock
  thread's tick code on the render thread). It is riskier because the callbacks may assume they
  run on the clock thread.
- The final option, 100 % speed: real interpolation in the renderer (see TECHNICAL.md, open
  questions).

## Tools on Windows

- **Measure:** [`tools/srwin.py`](tools/srwin.py) (Python 3.11+, no packages).
  - It is written for Windows but **not yet run on Windows**, so test it first.
  - `py tools\srwin.py sample out.csv` while the attract demo runs (wait ~40 s on the title
    screen), or during a race.
  - Then `py tools\sranalyze.py out.csv --state 20 --phase`.
  - The `--phase` histogram shows when the step ran relative to the frame-counter change.
    Compare DXVK against native D3D9.
- **Live patching:** `srwin.py write ADDR HEX` and `srwin.py dump ADDR N` (the cave vars are at
  `0xB38F10`: LASTF, LASTT, EDGE, INIT).
- **Build the patch:**
  - [`tools/srpatch.py`](tools/srpatch.py) is the readable reference (`--analyze` prints every
    derived address) and produces byte-identical output to the Rust patcher.
  - The cave source is [`tools/framelock.s`](tools/framelock.s) (GNU as; on Windows use WSL, or
    rewrite it for NASM).
  - After changing the cave, regenerate `CAVE_TEMPLATE` / `FIXUPS` in both `srpatch.py` and
    `patcher/src/engine.rs`. The method: assemble with every symbol at a distinct dummy address
    and diff to find the fixup offsets.
  - Update the tested-cave unit test and the KNOWN result hashes.
- **Rust patcher:** `cd patcher && cargo test && cargo build --release`.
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
