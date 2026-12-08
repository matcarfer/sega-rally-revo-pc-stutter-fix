#!/usr/bin/env python3
"""x86-32 disassembler with IAT annotations.

Usage: python disasm.py "SEGA Rally.exe" 0x592b80 0x592d00
Requires: pip install pefile capstone
Start at the beginning of a function: starting mid-instruction desynchronises the output.
"""
import sys, pefile, capstone
exe, a, b = sys.argv[1], int(sys.argv[2], 16), int(sys.argv[3], 16)
pe = pefile.PE(exe); data = open(exe, 'rb').read(); base = pe.OPTIONAL_HEADER.ImageBase
iat = {i.address: i.name.decode() for e in pe.DIRECTORY_ENTRY_IMPORT for i in e.imports if i.name}
def off(va):
    for s in pe.sections:
        x = base + s.VirtualAddress
        if x <= va < x + s.SizeOfRawData: return s.PointerToRawData + va - x
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
for i in md.disasm(data[off(a):off(a) + (b - a) + 16], a):
    if i.address >= b: break
    note = ''.join(f'   ; {n}' for v, n in iat.items() if f'{v:#x}' in i.op_str)
    print(f'{i.address:x}: {i.mnemonic} {i.op_str}{note}')
