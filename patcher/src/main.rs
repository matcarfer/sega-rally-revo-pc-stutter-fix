//! SEGA Rally Revo (PC, v4.060) stutter fix — by matcarfer.
//! https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix — GPL-3.0-or-later
//!
//! Double-click it inside the game folder, or drag the game .exe files onto it.
//! Patches "SEGA Rally.exe" and "SEGA Rally_SSE1.exe", keeping a backup "<name>.orig".
//! Run it again to restore the originals.
//!
//! The game runs all its logic on a clock thread that ticks every 16 ms (62.5 Hz) regardless of the
//! display, and the renderer does not interpolate, so on a 60 Hz screen ~1 frame in 9 shows 0 or 2
//! simulation steps (judder). The patch makes the clock thread tick once per rendered frame.
//!
//! Same algorithm as tools/srpatch.py (the readable reference). Nothing is hard-coded per build:
//! byte signatures locate the code, the addresses the cave needs are read from them, and the
//! cave is built from a template. Only builds whose SHA-256 is listed in KNOWN are patched unless
//! --experimental is given; for those the result must also match the tested SHA-256.

mod sha256;

use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const EXE_NAMES: [&str; 2] = ["SEGA Rally.exe", "SEGA Rally_SSE1.exe"];

/// (SHA-256 of the unpatched file, description, SHA-256 after patching).
/// Both entries are third-party no-CD (cracked) v4.060 exes, NOT the original retail files (untested).
const KNOWN: &[(&str, &str, &str)] = &[
    (
        "ad84ecea6ac5e86e1f1a420f07595866429bba63e7c489b40661a8032ba391d7",
        "SEGA Rally.exe v4.060 (SSE2 build, third-party no-CD exe)",
        "f01976dd8a56bf902e1d18c11b4839de06b9df384d4eecc69cdc5a341ddcc553",
    ),
    (
        "22655a54bad6932239ade58325703bd4b5a2020376737748026443fa5aadf76e",
        "SEGA Rally_SSE1.exe v4.060 (SSE1 build, third-party no-CD exe)",
        "240b1219487f215ebda84df3d4813638488f1ee00909cbbca4765148cc89674f",
    ),
];

// ------------------------------------------------------------------------------------------------
// Signatures: Some(byte) must match, None = wildcard / captured dword (see the CAP_* offsets).

/// Clock thread "wait for the next 16 ms tick" loop. The hook replaces its first 6 bytes.
const SIG_CLOCK: &str = "3B FB 77 4B 72 0A 8B 4C 24 18 39 4C 24 10 73 3F 6A 04 FF 15 ?? ?? ?? ?? \
    E8 ?? ?? ?? ?? 8B 15 ?? ?? ?? ?? 8B 35 ?? ?? ?? ?? 8B C2 2B C5 8B CE 1B 4C 24 24 01 44 24 10 \
    8B EA 89 74 24 24 13 F9 3B FB 72 CD 77 0A 8B 54 24 18 39 54 24 10 72 C1 \
    8B 4C 24 18 81 C1 80 3E 00 00 83 D3 00 83 05 ?? ?? ?? ?? 10";
// offsets of the captured dwords inside SIG_CLOCK
const CLK_SLEEP: usize = 20; // FF 15 [Sleep IAT]
const CLK_QPC_REL: usize = 25; // E8 rel32 -> clock update (next instruction at +29)
const CLK_CLK: usize = 31; // 8B 15 [clock lo]
const CLK_CLKHI: usize = 37; // 8B 35 [clock hi]
const BACK_OFFSET: u32 = 0x4F; // "mov ecx,[esp+18h]; add ecx,16000"
const HOOK_ORIG: [u8; 6] = [0x3B, 0xFB, 0x77, 0x4B, 0x72, 0x0A];

/// Main state machine (state, next state, frame counter += 1 per rendered frame), followed by its
/// initialiser. A second identical state machine exists; the trailing bytes pick the main one.
const SIG_STATE: &str = "A1 ?? ?? ?? ?? 8B 0D ?? ?? ?? ?? 3B C1 74 11 8B C1 A3 ?? ?? ?? ?? \
    C7 05 ?? ?? ?? ?? 00 00 00 00 8B 0D ?? ?? ?? ?? 8B 14 81 68 ?? ?? ?? ?? FF D2 A3 ?? ?? ?? ?? \
    B8 01 00 00 00 83 C4 04 01 05 ?? ?? ?? ?? 75 06 01 05 ?? ?? ?? ?? C3 CC CC CC CC C7 05 ?? ?? ?? ??";
