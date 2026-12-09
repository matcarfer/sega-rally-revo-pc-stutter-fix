//! Patch engine. Same algorithm as tools/srpatch.py (the readable reference).
//!
//! Nothing is hard-coded per build: byte signatures locate the code, the addresses the code cave
//! needs are read out of them (and out of the PE import table), and the cave is built from a
//! template (tools/lockstep.s, assembled by tools/mkcave.py).

pub struct Known {
    pub sha256: &'static str,
    pub name: &'static str,
    pub fixed: &'static str,          // SHA-256 after the stutter fix
    pub fixed_no_intro: &'static str, // SHA-256 after the stutter fix + intro skip
}

/// Both entries are third-party no-CD (cracked) v4.060 exes, NOT the original retail files.
pub const KNOWN: &[Known] = &[
    Known {
        sha256: "ad84ecea6ac5e86e1f1a420f07595866429bba63e7c489b40661a8032ba391d7",
        name: "SEGA Rally.exe v4.060 (SSE2 build, third-party no-CD exe)",
        fixed: "5cfcfaf74a8e9c81d1094805d19d86899b450165874f546c3c6c735125cd8225",
        fixed_no_intro: "56c6f379fb21940c8bef881adb7a1b3c58b55d4c63aa641be49c783bcd5351fd",
    },
    Known {
        sha256: "22655a54bad6932239ade58325703bd4b5a2020376737748026443fa5aadf76e",
        name: "SEGA Rally_SSE1.exe v4.060 (SSE1 build, third-party no-CD exe)",
        fixed: "24849dffcb18fc117536464dbf12dc08ddfe61edbb50f112e6f84ec8d591107a",
        fixed_no_intro: "5cee4bf52286bf6ddf7a1fc0003f31a6d9e28164dff5f609a81c8d1b4ee70eab",
    },
];

pub fn known(hash: &str) -> Option<&'static Known> {
    KNOWN.iter().find(|k| k.sha256 == hash)
}

// ------------------------------------------------------------------------------------------------
// Signatures ("??" = any byte).

/// Clock thread "wait for the next 16 ms tick" loop. The hook replaces its first 6 bytes.
pub const SIG_CLOCK: &str = "3B FB 77 4B 72 0A 8B 4C 24 18 39 4C 24 10 73 3F 6A 04 FF 15 ?? ?? ?? ?? \
    E8 ?? ?? ?? ?? 8B 15 ?? ?? ?? ?? 8B 35 ?? ?? ?? ?? 8B C2 2B C5 8B CE 1B 4C 24 24 01 44 24 10 \
    8B EA 89 74 24 24 13 F9 3B FB 72 CD 77 0A 8B 54 24 18 39 54 24 10 72 C1 \
    8B 4C 24 18 81 C1 80 3E 00 00 83 D3 00 83 05 ?? ?? ?? ?? 10";
const CLK_SLEEP: usize = 20; // FF 15 [Sleep IAT]
const CLK_QPC_REL: usize = 25; // E8 rel32 -> clock refresh function
const CLK_CLK: usize = 31; // 8B 15 [clock lo]
const CLK_CLKHI: usize = 37; // 8B 35 [clock hi]
const BACK_OFFSET: u32 = 0x4F; // "mov ecx,[esp+18h]; add ecx,16000"
const HOOK_ORIG: [u8; 6] = [0x3B, 0xFB, 0x77, 0x4B, 0x72, 0x0A];

/// Main state machine (state, next state, frame counter += 1 per rendered frame) + its initialiser.
/// A second, identical state machine exists; the trailing initialiser bytes pick the main one.
pub const SIG_STATE: &str = "A1 ?? ?? ?? ?? 8B 0D ?? ?? ?? ?? 3B C1 74 11 8B C1 A3 ?? ?? ?? ?? \
    C7 05 ?? ?? ?? ?? 00 00 00 00 8B 0D ?? ?? ?? ?? 8B 14 81 68 ?? ?? ?? ?? FF D2 A3 ?? ?? ?? ?? \
    B8 01 00 00 00 83 C4 04 01 05 ?? ?? ?? ?? 75 06 01 05 ?? ?? ?? ?? C3 CC CC CC CC C7 05 ?? ?? ?? ??";
