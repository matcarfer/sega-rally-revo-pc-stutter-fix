# SEGA Rally Revo stutter: technical write-up

This document covers what was wrong, how it was found, how the fix works, and what is still
open. All addresses are virtual addresses in `SEGA Rally.exe` v4.060 (PE32, image base
`0x400000`, no ASLR) unless noted.

**Executables analysed:** a third-party **no-CD (cracked) v4.060** `SEGA Rally.exe`
(SHA-256 `ad84ecea…`) and `SEGA Rally_SSE1.exe` (`22655a54…`), not the original retail files.
The original retail exe is likely protected by copy protection (DRM) and may have a different
layout; it has not been tested. The patcher locates the code by signatures rather than fixed
addresses for exactly this reason (see [§6](#6-supporting-other-executables)). The SSE1 build has the same code at other addresses
(table in [§5](#5-address-map)).

Labels used throughout:
- **[measured]**: comes from logs, which are in [`data/`](data/).
- **[read]**: read in the disassembly, not verified live.
- **[hypothesis]**: not confirmed.

Contents
1. [Symptom](#1-symptom)
2. [Root cause](#2-root-cause)
3. [How it was investigated](#3-how-it-was-investigated)
4. [The fix](#4-the-fix)
5. [Address map](#5-address-map)
6. [Supporting other executables](#6-supporting-other-executables)
7. [Reproducing the measurements](#7-reproducing-the-measurements)
8. [Open questions](#open-questions)

---

## 1. Symptom

At a locked 60 fps with VSync on (the default), motion in races is visibly jerky: a regular
micro-stutter several times per second. Earlier community observations:
- PCGamingWiki: "capped at 62.5 fps".
- NeoGAF thread 1167878: frames measured at 62.5 fps, with the frame order wrong.
- A 0.96× speed hack (Cheat Engine) "helps, inconsistently".

The 4.060 changelog lists "Improved PC Clock update accuracy" and "Improved game clock
synchronisation".

## 2. Root cause

**The game logic runs on its own clock thread, at 62.5 Hz, decoupled from rendering, and the
renderer does not interpolate.**

- **[read]** The clock thread `0x592B80` adds up real time from the game's QPC clock
  (`[0x93D928]`, in µs) with `Sleep(4)` polling. Every 16000 µs (`add ecx, 0x3E80` at
  `0x592C6A`) it does one **tick**:
  - adds 16 to the virtual game clock `[0x9540D8]` (ms, at `0x592C73`);
  - calls every registered task's `update` (vtable +0xC) from the loop at `0x592BD0`;
  - calls `SetEvent`;
  - if it falls more than 192 ms behind, it resyncs the virtual clock to real time.
- **[measured]** The race update `0x5D0B40` is one of those tasks. A probe stored its return
  address, which was `0x592C13`: the callback loop of the clock thread. It ran **62.4 times per
  second while 60 frames per second were rendered**.
- **[read]** Each task drives a generic fixed-timestep "stepper" `0x592600` (structure
  `S = this+0x18`):

  | field | meaning |
  |---|---|
  | `S+0x00` | step (16 ms) |
  | `S+0x04` | steps done |
  | `S+0x08` | steps due |
  | `S+0x10` | last clock value |
  | `S+0x18` | remainder |
  | `S+0x1C` | delta |
  | `S+0x20` | max catch-up |
  | `S+0x24` | **alpha = remainder / step**, clamped to [0, 1] |

  Alpha is the classic interpolation factor of a "fix your timestep" loop.
- **[measured]** Alpha is **always 0** (600 out of 600 samples, remainder always 0, delta
  always 16). The clock only ever moves in 16 ms quanta, so the interpolation path, if the
  renderer has one, can never act. Max catch-up is 1 step per call.
- The render thread just draws the latest simulation state. With 62.5 updates per second on a
  60 Hz display, a frame shows 0 or 2 updates about every 0.4 s, plus extra misses from the
  ±2 ms jitter of the `Sleep(4)` polling.
- **[measured]** At a locked 60 fps (16.69 ms mean period, 0.4 % irregular frames), **11.6 %**
  of frames advance the simulation by 0 or 2 steps instead of 1. The project owner confirmed by
  eye that this is the stutter.

### Ruled out (earlier Windows investigation, x32dbg)

Before the Linux work, the game was traced on Windows with log-only breakpoints (scripts in
[`research/x32dbg/`](research/x32dbg/)). These did not change anything:
- GPU or driver (NVIDIA, Radeon, Intel), DXVK, RTSS, compatibility modes.
- The MassiveAdClient `Tick`, gated every 16 ms at `0x66A945`: an in-memory patch that disables
  the gate had no effect **[measured]**.
- File I/O during races: there is none **[measured]**.
- Thread creation and late effect instantiation during races: there is none **[measured]**.
- `Present` errors: never **[measured]**.

That investigation also found **10–45 ms CPU stalls inside the state function, in the first
race after loading only**, which disappeared after restarting the race. They did **not**
appear under Linux/Wine with low settings. See [open questions](#open-questions).

## 3. How it was investigated

### Running it on Linux

Setup details are in [docs/linux.md](docs/linux.md). Summary:
- Wine 11 (WoW64) with DXVK, in a windowed 1920×1080 Wine virtual desktop.
- The intro videos never finish under Wine, so the boot sequence waits forever:
  - [read] `0x4DB660` returns "not finished" when there is no video object;
  - pressing Enter skips it.
- Graphics were set to the minimum so that the integrated GPU locks at 60 fps. Stutter had to
  be told apart from GPU slowdowns.
- The attract-mode demo uses the same state as a race (20), so it is a hands-free benchmark.

### Measuring without a debugger

[`tools/srctl.py`](tools/srctl.py) launches the game and reads its memory through
`/proc/PID/mem` at about 2 kHz. Every time the main state machine's frame counter
(`[0x7E4188]`) changes, it logs one CSV row with the game state, the QPC clock and the virtual
clock. The difference in the virtual clock between two frames, divided by 16, is the number of
simulation steps that frame displayed.

Two tricks were needed:
- **Reading memory without being a debugger.** With `ptrace_scope=1` a process may only read
  memory of its descendants. Wine starts the exe through `start.exe`, which exits, so the game
  becomes an orphan. The sampler calls `prctl(PR_SET_CHILD_SUBREAPER)` before launching, so the
  game is re-parented to it.
- **Live patching.** The same file descriptor is writable (`pwrite` to `/proc/PID/mem`), so
  code caves and hooks can be installed while the game runs, without pausing it. A debugger
  attempt (winedbg) was abandoned: killing it while a breakpoint was set crashed the game.

Input automation goes through XTest ([`tools/xkey.py`](tools/xkey.py)). `wtype` sends its
own keymap, and Wine then misreads keys: Enter arrived as Escape.

### Timeline of experiments

| # | Experiment | Result (state 20, 60 Hz) | Data |
|---|---|---|---|
| 1 | Original, default graphics | GPU-bound (55 fps); inconclusive | — |
| 2 | **Original, low graphics** | 16.69 ms period, **88.4 % one-step frames**, 62.51 steps/s | `01` |
| 3 | Original SSE1 build | 89.5 %, 62.50 steps/s | `02` |
| 4 | Probe: store the stepper pointer and read alpha every frame | alpha ≡ 0 | `08` |
| 5 | Probe: count race-update calls and their return address | 62.4 calls/s, called from `0x592C13` (clock thread) | — |
| 6 | **Tick period 16000 → 16667 µs** (`0x592C6C`) | Looked smooth at first. 91.5 % overall: every ~50 s there are ~15 s of up to 60 % bad frames, because the tick phase drifts across the vsync point (the monitor is not exactly 60.000 Hz, and the `Sleep(4)` jitter) | `03` |
| 7 | Framelock v1: tick when the frame counter differs from its value at the last tick | 66.67 ticks/s: the counter condition was always true after 14 ms | `03` (last segment) |
| 8 | Framelock v2: tick on a frame-counter **edge** | 60 ticks/s but 67 %: the tick landed < 1 ms after the frame boundary, racing the render thread | `04` |
| 9 | **Framelock v3: tick 8 ms after the edge (mid-frame)** | **99.3–99.7 %**, 59.8 steps/s, stable over minutes | `04`, `05` |
| 10 | v3 from disk, SSE1 build | 99.6 % | `06` |
| 11 | v3 in a driven race, then pause → Restart, then driving again | 99.9 % before the restart, 99.8 % after | `07` |

The project owner checked by eye at each step: experiment 6 "no longer visible", experiment 9
"smooth, no hitches".

## 4. The fix

There were three candidate designs:
1. **Feed the stepper a continuous clock**, so alpha varies and the renderer interpolates.
   - This keeps 100 % game speed.
   - Rejected for now: the renderer never reads alpha (or no interpolation path was found), and
     the logic does not run on the render thread anyway.
2. **Change the tick period to one display frame.** It is one dword, but it is not phase-locked:
   it drifts (experiment 6).
3. **Tick once per rendered frame (framelock).** Chosen.

### Lockstep (1.3, current)

Framelock (below) placed the tick by time, 8 ms after it saw the frame counter change, and
assumed that the render thread reads the simulation state at a stable point of that cycle. With
DXVK that holds. With native Direct3D 9 it does not: the driver queues frames ahead, so the frame
counter changes when the CPU finishes a frame, not when it is shown, and the read point moves
**[measured]**: with 1.2 and native D3D9 (RTX 3060, 60 Hz, attract demo, ~3600 frames, no
sampler attached), **8.6 %** of the frames reached the state function with no new step, and the game
ran at 54.8 steps/s.

1.3 removes the guess. The render thread asks for the tick and waits until it has run:

- **Render hook** (`0x5905B9`, SSE1 `0x592C69`, offset 41 of the state machine signature):
  `push STATE; call edx` (7 bytes) becomes `jmp RENDER; nop; nop`. The render cave creates two
  auto-reset events on the first frame, then each frame does `REQSEQ += 1; SetEvent(REQ)` and
  waits (at most 3 × 20 ms, so it can never hang) until `DONESEQ == REQSEQ`, then runs the
  original `push STATE; call edx` and returns.
- **Clock hook** (same place as before, `0x592C17`): the clock cave runs right after a tick's
  task callbacks. If that tick was a requested one it sets `DONESEQ` and signals `DONE`. Then it
  waits for `REQ` with a 30 ms timeout: signalled = take `REQSEQ` and tick, timeout = tick anyway
  (watchdog for loading screens and a minimised window). Before the events exist it falls back to
  plain 16 ms ticks.
- The sequence numbers matter: a late or stale event signal (after a timeout) can never shift
  the phase, because the render thread checks the number, not only the event.
- The game's own "pause the clock thread" handshakes (event `[0xB2F0A8]`, `WaitForSingleObjectEx`
  with no timeout, called at state changes) still complete: the clock thread wakes up within 30 ms
  at most.
- Source: [`tools/lockstep.s`](tools/lockstep.s); [`tools/mkcave.py`](tools/mkcave.py) assembles it
  (keystone) into the templates in `srpatch.py` and `engine.rs`. The cave is 0x171 bytes (clock
  cave, padding, render cave at `CAVE + 0x100`), its state 24 bytes: `REQ`, `DONE`, `REQSEQ`,
  `DONESEQ`, `TAKEN`, `LASTT`.
- **[measured]** Same setup as above, with [`tools/srprobe.py`](tools/srprobe.py) (a histogram of
  steps counted just before the state function): **3612 of 3613 frames with exactly one step, none
  with 0 or 2** (the missing one is the read timing), 60.0 steps/s. SSE1: 2406 frames, 2407 ticks,
  every one requested. `REQSEQ == DONESEQ` throughout.
- Simulation and rendering no longer overlap. That is no problem for a 2007 game.
- **Restart and state changes [read]:** the caves run in every state (menus, loading, race,
  pause). On a state change the game stops the clock thread with its own handshake (event
  `[0xB2F0A8]`, infinite wait); the clock thread answers after at most 30 ms, hidden by the loading.
  Nothing in the caves depends on the race, so a restart starts from the same state as the first
  race. (The earlier patch was measured across pause → Restart under Wine: 99.9 % / 99.8 %.)
- **Frame rate = game speed [read]:** below 60 fps the game slows down (no catch-up beyond the
  30 ms watchdog), above 60 fps it speeds up. The 1.0–1.2 framelock had the same coupling, softened
  by its 6 ms minimum.
- **Speed:** one 16 ms step per rendered frame, so the game speed follows the frame rate: 96 % at
  60 Hz. It must run at 60 fps (VSync on, which in full screen means the `RefreshRate` of
  `config.ini`, 60 by default). Unlike framelock there is no 6 ms minimum, so 120 Hz would run at
  double speed.
- Measuring note: `srwin.py`/`sranalyze.py` pair the frame counter with the virtual clock. With
  lockstep the tick happens just before the counter changes, so the sampler sees about 17 % "0"
  and 17 % "2" frames that are pure aliasing (the running sum of steps minus frames stays within
  one). Use `srprobe.py` for lockstep builds.

### Framelock (1.0–1.2, superseded)

A 6-byte hook replaces `cmp edi,ebx; ja; jb` at the top of the clock thread's wait loop
(`0x592C17`) with `jmp cave; nop`. The cave ([`tools/framelock.s`](tools/framelock.s), 187
bytes) does this:

```
once:
  timeBeginPeriod(1)                  (1 ms Windows timer resolution, see below)
loop:
  refresh the global µs clock (game function 0x5871E0)
  since_tick = now - last_tick
  if since_tick >= 30 ms              -> tick                  (watchdog: loading screens, minimised)
  if since_tick <  6 ms               -> remember frame counter, sleep 1 ms, loop
  if no frame edge seen yet:
      if frame counter changed        -> edge_time = now
      sleep 1 ms, loop
  if now - edge_time >= 8 ms          -> tick                  (mid-frame, away from rendering)
  sleep 1 ms, loop
tick:
  reset edge, remember frame counter and time
  make the thread's own accumulators consistent (accumulated = target, last sample = now)
  jmp 0x592C66   -> original code: target += 16000 µs, game clock += 16 ms, run all tasks
```

Notes:
- **Speed:** one 16 ms game step per displayed frame. That is 96 % speed at 60 Hz, and also at
  120 Hz, where the 6 ms minimum makes it tick every other frame. At 75 or 144 Hz the game
  would run fast: cap it to 60 fps.
- **Physics is untouched.** Every step is still exactly 16 ms of game time. Nothing else in the
  game changes.
- **The thread never resyncs:** the accumulators are set so it is never "behind".
- **Timer resolution (added in 1.1).** The cave polls with `Sleep(1)` and needs to hit a point
  8 ms into the frame. On Windows, `Sleep(1)` lasts up to ~15.6 ms unless the process raised the
  timer resolution. Wine always runs at 1 ms, which is why this did not show up in the Linux
  measurements. The game itself calls `timeBeginPeriod` from a single virtual method (vtable
  `0x688960`, probably the video player) [hypothesis], so the cave calls `timeBeginPeriod(1)`
  once itself (`winmm!timeBeginPeriod` is found in the import table). The first Windows report
  of 1.0.x matched this: smooth with DXVK, a different, milder unevenness with native D3D9.
  1.1 has not been confirmed on Windows yet.
- **Cave placement.** The cave goes in the zero padding right after `.text`'s `VirtualSize`,
  aligned to 256 bytes (`0x682800`). Its 16 bytes of state go in the zero-filled tail of the last
  page of `.data` (`0xB38F10`). The patcher grows `.text`'s `VirtualSize` to cover the cave, so
  the Windows loader is guaranteed to map it.

### Optional: skip the intro

The boot state (3) runs one function (`0x65C0F0`) that plays boot sequences 0, 2 and 4 through the
sequence player `0x657110` (logos, then the intro movie), then returns 4 (next state). The
option replaces the first `push 0` of those three calls (`0x65C142`, SSE1 `0x65E692`) with
`jmp +0x2E`, which lands on `mov eax, 4`. The one-time initialisation before them still runs.
It is located by a 53-byte signature that must match once. Measured under Wine: title screen
6 s after launch, and the attract demo afterwards still at 99.7 % (SSE2) / 99.4 % (SSE1) one
step per frame.

### Optional: keyboard layout

**[read, then tested in game]** The game has no key redefinition. Its player 1 keyboard is a static
table in `.data` with 89 dwords (SSE2: `0x721B10`), indexed by logical input, holding DirectInput
scan codes (`0x3E7` = none). It is copied at start-up (`0x66B760`, `0x66BFC0`). Race inputs:

| Index | Action | Default | `--keys arrows` |
|---|---|---|---|
| 15 | change camera | left Ctrl `1D` | C `2E` |
| 25 | accelerate | A `1E` | Up `C8` |
| 27 | brake / reverse | Z `2C` | Down `D0` |
| 32 | handbrake | Space `39` | unchanged |
| 38, 39 | steer left, right | `,` `33`, `.` `34` | Left `CB`, Right `CD` |
| 40, 41 | gear up, down | S `1F`, X `2D` | A `1E`, Z `2C` |

The menus use other entries (arrows at 45–51, Enter at 52), so the two do not collide. The table at
`0x721C80` is a second layout, on the numeric keypad. The patcher finds the table by its contents
and compares hashes on a copy that has the default keys.

### Registry settings

The game reads `HKLM\SOFTWARE\SEGA\SEGA Rally` (32-bit view, `WOW6432Node` on 64-bit Windows):
`language` at `0x57C980` (compared case-insensitively against `GERMAN`, `ITALIAN`, `FRENCH`,
`SPANISH`, `RUSSIAN`, `POLISH`, `CZECH`; anything else is English) and `sku` at `0x666170`.
The launcher reads `language` too. The `SEGA Rally.reg` file shipped with the game also sets
`installdir`. These three values are all the game uses from the registry. Options 1 and 2 of the
patcher write them when they are missing or different: `installdir` = the game folder, `sku` =
`Europe`, and `language` = the current valid value, or `English`. `--no-registry` skips this.
Option 3 changes the language. Writing elevates through UAC when needed.

## 5. Address map

| What | `SEGA Rally.exe` (SSE2) | `SEGA Rally_SSE1.exe` |
|---|---|---|
| Clock thread procedure | ~`0x592B80` | ~`0x595230` |
| Hook (wait-loop start) | `0x592C17` | `0x5952C7` |
| Return point (`BACK`) | `0x592C66` | `0x595316` |
| Tick period immediate (16000) | `0x592C6C` | `0x59531C` |
| QPC clock refresh function | `0x5871E0` | `0x589890` |
| Global µs clock (u64) | `0x93D928` | `0x950928` |
| Virtual game clock, ms (u64) | `0x9540D8` | `0x9670D8` |
| `kernel32!Sleep` IAT entry | `0x6831C4` | `0x6861B8` |
| Main state / next state / frame counter | `0x7E4180` / `+4` / `+8` | `0x7E7180` / `+4` / `+8` |
| State machine function | `0x590590` | `0x592C40` |
| Render hook (`push STATE; call edx`, 1.3) | `0x5905B9` | `0x592C69` |
| Code cave (render cave at +0x100) | `0x682800` | `0x685100` |
| Cave state | `0xB38F10` | `0xB4BF10` |

Other locations ([read] unless marked):
- **Stepper:** `0x592600`. Users:
  - race simulation `0x5D0B40` (vtable `0x6F7410` slot 3);
  - `0x5CD7B0`, `0x5D044E`, `0x65CDC3`;
  - boot sequence `0x6571DE`.
- **Race task:**
  - object created by `0x5CFB40` (initialises the stepper: step 16, max catch-up 1);
  - one vehicle physics tick is `0x5FF0CF`, called from `0x5D0CB7` (uses `62.5` at `0x6FAA10`);
  - the physics `dt` global `[0x9540F0]` is `max(16, virtual clock delta)`.
- **Game states:**
  - 3 = boot and intro;
  - 7 = title and menus;
  - 13 = loading;
  - **20 = race and attract demo**;
  - 21 = pause / post-race;
  - 23 = demo exit.
- **Rendering:**
  - `Direct3DCreate9` at `0x58BCCA`;
  - present parameters at `0x7E4194` (`PresentationInterval` at `0x7E41C8`);
  - EndScene/Present at `0x58C300`/`0x58C3FF`.
- **Intro video:**
  - frame update `0x4DB660`;
  - boot sequence player `0x657110`;
  - "any button" check `0x66B820`.
- **Config:**
  - `Documents\SEGA Rally\Saved Games\config.ini`, section `[Graphics]`;
  - keys: `HorizontalResolution`, `VerticalResolution`, `RefreshRate`, `VSync`,
    `MultisampleType`, and `*Quality` (`Shadow`, `Reflection`, `Track`, `Texture`, `Shader`,
    `DrawDistance`, `Particle`, `Mud`, `RearViewMirror`);
  - parsed around `0x587620`.

## 6. Supporting other executables

The patcher does **not** hard-code addresses. Two byte signatures are searched for, each of
which must match exactly once:
- **Clock thread wait loop** (99 bytes). It captures the `Sleep` IAT entry, the call to the
  clock refresh function, and the clock address.
- **Main state machine plus its initialiser** (86 bytes). It captures the frame counter. A
  second, identical-looking state machine exists (`0x588FA0`); the trailing initialiser bytes
  tell them apart.

The cave is then assembled from a template with the derived addresses. The cave and its state
go in the padding at the end of `.text` and `.data`.

Policy:
- **Known SHA-256:** patch, then require the result's SHA-256 to equal the tested one.
- **Unknown SHA-256 that matches the signatures:** report it as compatible but untested, and
  patch only with `--experimental`.
- **No match:** refuse.

To add a build:
1. Run `python3 tools/srpatch.py --analyze GAME.exe`.
2. Test it in game (see [§7](#7-reproducing-the-measurements)).
3. Add the three hashes (original, fixed, fixed + no intro) to `KNOWN` in
   [`patcher/src/engine.rs`](patcher/src/engine.rs) and [`tools/srpatch.py`](tools/srpatch.py).

`tools/srpatch.py` is the readable reference implementation. It produces byte-identical
output to the Rust patcher.

## 7. Reproducing the measurements

```bash
linux/setup.sh "/path/to/Sega Rally Revo"          # Wine prefix + DXVK + config (low settings)
python3 tools/srctl.py serve capture.csv &        # launches the game, skips the intro
# wait ~40 s on the title screen: the attract demo (state 20) starts by itself
python3 tools/srctl.py mark my_test                # optional marker
python3 tools/srctl.py quit
python3 tools/sranalyze.py capture.csv --state 20  # "1:99.7%" = fixed, "1:88%" = original
```

Live experiments:
- `srctl.py write ADDR HEX` patches the running game.
- `srctl.py watch PTR` logs an object every frame.
- `srctl.py key NAME` presses a key. Driving keys: `a` throttle, `z` brake, arrows steer,
  Esc pause.

For SSE1, set `SR_EXE="SEGA Rally_SSE1.exe"`. `tools/disasm.py` disassembles a range (needs
`pefile` and `capstone`).

## Open questions

1. **First-race CPU stalls on Windows.** The earlier Windows traces showed 10–45 ms stalls in
   14–19 % of frames, only in the first race after loading. They were not seen under Wine with
   low settings. Is that a separate problem (asset streaming, shader creation; see the trace
   [`research/x32dbg/trace_v12_d3d_resources.txt`](research/x32dbg/trace_v12_d3d_resources.txt),
   never run), or did it disappear in this setup? Windows test reports welcome.
   **Update (1.3, 2026-12-08) [measured]:** on Windows 11, native D3D9, RTX 3060, 2560×1440 at
   high settings, the attract demo right after loading showed slow frames only in its first
   0.4 s (end of loading), then a single 21 ms frame in 84 s. The stalls did not reproduce, and a
   driven race looked smooth to the project owner. With lockstep a render stall makes the game
   catch up by at most one step per 30 ms (the clock thread's watchdog) instead of one per 16 ms.

2. **100 % speed.** That would need real interpolation in the renderer: render the state blended
   with alpha between the last two steps. A VRR display running at exactly 62.5 Hz would also
   work, but the tick would still have to be phase-locked.
3. **High refresh rates** (75 or 144 Hz): a variant that ticks every *n* frames and adjusts the
   step would be needed. Not implemented.
4. **Other builds** (original retail exe before 4.060, other regions): untested. Use
   `--analyze`.