// capture offsets: st, st_next, st2, frames, table, st3, st_next2, frames2, frames3, table2
const ST_FIELDS: [usize; 10] = [1, 7, 18, 24, 34, 42, 49, 63, 71, 82];

/// tools/framelock.s assembled with every symbol = 0 (fields filled in by build_cave).
const CAVE_TEMPLATE: [u8; 160] = [
    0xe8, 0x00, 0x00, 0x00, 0x00, 0xa1, 0x00, 0x00, 0x00, 0x00, 0x2b, 0x05, 0x00, 0x00, 0x00, 0x00,
    0x3d, 0x30, 0x75, 0x00, 0x00, 0x73, 0x51, 0x3d, 0x70, 0x17, 0x00, 0x00, 0x72, 0x36, 0x8b, 0x0d,
    0x00, 0x00, 0x00, 0x00, 0x85, 0xc9, 0x74, 0x10, 0xa1, 0x00, 0x00, 0x00, 0x00, 0x29, 0xc8, 0x3d,
    0x40, 0x1f, 0x00, 0x00, 0x73, 0x32, 0xeb, 0x26, 0xa1, 0x00, 0x00, 0x00, 0x00, 0x3b, 0x05, 0x00,
    0x00, 0x00, 0x00, 0x74, 0x19, 0xa1, 0x00, 0x00, 0x00, 0x00, 0x83, 0xc8, 0x01, 0xa3, 0x00, 0x00,
    0x00, 0x00, 0xeb, 0x0a, 0xa1, 0x00, 0x00, 0x00, 0x00, 0xa3, 0x00, 0x00, 0x00, 0x00, 0x6a, 0x01,
    0xff, 0x15, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x98, 0xc7, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0xa1, 0x00, 0x00, 0x00, 0x00, 0xa3, 0x00, 0x00, 0x00, 0x00, 0xa1, 0x00, 0x00, 0x00,
    0x00, 0xa3, 0x00, 0x00, 0x00, 0x00, 0x89, 0xc5, 0xa1, 0x00, 0x00, 0x00, 0x00, 0x89, 0x44, 0x24,
    0x24, 0x8b, 0x4c, 0x24, 0x18, 0x89, 0x4c, 0x24, 0x10, 0x89, 0xdf, 0xe9, 0x00, 0x00, 0x00, 0x00,
];

#[derive(Clone, Copy)]
enum Sym { Qpc, Clk, ClkHi, Frames, Sleep, LastF, LastT, Edge, Back }

const FIXUPS: &[(Sym, &[usize])] = &[
    (Sym::Qpc, &[1]),
    (Sym::Clk, &[6, 41, 70, 125]),
    (Sym::ClkHi, &[137]),
    (Sym::Frames, &[57, 85, 115]),
    (Sym::Sleep, &[98]),
    (Sym::LastF, &[63, 90, 120]),
    (Sym::LastT, &[12, 130]),
    (Sym::Edge, &[32, 78, 106]),
    (Sym::Back, &[156]),
];

// ------------------------------------------------------------------------------------------------

struct Section { header: usize, vsize: u32, va: u32, raw_size: u32, raw: u32 }

struct Addrs {
    hook: u32, back: u32, sleep: u32, qpc: u32, clk: u32, clk_hi: u32, frames: u32,
    cave: u32, vars: u32,
}

fn rd16(d: &[u8], o: usize) -> Option<u16> { Some(u16::from_le_bytes(d.get(o..o + 2)?.try_into().ok()?)) }
fn rd32(d: &[u8], o: usize) -> Option<u32> { Some(u32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?)) }

fn parse_sig(s: &str) -> Vec<Option<u8>> {
    s.split_whitespace().map(|t| if t == "??" { None } else { u8::from_str_radix(t, 16).ok() }).collect()
}

