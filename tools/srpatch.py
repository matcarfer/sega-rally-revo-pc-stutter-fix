#!/usr/bin/env python3
"""Reference implementation of the SEGA Rally Revo stutter fix ("lockstep", since 1.3).

The Rust patcher (patcher/) implements exactly the same algorithm; this script is the readable
reference and the tool to support new executables.

  srpatch.py --analyze GAME.exe        identify the build, print SHA-256 and every derived address
  srpatch.py GAME.exe [...]            patch (known SHA-256 only)
  srpatch.py --experimental GAME.exe   also patch an unknown build if every signature matches
  srpatch.py --restore GAME.exe        copy GAME.exe.orig back
  --keys arrows|default                 also set the keyboard layout (alone on a patched file)
  --keep-intro                          do not apply the optional "skip intro videos" patch

How it works (see TECHNICAL.md): nothing is hard-coded per build. Byte signatures locate the
game's clock thread and the state machine; every address the code cave needs is read out of those
signatures and the import table; the two caves (tools/lockstep.s) are assembled from templates
with those addresses; they go in the zero padding at the end of .text and their 24 bytes of state
in the padding at the end of .data. Known builds are listed by SHA-256 together with the SHA-256 the result must have,
so a known exe is only reported as patched when the output is bit-identical to the tested one.
"""
import hashlib, os, re, shutil, struct, sys

# ---------------------------------------------------------------------------------------------
# Known executables (v4.060). The two below are third-party no-CD (cracked) exes, NOT the original
# retail files, which are untested. Add new builds here (and in patcher/src/main.rs) after testing.
KNOWN = {
    # sha256 of original file: (description, sha256 after fix only, sha256 after fix + no intro)
    'ad84ecea6ac5e86e1f1a420f07595866429bba63e7c489b40661a8032ba391d7':
        ('SEGA Rally.exe v4.060 (SSE2 build, third-party no-CD exe)',
         '5cfcfaf74a8e9c81d1094805d19d86899b450165874f546c3c6c735125cd8225',
         '56c6f379fb21940c8bef881adb7a1b3c58b55d4c63aa641be49c783bcd5351fd'),
    '22655a54bad6932239ade58325703bd4b5a2020376737748026443fa5aadf76e':
        ('SEGA Rally_SSE1.exe v4.060 (SSE1 build, third-party no-CD exe)',
         '24849dffcb18fc117536464dbf12dc08ddfe61edbb50f112e6f84ec8d591107a',
         '5cee4bf52286bf6ddf7a1fc0003f31a6d9e28164dff5f609a81c8d1b4ee70eab'),
}

# ---------------------------------------------------------------------------------------------
# Signatures. '??' = wildcard. Named 4-byte captures are written as {name}.
# Clock thread: the "wait until the next 16 ms tick" loop. The hook goes on its first instruction.
SIG_CLOCK = ('3B FB 77 4B 72 0A 8B 4C 24 18 39 4C 24 10 73 3F 6A 04 FF 15 {sleep_iat} '
             'E8 {qpc_rel} 8B 15 {clk} 8B 35 {clk_hi} 8B C2 2B C5 8B CE 1B 4C 24 24 01 44 24 10 '
             '8B EA 89 74 24 24 13 F9 3B FB 72 CD 77 0A 8B 54 24 18 39 54 24 10 72 C1 '
             '8B 4C 24 18 81 C1 80 3E 00 00 83 D3 00 83 05 {vclk} 10')
# Main state machine: if (state != next) { state = next; frames = 0 } ... frames += 1 per rendered
# frame. A second, identical state machine exists (front-end); the main one is followed by its
# initialiser, which stores the state-function table pointer.
SIG_STATE = ('A1 {st} 8B 0D {st_next} 3B C1 74 11 8B C1 A3 {st2} C7 05 {frames} 00 00 00 00 '
             '8B 0D {table} 8B 14 81 68 {st3} FF D2 A3 {st_next2} B8 01 00 00 00 83 C4 04 '
             '01 05 {frames2} 75 06 01 05 {frames3} C3 CC CC CC CC C7 05 {table2}')
# Optional "no intro": the boot function (state 3) plays boot sequences 0, 2 and 4 through the sequence
# player (logos and intro movie). The first push of the first call becomes "jmp past the 3rd call";
# the one-time init calls before them still run. Under Wine this also avoids the black-screen hang.
SIG_INTRO = ('6A 00 68 F4 01 00 00 6A 00 56 E8 ?? ?? ?? ?? 6A 00 68 F4 01 00 00 6A 02 56 E8 ?? ?? ?? ?? '
             '68 88 13 00 00 68 88 13 00 00 6A 04 56 E8 ?? ?? ?? ?? B8 04 00 00 00')
