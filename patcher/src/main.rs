//! SEGA Rally Revo (PC, v4.060) stutter fix — by Matías Ferrero (matcarfer).
//! https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix — GPL-3.0-or-later
//!
//! Double-click it inside the game folder (or drag the game .exe files onto it) and pick an option:
//!   1) stutter fix + skip the intro videos   2) stutter fix only
//!   3) game language (default English)       4) restore the original files
//!   5) keyboard controls (original keys, or arrow keys + C for the camera)
//! Options 1 and 2 also write the game's registry keys (like "SEGA Rally.reg").
//!
//! The game runs all its logic on a clock thread that ticks every 16 ms (62.5 Hz) regardless of the
//! display, and the renderer does not interpolate, so on a 60 Hz screen ~1 frame in 9 shows 0 or 2
//! simulation steps (judder). The patch (1.3 "lockstep") makes the render thread request exactly
//! one tick per frame and wait for it, which works with native Direct3D 9, DXVK and Wine alike.
//! See engine.rs (and tools/srpatch.py, the readable reference) for how the patch is built.
//!
//! Command line: srr-stutter-fix [--fix] [--keep-intro] [--no-registry] [--restore] [--language NAME]
//!               [--keys arrows|default] [--experimental] [--hash] [--no-pause] [FILE.exe ...]

mod engine;
mod registry;
mod sha256;

use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const EXE_NAMES: [&str; 2] = ["SEGA Rally.exe", "SEGA Rally_SSE1.exe"];

fn backup_path(p: &Path) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(".orig");
    PathBuf::from(s)
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Unmodified game code: the clock signature (with the original bytes) is present.
fn is_unpatched(d: &[u8]) -> bool {
    engine::analyze(d, None).is_ok()
}

/// The file with the game's own keys (what hashes and "unmodified" checks must look at).
fn default_keys(d: &[u8]) -> Vec<u8> {
    engine::with_keys(d, &engine::KEYS_DEFAULT)
}

fn status(p: &Path) -> String {
    let Ok(d) = fs::read(p) else { return "cannot read".into() };
    match engine::read_keys(&d) {
        Some(engine::KEYS_DEFAULT) | None => fix_status(p, &d),
        Some(k) => format!("{} + {}", fix_status(p, &default_keys(&d)), keys_name(&k)),
    }
}

fn keys_name(k: &engine::Keys) -> &'static str {
    match *k {
        engine::KEYS_DEFAULT => "original keys",
        engine::KEYS_ARROWS => "arrow keys",
        _ => "custom keys",
    }
}

fn fix_status(p: &Path, d: &[u8]) -> String {
    let h = sha256::hex(d);
    if let Some(k) = engine::known(&h) { return format!("original  [{}]", k.name); }
    if engine::has_fix(d) {
        return if engine::has_no_intro(d) { "FIXED + intro skipped".into() } else { "FIXED".into() };
    }
    if is_unpatched(d) { return "unknown build (looks compatible, untested)".into(); }
    if backup_path(p).exists() { return "patched by an older version (run option 1 or 2 to update)".into(); }
    "not compatible".into()
}

/// The unmodified bytes to patch: the file itself, or its .orig backup if the file is already
/// patched (by this or an older version of the patcher). Always with the game's own keys.
fn source(p: &Path, name: &str) -> Result<Vec<u8>, String> {
    let d = default_keys(&fs::read(p).map_err(|e| format!("{name}: cannot read ({e})"))?);
    if engine::known(&sha256::hex(&d)).is_some() || is_unpatched(&d) { return Ok(d); }
    let bak = backup_path(p);
    if let Ok(b) = fs::read(&bak).map(|b| default_keys(&b)) {
        if engine::known(&sha256::hex(&b)).is_some() || is_unpatched(&b) { return Ok(b); }
    }
    // not patchable: report why using the file itself
    let hash = sha256::hex(&d);
    Err(match engine::analyze(&d, None) {
        Err(e) => format!("{name}: not compatible ({e}).\n        This fix is for SEGA Rally Revo PC v4.060. SHA-256: {hash}"),
        Ok(_) => unreachable!(),
    })
}

