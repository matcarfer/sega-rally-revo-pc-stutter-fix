#!/usr/bin/env python3
"""Debugger-free sampler and live memory tool for SEGA Rally Revo v4.060 on WINDOWS.

The Windows counterpart of srctl.py (which only works under Wine on Linux). Pure Python 3.8+,
no packages: it uses ReadProcessMemory / WriteProcessMemory through ctypes.

  py srwin.py sample out.csv [--seconds N] [--exe "SEGA Rally_SSE1.exe"]
        Waits for the game (start it normally), then logs one CSV line per rendered frame.
        While sampling, press  M  in this console to add a marker, Q to stop.
  py srwin.py dump ADDR N            N dwords (hex) at ADDR
  py srwin.py write ADDR HEX         write bytes into the running game (code pages too)
  py srwin.py status                 game state, frame counter, clocks, cave variables

CSV columns (same as srctl.py, plus one):
  t_ns     sampler clock (QueryPerformanceCounter, ns) when the frame counter changed
  st, n    game state [0x7E4180] and its frame counter [0x7E4188]
  clk_us   game's global QPC clock (µs)        vclk  16 ms virtual clock (ms)
  tick_ns  sampler clock when vclk last changed (= when the last simulation step ran)
Analyse with:  py sranalyze.py out.csv --state 20 --phase
"tick phase" = t_ns - tick_ns: how long before the frame-counter change the last step ran.

Run the console as the same user as the game (administrator only if the game runs elevated).
Addresses are for the two known v4.060 exes; use srpatch.py --analyze for other builds.
"""
import ctypes, ctypes.wintypes as wt, struct, sys, time, os

k32 = ctypes.WinDLL('kernel32', use_last_error=True)
winmm = ctypes.WinDLL('winmm')
for fn in ('CreateToolhelp32Snapshot', 'OpenProcess', 'GetCurrentThread'):
    getattr(k32, fn).restype = wt.HANDLE
k32.ReadProcessMemory.argtypes = [wt.HANDLE, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t)]
k32.WriteProcessMemory.argtypes = [wt.HANDLE, ctypes.c_void_p, ctypes.c_char_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t)]
k32.VirtualProtectEx.argtypes = [wt.HANDLE, ctypes.c_void_p, ctypes.c_size_t, wt.DWORD, ctypes.POINTER(wt.DWORD)]
k32.FlushInstructionCache.argtypes = [wt.HANDLE, ctypes.c_void_p, ctypes.c_size_t]
k32.Process32FirstW.argtypes = k32.Process32NextW.argtypes = [wt.HANDLE, ctypes.c_void_p]
k32.GetExitCodeProcess.argtypes = [wt.HANDLE, ctypes.POINTER(wt.DWORD)]
k32.SetThreadPriority.argtypes = [wt.HANDLE, ctypes.c_int]
k32.CloseHandle.argtypes = [wt.HANDLE]

ADDR = {  # state block (+0 state, +8 frame counter), global clock, virtual clock, cave vars
    'SEGA Rally.exe':      dict(st=0x7E4180, clk=0x93D928, vclk=0x9540D8, cave=0xB38F10),
    'SEGA Rally_SSE1.exe': dict(st=0x7E7180, clk=0x950928, vclk=0x9670D8, cave=0xB4BF10),
}

PROCESS_ALL = 0x0438  # QUERY_INFORMATION | VM_WRITE | VM_READ | VM_OPERATION


class PROCESSENTRY32W(ctypes.Structure):
    _fields_ = [('dwSize', wt.DWORD), ('cntUsage', wt.DWORD), ('th32ProcessID', wt.DWORD),
                ('th32DefaultHeapID', ctypes.c_size_t), ('th32ModuleID', wt.DWORD),
                ('cntThreads', wt.DWORD), ('th32ParentProcessID', wt.DWORD),
                ('pcPriClassBase', ctypes.c_long), ('dwFlags', wt.DWORD),
                ('szExeFile', ctypes.c_wchar * 260)]


def find_pid(names):
    snap = k32.CreateToolhelp32Snapshot(2, 0)
    e = PROCESSENTRY32W(); e.dwSize = ctypes.sizeof(e)
    ok = k32.Process32FirstW(snap, ctypes.byref(e))
    try:
        while ok:
            if e.szExeFile.lower() in names:
                return e.th32ProcessID, next(n for n in ADDR if n.lower() == e.szExeFile.lower())
            ok = k32.Process32NextW(snap, ctypes.byref(e))
    finally:
        k32.CloseHandle(snap)
    return None, None