// captured dwords: st, st_next, st2, frames, table, st3, st_next2, frames2, frames3, table2
const ST_FIELDS: [usize; 10] = [1, 7, 18, 24, 34, 42, 49, 63, 71, 82];
/// The render hook replaces "push STATE; call edx" (7 bytes at this signature offset).
const RHOOK_OFFSET: usize = 41;

/// Boot function: plays boot sequences 0, 2 and 4 (logos + intro movie). The intro skip turns
/// the first "push 0" into "jmp +0x2E" (to "mov eax, 4"); the one-time init before it still runs.
pub const SIG_INTRO: &str = "6A 00 68 F4 01 00 00 6A 00 56 E8 ?? ?? ?? ?? 6A 00 68 F4 01 00 00 6A 02 56 E8 ?? ?? ?? ?? \
    68 88 13 00 00 68 88 13 00 00 6A 04 56 E8 ?? ?? ?? ?? B8 04 00 00 00";
const INTRO_PATCH: [u8; 2] = [0xEB, 0x2E];

/// tools/lockstep.s assembled by tools/mkcave.py (clock cave and render cave, symbols = 0).
const CLOCK_TEMPLATE: [u8; 144] = [
    0xa1, 0x00, 0x00, 0x00, 0x00, 0x3b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x74, 0x16, 0xa3, 0x00, 0x00,
    0x00, 0x00, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x85, 0xc9, 0x74, 0x07, 0x51, 0xff, 0x15, 0x00,
    0x00, 0x00, 0x00, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x85, 0xc9, 0x74, 0x19, 0x6a, 0x1e, 0x51,
    0xff, 0x15, 0x00, 0x00, 0x00, 0x00, 0x85, 0xc0, 0x75, 0x2d, 0xa1, 0x00, 0x00, 0x00, 0x00, 0xa3,
    0x00, 0x00, 0x00, 0x00, 0xeb, 0x21, 0xe8, 0x00, 0x00, 0x00, 0x00, 0xa1, 0x00, 0x00, 0x00, 0x00,
    0x2b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x3d, 0x80, 0x3e, 0x00, 0x00, 0x73, 0x0a, 0x6a, 0x01, 0xff,
    0x15, 0x00, 0x00, 0x00, 0x00, 0xeb, 0xdf, 0xe8, 0x00, 0x00, 0x00, 0x00, 0xa1, 0x00, 0x00, 0x00,
    0x00, 0xa3, 0x00, 0x00, 0x00, 0x00, 0x89, 0xc5, 0xa1, 0x00, 0x00, 0x00, 0x00, 0x89, 0x44, 0x24,
    0x24, 0x8b, 0x4c, 0x24, 0x18, 0x89, 0x4c, 0x24, 0x10, 0x89, 0xdf, 0xe9, 0x00, 0x00, 0x00, 0x00,
];

const RENDER_TEMPLATE: [u8; 113] = [
    0x60, 0xa1, 0x00, 0x00, 0x00, 0x00, 0x85, 0xc0, 0x75, 0x2a, 0x6a, 0x00, 0x6a, 0x00, 0x6a, 0x00,
    0x6a, 0x00, 0xff, 0x15, 0x00, 0x00, 0x00, 0x00, 0xa3, 0x00, 0x00, 0x00, 0x00, 0x6a, 0x00, 0x6a,
    0x00, 0x6a, 0x00, 0x6a, 0x00, 0xff, 0x15, 0x00, 0x00, 0x00, 0x00, 0xa3, 0x00, 0x00, 0x00, 0x00,
    0x85, 0xc0, 0x74, 0x30, 0xff, 0x05, 0x00, 0x00, 0x00, 0x00, 0x50, 0xff, 0x15, 0x00, 0x00, 0x00,
    0x00, 0x6a, 0x03, 0xa1, 0x00, 0x00, 0x00, 0x00, 0x3b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x74, 0x13,
    0x6a, 0x14, 0xff, 0x35, 0x00, 0x00, 0x00, 0x00, 0xff, 0x15, 0x00, 0x00, 0x00, 0x00, 0xff, 0x0c,
    0x24, 0x75, 0xe0, 0x58, 0x61, 0x68, 0x00, 0x00, 0x00, 0x00, 0xff, 0xd2, 0xe9, 0x00, 0x00, 0x00,
    0x00,
];

/// The render cave starts at CAVE + RENDER_OFF; the whole cave is CAVE_SIZE bytes.
const RENDER_OFF: usize = 0x100;
const CAVE_SIZE: usize = RENDER_OFF + RENDER_TEMPLATE.len();

