#!/usr/bin/env python3
"""Debugger-free sampler and live patcher for SEGA Rally Revo v4.060 running under Wine (Linux).

  srctl.py serve out.csv         launch the game, skip the intro, log one CSV line per rendered frame,
                                 and listen for commands on a Unix socket.
  srctl.py <command...>          client: send a command to the running server and print the answer.

Commands:
  read ADDR LEN                  hex dump of LEN bytes
  dump ADDR N                    N dwords (hex)
  write ADDR HEX                 write bytes into the live process (e.g. write 592c6c 1b410000)
  watch PTR                      also log, per frame, 10 dwords of the object pointed to by [PTR]
  key NAME                       focus the game window and press a key (X keysym name, e.g. Return)
  mark TEXT                      write a marker line into the CSV (st column = -999)
  quit                           kill the game (wineserver -k)

CSV columns: t_ns (sampler CLOCK_MONOTONIC), st (game state), n (frame counter of the state),
clk_us (game's global QPC clock, µs), vclk (16 ms virtual clock driving the simulation), [watch].

How it reads memory without a debugger: with kernel.yama.ptrace_scope=1 a process may only read
/proc/PID/mem of its descendants. Wine starts the game through start.exe, which exits and orphans it,
so the server marks itself PR_SET_CHILD_SUBREAPER first: the game is re-parented to us.

Environment: SR_RUN (launcher script, default ~/Games/SegaRallyRevo/run.sh),
             SR_EXE ("SEGA Rally.exe" or "SEGA Rally_SSE1.exe"), SR_PREFIX (WINEPREFIX for quit).
"""
import os, sys, time, struct, socket, subprocess, threading, json, ctypes

SOCK = os.path.join(os.environ.get('XDG_RUNTIME_DIR', '/tmp'), 'srctl.sock')
RUN = os.path.expanduser(os.environ.get('SR_RUN', '~/Games/SegaRallyRevo/run.sh'))
EXE = os.environ.get('SR_EXE', 'SEGA Rally.exe')
PREFIX = os.path.expanduser(os.environ.get('SR_PREFIX', '~/Games/SegaRallyRevo/prefix'))
# state (+0 state, +4 previous state, +8 frame counter), global clock (µs), virtual clock (ms)
A_ST, A_CLK, A_VCLK = (0x7E7180, 0x950928, 0x9670D8) if 'SSE1' in EXE else (0x7E4180, 0x93D928, 0x9540D8)
HERE = os.path.dirname(os.path.abspath(__file__))


def client(args):
    s = socket.socket(socket.AF_UNIX); s.connect(SOCK)
    s.sendall((' '.join(args) + '\n').encode())
    data = b''
    while True:
        c = s.recv(65536)
        if not c: break
        data += c
    print(data.decode(), end='')


def find_game():
    for p in os.listdir('/proc'):
        if p.isdigit():
            try:
                if open(f'/proc/{p}/cmdline', 'rb').read().split(b'\0')[0].endswith(EXE.encode()):
                    return int(p)
            except OSError:
                pass


def focus_key(name):
    # Hyprland window focus; adapt for other compositors.
    try:
        cl = json.loads(subprocess.check_output(['hyprctl', 'clients', '-j']))
        addr = next(c['address'] for c in cl if c['class'] == 'explorer.exe')
        subprocess.run(['hyprctl', 'dispatch', f'hl.dsp.focus({{window = hl.get_window("address:{addr}")}})'],
                       stdout=subprocess.DEVNULL)
        time.sleep(0.3)
    except Exception:
        pass
    # XTest straight into Xwayland. Do not use wtype: it uploads its own keymap and Wine then reads
    # the wrong keys (Enter arrives as Escape).
    subprocess.run([sys.executable, os.path.join(HERE, 'xkey.py'), name])


def serve(out):
    ctypes.CDLL(None).prctl(36, 1, 0, 0, 0)  # PR_SET_CHILD_SUBREAPER
    subprocess.Popen([RUN, EXE], stdout=open(out + '.wine.txt', 'w'), stderr=subprocess.STDOUT)
    pid = None
    while pid is None:
        time.sleep(0.2); pid = find_game()
    fd = os.open(f'/proc/{pid}/mem', os.O_RDWR)
    lock = threading.Lock()
    f = open(out, 'w'); f.write('t_ns,st,n,clk_us,vclk\n')
    marks, watch = [], [None]

    def rd(a, n): return os.pread(fd, n, a)

    def handle(conn):
        line = conn.makefile().readline().split()
        try:
            cmd, a = line[0], line[1:]
            if cmd == 'read':
                r = rd(int(a[0], 16), int(a[1])).hex()
            elif cmd == 'dump':
                b = rd(int(a[0], 16), 4 * int(a[1]))
                r = ' '.join(f'{x:08x}' for x in struct.unpack(f'<{len(b)//4}I', b))
            elif cmd == 'write':
                os.pwrite(fd, bytes.fromhex(a[1]), int(a[0], 16)); r = 'ok'
            elif cmd == 'watch':
                watch[0] = int(a[0], 16); r = 'ok'
            elif cmd == 'key':
                focus_key(a[0]); r = 'ok'
            elif cmd == 'mark':
                with lock: marks.append(' '.join(a))
                r = 'ok'
            elif cmd == 'quit':
                subprocess.run(['wineserver', '-k'], env=dict(os.environ, WINEPREFIX=PREFIX)); r = 'ok'
            else:
                r = 'unknown command'
        except Exception as e:
            r = f'error: {e!r}'
        conn.sendall((r + '\n').encode()); conn.close()

    def server():
        if os.path.exists(SOCK): os.unlink(SOCK)
        s = socket.socket(socket.AF_UNIX); s.bind(SOCK); s.listen()
        while True:
            c, _ = s.accept(); threading.Thread(target=handle, args=(c,), daemon=True).start()

    threading.Thread(target=server, daemon=True).start()
    last = None; skipped = False; t0 = time.monotonic(); n = 0
    try:
        while True:
            try:
                a = rd(A_ST, 12); c = rd(A_CLK, 8); v = rd(A_VCLK, 8)
            except OSError:
                break  # game exited
            if len(a) < 12: break
            st, _, fr = struct.unpack('<iII', a)
            with lock:
                for m in marks: f.write(f'{time.monotonic_ns()},-999,0,0,0 # {m}\n')
                marks.clear()
            if (st, fr) != last:
                last = (st, fr)
                ex = ''
                if watch[0]:
                    try:
                        pp = struct.unpack('<I', rd(watch[0], 4))[0]
                        if pp: ex = ',' + ' '.join(f'{x:08x}' for x in struct.unpack('<10I', rd(pp, 40)))
                    except OSError: pass
                f.write(f'{time.monotonic_ns()},{st},{fr},{struct.unpack("<Q", c)[0]},{struct.unpack("<Q", v)[0]}{ex}\n')
                n += 1
                if n % 120 == 0: f.flush()
            # Under Wine the intro videos do not play and the boot sequence (state 3) waits forever
            # for them: press Enter once.
            if not skipped and st == 3 and time.monotonic() - t0 > 6:
                focus_key('Return'); skipped = True
            time.sleep(0.0003)
    finally:
        f.close()


if __name__ == '__main__':
    if len(sys.argv) > 2 and sys.argv[1] == 'serve':
        serve(sys.argv[2])
    elif len(sys.argv) > 1:
        client(sys.argv[1:])
    else:
        print(__doc__)