INTRO_PATCH = bytes.fromhex('eb2e')        # jmp +0x2E -> "mov eax, 4" (next state)
HOOK_ORIG = bytes.fromhex('3bfb774b720a')   # cmp edi,ebx ; ja ; jb   (6 bytes replaced)
BACK_OFFSET = 0x4F                           # hook -> "mov ecx,[esp+18h]; add ecx,16000"
RHOOK_OFFSET = 41                            # state machine signature -> "push STATE; call edx"
RENDER_OFF = 0x100                           # render cave = CAVE + 0x100

# Cave templates = tools/lockstep.s assembled by tools/mkcave.py (which also checks that the values
# below are current: py tools/mkcave.py --check). FIXUPS list where each 32-bit field goes; QPCUPD,
# BACK and RBACK are rel32 (call/jmp), everything else is absolute.
CLOCK_TEMPLATE = bytes.fromhex(
    'a1000000003b05000000007416a3000000008b0d0000000085c9740751ff15000000008b0d0000000085c974196a1e'
    '51ff150000000085c0752da100000000a300000000eb21e800000000a1000000002b05000000003d803e0000730a6a'
    '01ff1500000000ebdfe800000000a100000000a30000000089c5a100000000894424248b4c2418894c241089dfe900'
    '000000')
CLOCK_FIXUPS = {'CLK': [76, 109], 'CLKHI': [121], 'SLEEP': [97], 'SETEV': [31], 'WAITSO': [50], 'REQ': [37], 'DONE': [20], 'REQSEQ': [59], 'DONESEQ': [7, 14], 'TAKEN': [1, 64], 'LASTT': [82, 114], 'QPCUPD': [71, 104], 'BACK': [140]}
RENDER_TEMPLATE = bytes.fromhex(
    '60a10000000085c0752a6a006a006a006a00ff1500000000a3000000006a006a006a006a00ff1500000000a3000000'
    '0085c07430ff050000000050ff15000000006a03a1000000003b050000000074136a14ff3500000000ff1500000000'
    'ff0c2475e058616800000000ffd2e900000000')
RENDER_FIXUPS = {'STATE': [102], 'CREATEEV': [20, 39], 'SETEV': [61], 'WAITSO': [90], 'REQ': [2, 44], 'DONE': [25, 84], 'REQSEQ': [54, 74], 'DONESEQ': [68], 'RBACK': [109]}
REL = ('QPCUPD', 'BACK', 'RBACK')
CAVE_SIZE = RENDER_OFF + len(RENDER_TEMPLATE)


class NotCompatible(Exception):
    pass


def compile_sig(sig):
    rx, names = b'', []
    for tok in re.findall(r'\{\w+\}|\?\?|[0-9A-Fa-f]{2}', sig):
        if tok.startswith('{'):
            rx += b'(....)'; names.append(tok[1:-1])
        elif tok == '??':
            rx += b'.'
        else:
            rx += re.escape(bytes.fromhex(tok))
    return re.compile(rx, re.S), names


def find_unique(data, sig, what):
    rx, names = compile_sig(sig)
    hits = list(rx.finditer(data))
    if len(hits) != 1:
        raise NotCompatible(f'{what} signature found {len(hits)} times (need exactly 1)')
    m = hits[0]
    return m.start(), {n: struct.unpack('<I', m.group(i + 1))[0] for i, n in enumerate(names)}


def sections(data):
    if data[:2] != b'MZ':
        raise NotCompatible('not a PE file')
    pe = struct.unpack_from('<I', data, 0x3C)[0]
    if data[pe:pe + 4] != b'PE\0\0' or struct.unpack_from('<H', data, pe + 4)[0] != 0x14C:
        raise NotCompatible('not a 32-bit PE file')
    nsec = struct.unpack_from('<H', data, pe + 6)[0]
    opt = struct.unpack_from('<H', data, pe + 20)[0]
    base = struct.unpack_from('<I', data, pe + 24 + 28)[0]
    out = {}
    for i in range(nsec):
        h = pe + 24 + opt + 40 * i
        name = data[h:h + 8].rstrip(b'\0').decode(errors='replace')
        vsize, va, rawsize, raw = struct.unpack_from('<IIII', data, h + 8)
        out[name] = dict(header=h, vsize=vsize, va=base + va, rawsize=rawsize, raw=raw)
    return base, out


