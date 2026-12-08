#!/usr/bin/env python3
"""Regenerate the README charts from data/ (needs matplotlib). Run from the repository root."""
import gzip, matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt

TXT, TXT2, GRID, BLUE, GRAY = '#191919', '#666666', '#e6e6e6', '#257de0', '#9c9c9c'
plt.rcParams.update({'font.family': 'DejaVu Sans', 'font.size': 11, 'text.color': TXT, 'axes.labelcolor': TXT2,
                     'xtick.color': TXT2, 'ytick.color': TXT2, 'axes.edgecolor': GRID})


def race_rows(path, label=None):
    rows, on = [], label is None
    for l in gzip.open(path, 'rt'):
        p = l.split('#')[0].strip().split(',')
        if p[0] == 't_ns': continue
        if p[1] == '-999':
            on = label is None or label in l; continue
        if on and p[1] == '20': rows.append(p)
    return rows


def hitch_pct(path, label=None):
    r = race_rows(path, label)
    d = [(int(b[4]) - int(a[4])) // 16 for a, b in zip(r, r[1:]) if int(b[2]) > int(a[2])]
    return 100 * sum(1 for v in d if v != 1) / len(d)


def style(ax):
    for s in ('top', 'right', 'left'): ax.spines[s].set_visible(False)
    ax.tick_params(axis='y', length=0); ax.set_axisbelow(True)


rows = [('Original game (SSE2 exe)', hitch_pct('data/01_original_demo.csv.gz'), False),
        ('Original game (SSE1 exe)', hitch_pct('data/02_original_sse1_demo.csv.gz'), False),
        ('Tick period changed to 16.67 ms only', 8.5, False),   # first segment of file 03
        ('Stutter Fix (SSE2 exe), attract demo', hitch_pct('data/05_framelock_final_demo.csv.gz'), True),
        ('Stutter Fix (SSE1 exe), attract demo', hitch_pct('data/06_framelock_final_sse1_demo.csv.gz'), True),
        ('Stutter Fix, driven race', hitch_pct('data/07_framelock_race_and_restart.csv.gz', 'drive1'), True),
        ('Stutter Fix, same race after "Restart"', hitch_pct('data/07_framelock_race_and_restart.csv.gz', 'drive2'), True)]
fig, ax = plt.subplots(figsize=(9, 3.9), dpi=150)
y = list(range(len(rows)))[::-1]
for yi, (lab, v, fix) in zip(y, rows):
    ax.barh(yi, v, height=0.6, color=BLUE if fix else GRAY)
    ax.text(v + 0.15, yi, f'{v:.1f} %', va='center', fontsize=10, color=TXT)
ax.set_yticks(y); ax.set_yticklabels([r[0] for r in rows])
ax.set_xlim(0, 13.5); ax.set_xticks(range(0, 13, 2)); ax.set_xticklabels([f'{v} %' for v in range(0, 13, 2)])
ax.grid(axis='x', color=GRID, lw=0.8); style(ax)
ax.set_title('Frames with a hitch (0 or 2 game steps instead of 1) at 60 Hz', loc='left', fontsize=12, pad=10)
fig.text(0.01, 0.01, 'Lower is smoother. 11.6 % = about 7 hitches per second. Measured under Wine with VSync on; raw data in data/.',
         fontsize=8.5, color=TXT2)
fig.tight_layout(rect=(0, 0.04, 1, 1)); fig.savefig('docs/images/hitches.png', facecolor='white')


def steps(path, start=600, n=300):
    r = race_rows(path)[start:start + n + 1]
    t0 = int(r[0][0])
    return [((int(b[0]) - t0) / 1e9, (int(b[4]) - int(a[4])) // 16) for a, b in zip(r, r[1:])]


fig, axs = plt.subplots(2, 1, figsize=(9, 3.6), dpi=150, sharex=True)
for ax, d, title, c in ((axs[0], steps('data/01_original_demo.csv.gz'), 'Original: 62.5 game steps/s on a 60 Hz screen', GRAY),
                        (axs[1], steps('data/05_framelock_final_demo.csv.gz'), 'With the Stutter Fix: one step per frame', BLUE)):
    xs = [x for x, _ in d]; ys = [v for _, v in d]
    ax.scatter(xs, ys, s=9, color=c, linewidths=0)
    ax.set_ylim(-0.5, 2.5); ax.set_yticks([0, 1, 2]); ax.grid(axis='y', color=GRID, lw=0.8); style(ax)
    ax.set_title(f'{title}   ({sum(1 for v in ys if v != 1)} hitches in {xs[-1]:.0f} s)', loc='left', fontsize=10.5)
    ax.set_ylabel('steps')
axs[1].set_xlabel('seconds')
fig.tight_layout(); fig.savefig('docs/images/steps_per_frame.png', facecolor='white')