class Game:
    def __init__(self, exe=None, wait=True):
        names = {exe.lower()} if exe else {n.lower() for n in ADDR}
        pid, name = find_pid(names)
        if pid is None and wait:
            print('Waiting for the game to start...', flush=True)
            while pid is None:
                time.sleep(0.5); pid, name = find_pid(names)
        if pid is None:
            sys.exit('Game not running.')
        self.h = k32.OpenProcess(PROCESS_ALL, False, pid)
        if not self.h:
            sys.exit(f'OpenProcess failed (error {ctypes.get_last_error()}). Run this console as administrator?')
        self.pid, self.name, self.a = pid, name, ADDR[name]
        self.buf = ctypes.create_string_buffer(64)
        print(f'Attached to {name} (pid {pid})', flush=True)

    def read(self, addr, n):
        got = ctypes.c_size_t()
        if not k32.ReadProcessMemory(self.h, ctypes.c_void_p(addr), self.buf, n, ctypes.byref(got)) or got.value != n:
            raise OSError(f'ReadProcessMemory {addr:#x} failed ({ctypes.get_last_error()})')
        return self.buf.raw[:n]

    def write(self, addr, data):
        old = wt.DWORD()
        k32.VirtualProtectEx(self.h, ctypes.c_void_p(addr), len(data), 0x40, ctypes.byref(old))  # RWX
        got = ctypes.c_size_t()
        ok = k32.WriteProcessMemory(self.h, ctypes.c_void_p(addr), data, len(data), ctypes.byref(got))
        k32.VirtualProtectEx(self.h, ctypes.c_void_p(addr), len(data), old.value, ctypes.byref(old))
        k32.FlushInstructionCache(self.h, ctypes.c_void_p(addr), len(data))
        if not ok:
            raise OSError(f'WriteProcessMemory {addr:#x} failed ({ctypes.get_last_error()})')

    def alive(self):
        code = wt.DWORD()
        return k32.GetExitCodeProcess(self.h, ctypes.byref(code)) and code.value == 259  # STILL_ACTIVE


def qpc_ns():
    c = ctypes.c_int64(); k32.QueryPerformanceCounter(ctypes.byref(c))
    return c.value * 1_000_000_000 // FREQ


_f = ctypes.c_int64(); k32.QueryPerformanceFrequency(ctypes.byref(_f)); FREQ = _f.value


def sample(out, seconds=None, exe=None):
    import msvcrt
    g = Game(exe)
    a = g.a
    winmm.timeBeginPeriod(1)
    k32.SetThreadPriority(k32.GetCurrentThread(), 2)  # THREAD_PRIORITY_HIGHEST
    f = open(out, 'w', newline='\n')
    f.write('t_ns,st,n,clk_us,vclk,tick_ns\n')
    print('Sampling. M = marker, Q = stop.', flush=True)
    last, last_v, tick_ns, frames = None, None, 0, 0
    t_end = time.monotonic() + seconds if seconds else None
    while True:
        try:
            st, _, n = struct.unpack('<iiI', g.read(a['st'], 12))
            clk = struct.unpack('<Q', g.read(a['clk'], 8))[0]
            v = struct.unpack('<Q', g.read(a['vclk'], 8))[0]
        except OSError:
            if not g.alive(): break
            raise
        now = qpc_ns()
        if v != last_v:
            tick_ns, last_v = now, v
        if (st, n) != last:
            f.write(f'{now},{st},{n},{clk},{v},{tick_ns}\n')
            last = (st, n); frames += 1
        if msvcrt.kbhit():
            c = msvcrt.getwch().lower()
            if c == 'q': break
            if c == 'm':
                text = input('marker text: ').strip().replace(',', ' ') or 'mark'
                f.write(f'{qpc_ns()},-999,0,0,0,0 # {text}\n'); print('marked', text, flush=True)
        if t_end and time.monotonic() > t_end: break
        # ~0.25 ms poll. Python 3.11+ uses a high-resolution waitable timer for sleep().
        time.sleep(0.00025)
    f.close(); winmm.timeEndPeriod(1)
    print(f'{frames} frames written to {out}')


def status(exe=None):
    g = Game(exe, wait=False)
    a = g.a
    st, prev, n = struct.unpack('<iiI', g.read(a['st'], 12))
    clk = struct.unpack('<Q', g.read(a['clk'], 8))[0]
    v = struct.unpack('<Q', g.read(a['vclk'], 8))[0]
    req, done, reqseq, doneseq, taken, lastt = struct.unpack('<6I', g.read(a['cave'], 24))
    print(f'state={st} prev={prev} frame={n} clk_us={clk} vclk_ms={v}')
    print(f'lockstep vars: REQ={req:#x} DONE={done:#x} REQSEQ={reqseq} DONESEQ={doneseq} TAKEN={taken} LASTT={lastt}')
    print('  (REQ = 0: the exe is not patched with 1.3+, or no frame rendered yet;')
    print('   REQSEQ - DONESEQ stays 0 or 1 while the lockstep works)')


if __name__ == '__main__':
    args = sys.argv[1:]
    exe = None
    if '--exe' in args:
        i = args.index('--exe'); exe = args[i + 1]; del args[i:i + 2]
    if not args:
        sys.exit(__doc__)
    cmd = args[0]
    if cmd == 'sample':
        secs = None
        if '--seconds' in args:
            i = args.index('--seconds'); secs = float(args[i + 1]); del args[i:i + 2]
        sample(args[1], secs, exe)
    elif cmd == 'dump':
        g = Game(exe, wait=False); addr, n = int(args[1], 16), int(args[2])
        print(' '.join(f'{x:08x}' for x in struct.unpack(f'<{n}I', b''.join(g.read(addr + 4 * i, 4) for i in range(n)))))
    elif cmd == 'write':
        g = Game(exe, wait=False); g.write(int(args[1], 16), bytes.fromhex(args[2])); print('ok')
    elif cmd == 'status':
        status(exe)
    else:
        sys.exit(__doc__)