def find_import(data, dll, func):
    """IAT address of dll!func, read from the PE import directory."""
    pe = struct.unpack_from('<I', data, 0x3C)[0]
    opt = pe + 24
    base = struct.unpack_from('<I', data, opt + 28)[0]
    imp_rva = struct.unpack_from('<I', data, opt + 96 + 8)[0]
    _, secs = sections(data)

    def rva2off(rva):
        for x in secs.values():
            va = x['va'] - base
            if va <= rva < va + max(x['vsize'], x['rawsize']):
                return x['raw'] + rva - va
        raise NotCompatible('bad import table')

    def cstr(rva):
        o = rva2off(rva); return data[o:data.index(b'\0', o)].decode(errors='replace')

    d = rva2off(imp_rva)
    while True:
        oft, _, _, name, ft = struct.unpack_from('<IIIII', data, d)
        if not name: break
        if cstr(name).lower() == dll.lower():
            t, i = rva2off(oft or ft), 0
            while True:
                th = struct.unpack_from('<I', data, t + 4 * i)[0]
                if not th: break
                if not th & 0x80000000 and cstr(th + 2) == func:
                    return base + ft + 4 * i
                i += 1
        d += 20
    raise NotCompatible(f'{dll}!{func} is not imported')


def analyze(data, cave=None):
    """Derive every address the patch needs. Raises NotCompatible with the reason."""
    base, secs = sections(data)
    text, dat = secs.get('.text'), secs.get('.data')
    if not text or not dat:
        raise NotCompatible('missing .text/.data')
    f2va = lambda off: text['va'] + off - text['raw']
    va2f = lambda va: va - text['va'] + text['raw']

    off, c = find_unique(data, SIG_CLOCK, 'clock thread')
    hook = f2va(off)
    if not text['raw'] <= off < text['raw'] + text['rawsize']:
        raise NotCompatible('clock signature outside .text')
    if c['clk_hi'] != c['clk'] + 4:
        raise NotCompatible('clock high dword is not clock+4')
    soff, s = find_unique(data, SIG_STATE, 'state machine')
    if not (s['st_next'] == s['st'] + 4 and s['st2'] == s['st'] == s['st3'] and s['frames'] == s['st'] + 8
            and s['st_next2'] == s['st_next'] and s['frames2'] == s['frames3'] == s['frames'] and s['table2'] == s['table']):
        raise NotCompatible('state machine layout differs')
    call_next = hook + 0x18 + 5
    a = dict(HOOK=hook, BACK=hook + BACK_OFFSET, SLEEP=c['sleep_iat'], QPCUPD=(call_next + c['qpc_rel']) & 0xFFFFFFFF,
             CLK=c['clk'], CLKHI=c['clk_hi'], VCLK=c['vclk'], FRAMES=s['frames'], STATE=s['st'],
             RHOOK=f2va(soff + RHOOK_OFFSET), RBACK=f2va(soff + RHOOK_OFFSET + 7))

    # Cave: start of the zero padding after .text's VirtualSize, 256-byte aligned.
    if cave is None:
        cave = (text['va'] + text['vsize'] + 0xFF) & ~0xFF
    end = cave + CAVE_SIZE
    if end > text['va'] + text['rawsize'] or any(data[va2f(cave):va2f(end)]):
        raise NotCompatible('no free padding at the end of .text for the code cave')
    # Cave state (24 bytes): end of the last page of .data, which the loader maps zero-filled.
    page_end = (dat['va'] + dat['vsize'] + 0xFFF) & ~0xFFF
    vars_ = page_end - 0xF0
    if vars_ < dat['va'] + dat['vsize']:
        raise NotCompatible('no free space at the end of .data')
    a.update(CAVE=cave, REQ=vars_, DONE=vars_ + 4, REQSEQ=vars_ + 8, DONESEQ=vars_ + 12,
             TAKEN=vars_ + 16, LASTT=vars_ + 20,
             CREATEEV=find_import(data, 'kernel32.dll', 'CreateEventA'),
             SETEV=find_import(data, 'kernel32.dll', 'SetEvent'),
             WAITSO=find_import(data, 'kernel32.dll', 'WaitForSingleObject'))

    # Sanity: the instruction at BACK must be the "next tick" code, Sleep must be imported.
    if data[va2f(a['BACK']):va2f(a['BACK']) + 10] != bytes.fromhex('8b4c241881c1803e0000'):
        raise NotCompatible('unexpected code after the wait loop')
    return a, text