/// `keys`: the keyboard layout to install, or None to keep the one the file has.
fn fix(p: &Path, no_intro: bool, experimental: bool, keys: Option<engine::Keys>) -> Result<String, String> {
    let name = file_name(p);
    let current = fs::read(p).ok().and_then(|d| engine::read_keys(&d));
    let d = source(p, &name)?;
    let hash = sha256::hex(&d);
    let k = engine::known(&hash);
    if k.is_none() && !experimental {
        return Err(format!(
            "{name}: unknown build (SHA-256 {hash}).\n        It looks compatible, but it has not been tested. \
             Please report this hash on GitHub,\n        or run the patcher with --experimental to patch it anyway."
        ));
    }
    let (a, text) = engine::analyze(&d, None).map_err(|e| format!("{name}: not compatible ({e})"))?;
    let mut out = engine::apply_fix(&d, &a, &text);
    let mut intro = no_intro;
    let mut note = String::new();
    if no_intro {
        match engine::apply_no_intro(&out) {
            Ok(o) => out = o,
            Err(e) => { intro = false; note = format!(" (intro skip not possible: {e})"); }
        }
    }
    if let Some(k) = k {
        let want = if intro { k.fixed_no_intro } else { k.fixed };
        if sha256::hex(&out) != want {
            return Err(format!("{name}: internal check failed (result hash mismatch), file NOT modified"));
        }
    }
    // after the hash check, which is for the game's own keys
    if let Some(k) = keys.or(current) {
        match engine::read_keys(&out) {
            Some(_) => {
                out = engine::with_keys(&out, &k);
                if k != engine::KEYS_DEFAULT { note += &format!(" + {}", keys_name(&k)); }
            }
            None => note += " (keys not changed: key table not found)",
        }
    }
    let bak = backup_path(p);
    if !bak.exists() {
        fs::write(&bak, &d).map_err(|e| format!("{name}: cannot write backup ({e})"))?;
    }
    write_game(p, &name, &out)?;
    let what = if intro { "FIXED + intro skipped" } else { "FIXED" };
    Ok(format!("{name}: {what}{note}  [{}]", k.map_or("EXPERIMENTAL - unknown build", |k| k.name)))
}

fn write_game(p: &Path, name: &str, d: &[u8]) -> Result<(), String> {
    fs::write(p, d).map_err(|e| {
        format!("{name}: cannot write ({e}).\n        Close the game, or run as administrator if the game is in Program Files.")
    })
}

/// Change only the keyboard layout, with or without the stutter fix installed.
fn set_keys(p: &Path, keys: engine::Keys, experimental: bool) -> Result<String, String> {
    let name = file_name(p);
    let d = fs::read(p).map_err(|e| format!("{name}: cannot read ({e})"))?;
    let clean = default_keys(&d);
    let original = engine::known(&sha256::hex(&clean)).is_some();
    if !original && !engine::has_fix(&clean) && !(experimental && is_unpatched(&clean)) {
        return Err(format!("{name}: not a known build, or patched by an older version (run option 1 or 2 first)."));
    }
    if engine::read_keys(&d).is_none() {
        return Err(format!("{name}: key table not found, file NOT modified"));
    }
    let bak = backup_path(p);
    if !bak.exists() && !engine::has_fix(&clean) {
        fs::write(&bak, &clean).map_err(|e| format!("{name}: cannot write backup ({e})"))?;
    }
    write_game(p, &name, &engine::with_keys(&clean, &keys))?;
    Ok(format!("{name}: {}", keys_name(&keys)))
}

fn restore(p: &Path) -> Result<String, String> {
    let name = file_name(p);
    let d = fs::read(p).map_err(|e| format!("{name}: cannot read ({e})"))?;
    let clean = default_keys(&d);
    if engine::known(&sha256::hex(&clean)).is_some() || is_unpatched(&clean) {
        if clean == d { return Ok(format!("{name}: not patched, nothing to restore")); }
        write_game(p, &name, &clean)?;
        return Ok(format!("{name}: RESTORED (original keys)"));
    }
    let bak = backup_path(p);
    if !bak.exists() { return Err(format!("{name}: no {name}.orig backup, cannot restore")); }
    fs::copy(&bak, p).map_err(|e| format!("{name}: cannot restore ({e})"))?;
    Ok(format!("{name}: RESTORED from {name}.orig"))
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
    s.trim().to_string()
}