fn find_all(d: &[u8], sig: &[Option<u8>]) -> Vec<usize> {
    let first = sig[0].expect("signature starts with a fixed byte");
    let mut hits = vec![];
    if d.len() < sig.len() { return hits; }
    for i in 0..=d.len() - sig.len() {
        if d[i] == first && sig.iter().enumerate().all(|(k, b)| b.map_or(true, |b| d[i + k] == b)) {
            hits.push(i);
        }
    }
    hits
}

fn sections(d: &[u8]) -> Result<(Section, Section), String> {
    let bad = || "not a 32-bit Windows executable".to_string();
    if d.get(0..2) != Some(b"MZ") { return Err(bad()); }
    let pe = rd32(d, 0x3C).ok_or_else(bad)? as usize;
    if d.get(pe..pe + 4) != Some(b"PE\0\0") || rd16(d, pe + 4) != Some(0x14C) { return Err(bad()); }
    let nsec = rd16(d, pe + 6).ok_or_else(bad)? as usize;
    let opt = rd16(d, pe + 20).ok_or_else(bad)? as usize;
    let base = rd32(d, pe + 24 + 28).ok_or_else(bad)?;
    let (mut text, mut data) = (None, None);
    for i in 0..nsec {
        let h = pe + 24 + opt + 40 * i;
        let name = d.get(h..h + 8).ok_or_else(bad)?;
        let s = Section {
            header: h,
            vsize: rd32(d, h + 8).ok_or_else(bad)?,
            va: base.wrapping_add(rd32(d, h + 12).ok_or_else(bad)?),
            raw_size: rd32(d, h + 16).ok_or_else(bad)?,
            raw: rd32(d, h + 20).ok_or_else(bad)?,
        };
        if name.starts_with(b".text\0") { text = Some(s) } else if name.starts_with(b".data\0") { data = Some(s) }
    }
    Ok((text.ok_or("no .text section")?, data.ok_or("no .data section")?))
}

impl Section {
    fn off(&self, va: u32) -> usize { va.wrapping_sub(self.va).wrapping_add(self.raw) as usize }
    fn va_of(&self, off: usize) -> u32 { self.va.wrapping_add(off as u32).wrapping_sub(self.raw) }
}

/// Derive every address the patch needs. `cave` forces the cave address (used to recognise
/// already-patched files, whose .text VirtualSize was grown).
fn analyze(d: &[u8], cave: Option<u32>) -> Result<(Addrs, Section), String> {
    let (text, data) = sections(d)?;
    let hits = find_all(d, &parse_sig(SIG_CLOCK));
    if hits.len() != 1 { return Err(format!("clock thread signature found {} times", hits.len())); }
    let o = hits[0];
    let hook = text.va_of(o);
    let clk = rd32(d, o + CLK_CLK).unwrap();
    let clk_hi = rd32(d, o + CLK_CLKHI).unwrap();
    if clk_hi != clk.wrapping_add(4) { return Err("clock layout differs".into()); }
    let qpc_rel = rd32(d, o + CLK_QPC_REL).unwrap();
    let qpc = hook.wrapping_add(CLK_QPC_REL as u32 + 4).wrapping_add(qpc_rel);
    let sleep = rd32(d, o + CLK_SLEEP).unwrap();

    let hits = find_all(d, &parse_sig(SIG_STATE));
    if hits.len() != 1 { return Err(format!("state machine signature found {} times", hits.len())); }
    let f: Vec<u32> = ST_FIELDS.iter().map(|k| rd32(d, hits[0] + k).unwrap()).collect();
    let (st, st_next, st2, frames, table, st3, st_next2, frames2, frames3, table2) =
        (f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7], f[8], f[9]);
    if !(st_next == st + 4 && st2 == st && st3 == st && frames == st + 8 && st_next2 == st_next
        && frames2 == frames && frames3 == frames && table2 == table)
    {
        return Err("state machine layout differs".into());
    }

    let cave = cave.unwrap_or((text.va + text.vsize + 0xFF) & !0xFF);
    let (cs, ce) = (text.off(cave), text.off(cave) + CAVE_TEMPLATE.len());
    if cave + CAVE_TEMPLATE.len() as u32 > text.va + text.raw_size
        || d.get(cs..ce).map_or(true, |c| c.iter().any(|&b| b != 0))
    {
        return Err("no free padding at the end of .text".into());
    }
    let page_end = (data.va + data.vsize + 0xFFF) & !0xFFF;
    let vars = page_end - 0xF0;
    if vars < data.va + data.vsize { return Err("no free space at the end of .data".into()); }
    let back = hook + BACK_OFFSET;
    if d.get(text.off(back)..text.off(back) + 10) != Some(&[0x8b, 0x4c, 0x24, 0x18, 0x81, 0xc1, 0x80, 0x3e, 0x00, 0x00][..]) {
        return Err("unexpected code after the wait loop".into());
    }
    Ok((Addrs { hook, back, sleep, qpc, clk, clk_hi, frames, cave, vars }, text))
}

