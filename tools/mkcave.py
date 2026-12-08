#!/usr/bin/env python3
"""Assemble tools/lockstep.s into the cave templates used by srpatch.py and patcher/src/engine.rs.

  py mkcave.py            print CLOCK_TEMPLATE / RENDER_TEMPLATE and their fixups (Python and Rust)
  py mkcave.py --check    also verify that srpatch.py holds exactly these templates

Needs: pip install keystone-engine. Every symbol is replaced by a distinct dummy address, both pieces
are assembled at a dummy cave address, and the fixups are found by looking for each dummy value
(absolute) or for the matching rel32 (call/jmp targets).
"""
import os, re, struct, sys
import keystone

HERE = os.path.dirname(os.path.abspath(__file__))
ABS = ['CLK', 'CLKHI', 'STATE', 'SLEEP', 'CREATEEV', 'SETEV', 'WAITSO',
       'REQ', 'DONE', 'REQSEQ', 'DONESEQ', 'TAKEN', 'LASTT']
REL = ['QPCUPD', 'BACK', 'RBACK']
CAVE, RENDER_OFF = 0x10000000, 0x100


def source():
    s = open(os.path.join(HERE, 'lockstep.s'), encoding='utf-8').read()
    s = re.sub(r'#.*', '', s).replace('.intel_syntax noprefix', '')
    clock, render = s.split('render:')
    return clock, 'render:' + render


def assemble(text, addr, syms):
    for k, v in syms.items():
        text = re.sub(rf'\b{k}\b', hex(v), text)
    ks = keystone.Ks(keystone.KS_ARCH_X86, keystone.KS_MODE_32)
    enc, _ = ks.asm(text, addr)
    return bytes(enc)


def build(syms, cave):
    clock, render = source()
    return assemble(clock, cave, syms), assemble(render, cave + RENDER_OFF, syms)


def fixups(blob, base, syms):
    out = {}
    for k in ABS:
        offs = [o for o in range(len(blob) - 3) if struct.unpack_from('<I', blob, o)[0] == syms[k]]
        if offs: out[k] = offs
    for k in REL:
        offs = [o for o in range(len(blob) - 3)
                if struct.unpack_from('<I', blob, o)[0] == (syms[k] - (base + o + 4)) & 0xFFFFFFFF]
        if offs: out[k] = offs
    return out


def templates():
    dummy = {k: 0x20000000 + 0x01010000 * i for i, k in enumerate(ABS + REL)}
    c, r = build(dummy, CAVE)
    fc, fr = fixups(c, CAVE, dummy), fixups(r, CAVE + RENDER_OFF, dummy)
    n = sum(len(v) for v in fc.values()) + sum(len(v) for v in fr.values())
    assert n == len(re.findall(r'\b(' + '|'.join(ABS + REL) + r')\b', ''.join(source()))), 'fixup count'
    zero = lambda b, f: bytes(bytearray(b) if not f else _zero(b, f))
    return _zero(c, fc), fc, _zero(r, fr), fr


def _zero(b, f):
    b = bytearray(b)
    for offs in f.values():
        for o in offs: b[o:o + 4] = bytes(4)
    return bytes(b)


if __name__ == '__main__':
    c, fc, r, fr = templates()
    print(f'CLOCK_TEMPLATE ({len(c)} bytes) = {c.hex()}')
    print(f'CLOCK_FIXUPS = {fc}')
    print(f'RENDER_TEMPLATE ({len(r)} bytes) = {r.hex()}')
    print(f'RENDER_FIXUPS = {fr}')
    if '--check' in sys.argv:
        sys.path.insert(0, HERE)
        import srpatch
        ok = (srpatch.CLOCK_TEMPLATE == c and srpatch.CLOCK_FIXUPS == fc and
              srpatch.RENDER_TEMPLATE == r and srpatch.RENDER_FIXUPS == fr)
        print('srpatch.py templates:', 'OK' if ok else 'DIFFERENT')
        sys.exit(0 if ok else 1)
