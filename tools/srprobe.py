#!/usr/bin/env python3
"""Render-side probe: how many simulation steps does each rendered frame actually show?

srwin.py / srctl.py see the frame counter, which changes when the state function *returns* (after
Present). With a render-ahead queue, or with the 1.3 lockstep (tick right before the state
function), that cannot tell on which side of the render thread's read a step landed. This probe
counts it where it matters: just before the state function runs, it adds (virtual clock delta / 16)
to a histogram in the game's memory.

  py srprobe.py build ORIG.exe PATCHED.exe OUT.exe   OUT = PATCHED + probe (test only, never ship)
  py srprobe.py read                                  print the histogram of the running game

PATCHED may be unpatched, a 1.0-1.2 build (hook on "push STATE; call edx") or a 1.3 build (the
probe goes at the end of the render cave, after the lockstep wait). Read it twice during the
attract demo or a race and subtract: hist[0] = frames with no new step (judder), hist[1] = good
frames, hist[2], hist[3+] = double steps. Needs keystone-engine (pip install keystone-engine).
Measured 2026-12-08, native D3D9, RTX 3060, 60 Hz, attract demo, ~3600 frames:
v1.2 = 8.6 % frames with 0 steps; 1.3 lockstep = 100 % one step.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import srpatch

PROBE_OFF = 0x200   # probe code at CAVE + 0x200
VARS_OFF = 0x40     # PLAST, HIST[0..3] at cave vars + 0x40


def build(orig, patched, out):
    import keystone
    a, text = srpatch.analyze(open(orig, 'rb').read())
    d = bytearray(open(patched, 'rb').read())
    va2f = lambda va: va - text['va'] + text['raw']
    P, V = a['CAVE'] + PROBE_OFF, a['REQ'] + VARS_OFF
    asm = f'''
      push eax
      mov eax, dword ptr [{a["VCLK"]:#x}]
      sub eax, dword ptr [{V:#x}]
      add dword ptr [{V:#x}], eax
      shr eax, 4
      cmp eax, 3
      jbe ok
      mov eax, 3
    ok:
      inc dword ptr [{V + 4:#x} + eax*4]
      pop eax
      push {a["STATE"]:#x}
      call edx
      jmp {a["RBACK"]:#x}
    '''
    code = bytes(keystone.Ks(keystone.KS_ARCH_X86, keystone.KS_MODE_32).asm(asm, P)[0])
    push_state = b'\x68' + struct.pack('<I', a['STATE']) + b'\xff\xd2'
    if d[va2f(a['RHOOK']):va2f(a['RHOOK']) + 7] == push_state:
        at = a['RHOOK']                                    # unpatched or 1.0-1.2
    else:
        at = a['CAVE'] + srpatch.RENDER_OFF + 101          # 1.3: "push STATE; call edx" in the render cave
        assert d[va2f(at):va2f(at) + 7] == push_state, 'unknown layout'
    d[va2f(P):va2f(P) + len(code)] = code
    d[va2f(at):va2f(at) + 5] = b'\xe9' + struct.pack('<i', P - (at + 5))
    struct.pack_into('<I', d, text['header'] + 8, text['rawsize'])   # map the probe
    open(out, 'wb').write(d)
    print(f'{out}: probe at {P:#x}, histogram at {V + 4:#x}')


def read():
    import srwin
    g = srwin.Game(wait=False)
    V = g.a['cave'] + VARS_OFF
    h = struct.unpack('<4I', g.read(V + 4, 16))
    tot = sum(h) or 1
    print(f'frames={sum(h)}  ' + '  '.join(f'{k}:{v} ({100 * v / tot:.1f}%)' for k, v in zip(('0', '1', '2', '3+'), h)))


if __name__ == '__main__':
    if len(sys.argv) == 5 and sys.argv[1] == 'build':
        build(*sys.argv[2:5])
    elif sys.argv[1:] == ['read']:
        read()
    else:
        sys.exit(__doc__)