#[derive(Clone, Copy)]
enum Sym { Qpc, Clk, ClkHi, State, Sleep, CreateEv, SetEv, WaitSo, Req, Done, ReqSeq, DoneSeq, Taken, LastT, Back, RBack }

const CLOCK_FIXUPS: &[(Sym, &[usize])] = &[
    (Sym::Clk, &[76, 109]),
    (Sym::ClkHi, &[121]),
    (Sym::Sleep, &[97]),
    (Sym::SetEv, &[31]),
    (Sym::WaitSo, &[50]),
    (Sym::Req, &[37]),
    (Sym::Done, &[20]),
    (Sym::ReqSeq, &[59]),
    (Sym::DoneSeq, &[7, 14]),
    (Sym::Taken, &[1, 64]),
    (Sym::LastT, &[82, 114]),
    (Sym::Qpc, &[71, 104]),
    (Sym::Back, &[140]),
];

const RENDER_FIXUPS: &[(Sym, &[usize])] = &[
    (Sym::State, &[102]),
    (Sym::CreateEv, &[20, 39]),
    (Sym::SetEv, &[61]),
    (Sym::WaitSo, &[90]),
    (Sym::Req, &[2, 44]),
    (Sym::Done, &[25, 84]),
    (Sym::ReqSeq, &[54, 74]),
    (Sym::DoneSeq, &[68]),
    (Sym::RBack, &[109]),
];

// ------------------------------------------------------------------------------------------------

pub struct Section { header: usize, vsize: u32, va: u32, raw_size: u32, raw: u32 }

pub struct Addrs {
    pub hook: u32, pub back: u32, pub sleep: u32, pub qpc: u32, pub clk: u32, pub clk_hi: u32,
    pub state: u32, pub rhook: u32, pub cave: u32, pub vars: u32,
    pub create_ev: u32, pub set_ev: u32, pub wait_so: u32,
}

fn rd16(d: &[u8], o: usize) -> Option<u16> { Some(u16::from_le_bytes(d.get(o..o + 2)?.try_into().ok()?)) }
fn rd32(d: &[u8], o: usize) -> Option<u32> { Some(u32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?)) }

pub fn parse_sig(s: &str) -> Vec<Option<u8>> {
    s.split_whitespace().map(|t| if t == "??" { None } else { u8::from_str_radix(t, 16).ok() }).collect()
}

fn find_all(d: &[u8], sig: &[Option<u8>]) -> Vec<usize> {
    let mut hits = vec![];
    let Some(first) = sig[0] else { return hits };
    if d.len() < sig.len() { return hits; }
    for i in 0..=d.len() - sig.len() {
        if d[i] == first && sig.iter().enumerate().all(|(k, b)| b.map_or(true, |b| d[i + k] == b)) {
            hits.push(i);
        }
    }
    hits
}

struct Pe { base: u32, imp_rva: u32, sections: Vec<(String, Section)> }

fn parse_pe(d: &[u8]) -> Result<Pe, String> {
    let bad = || "not a 32-bit Windows executable".to_string();
    if d.get(0..2) != Some(b"MZ") { return Err(bad()); }
    let pe = rd32(d, 0x3C).ok_or_else(bad)? as usize;
    if d.get(pe..pe + 4) != Some(b"PE\0\0") || rd16(d, pe + 4) != Some(0x14C) { return Err(bad()); }
    let nsec = rd16(d, pe + 6).ok_or_else(bad)? as usize;
    let opt_size = rd16(d, pe + 20).ok_or_else(bad)? as usize;
    let opt = pe + 24;
    let base = rd32(d, opt + 28).ok_or_else(bad)?;
    let imp_rva = rd32(d, opt + 96 + 8).ok_or_else(bad)?;
    let mut sections = vec![];
    for i in 0..nsec {
        let h = opt + opt_size + 40 * i;
        let name = d.get(h..h + 8).ok_or_else(bad)?;
        let name = String::from_utf8_lossy(name).trim_end_matches('\0').to_string();
        sections.push((name, Section {
            header: h,
            vsize: rd32(d, h + 8).ok_or_else(bad)?,
            va: base.wrapping_add(rd32(d, h + 12).ok_or_else(bad)?),
            raw_size: rd32(d, h + 16).ok_or_else(bad)?,
            raw: rd32(d, h + 20).ok_or_else(bad)?,
        }));
    }
    Ok(Pe { base, imp_rva, sections })
}

