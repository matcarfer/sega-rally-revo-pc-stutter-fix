#!/usr/bin/env python3
"""Analyse an x32dbg log produced by the trace scripts in this folder (lines T, S, E, P).

Splits races (state 20) and compares them: main-loop regularity, CPU time per frame,
physics ticks per frame.
Usage: python analyze_x32dbg.py log-XXXX.txt
"""
import re, sys, collections, statistics as st
its, c, nrun, prev = [], None, 0, None
for l in open(sys.argv[1], errors='replace'):
    s = l.strip()
    m = re.match(r'S st=(-?\d+) n=(\d+)', s)
    if m:
        v = int(m.group(1))
        if v == 20 and prev != 20: nrun += 1
        prev = v
        c = {'run': nrun if v == 20 else None, 'n': int(m.group(2)), 'p': 0, 'E': None, 't': None}; its.append(c); continue
    if c is None: continue
    if s == 'P': c['p'] += 1; continue
    m = re.match(r'E us=(\d+)', s)
    if m and c['E'] is None: c['E'] = int(m.group(1)); continue
    m = re.match(r'T us=(\d+)', s)
    if m and c['t'] is None: c['t'] = int(m.group(1))
for run in sorted({x['run'] for x in its if x['run']}):
    r = [x for x in its if x['run'] == run and x['t'] and x['n'] >= 300]
    if len(r) < 100: continue
    tt = [(r[i]['t'] - r[i-1]['t']) / 1000 for i in range(1, len(r))]
    print(f"race #{run}: frames={len(r)} mean period={st.mean(tt):.3f}ms stdev={st.pstdev(tt):.2f} "
          f"irregular(<15.5|>18ms)={100*sum(1 for v in tt if v<15.5 or v>18)/len(tt):.1f}%")
    rE = [x for x in r if x['E']]
    if len(rE) > 100:
        cpu = [(rE[i]['E'] - rE[i-1]['t']) / 1000 for i in range(1, len(rE))]
        print(f"   CPU per frame (previous T -> EndScene): mean={st.mean(cpu):.2f} max={max(cpu):.1f} >10ms={100*sum(1 for v in cpu if v>10)/len(cpu):.1f}%")
    if any(x['p'] for x in r):
        print(f"   physics ticks/frame: {dict(sorted(collections.Counter(min(x['p'],3) for x in r).items()))}")
