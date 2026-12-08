//! Game registry settings, the same keys as the "SEGA Rally.reg" file shipped with the game:
//! HKLM\SOFTWARE\Sega\SEGA Rally (32-bit view, i.e. WOW6432Node on 64-bit Windows):
//!   installdir = game folder (used by the launcher), sku = Europe, language = <name>.
//! The game reads "language" (case-insensitive: German, Italian, French, Spanish, Russian, Polish,
//! Czech; anything else = English) and "sku" (0x57C980 / 0x666170 in SEGA Rally.exe); the launcher
//! reads "language". These three values are everything the game uses from the registry.

pub const LANGUAGES: [&str; 8] = ["English", "French", "German", "Italian", "Spanish", "Russian", "Polish", "Czech"];
pub const SKU: &str = "Europe";

#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    pub type Hkey = isize;
    pub const HKEY_LOCAL_MACHINE: Hkey = 0x8000_0002u32 as i32 as isize;
    pub const KEY_QUERY_VALUE: u32 = 0x1;
    pub const KEY_SET_VALUE: u32 = 0x2;
    pub const KEY_WOW64_32KEY: u32 = 0x200;
    pub const REG_SZ: u32 = 1;

    #[link(name = "advapi32")]
    extern "system" {
        pub fn RegCreateKeyExW(key: Hkey, sub: *const u16, reserved: u32, class: *const u16, options: u32,
                               sam: u32, sec: *const c_void, result: *mut Hkey, disp: *mut u32) -> i32;
        pub fn RegOpenKeyExW(key: Hkey, sub: *const u16, options: u32, sam: u32, result: *mut Hkey) -> i32;
        pub fn RegSetValueExW(key: Hkey, name: *const u16, reserved: u32, typ: u32, data: *const u8, len: u32) -> i32;
        pub fn RegQueryValueExW(key: Hkey, name: *const u16, reserved: *mut u32, typ: *mut u32, data: *mut u8, len: *mut u32) -> i32;
        pub fn RegCloseKey(key: Hkey) -> i32;
    }

    #[repr(C)]
    #[allow(non_snake_case)]
    pub struct ShellExecuteInfoW {
        pub cbSize: u32,
        pub fMask: u32,
        pub hwnd: isize,
        pub lpVerb: *const u16,
        pub lpFile: *const u16,
        pub lpParameters: *const u16,
        pub lpDirectory: *const u16,
        pub nShow: i32,
        pub hInstApp: isize,
        pub lpIDList: *mut c_void,
        pub lpClass: *const u16,
        pub hkeyClass: isize,
        pub dwHotKey: u32,
        pub hIconOrMonitor: isize,
        pub hProcess: isize,
    }

    #[link(name = "shell32")]
    extern "system" {
        pub fn ShellExecuteExW(info: *mut ShellExecuteInfoW) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        pub fn WaitForSingleObject(h: isize, ms: u32) -> u32;
        pub fn GetExitCodeProcess(h: isize, code: *mut u32) -> i32;
        pub fn CloseHandle(h: isize) -> i32;
    }

    pub fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
}

/// Current "language" value, if any.
pub fn current_language() -> Option<String> { read_value("language") }

/// Language to write: the current one if valid, otherwise English (the default).
pub fn language_or_default() -> &'static str {
    current_language()
        .and_then(|c| LANGUAGES.iter().find(|l| l.eq_ignore_ascii_case(c.trim())).copied())
        .unwrap_or(LANGUAGES[0])
}

/// True if the three values are already exactly what we would write.
pub fn is_set(installdir: &str, language: &str) -> bool {
    read_value("installdir").is_some_and(|v| v.eq_ignore_ascii_case(installdir))
        && read_value("sku").as_deref() == Some(SKU)
        && read_value("language").as_deref() == Some(language)
}

/// A REG_SZ value of HKLM\SOFTWARE\Sega\SEGA Rally (32-bit view).
#[cfg(windows)]
pub fn read_value(name: &str) -> Option<String> {
    use win::*;
    unsafe {
        let mut k: Hkey = 0;
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, wide("SOFTWARE\\Sega\\SEGA Rally").as_ptr(), 0,
                         KEY_QUERY_VALUE | KEY_WOW64_32KEY, &mut k) != 0 {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = (buf.len() * 2) as u32;
        let mut typ = 0u32;
        let r = RegQueryValueExW(k, wide(name).as_ptr(), std::ptr::null_mut(), &mut typ,
                                 buf.as_mut_ptr() as *mut u8, &mut len);
        RegCloseKey(k);
        if r != 0 || typ != REG_SZ { return None; }
        let n = (len as usize / 2).min(buf.len());
        Some(String::from_utf16_lossy(&buf[..n]).trim_end_matches('\0').to_string())
    }
}

#[cfg(not(windows))]
pub fn read_value(_name: &str) -> Option<String> { None }

/// Write the three values. Err(5) = access denied (needs administrator rights).
#[cfg(windows)]
pub fn write(installdir: &str, language: &str) -> Result<(), i32> {
    use win::*;
    unsafe {
        let mut k: Hkey = 0;
        let r = RegCreateKeyExW(HKEY_LOCAL_MACHINE, wide("SOFTWARE\\Sega\\SEGA Rally").as_ptr(), 0,
                                std::ptr::null(), 0, KEY_SET_VALUE | KEY_WOW64_32KEY, std::ptr::null(),
                                &mut k, std::ptr::null_mut());
        if r != 0 { return Err(r); }
        for (name, value) in [("installdir", installdir), ("sku", SKU), ("language", language)] {
            let v = wide(value);
            let r = RegSetValueExW(k, wide(name).as_ptr(), 0, REG_SZ, v.as_ptr() as *const u8, (v.len() * 2) as u32);
            if r != 0 { RegCloseKey(k); return Err(r); }
        }
        RegCloseKey(k);
        Ok(())
    }
}

#[cfg(not(windows))]
pub fn write(_installdir: &str, _language: &str) -> Result<(), i32> { Err(-1) }

/// Run this program again elevated (UAC prompt) with `args`; returns its exit code.
#[cfg(windows)]
pub fn run_elevated(args: &str) -> Result<u32, String> {
    use win::*;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let (verb, file, params) = (wide("runas"), wide(&exe.to_string_lossy()), wide(args));
    unsafe {
        let mut info: ShellExecuteInfoW = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<ShellExecuteInfoW>() as u32;
        info.fMask = 0x40; // SEE_MASK_NOCLOSEPROCESS
        info.lpVerb = verb.as_ptr();
        info.lpFile = file.as_ptr();
        info.lpParameters = params.as_ptr();
        info.nShow = 1;
        if ShellExecuteExW(&mut info) == 0 || info.hProcess == 0 {
            return Err("administrator permission was not granted".into());
        }
        WaitForSingleObject(info.hProcess, 0xFFFF_FFFF);
        let mut code = 1u32;
        GetExitCodeProcess(info.hProcess, &mut code);
        CloseHandle(info.hProcess);
        Ok(code)
    }
}

#[cfg(not(windows))]
pub fn run_elevated(_args: &str) -> Result<u32, String> { Err("only available on Windows".into()) }
