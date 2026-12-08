# SEGA Rally Revo stutter fix 1.3: "lockstep" code caves (Intel syntax, 32-bit).
#
# The render thread asks for exactly one simulation tick before it updates and draws each frame,
# and waits until that tick has finished. No timing guesses: it works the same with DXVK, with
# native Direct3D 9 (render-ahead queue), and with any Windows timer resolution.
#
# Two pieces, assembled separately by tools/mkcave.py (which also writes the templates used by
# srpatch.py and patcher/src/engine.rs):
#
#   CLOCK cave (at CAVE)        entered by "jmp CLOCK; nop" over "cmp edi,ebx; ja; jb" at the top
#                               of the clock thread's wait loop (HOOK), i.e. right after a tick's
#                               task callbacks returned. Leaves to BACK, the original tick code.
#   RENDER cave (at CAVE+0x100) entered by "jmp RENDER; nop; nop" over "push STATE; call edx" in
#                               the main state machine (RHOOK), just before the state function
#                               updates and renders the frame. Leaves to RHOOK+7.
#
# Protocol (sequence numbers, so a late or stale event signal can never shift the phase):
#   render:  REQSEQ += 1; SetEvent(REQ); wait (<= 3 x 20 ms) until DONESEQ == REQSEQ; draw
#   clock:   after each tick: if TAKEN != DONESEQ { DONESEQ = TAKEN; SetEvent(DONE) }
#            WaitForSingleObject(REQ, 30 ms): signalled -> TAKEN = REQSEQ; tick
#                                             timeout   -> tick anyway (loading, minimised)
#   Before the render thread has created the events, the clock thread ticks every 16 ms.
#
# State (24 bytes, end of the last .data page): REQ, DONE (event handles), REQSEQ, DONESEQ,
# TAKEN, LASTT (time of the last tick, µs, low dword).
#
# Symbols: QPCUPD = game function that refreshes the global µs clock (preserves ebx/esi/edi/ebp)
#   CLK/CLKHI = global µs clock (u64)   STATE = main state block (argument of the state function)
#   SLEEP, CREATEEV, SETEV, WAITSO = IAT entries of kernel32 Sleep, CreateEventA, SetEvent,
#   WaitForSingleObject   BACK = "mov ecx,[esp+18h]; add ecx,16000"   RBACK = RHOOK + 7
# Clock thread registers (0x592B80): ebx:[esp+18h] = next tick target, edi:[esp+10h] = accumulated
# µs, ebp/[esp+24h] = last clock sample lo/hi.

.intel_syntax noprefix
# ---- CLOCK ----------------------------------------------------------------------------------
clock:
    mov eax, dword ptr [TAKEN]      # a requested tick just finished: report it
    cmp eax, dword ptr [DONESEQ]
    je c_wait
    mov dword ptr [DONESEQ], eax
    mov ecx, dword ptr [DONE]
    test ecx, ecx
    je c_wait
    push ecx
    call dword ptr [SETEV]
c_wait:
    mov ecx, dword ptr [REQ]
    test ecx, ecx
    je c_fallback
    push 30
    push ecx
    call dword ptr [WAITSO]         # 0 = request, 0x102 = timeout (watchdog tick)
    test eax, eax
    jne c_tick
    mov eax, dword ptr [REQSEQ]
    mov dword ptr [TAKEN], eax
    jmp c_tick
c_fallback:                         # no events yet: plain 16 ms ticks
    call QPCUPD
    mov eax, dword ptr [CLK]
    sub eax, dword ptr [LASTT]
    cmp eax, 16000
    jae c_tick
    push 1
    call dword ptr [SLEEP]
    jmp c_fallback
c_tick:
    call QPCUPD
    mov eax, dword ptr [CLK]
    mov dword ptr [LASTT], eax
    mov ebp, eax                    # resync the thread's own accumulators: last sample = now,
    mov eax, dword ptr [CLKHI]
    mov dword ptr [esp+0x24], eax
    mov ecx, dword ptr [esp+0x18]
    mov dword ptr [esp+0x10], ecx   # accumulated = target, so it is never "behind"
    mov edi, ebx
    jmp BACK                        # original code: target += 16000, game clock += 16 ms, tasks

# ---- RENDER ---------------------------------------------------------------------------------
render:
    pushad
    mov eax, dword ptr [REQ]
    test eax, eax
    jne r_req
    push 0                          # first frame: two auto-reset events
    push 0
    push 0
    push 0
    call dword ptr [CREATEEV]
    mov dword ptr [DONE], eax
    push 0
    push 0
    push 0
    push 0
    call dword ptr [CREATEEV]
    mov dword ptr [REQ], eax
    test eax, eax
    je r_draw
r_req:
    inc dword ptr [REQSEQ]
    push eax
    call dword ptr [SETEV]
    push 3                          # at most 3 waits of 20 ms: never hang
r_loop:
    mov eax, dword ptr [DONESEQ]
    cmp eax, dword ptr [REQSEQ]
    je r_done
    push 20
    push dword ptr [DONE]
    call dword ptr [WAITSO]
    dec dword ptr [esp]
    jne r_loop
r_done:
    pop eax
r_draw:
    popad
    push STATE                      # original: push STATE; call edx
    call edx
    jmp RBACK
