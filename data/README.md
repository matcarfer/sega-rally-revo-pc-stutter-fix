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
