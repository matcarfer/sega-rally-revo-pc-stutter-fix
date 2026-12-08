#!/usr/bin/env python3
"""Draws the patcher icon (original artwork, GPL-3.0 like the rest of the repo).
A rally speedometer whose needle sits in a steady green zone: "smooth 60".
Writes icon.png (512 px) and patcher/icon.ico (16-256 px). Needs Pillow."""
import math, os
from PIL import Image, ImageDraw, ImageFont

S = 1024
here = os.path.dirname(os.path.abspath(__file__))
img = Image.new('RGBA', (S, S), (0, 0, 0, 0))
d = ImageDraw.Draw(img)

# background: rounded square, vertical gradient navy -> deep blue
bg = Image.new('RGBA', (S, S))
g = ImageDraw.Draw(bg)
for y in range(S):
    t = y / S
    g.line([(0, y), (S, y)], fill=(int(18 + 10 * t), int(40 + 30 * t), int(92 + 60 * t), 255))
mask = Image.new('L', (S, S), 0)
ImageDraw.Draw(mask).rounded_rectangle([24, 24, S - 24, S - 24], radius=210, fill=255)
img.paste(bg, (0, 0), mask)

cx, cy, r = S // 2, 590, 360
def pt(a, rr):  # angle in degrees, 0 = up, clockwise
    a = math.radians(a)
    return cx + rr * math.sin(a), cy - rr * math.cos(a)

# gauge arc (from -120 to +120 degrees), white, with a green "steady" zone
box = [cx - r, cy - r, cx + r, cy + r]
d.arc(box, start=-210, end=30, fill=(235, 240, 250, 255), width=58)
d.arc(box, start=-115, end=-65, fill=(60, 220, 120, 255), width=58)
# ticks
for i in range(9):
    a = -120 + i * 30
    if a == 0: continue  # under the needle
    d.line([pt(a, r - 70), pt(a, r - 125)], fill=(235, 240, 250, 255), width=26)
# needle pointing into the green zone (straight up = -90 in PIL terms = 0 here)
tip, base = pt(0, r - 40), 46
left, right = pt(-90, base), pt(90, base)
d.polygon([tip, left, pt(180, base), right], fill=(255, 140, 30, 255))
d.ellipse([cx - 78, cy - 78, cx + 78, cy + 78], fill=(255, 140, 30, 255))
d.ellipse([cx - 34, cy - 34, cx + 34, cy + 34], fill=(20, 45, 100, 255))

# "60" under the hub
f = None
for name in ('DejaVuSans-Bold.ttf', '/usr/share/fonts/liberation/LiberationSans-Bold.ttf',
             'LiberationSans-Bold.ttf', '/usr/share/fonts/TTF/DejaVuSans-Bold.ttf',
             '/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf', 'arialbd.ttf'):
    try: f = ImageFont.truetype(name, 190); break
    except OSError: pass
if f is None: raise SystemExit('needs a bold TrueType font (DejaVu Sans, Liberation Sans or Arial, bold)')
d.text((cx, 820), '60', font=f, fill=(235, 240, 250, 255), anchor='mm')

img.resize((512, 512), Image.LANCZOS).save(os.path.join(here, 'icon.png'))
ico = os.path.join(here, '..', '..', 'patcher', 'icon.ico')
img.save(ico, sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
print('ok')