fn game_dir(targets: &[PathBuf]) -> String {
    let d = targets.first().and_then(|p| p.parent()).map(Path::to_path_buf).unwrap_or_default();
    let d = fs::canonicalize(&d).unwrap_or(d);
    let mut s = d.to_string_lossy().trim_start_matches(r"\\?\").to_string();
    if !s.ends_with('\\') { s.push('\\'); }
    s
}

/// Write the registry settings; if access is denied, ask for administrator rights (UAC) and
/// let an elevated copy of this program do it.
fn set_registry(dir: &str, lang: &str) -> Result<String, String> {
    match registry::write(dir, lang) {
        Ok(()) => Ok(format!("Registry: language = {lang}, sku = {}, installdir = {dir}", registry::SKU)),
        Err(5) => {
            println!("  Administrator permission is needed to write the registry (a Windows prompt will appear).");
            let args = format!("--language {lang} --dir \"{}\" --no-pause", dir.trim_end_matches('\\'));
            match registry::run_elevated(&args)? {
                0 => Ok(format!("Registry: language = {lang}, sku = {}, installdir = {dir}", registry::SKU)),
                c => Err(format!("Registry: the elevated helper failed (code {c})")),
            }
        }
        Err(-1) => Err("Registry settings are only available on Windows (on Linux/Wine run the .exe).".into()),
        Err(c) => Err(format!("Registry: write failed (error {c})")),
    }
}

/// Make sure the game's registry keys exist (like "SEGA Rally.reg"): installdir = game folder,
/// sku = Europe, language = the current one if valid, otherwise English. No-op if already set.
fn ensure_registry(dir: &str) -> Option<Result<String, String>> {
    if !cfg!(windows) { return None; }
    let lang = registry::language_or_default();
    if registry::is_set(dir, lang) {
        return Some(Ok(format!("Registry: already set (language = {lang}, sku = {})", registry::SKU)));
    }
    Some(set_registry(dir, lang))
}

fn pick_language() -> Option<&'static str> {
    let cur = registry::current_language();
    println!("  Game language (current: {}):", cur.as_deref().unwrap_or("not set"));
    for (i, l) in registry::LANGUAGES.iter().enumerate() {
        println!("    {}) {l}{}", i + 1, if i == 0 { "   (default)" } else { "" });
    }
    let a = ask("  Choose 1-8 (Enter = English, 0 = cancel): ");
    if a.is_empty() { return Some(registry::LANGUAGES[0]); }
    let i: usize = a.parse().ok()?;
    registry::LANGUAGES.get(i.checked_sub(1)?).copied()
}

fn pick_keys() -> Option<engine::Keys> {
    println!("  Keyboard controls:            1) original      2) arrow keys");
    println!("    Accelerate / brake          A / Z            Up / Down");
    println!("    Steer left / right          , / .            Left / Right");
    println!("    Handbrake                   Space            Space");
    println!("    Gear up / down              S / X            A / Z");
    println!("    Change camera               left Ctrl        C");
    match ask("  Choose 1 or 2 (0 = cancel): ").as_str() {
        "1" => Some(engine::KEYS_DEFAULT),
        "2" => Some(engine::KEYS_ARROWS),
        _ => None,
    }
}

fn banner() {
    println!("SEGA Rally Revo - Stutter Fix v{VERSION}");
    println!("by Matias Ferrero (matcarfer) - https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix");
    println!();
}

fn clear_screen() {
    #[cfg(windows)]
    { let _ = std::process::Command::new("cmd").args(["/c", "cls"]).status(); }
    #[cfg(not(windows))]
    { print!("\x1b[2J\x1b[H"); io::stdout().flush().ok(); }
}

