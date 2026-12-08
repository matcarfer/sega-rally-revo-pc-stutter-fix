//! Patch engine. Same algorithm as tools/srpatch.py (the readable reference).
//!
//! Nothing is hard-coded per build: byte signatures locate the code, the addresses the code cave
//! needs are read out of them (and out of the PE import table), and the cave is built from a
//! template (tools/framelock.s assembled with every symbol = 0).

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
        fixed: "46c9417dccc312c4663f8fc21e26d5476ff3d8aed5adf27f77696320f07e1f2a",
        fixed_no_intro: "b97fe3a6e3545a0b0338263e1f5fd8c046426c0e0fad12317808e7000b482bd4",
    },
    Known {
        sha256: "22655a54bad6932239ade58325703bd4b5a2020376737748026443fa5aadf76e",
        name: "SEGA Rally_SSE1.exe v4.060 (SSE1 build, third-party no-CD exe)",
        fixed: "576ff4a19ece761f73e5b4f016716fbf7ff8f2f2ccedbddae0b2f448604954c1",
        fixed_no_intro: "458d5a67ba1d0f38796772939eedcf3ee62e563a556b6992144fe4e6f5328653",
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

/// Boot function: plays boot sequences 0, 2 and 4 (logos + intro movie). The intro skip turns
/// the first "push 0" into "jmp +0x2E" (to "mov eax, 4"); the one-time init before it still runs.
pub const SIG_INTRO: &str = "6A 00 68 F4 01 00 00 6A 00 56 E8 ?? ?? ?? ?? 6A 00 68 F4 01 00 00 6A 02 56 E8 ?? ?? ?? ?? \
    68 88 13 00 00 68 88 13 00 00 6A 04 56 E8 ?? ?? ?? ?? B8 04 00 00 00";
const INTRO_PATCH: [u8; 2] = [0xEB, 0x2E];

/// tools/framelock.s assembled with every symbol = 0.
const CAVE_TEMPLATE: [u8; 187] = [
    0x83, 0x3d, 0x00, 0x00, 0x00, 0x00, 0x00, 0x75, 0x12, 0xc7, 0x05, 0x00, 0x00, 0x00, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x6a, 0x01, 0xff, 0x15, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00,
    0xa1, 0x00, 0x00, 0x00, 0x00, 0x2b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x3d, 0x30, 0x75, 0x00, 0x00,
    0x73, 0x51, 0x3d, 0x70, 0x17, 0x00, 0x00, 0x72, 0x36, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x85,
    0xc9, 0x74, 0x10, 0xa1, 0x00, 0x00, 0x00, 0x00, 0x29, 0xc8, 0x3d, 0x40, 0x1f, 0x00, 0x00, 0x73,
    0x32, 0xeb, 0x26, 0xa1, 0x00, 0x00, 0x00, 0x00, 0x3b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x74, 0x19,
    0xa1, 0x00, 0x00, 0x00, 0x00, 0x83, 0xc8, 0x01, 0xa3, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x0a, 0xa1,
    0x00, 0x00, 0x00, 0x00, 0xa3, 0x00, 0x00, 0x00, 0x00, 0x6a, 0x01, 0xff, 0x15, 0x00, 0x00, 0x00,
    0x00, 0xeb, 0x98, 0xc7, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xa1, 0x00, 0x00,
    0x00, 0x00, 0xa3, 0x00, 0x00, 0x00, 0x00, 0xa1, 0x00, 0x00, 0x00, 0x00, 0xa3, 0x00, 0x00, 0x00,
    0x00, 0x89, 0xc5, 0xa1, 0x00, 0x00, 0x00, 0x00, 0x89, 0x44, 0x24, 0x24, 0x8b, 0x4c, 0x24, 0x18,
    0x89, 0x4c, 0x24, 0x10, 0x89, 0xdf, 0xe9, 0x00, 0x00, 0x00, 0x00,
];

#[derive(Clone, Copy)]
enum Sym { Qpc, Clk, ClkHi, Frames, Sleep, LastF, LastT, Edge, Init, Tbp, Back }

const FIXUPS: &[(Sym, &[usize])] = &[
    (Sym::Qpc, &[28]),
    (Sym::Clk, &[33, 68, 97, 152]),
    (Sym::ClkHi, &[164]),
    (Sym::Frames, &[84, 112, 142]),
    (Sym::Sleep, &[125]),
    (Sym::LastF, &[90, 117, 147]),
    (Sym::LastT, &[39, 157]),
    (Sym::Edge, &[59, 105, 133]),
    (Sym::Init, &[2, 11]),
    (Sym::Tbp, &[23]),
    (Sym::Back, &[183]),
];

// ------------------------------------------------------------------------------------------------

pub struct Section { header: usize, vsize: u32, va: u32, raw_size: u32, raw: u32 }

pub struct Addrs {
    pub hook: u32, pub back: u32, pub sleep: u32, pub qpc: u32, pub clk: u32, pub clk_hi: u32,
    pub frames: u32, pub cave: u32, pub vars: u32, pub tbp: u32,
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
    if !(f[1] == st + 4 && f[2] == st && f[5] == st && frames == st + 8 && f[6] == f[1]
        && f[7] == frames && f[8] == frames && f[9] == f[4])
    {
        return Err("state machine layout differs".into());
    }

    let cave = cave.unwrap_or((text.va + text.vsize + 0xFF) & !0xFF);
    let cs = text.off(cave);
    let n = CAVE_TEMPLATE.len();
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
    let tbp = pe.import(d, "winmm.dll", "timeBeginPeriod")?;
    let t = Section { header: text.header, vsize: text.vsize, va: text.va, raw_size: text.raw_size, raw: text.raw };
    Ok((Addrs { hook, back, sleep, qpc, clk, clk_hi, frames, cave, vars, tbp }, t))
}

pub fn build_cave(a: &Addrs) -> Vec<u8> {
    let mut c = CAVE_TEMPLATE.to_vec();
    for (sym, offs) in FIXUPS {
        for &o in offs.iter() {
            let rel = |t: u32| t.wrapping_sub(a.cave + o as u32 + 4);
            let v = match sym {
                Sym::Qpc => rel(a.qpc),
                Sym::Back => rel(a.back),
                Sym::Clk => a.clk,
                Sym::ClkHi => a.clk_hi,
                Sym::Frames => a.frames,
                Sym::Sleep => a.sleep,
                Sym::LastF => a.vars,
                Sym::LastT => a.vars + 4,
                Sym::Edge => a.vars + 8,
                Sym::Init => a.vars + 12,
                Sym::Tbp => a.tbp,
            };
            c[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
    }
    c
}

pub fn hook_bytes(a: &Addrs) -> [u8; 6] {
    let r = a.cave.wrapping_sub(a.hook + 5).to_le_bytes();
    [0xE9, r[0], r[1], r[2], r[3], 0x90]
}

pub fn apply_fix(d: &[u8], a: &Addrs, t: &Section) -> Vec<u8> {
    let mut out = d.to_vec();
    let cave = build_cave(a);
    let o = t.off(a.cave);
    out[o..o + cave.len()].copy_from_slice(&cave);
    let h = t.off(a.hook);
    out[h..h + 6].copy_from_slice(&hook_bytes(a));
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
    let n = CAVE_TEMPLATE.len();
    if co.checked_add(n).map_or(true, |e| e > d.len()) { return false; }
    let mut r = d.to_vec();
    r[o..o + 6].copy_from_slice(&HOOK_ORIG);
    r[co..co + n].fill(0);
    match analyze(&r, Some(cave)) {
        Ok((a, _)) => d[co..co + n] == build_cave(&a)[..],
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
            clk_hi: 0x95092C, frames: 0x7E7188, cave: 0x685100, vars: 0xB4BF10, tbp: 0x6862E4,
        };
        let tested = "833d1cbfb400007512c7051cbfb400010000006a01ff15e4626800e87047f0ffa1280995002b0514bfb4003d3075000073513d7017000072368b0d18bfb40085c97410a12809950029c83d401f00007332eb26a188717e003b0510bfb4007419a12809950083c801a318bfb400eb0aa188717e00a310bfb4006a01ff15b8616800eb98c70518bfb40000000000a188717e00a310bfb400a128099500a314bfb40089c5a12c099500894424248b4c2418894c241089dfe95b01f1ff";
        let built: String = build_cave(&a).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(built, tested);
        assert_eq!(hook_bytes(&a), [0xE9, 0x34, 0xFE, 0x0E, 0x00, 0x90]);
    }

    #[test]
    fn signatures_parse() {
        assert_eq!(parse_sig(SIG_CLOCK).len(), 99);
        assert_eq!(parse_sig(SIG_STATE).len(), 86);
        assert_eq!(parse_sig(SIG_INTRO).len(), 53);
        assert!(parse_sig(SIG_CLOCK).iter().filter(|b| b.is_none()).count() == 20);
    }
}
