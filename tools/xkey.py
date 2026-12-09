#!/usr/bin/env python3
"""Send keys to the focused X11/Xwayland window through XTest.

Use this instead of wtype: wtype uploads its own keymap and Wine then reads the wrong keys
(e.g. Enter arrives as Escape, which opens "Are you sure you want to quit?").
  xkey.py Return [ms]      press and release (hold 200 ms by default)
  xkey.py down a           hold a key (original game controls: a = throttle, z = brake, arrows = steer)
  xkey.py up a             release it
"""
import ctypes, sys, time, os
x = ctypes.CDLL('libX11.so.6'); t = ctypes.CDLL('libXtst.so.6')
x.XOpenDisplay.restype = ctypes.c_void_p; x.XStringToKeysym.restype = ctypes.c_ulong
x.XKeysymToKeycode.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
t.XTestFakeKeyEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_int, ctypes.c_ulong]
x.XFlush.argtypes = [ctypes.c_void_p]
d = x.XOpenDisplay(os.environ.get('DISPLAY', ':0').encode())


def ev(name, down):
    kc = x.XKeysymToKeycode(d, x.XStringToKeysym(name.encode()))
    t.XTestFakeKeyEvent(d, kc, int(down), 0); x.XFlush(d)


a = sys.argv[1:]
if a[0] == 'down': ev(a[1], 1)
elif a[0] == 'up': ev(a[1], 0)
else:
    ev(a[0], 1); time.sleep(int(a[1]) / 1000 if len(a) > 1 else 0.2); ev(a[0], 0)