fn print_results(results: Vec<Result<String, String>>) -> bool {
    let mut failed = false;
    for r in results {
        match r {
            Ok(m) => println!("  OK    {m}"),
            Err(m) => { println!("  FAIL  {m}"); failed = true; }
        }
    }
    failed
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let flag = |f: &str| args.iter().any(|a| a == f);
    let value = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1)).cloned();
    let no_pause = flag("--no-pause");
    let experimental = flag("--experimental");
    let language = value("--language");
    let dir_arg = value("--dir");
    let files: Vec<PathBuf> = args.iter().enumerate()
        .filter(|(i, a)| !a.starts_with("--") && !(*i > 0 && matches!(args[i - 1].as_str(), "--language" | "--dir" | "--keys")))
        .map(|(_, a)| PathBuf::from(a)).collect();

    let keys = value("--keys").and_then(|k| engine::keys_by_name(&k));

    banner();

    if flag("--keys") && keys.is_none() {
        println!("Unknown keyboard layout. Use: --keys arrows, or --keys default");
        std::process::exit(2);
    }
    if flag("--help") || flag("-h") {
        println!("Usage: run it in the game folder and pick an option, or:");
        println!("  srr-stutter-fix --fix [--keep-intro] [--keys arrows|default] [--no-registry] [--experimental] [FILE.exe ...]");
        println!("  srr-stutter-fix --keys arrows|default [FILE.exe ...]");
        println!("  srr-stutter-fix --restore [FILE.exe ...]");
        println!("  srr-stutter-fix --language English|French|German|Italian|Spanish|Russian|Polish|Czech [--dir GAMEDIR]");
        println!("  srr-stutter-fix --hash [FILE.exe ...]");
        println!("  add --no-pause to skip the final \"Press Enter\"");
        return;
    }

    let targets = find_targets(&files);
    let mut failed = false;

    if flag("--hash") {
        for p in &targets {
            match fs::read(p) {
                Ok(d) => println!("{}  {}", sha256::hex(&d), p.display()),
                Err(e) => println!("{}: {e}", p.display()),
            }
        }
    } else if let Some(lang) = language {
        // registry only (also what the elevated helper runs)
        let Some(lang) = registry::LANGUAGES.iter().find(|l| l.eq_ignore_ascii_case(&lang)) else {
            println!("Unknown language \"{lang}\". Use one of: {}", registry::LANGUAGES.join(", "));
            std::process::exit(2);
        };
        let dir = dir_arg.map(|d| if d.ends_with('\\') { d } else { d + "\\" }).unwrap_or_else(|| game_dir(&targets));
        failed = print_results(vec![set_registry(&dir, lang)]);
    } else if targets.is_empty() {
        println!("Game files not found.");
        println!("Copy this program into the SEGA Rally Revo folder (next to \"SEGA Rally.exe\")");
        println!("and run it again, or drag \"SEGA Rally.exe\" onto it.");
        failed = true;
    } else if flag("--fix") {
        let keep = flag("--keep-intro");
        let mut r: Vec<_> = targets.iter().map(|p| fix(p, !keep, experimental, keys)).collect();
        if r.iter().all(|x| x.is_ok()) && !flag("--no-registry") {
            r.extend(ensure_registry(&game_dir(&targets)));
        }
        failed = print_results(r);
    } else if flag("--restore") {
        failed = print_results(targets.iter().map(|p| restore(p)).collect());
    } else if let Some(k) = keys {
        failed = print_results(targets.iter().map(|p| set_keys(p, k, experimental)).collect());
    } else {
        // interactive menu
        loop {
            println!("Game folder: {}", game_dir(&targets).trim_end_matches('\\'));
            for p in &targets { println!("  {:<22} {}", file_name(p), status(p)); }
            if cfg!(windows) {
                println!("  {:<22} {}", "Language (registry)", registry::current_language().unwrap_or_else(|| "not set (English will be used)".into()));
            }
            println!();
            println!("  1) Install the stutter fix + skip the intro videos   (recommended)");
            println!("  2) Install the stutter fix, keep the intro videos");
            println!("  3) Change the game language (default: English)");
            println!("  4) Restore the original files");
            println!("  5) Keyboard controls (original, or arrow keys)");
            println!("  0) Exit");
            println!();
            println!("  Options 1 and 2 also set the game's registry keys, like \"SEGA Rally.reg\"");
            println!("  (install folder, region, language; English unless another language is set).");
            println!();
            let choice = ask("Choose an option: ");
            if matches!(choice.as_str(), "0" | "" | "q") { break; }
            clear_screen();
            banner();
            match choice.as_str() {
                "1" | "2" => {
                    let mut r: Vec<_> = targets.iter().map(|p| fix(p, choice == "1", experimental, None)).collect();
                    if r.iter().all(|x| x.is_ok()) {
                        r.extend(ensure_registry(&game_dir(&targets)));
                    }
                    failed = print_results(r);
                    if !failed {
                        println!("\n  Done. Play with VSync on at 60 Hz (or 120 Hz). Run this program again to change or undo.");
                    }
                }
                "3" => {
                    if let Some(lang) = pick_language() {
                        failed = print_results(vec![set_registry(&game_dir(&targets), lang)]);
                    } else {
                        println!("  Nothing changed.");
                    }
                }
                "4" => failed = print_results(targets.iter().map(|p| restore(p)).collect()),
                "5" => {
                    if let Some(k) = pick_keys() {
                        failed = print_results(targets.iter().map(|p| set_keys(p, k, experimental)).collect());
                    } else {
                        println!("  Nothing changed.");
                    }
                }
                _ => { println!("  Unknown option \"{choice}\"."); }
            }
            println!();
            println!("------------------------------------------------------------------------------");
        }
        return;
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
}