impl Pe {
    fn section(&self, name: &str) -> Result<&Section, String> {
        self.sections.iter().find(|s| s.0 == name).map(|s| &s.1).ok_or(format!("no {name} section"))
    }
    fn rva_off(&self, rva: u32) -> Option<usize> {
        self.sections.iter().map(|s| &s.1).find_map(|s| {
            let va = s.va - self.base;
            (rva >= va && rva < va + s.vsize.max(s.raw_size)).then(|| (s.raw + rva - va) as usize)
        })
    }
    fn cstr<'a>(&self, d: &'a [u8], rva: u32) -> Option<&'a [u8]> {
        let o = self.rva_off(rva)?;
        let end = d.get(o..)?.iter().position(|&b| b == 0)?;
        d.get(o..o + end)
    }
    /// IAT address of dll!func.
    fn import(&self, d: &[u8], dll: &str, func: &str) -> Result<u32, String> {
        let err = || format!("{dll}!{func} is not imported");
        let mut desc = self.rva_off(self.imp_rva).ok_or_else(err)?;
        loop {
            let (oft, name, ft) = (rd32(d, desc).ok_or_else(err)?, rd32(d, desc + 12).ok_or_else(err)?, rd32(d, desc + 16).ok_or_else(err)?);
            if name == 0 { return Err(err()); }
            if self.cstr(d, name).is_some_and(|n| n.eq_ignore_ascii_case(dll.as_bytes())) {
                let t = self.rva_off(if oft != 0 { oft } else { ft }).ok_or_else(err)?;
                for i in 0.. {
                    let th = rd32(d, t + 4 * i).ok_or_else(err)?;
                    if th == 0 { break; }
                    if th & 0x8000_0000 == 0 && self.cstr(d, th + 2) == Some(func.as_bytes()) {
                        return Ok(self.base + ft + 4 * i as u32);
                    }
                }
            }
            desc += 20;
        }
    }
}

impl Section {
    fn off(&self, va: u32) -> usize { va.wrapping_sub(self.va).wrapping_add(self.raw) as usize }
    fn va_of(&self, off: usize) -> u32 { self.va.wrapping_add(off as u32).wrapping_sub(self.raw) }
}

/// Derive every address the patch needs. `cave` forces the cave address (used to recognise an
/// already patched file, whose .text VirtualSize was grown).
pub fn analyze(d: &[u8], cave: Option<u32>) -> Result<(Addrs, Section), String> {
    let pe = parse_pe(d)?;
    let text = pe.section(".text")?;
    let data = pe.section(".data")?;
    let hits = find_all(d, &parse_sig(SIG_CLOCK));
    if hits.len() != 1 { return Err(format!("clock thread signature found {} times", hits.len())); }
    let o = hits[0];
    let hook = text.va_of(o);
    let clk = rd32(d, o + CLK_CLK).unwrap();
    let clk_hi = rd32(d, o + CLK_CLKHI).unwrap();
    if clk_hi != clk.wrapping_add(4) { return Err("clock layout differs".into()); }
    let qpc = hook.wrapping_add(CLK_QPC_REL as u32 + 4).wrapping_add(rd32(d, o + CLK_QPC_REL).unwrap());
    let sleep = rd32(d, o + CLK_SLEEP).unwrap();

    let hits = find_all(d, &parse_sig(SIG_STATE));
    if hits.len() != 1 { return Err(format!("state machine signature found {} times", hits.len())); }
    let f: Vec<u32> = ST_FIELDS.iter().map(|k| rd32(d, hits[0] + k).unwrap()).collect();
    let (st, frames) = (f[0], f[3]);
    let rhook = text.va_of(hits[0] + RHOOK_OFFSET);
    if !(f[1] == st + 4 && f[2] == st && f[5] == st && frames == st + 8 && f[6] == f[1]
        && f[7] == frames && f[8] == frames && f[9] == f[4])
    {
        return Err("state machine layout differs".into());
    }

    let cave = cave.unwrap_or((text.va + text.vsize + 0xFF) & !0xFF);
    let cs = text.off(cave);
    let n = CAVE_SIZE;
    if cave + n as u32 > text.va + text.raw_size || d.get(cs..cs + n).map_or(true, |c| c.iter().any(|&b| b != 0)) {
        return Err("no free padding at the end of .text".into());
    }
    let page_end = (data.va + data.vsize + 0xFFF) & !0xFFF;
    let vars = page_end - 0xF0;
    if vars < data.va + data.vsize { return Err("no free space at the end of .data".into()); }
    let back = hook + BACK_OFFSET;
    if d.get(text.off(back)..text.off(back) + 10) != Some(&[0x8b, 0x4c, 0x24, 0x18, 0x81, 0xc1, 0x80, 0x3e, 0x00, 0x00][..]) {
        return Err("unexpected code after the wait loop".into());
    }
    let create_ev = pe.import(d, "kernel32.dll", "CreateEventA")?;
    let set_ev = pe.import(d, "kernel32.dll", "SetEvent")?;
    let wait_so = pe.import(d, "kernel32.dll", "WaitForSingleObject")?;
    let t = Section { header: text.header, vsize: text.vsize, va: text.va, raw_size: text.raw_size, raw: text.raw };
    Ok((Addrs { hook, back, sleep, qpc, clk, clk_hi, state: st, rhook, cave, vars, create_ev, set_ev, wait_so }, t))
}