def _fill(template, fixups, a, base):
    out = bytearray(template)
    for sym, offs in fixups.items():
        for o in offs:
            v = (a[sym] - (base + o + 4)) if sym in REL else a[sym]
            struct.pack_into('<I', out, o, v & 0xFFFFFFFF)
    return bytes(out)


def build_cave(a):
    """CAVE_SIZE bytes: clock cave, zero padding, render cave at CAVE + RENDER_OFF."""
    clock = _fill(CLOCK_TEMPLATE, CLOCK_FIXUPS, a, a['CAVE'])
    render = _fill(RENDER_TEMPLATE, RENDER_FIXUPS, a, a['CAVE'] + RENDER_OFF)
    return clock + bytes(RENDER_OFF - len(clock)) + render


def hook_bytes(a):
    return b'\xe9' + struct.pack('<i', a['CAVE'] - (a['HOOK'] + 5)) + b'\x90'


def rhook_bytes(a):
    return b'\xe9' + struct.pack('<i', a['CAVE'] + RENDER_OFF - (a['RHOOK'] + 5)) + b'\x90\x90'


def apply(data, a, text):
    out = bytearray(data)
    va2f = lambda va: va - text['va'] + text['raw']
    cave = build_cave(a)
    out[va2f(a['CAVE']):va2f(a['CAVE']) + len(cave)] = cave
    out[va2f(a['HOOK']):va2f(a['HOOK']) + 6] = hook_bytes(a)
    out[va2f(a['RHOOK']):va2f(a['RHOOK']) + 7] = rhook_bytes(a)
    need = a['CAVE'] + len(cave) - text['va']           # make the loader map the cave
    if text['vsize'] < need:
        struct.pack_into('<I', out, text['header'] + 8, min(text['rawsize'], (need + 0xFF) & ~0xFF))
    return bytes(out)


def find_intro(data, patched=False):
    sig = SIG_INTRO.replace('6A 00', 'EB 2E', 1) if patched else SIG_INTRO
    rx, _ = compile_sig(sig)
    hits = [m.start() for m in rx.finditer(data)]
    return hits[0] if len(hits) == 1 else None


def apply_nointro(data):
    o = find_intro(data)
    if o is None:
        raise NotCompatible('intro signature not found exactly once')
    out = bytearray(data); out[o:o + 2] = INTRO_PATCH
    return bytes(out)


# Optional keyboard layout: the game copies a static "logical input -> DirectInput scan code" table
# (0x3E7 = none) at start-up and has no key redefinition. The KEY_SLOTS entries may hold any key.
KEY_TABLE = [0x14, 0x20, 0x1E, 0x1F, 0x11, 0x48, 0x50, 0x4B, 0x4D, 0xC9, 0xD1, 0x19, 0x26, 0x18, 0x17, 0x1D,
             0x2F, 0x49, 0x47, 0x52, 0x4E, 0x4F, 0x51, 0x9C, 0x3E7, 0x1E, 0x3E7, 0x2C, 0x3E7, 0x3E7, 0x3E7, 0x3E7,
             0x39, 0x3E7, 0x3E7, 0x3E7, 0x3E7, 0x3E7, 0x33, 0x34, 0x1F, 0x2D]
# camera, accelerate, brake, steer left, steer right, gear up, gear down
KEY_SLOTS = [15, 25, 27, 38, 39, 40, 41]
KEYS = {'default': [0x1D, 0x1E, 0x2C, 0x33, 0x34, 0x1F, 0x2D],   # left Ctrl, A, Z, comma, period, S, X
        'arrows': [0x2E, 0xC8, 0xD0, 0xCB, 0xCD, 0x1E, 0x2C]}    # C, Up, Down, Left, Right, A, Z


def find_keys(data):
    rx = b''.join(b'....' if i in KEY_SLOTS else re.escape(struct.pack('<I', k)) for i, k in enumerate(KEY_TABLE))
    hits = [m.start() for m in re.finditer(rx, data, re.S)]
    return hits[0] if len(hits) == 1 else None


def read_keys(data):
    o = find_keys(data)
    return None if o is None else [struct.unpack_from('<I', data, o + 4 * s)[0] for s in KEY_SLOTS]


def with_keys(data, keys):
    o = find_keys(data)
    out = bytearray(data)
    if o is not None:
        for s, k in zip(KEY_SLOTS, keys): struct.pack_into('<I', out, o + 4 * s, k)
    return bytes(out)


