# Measurement data

Captures written by [`tools/srctl.py`](../tools/srctl.py) under Wine/DXVK at 1920×1080, with
60 Hz, VSync on and every quality setting at 0. There is one row per rendered frame:

| column | meaning |
|---|---|
| `t_ns` | sampler monotonic clock when the frame counter changed |
| `st` | game state (20 = race / attract demo) |
| `n` | frame counter within the state |
| `clk_us` | game's global QPC clock (µs) |
| `vclk` | virtual game clock (ms); `Δvclk / 16` = simulation steps shown by that frame |
| extra (file 08 only) | 10 dwords of the race stepper (`S+0x00..S+0x24`) |

Rows with `st = -999` are markers (`# text`). Analyse with
`python3 tools/sranalyze.py data/FILE.csv.gz --state 20`.

| File | What | Result (one-step frames) |
|---|---|---|
| `01_original_demo` | original `SEGA Rally.exe` | 88.4 %, 62.51 steps/s |
| `02_original_sse1_demo` | original `SEGA Rally_SSE1.exe` | 89.5 % |
| `03_period_only_demo` | tick period 16667 µs (from disk); last segment: framelock v1 applied live | 91.5 %; v1 67 % |
| `04_framelock_v2_edge_demo` | live: framelock v2 (tick on the frame edge), then v3 (mid-frame) over several demo loops | v2 67 %; v3 99.2–99.5 % |
| `05_framelock_final_demo` | final patch from disk (released bytes, SSE2) | **99.7 %** |
| `06_framelock_final_sse1_demo` | final patch from disk, SSE1 | **99.6 %** |
| `07_framelock_race_and_restart` | quick race (Safari) driven with throttle + steering, pause → Restart, driven again (markers `drive1`, `restart1`, `drive2`) | 99.9 % / 99.8 % |
| `08_stepper_alpha_probe` | original game, race stepper dumped every frame: `S+0x24` (alpha) is always 0 | 86.5 % |
| `09_v1.1_no_intro_demo` | v1.1 patch from disk (fix + `timeBeginPeriod(1)` + intro skip), SSE2, boot to demo | **99.7 %** |
| `10_v1.1_no_intro_sse1_demo` | same, SSE1 | **99.9 %** |

## `raw/`

Every capture taken during the investigation, unedited:
- `linux_orig_*`: the unpatched game.
- `linux_fix_*`: patch experiments, in chronological order of the work described in
  TECHNICAL.md.

Some files contain several experiments applied live, separated by markers. `linux_fix_alpha1`
has 10 extra stepper dwords per row (`srctl.py watch`).

Windows captures (`raw/windows_*`, [`tools/srwin.py`](../tools/srwin.py), native Direct3D 9, RTX 3060,
2560×1440 at 60 Hz). For the 1.3 lockstep the frame-counter method aliases (see TECHNICAL.md); the
real per-frame result comes from `tools/srprobe.py`:

| File | What | srprobe.py result (one-step frames) |
|---|---|---|
| `raw/windows_native_v1.2_demo` | v1.2 (framelock), native D3D9 | 91.4 % (8.6 % with 0 steps) |
| `raw/windows_native_v1.3_lockstep_demo` | 1.3 lockstep, native D3D9 | **100 %** (3612/3613) |

Linux, Intel HD 4400 (Haswell, DXVK-Sarek 1.14.1), 1024×576, Low, VSync on, attract demo,
2026-12-09 (histogram read with `srctl.py dump`, no CSV):

| Build | srprobe.py result (one-step frames) |
|---|---|
| v1.2 (framelock) | 99.9 % (3576/3580) |
| 1.3 lockstep | **99.7 %** (2391/2399), 60.0 fps |