fn fill(template: &[u8], fixups: &[(Sym, &[usize])], a: &Addrs, base: u32) -> Vec<u8> {
    let mut c = template.to_vec();
    for (sym, offs) in fixups {
        for &o in offs.iter() {
            let rel = |t: u32| t.wrapping_sub(base + o as u32 + 4);
            let v = match sym {
                Sym::Qpc => rel(a.qpc),
                Sym::Back => rel(a.back),
                Sym::RBack => rel(a.rhook + 7),
                Sym::Clk => a.clk,
                Sym::ClkHi => a.clk_hi,
                Sym::State => a.state,
                Sym::Sleep => a.sleep,
                Sym::CreateEv => a.create_ev,
                Sym::SetEv => a.set_ev,
                Sym::WaitSo => a.wait_so,
                Sym::Req => a.vars,
                Sym::Done => a.vars + 4,
                Sym::ReqSeq => a.vars + 8,
                Sym::DoneSeq => a.vars + 12,
                Sym::Taken => a.vars + 16,
                Sym::LastT => a.vars + 20,
            };
            c[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
    }
    c
}

/// CAVE_SIZE bytes: the clock cave, zero padding, the render cave at CAVE + RENDER_OFF.
pub fn build_cave(a: &Addrs) -> Vec<u8> {
    let mut c = fill(&CLOCK_TEMPLATE, CLOCK_FIXUPS, a, a.cave);
    c.resize(RENDER_OFF, 0);
    c.extend(fill(&RENDER_TEMPLATE, RENDER_FIXUPS, a, a.cave + RENDER_OFF as u32));
    c
}

pub fn hook_bytes(a: &Addrs) -> [u8; 6] {
    let r = a.cave.wrapping_sub(a.hook + 5).to_le_bytes();
    [0xE9, r[0], r[1], r[2], r[3], 0x90]
}

pub fn rhook_bytes(a: &Addrs) -> [u8; 7] {
    let r = (a.cave + RENDER_OFF as u32).wrapping_sub(a.rhook + 5).to_le_bytes();
    [0xE9, r[0], r[1], r[2], r[3], 0x90, 0x90]
}

pub fn apply_fix(d: &[u8], a: &Addrs, t: &Section) -> Vec<u8> {
    let mut out = d.to_vec();
    let cave = build_cave(a);
    let o = t.off(a.cave);
    out[o..o + cave.len()].copy_from_slice(&cave);
    let h = t.off(a.hook);
    out[h..h + 6].copy_from_slice(&hook_bytes(a));
    let r = t.off(a.rhook);
    out[r..r + 7].copy_from_slice(&rhook_bytes(a));
    // Grow .text VirtualSize so the Windows loader is guaranteed to map the cave.
    let need = a.cave + cave.len() as u32 - t.va;
    if t.vsize < need {
        let v = ((need + 0xFF) & !0xFF).min(t.raw_size);
        out[t.header + 8..t.header + 12].copy_from_slice(&v.to_le_bytes());
    }
    out
}

fn intro_sig(patched: bool) -> Vec<Option<u8>> {
    let mut s = parse_sig(SIG_INTRO);
    if patched { s[0] = Some(INTRO_PATCH[0]); s[1] = Some(INTRO_PATCH[1]); }
    s
}

pub fn apply_no_intro(d: &[u8]) -> Result<Vec<u8>, String> {
    let hits = find_all(d, &intro_sig(false));
    if hits.len() != 1 { return Err(format!("intro signature found {} times", hits.len())); }
    let mut out = d.to_vec();
    out[hits[0]..hits[0] + 2].copy_from_slice(&INTRO_PATCH);
    Ok(out)
}

pub fn has_no_intro(d: &[u8]) -> bool {
    find_all(d, &intro_sig(true)).len() == 1
}

// ------------------------------------------------------------------------------------------------
// Keyboard layout (optional). The game has no key redefinition: it copies a static table in .data,
// "logical input -> DirectInput scan code" (0x3E7 = none), at start-up. See TECHNICAL.md.

/// Start of the player 1 keyboard table as shipped. The KEY_SLOTS entries may hold any key.
const KEY_TABLE: [u32; 42] = [
    0x14, 0x20, 0x1E, 0x1F, 0x11, 0x48, 0x50, 0x4B, 0x4D, 0xC9, 0xD1, 0x19, 0x26, 0x18, 0x17, 0x1D,
    0x2F, 0x49, 0x47, 0x52, 0x4E, 0x4F, 0x51, 0x9C, 0x3E7, 0x1E, 0x3E7, 0x2C, 0x3E7, 0x3E7, 0x3E7, 0x3E7,
    0x39, 0x3E7, 0x3E7, 0x3E7, 0x3E7, 0x3E7, 0x33, 0x34, 0x1F, 0x2D,
];
/// Table entries of: camera, accelerate, brake, steer left, steer right, gear up, gear down.
const KEY_SLOTS: [usize; 7] = [15, 25, 27, 38, 39, 40, 41];
pub type Keys = [u32; 7];
/// The game's own keys: left Ctrl, A, Z, comma, period, S, X.
pub const KEYS_DEFAULT: Keys = [0x1D, 0x1E, 0x2C, 0x33, 0x34, 0x1F, 0x2D];
/// C, Up, Down, Left, Right, A, Z (the handbrake stays on the space bar).
pub const KEYS_ARROWS: Keys = [0x2E, 0xC8, 0xD0, 0xCB, 0xCD, 0x1E, 0x2C];

pub fn keys_by_name(name: &str) -> Option<Keys> {
    match name.to_ascii_lowercase().as_str() {
        "default" => Some(KEYS_DEFAULT),
        "arrows" => Some(KEYS_ARROWS),
        _ => None,
    }
}

fn find_keys(d: &[u8]) -> Option<usize> {
    let mut sig: Vec<Option<u8>> = KEY_TABLE.iter().flat_map(|k| k.to_le_bytes()).map(Some).collect();
    for s in KEY_SLOTS { sig[4 * s..4 * s + 4].fill(None); }
    let hits = find_all(d, &sig);
    if hits.len() == 1 { Some(hits[0]) } else { None }
}

/// The keyboard layout in the file, or None if the key table is not there exactly once.
pub fn read_keys(d: &[u8]) -> Option<Keys> {
    let o = find_keys(d)?;
    let mut k = [0; 7];
    for (k, s) in k.iter_mut().zip(KEY_SLOTS) { *k = rd32(d, o + 4 * s)?; }
    Some(k)
}

/// A copy of the file with another keyboard layout (unchanged if it has no key table).
pub fn with_keys(d: &[u8], keys: &Keys) -> Vec<u8> {
    let mut out = d.to_vec();
    if let Some(o) = find_keys(d) {
        for (k, s) in keys.iter().zip(KEY_SLOTS) {
            out[o + 4 * s..o + 4 * s + 4].copy_from_slice(&k.to_le_bytes());
        }
    }
    out
}

/// The hook jumps to a cave byte-identical to the one we would build for this file.
pub fn has_fix(d: &[u8]) -> bool {
    let mut sig = parse_sig(SIG_CLOCK);
    sig[0] = Some(0xE9);
    for s in sig.iter_mut().take(5).skip(1) { *s = None; }
    sig[5] = Some(0x90);
    let hits = find_all(d, &sig);
    if hits.len() != 1 { return false; }
    let Ok(pe) = parse_pe(d) else { return false };
    let Ok(text) = pe.section(".text") else { return false };
    let o = hits[0];
    let cave = text.va_of(o).wrapping_add(5).wrapping_add(rd32(d, o + 1).unwrap());
    let co = text.off(cave);
    let n = CAVE_SIZE;
    if co.checked_add(n).map_or(true, |e| e > d.len()) { return false; }
    let mut r = d.to_vec();
    r[o..o + 6].copy_from_slice(&HOOK_ORIG);
    r[co..co + n].fill(0);
    // render hook: "push STATE; call edx" became "jmp RENDER; nop; nop"
    let mut rs = parse_sig(SIG_STATE);
    rs[RHOOK_OFFSET..RHOOK_OFFSET + 7].copy_from_slice(&[Some(0xE9), None, None, None, None, Some(0x90), Some(0x90)]);
    let rh = find_all(d, &rs);
    if rh.len() != 1 { return false; }
    let st = rd32(d, rh[0] + ST_FIELDS[0]).unwrap().to_le_bytes();
    let ro = rh[0] + RHOOK_OFFSET;
    r[ro..ro + 7].copy_from_slice(&[0x68, st[0], st[1], st[2], st[3], 0xFF, 0xD2]);
    match analyze(&r, Some(cave)) {
        Ok((a, _)) => d[co..co + n] == build_cave(&a)[..] && d[ro..ro + 7] == rhook_bytes(&a)[..],
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cave built for the SSE1 build must equal the one tested in game (tools/srpatch.py output).
    #[test]
    fn cave_matches_tested_sse1() {
        let a = Addrs {
            hook: 0x5952C7, back: 0x595316, sleep: 0x6861B8, qpc: 0x589890, clk: 0x950928,
            clk_hi: 0x95092C, state: 0x7E7180, rhook: 0x592C69, cave: 0x685100, vars: 0xB4BF10,
            create_ev: 0x686120, set_ev: 0x686114, wait_so: 0x686200,
        };
        let tested = "a120bfb4003b051cbfb4007416a31cbfb4008b0d14bfb40085c9740751ff15146168008b0d10bfb40085c974196a1e51ff150062680085c0752da118bfb400a320bfb400eb21e84547f0ffa1280995002b0524bfb4003d803e0000730a6a01ff15b8616800ebdfe82447f0ffa128099500a324bfb40089c5a12c099500894424248b4c2418894c241089dfe98601f1ff0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000060a110bfb40085c0752a6a006a006a006a00ff1520616800a314bfb4006a006a006a006a00ff1520616800a310bfb40085c07430ff0518bfb40050ff15146168006a03a11cbfb4003b0518bfb40074136a14ff3514bfb400ff1500626800ff0c2475e058616880717e00ffd2e9ffd9f0ff";
        let built: String = build_cave(&a).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(built, tested);
        assert_eq!(hook_bytes(&a), [0xE9, 0x34, 0xFE, 0x0E, 0x00, 0x90]);
        assert_eq!(rhook_bytes(&a), [0xE9, 0x92, 0x25, 0x0F, 0x00, 0x90, 0x90]);
    }

    #[test]
    fn keyboard_layouts() {
        let mut d = vec![0x90u8; 64];
        d.extend(KEY_TABLE.iter().flat_map(|k| k.to_le_bytes()));
        d.extend([0x90u8; 64]);
        assert_eq!(read_keys(&d), Some(KEYS_DEFAULT));
        let arrows = with_keys(&d, &KEYS_ARROWS);
        assert_eq!(read_keys(&arrows), Some(KEYS_ARROWS));
        assert_eq!(arrows.iter().zip(&d).filter(|(a, b)| a != b).count(), 7);
        assert_eq!(with_keys(&arrows, &KEYS_DEFAULT), d);
        // no table, or an ambiguous one: hands off
        assert_eq!(read_keys(&[0; 400]), None);
        let twice = [d.clone(), d].concat();
        assert_eq!(read_keys(&twice), None);
        assert_eq!(with_keys(&twice, &KEYS_ARROWS), twice);
    }

    #[test]
    fn signatures_parse() {
        assert_eq!(parse_sig(SIG_CLOCK).len(), 99);
        assert_eq!(parse_sig(SIG_STATE).len(), 86);
        assert_eq!(parse_sig(SIG_INTRO).len(), 53);
        assert!(parse_sig(SIG_CLOCK).iter().filter(|b| b.is_none()).count() == 20);
    }
}
