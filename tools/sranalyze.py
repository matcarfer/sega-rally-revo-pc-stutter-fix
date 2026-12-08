#!/usr/bin/env python3
"""Analyse a CSV written by srctl.py: frame pacing and simulation steps per rendered frame.

For every continuous state segment with >= 100 frames prints: mean frame period, stdev,
% irregular frames (<15.5 or >18 ms), max, the distribution of simulation steps per frame
(delta of the virtual clock / 16 ms) and steps per second. Marker lines (st = -999) split segments.

  sranalyze.py capture.csv[.gz]       all segments
  sranalyze.py capture.csv -v         also list slow frames (> 18 ms)
  sranalyze.py capture.csv --state 20 only races / attract demo
  sranalyze.py capture.csv --phase    (srwin.py captures) histogram of the tick phase: time from
                                      the last simulation step to the frame-counter change, and
                                      the steps/frame for each phase bin

A judder-free result at 60 Hz is "1 step: ~100 %". The unpatched game shows ~88 % (62.5 steps/s).
"""
import sys, gzip, statistics as st, collections

args = sys.argv[1:]
verbose = '-v' in args
phase = '--phase' in args
only = int(args[args.index('--state') + 1]) if '--state' in args else None
segs, cur, label, has_tick = [], [], '', False
for line in (gzip.open(args[0], 'rt') if args[0].endswith('.gz') else open(args[0])):
    if line.startswith('t_ns'):
        has_tick = 'tick_ns' in line  # srwin.py captures; srctl.py "watch" captures have other extras
        continue
    p = line.split('#')[0].strip().split(',')
    if p[1] == '-999':
        if cur: segs.append((label, cur)); cur = []
        label = line.split('#', 1)[1].strip() if '#' in line else ''
        continue
    r = dict(t=int(p[0]), st=int(p[1]), n=int(p[2]), vclk=int(p[4]), tick=int(p[5]) if has_tick else None)
    if cur and (r['st'] != cur[-1]['st'] or r['n'] < cur[-1]['n']):
        segs.append((label, cur)); cur = []
    cur.append(r)
if cur:
    segs.append((label, cur))

for i, (lab, s) in enumerate(segs):
    if len(s) < 100 or (only is not None and s[0]['st'] != only):
        continue
    dt = [(s[j]['t'] - s[j-1]['t']) / 1e6 for j in range(1, len(s))]
    steps = collections.Counter(min((s[j]['vclk'] - s[j-1]['vclk']) // 16, 4) for j in range(1, len(s)))
    irr = sum(1 for v in dt if v < 15.5 or v > 18)
    dur = (s[-1]['t'] - s[0]['t']) / 1e9
    rate = (s[-1]['vclk'] - s[0]['vclk']) / 16 / dur if dur else 0
    tot = sum(steps.values())
    dist = '  '.join(f'{k}:{100*v/tot:.1f}%' for k, v in sorted(steps.items()))
    print(f"seg {i:2d} state {s[0]['st']:3d} {lab!s:12.12} frames={len(s):5d} {dur:6.1f}s "
          f"period={st.mean(dt):5.2f}ms sd={st.pstdev(dt):4.2f} irregular={100*irr/len(dt):4.1f}% "
          f"max={max(dt):5.1f}ms  steps/frame {dist}  steps/s={rate:.2f}")
    if verbose:
        slow = [(round((s[j]['t'] - s[0]['t']) / 1e9, 2), round(dt[j-1], 1)) for j in range(1, len(s)) if dt[j-1] > 18]
        print('   slow frames (s, ms):', slow[:80])
    if phase and s[0]['tick'] is not None:
        bins = collections.defaultdict(collections.Counter)
        for j in range(1, len(s)):
            ph = (s[j]['t'] - s[j]['tick']) / 1e6
            bins[min(int(ph // 2) * 2, 34)][min((s[j]['vclk'] - s[j-1]['vclk']) // 16, 4)] += 1
        print('   tick phase (ms before the frame change) -> frames, steps/frame')
        for b in sorted(bins):
            c = bins[b]; tot = sum(c.values())
            print(f'     {b:2d}-{b+2:2d} ms  {tot:5d}  ' + '  '.join(f'{k}:{100*v/tot:.0f}%' for k, v in sorted(c.items())))