fn build_cave(a: &Addrs) -> Vec<u8> {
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
            };
            c[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
    }
    c
}

fn hook_bytes(a: &Addrs) -> [u8; 6] {
    let r = a.cave.wrapping_sub(a.hook + 5).to_le_bytes();
    [0xE9, r[0], r[1], r[2], r[3], 0x90]
}

fn apply(d: &[u8], a: &Addrs, t: &Section) -> Vec<u8> {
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

/// A patched file: hook jumps to a cave that is byte-identical to what we would build.
fn is_patched(d: &[u8]) -> bool {
    let mut sig = parse_sig(SIG_CLOCK);
    sig[0] = Some(0xE9);
    for s in sig.iter_mut().take(5).skip(1) { *s = None; }
    sig[5] = Some(0x90);
    let hits = find_all(d, &sig);
    if hits.len() != 1 { return false; }
    let Ok((text, _)) = sections(d) else { return false };
    let o = hits[0];
    let rel = rd32(d, o + 1).unwrap();
    let cave = text.va_of(o).wrapping_add(5).wrapping_add(rel);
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

// ------------------------------------------------------------------------------------------------

struct Opts { restore: bool, experimental: bool }

fn known(h: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    KNOWN.iter().find(|k| k.0 == h)
}

fn backup_path(p: &Path) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(".orig");
    PathBuf::from(s)
}

fn process(p: &Path, o: &Opts) -> Result<String, String> {
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let d = fs::read(p).map_err(|e| format!("{name}: cannot read ({e})"))?;
    let bak = backup_path(p);
    let hash = sha256::hex(&d);

    if is_patched(&d) {
        if !o.restore { return Ok(format!("{name}: already patched")); }
        if !bak.exists() { return Err(format!("{name}: no {name}.orig backup, cannot restore")); }
        fs::copy(&bak, p).map_err(|e| format!("{name}: cannot restore ({e})"))?;
        return Ok(format!("{name}: RESTORED from {name}.orig"));
    }
    if o.restore { return Ok(format!("{name}: not patched, nothing to restore")); }

    let k = known(&hash);
    let (a, text) = analyze(&d, None).map_err(|e| {
        format!("{name}: not compatible ({e}).\n        This fix is for SEGA Rally Revo PC v4.060. SHA-256: {hash}")
    })?;
    if k.is_none() && !o.experimental {
        return Err(format!(
            "{name}: unknown build (SHA-256 {hash}).\n        It looks compatible, but it has not been tested. \
             Please report this hash on GitHub,\n        or run the patcher with --experimental to patch it anyway."
        ));
    }
    let out = apply(&d, &a, &text);
    if let Some(k) = k {
        if sha256::hex(&out) != k.2 {
            return Err(format!("{name}: internal check failed (result hash mismatch), file NOT modified"));
        }
    }
    if !bak.exists() {
        fs::write(&bak, &d).map_err(|e| format!("{name}: cannot write backup ({e})"))?;
    }
    fs::write(p, &out).map_err(|e| {
        format!("{name}: cannot write ({e}).\n        Close the game, or run as administrator if the game is in Program Files.")
    })?;
    Ok(format!("{name}: PATCHED  [{}]", k.map_or("EXPERIMENTAL - unknown build", |k| k.1)))
}

fn find_targets(files: &[PathBuf]) -> Vec<PathBuf> {
    if !files.is_empty() { return files.to_vec(); }
    let mut dirs = vec![];
    if let Some(d) = env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) { dirs.push(d); }
    if let Ok(d) = env::current_dir() { if !dirs.contains(&d) { dirs.push(d); } }
    for d in dirs {
        let found: Vec<PathBuf> = EXE_NAMES.iter().map(|n| d.join(n)).filter(|p| p.is_file()).collect();
        if !found.is_empty() { return found; }
    }
    vec![]
}

