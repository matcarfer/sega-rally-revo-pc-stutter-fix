# Earlier Windows investigation (x32dbg)

Before the game ran on Linux, it was traced on Windows with x32dbg, using breakpoints that only
log (no break, no fast resume). Every script is in [`traces/`](traces/) (v2–v12, in the order they were written) and every raw
x32dbg log in [`logs/`](logs/) (gzip; the Windows user name was replaced by `USER`). The two
most representative scripts are also kept at the top level:
- `trace_v9_loop.txt`: main-loop (`T`), state (`S`), physics-tick (`P`), EndScene (`E`),
  message-pump (`M`) and pre-state-function (`X`) probes, plus the in-memory ad-client gate patch.
- `trace_v12_d3d_resources.txt`: logs D3D9 resource creation during races. It was **never run**
  (see the open questions in TECHNICAL.md).

`analyze_x32dbg.py LOG` compares races in a log: loop regularity, CPU time per frame, and
physics ticks per frame.

How to use the scripts:
1. In Preferences → Events, keep only "Entry breakpoint"; under exceptions, ignore `E06D7363`.
2. Open `SEGA Rally.exe` and run to the entry point (`0x4AB977`).
3. Run `scriptload "path\trace_vN.txt"`, then `scriptrun`, then F9.
4. Do not alt-tab; quit the game from its menu.

Notes:
- `SetBreakpointFastResume ... 1` suppresses logging.
- Scripts start with `bpc`, because x32dbg keeps breakpoints between sessions.
- Many breakpoints distort the timing: one 47-breakpoint trace made even the healthy race
  stutter.

Main results (summarised in TECHNICAL.md):
- In the first race after loading, 14–19 % of frames had 10–45 ms CPU stalls inside the state
  function. A restarted race had 0.2–0.9 %.
- 0/1/2 physics ticks per frame happened in both races (the 62.5 Hz judder).
- No file I/O and no thread creation during races.
- The ad-client gate was ruled out.

The raw logs are not published, because they contain local paths.
