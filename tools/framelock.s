# SEGA Rally Revo stutter fix: "framelock" code cave (GNU as, Intel syntax, 32-bit).
#
# Replaces the clock thread's "wait until 16 ms have passed" loop. Instead of ticking every
# 16000 µs, the thread ticks once per rendered frame, 8 ms after the frame counter changes
# (mid-frame, away from the render thread reading the simulation state).
#
# Entered by a 6-byte hook (jmp cave; nop) over "cmp edi,ebx; ja; jb" at the top of the wait loop.
# Leaves to BACK ("mov ecx,[esp+18h]; add ecx,16000"), the original "do one tick" code, with the
# thread's accumulators made consistent so its >192 ms resync never fires.
#
# Rules:   tick when  (>= 6 ms since last tick) and (8 ms passed since a frame-counter change seen
#                     after those 6 ms)
#          or when    >= 30 ms since last tick (loading screens, minimised window: never stall)
# State (12 bytes, end of .data page): LASTF last frame counter, LASTT time of last tick (µs, low
# dword), EDGE time the frame change was seen (0 = none yet).
#
# Build (addresses for SEGA Rally.exe; tools/srpatch.py --analyze prints them for any build):
#   as --32 framelock.s -o fl.o --defsym QPCUPD=0x5871e0 --defsym CLK=0x93d928 \
#      --defsym CLKHI=0x93d92c --defsym FRAMES=0x7e4188 --defsym SLEEP=0x6831c4 \
#      --defsym LASTF=0xb38f10 --defsym LASTT=0xb38f14 --defsym EDGE=0xb38f18 --defsym BACK=0x592c66
#   ld -m elf_i386 -Ttext=0x682800 --oformat binary fl.o -o fl.bin      # first 160 bytes
#
# Symbols: QPCUPD = game function that refreshes the global µs clock (preserves ebx/esi/edi/ebp)
#          CLK/CLKHI = global µs clock (u64)   FRAMES = main state machine frame counter
#          SLEEP = IAT entry of kernel32!Sleep  BACK = see above
# Thread registers (clock thread 0x592B80): ebx:[esp+18h] = next tick target, edi:[esp+10h] =
# accumulated µs, ebp/[esp+24h] = last clock sample lo/hi.
.intel_syntax noprefix
.globl _start
_start:
L:  call QPCUPD
    mov eax, dword ptr [CLK]
    sub eax, dword ptr [LASTT]
    cmp eax, 30000              # watchdog: tick at least every 30 ms
    jae T
    cmp eax, 6000               # too soon after the last tick: just track the frame counter
    jb W
    mov ecx, dword ptr [EDGE]
    test ecx, ecx
    jz E
    mov eax, dword ptr [CLK]    # frame change already seen: wait until it is 8 ms old
    sub eax, ecx
    cmp eax, 8000
    jae T
    jmp S
E:  mov eax, dword ptr [FRAMES] # look for a frame change
    cmp eax, dword ptr [LASTF]
    je S
    mov eax, dword ptr [CLK]
    or eax, 1                   # never 0
    mov dword ptr [EDGE], eax
    jmp S
W:  mov eax, dword ptr [FRAMES]
    mov dword ptr [LASTF], eax
S:  push 1
    call dword ptr [SLEEP]      # Sleep(1)
    jmp L
T:  mov dword ptr [EDGE], 0
    mov eax, dword ptr [FRAMES]
    mov dword ptr [LASTF], eax
    mov eax, dword ptr [CLK]
    mov dword ptr [LASTT], eax
    mov ebp, eax                # resync the thread's own accumulators: last sample = now,
    mov eax, dword ptr [CLKHI]
    mov dword ptr [esp+0x24], eax
    mov ecx, dword ptr [esp+0x18]
    mov dword ptr [esp+0x10], ecx   # accumulated = target, so it is never "behind"
    mov edi, ebx
    jmp BACK                    # original code: target += 16000, game clock += 16 ms, callbacks