fn ask(q: &str) -> String {
    print!("{q}");
    io::stdout().flush().ok();
    let mut s = String::new();
    io::stdin().lock().read_line(&mut s).ok();
    s.trim().to_lowercase()
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let flag = |f: &str| args.iter().any(|a| a == f);
    let no_pause = flag("--no-pause");
    let mut opts = Opts { restore: flag("--restore"), experimental: flag("--experimental") };
    let files: Vec<PathBuf> = args.iter().filter(|a| !a.starts_with("--")).map(PathBuf::from).collect();

    println!("SEGA Rally Revo - Stutter Fix v{VERSION}");
    println!("by matcarfer - https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix");
    println!();

    if flag("--help") || flag("-h") {
        println!("Usage: run it in the game folder, or: srr-stutter-fix [--restore] [--experimental] [--no-pause] [FILE.exe ...]");
        return;
    }
    if flag("--hash") {
        for p in find_targets(&files) {
            match fs::read(&p) {
                Ok(d) => println!("{}  {}", sha256::hex(&d), p.display()),
                Err(e) => println!("{}: {e}", p.display()),
            }
        }
        return;
    }

    let targets = find_targets(&files);
    let mut failed = false;
    if targets.is_empty() {
        println!("Game files not found.");
        println!("Copy this program into the SEGA Rally Revo folder (next to \"SEGA Rally.exe\")");
        println!("and run it again, or drag \"SEGA Rally.exe\" onto it.");
        failed = true;
    } else {
        let all_patched = targets.iter().all(|p| fs::read(p).map(|d| is_patched(&d)).unwrap_or(false));
        let mut go = true;
        if all_patched && !opts.restore {
            println!("The game is already patched.");
            if no_pause { go = false; } else {
                opts.restore = ask("Restore the original files? [y/N] ") == "y";
                go = opts.restore;
                if !go { println!("Nothing changed."); }
            }
        }
        if go {
            for p in &targets {
                match process(p, &opts) {
                    Ok(m) => println!("  OK    {m}"),
                    Err(m) => { println!("  FAIL  {m}"); failed = true; }
                }
            }
            println!();
            if !failed && !opts.restore {
                println!("Done. Play with VSync on at 60 Hz (or 120 Hz). Run this program again to undo.");
            }
        }
    }
    if !no_pause { ask("\nPress Enter to close..."); }
    std::process::exit(if failed { 1 } else { 0 });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_vectors() {
        assert_eq!(sha256::hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256::hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let m = vec![b'a'; 1_000_000];
        assert_eq!(sha256::hex(&m), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    }

    /// The cave built for the SSE1 build must equal the one tested in-game.
    #[test]
    fn cave_matches_tested_sse1() {
        let a = Addrs {
            hook: 0x5952C7, back: 0x595316, sleep: 0x6861B8, qpc: 0x589890, clk: 0x950928,
            clk_hi: 0x95092C, frames: 0x7E7188, cave: 0x685100, vars: 0xB4BF10,
        };
        let tested = "e88b47f0ffa1280995002b0514bfb4003d3075000073513d7017000072368b0d18bfb40085c97410a12809950029c83d401f00007332eb26a188717e003b0510bfb4007419a12809950083c801a318bfb400eb0aa188717e00a310bfb4006a01ff15b8616800eb98c70518bfb40000000000a188717e00a310bfb400a128099500a314bfb40089c5a12c099500894424248b4c2418894c241089dfe97601f1ff";
        let built: String = build_cave(&a).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(built, tested);
        assert_eq!(hook_bytes(&a), [0xE9, 0x34, 0xFE, 0x0E, 0x00, 0x90]);
    }

    #[test]
    fn signatures_parse() {
        assert_eq!(parse_sig(SIG_CLOCK).len(), 99);
        assert_eq!(parse_sig(SIG_STATE).len(), 86);
    }
}