def is_patched(data):
    """True if data is a build we can analyse with our hook and cave already in place."""
    rx, _ = compile_sig(SIG_CLOCK.replace('3B FB 77 4B 72 0A', 'E9 ?? ?? ?? ?? 90', 1))
    hits = list(rx.finditer(data))
    if len(hits) != 1:
        return False
    _, secs = sections(data)
    text = secs['.text']
    o = hits[0].start()
    cave = text['va'] + o - text['raw'] + 5 + struct.unpack_from('<i', data, o + 1)[0]
    co = cave - text['va'] + text['raw']
    if not 0 <= co <= len(data) - CAVE_SIZE:
        return False
    restored = bytearray(data)
    restored[o:o + 6] = HOOK_ORIG
    restored[co:co + CAVE_SIZE] = bytes(CAVE_SIZE)
    # render hook: "push STATE; call edx" was replaced by "jmp RENDER; nop; nop"
    rx, names = compile_sig(SIG_STATE.replace('68 {st3} FF D2', 'E9 ?? ?? ?? ?? 90 90'))
    rh = list(rx.finditer(data))
    if len(rh) != 1:
        return False
    st = struct.unpack('<I', rh[0].group(names.index('st') + 1))[0]
    ro = rh[0].start() + RHOOK_OFFSET
    restored[ro:ro + 7] = b'\x68' + struct.pack('<I', st) + b'\xff\xd2'
    try:
        a, _ = analyze(bytes(restored), cave=cave)
    except NotCompatible:
        return False
    return data[co:co + CAVE_SIZE] == build_cave(a) and data[ro:ro + 7] == rhook_bytes(a)


def sha256(b):
    return hashlib.sha256(b).hexdigest()


def main():
    args = sys.argv[1:]
    keys = None
    if '--keys' in args:
        i = args.index('--keys')
        keys = KEYS.get(args[i + 1].lower()) if i + 1 < len(args) else None
        if keys is None:
            print('Unknown keyboard layout. Use: --keys arrows, or --keys default'); return 2
        del args[i:i + 2]
    flags = {a for a in args if a.startswith('--')}
    files = [a for a in args if not a.startswith('--')]
    if not files:
        print(__doc__); return 1
    rc = 0
    for p in files:
        raw = open(p, 'rb').read()
        want = keys or read_keys(raw) or KEYS['default']
        data = with_keys(raw, KEYS['default'])   # hashes and checks are for the game's own keys
        h = sha256(data)
        name = os.path.basename(p)
        if '--restore' in flags:
            shutil.copy2(p + '.orig', p); print(f'{name}: restored'); continue
        if '--analyze' in flags:
            print(f'{name}\n  sha256 {h}\n  known: {KNOWN[h][0] if h in KNOWN else "NO"}')
            if is_patched(data):
                print('  state: already patched with this fix'); continue
            try:
                a, _ = analyze(data)
                print('  compatible: YES')
                for k, v in a.items(): print(f'  {k:7} 0x{v:08X}')
                out = apply(data, a, _)
                print(f'  sha256 after patching: {sha256(out)}')
                try: print(f'  sha256 after patching + no intro: {sha256(apply_nointro(out))}')
                except NotCompatible as e: print(f'  no-intro patch: not possible ({e})')
            except NotCompatible as e:
                print(f'  compatible: NO ({e})')
            continue
        if is_patched(data):
            if keys and read_keys(data):
                open(p, 'wb').write(with_keys(data, keys)); print(f'{name}: keyboard layout set'); continue
            print(f'{name}: already patched'); continue
        try:
            a, text = analyze(data)
        except NotCompatible as e:
            print(f'{name}: NOT compatible ({e}). sha256 {h}'); rc = 1; continue
        if h not in KNOWN and '--experimental' not in flags:
            print(f'{name}: unknown build (sha256 {h}). Signatures match, so it is probably compatible.\n'
                  f'  Re-run with --experimental to patch anyway, and please report the hash.')
            rc = 1; continue
        out = apply(data, a, text)
        nointro = '--keep-intro' not in flags
        if nointro:
            try: out = apply_nointro(out)
            except NotCompatible as e: print(f'{name}: intro skip not applied ({e})'); nointro = False
        exp = KNOWN.get(h, (None, None, None))[2 if nointro else 1]
        if exp and sha256(out) != exp:
            print(f'{name}: internal error, result hash mismatch; not writing'); rc = 1; continue
        if not os.path.exists(p + '.orig'):
            open(p + '.orig', 'wb').write(data)
        open(p, 'wb').write(with_keys(out, want))
        print(f'{name}: patched{" + intro skipped" if nointro else ""} ({KNOWN[h][0] if h in KNOWN else "EXPERIMENTAL, unknown build"})')
    return rc


if __name__ == '__main__':
    sys.exit(main())
