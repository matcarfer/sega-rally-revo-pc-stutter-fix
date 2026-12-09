// Embeds the icon (icon.ico, drawn by docs/icon/make_icon.py) and the file version info
// into the Windows exe. Does nothing for other targets.
fn main() {
    println!("cargo:rerun-if-changed=icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icon.ico")
            .set("ProductName", "SEGA Rally Revo Stutter Fix")
            .set("FileDescription", "SEGA Rally Revo (PC v4.060) stutter fix patcher")
            .set("CompanyName", "Matías Ferrero (matcarfer)")
            .set("LegalCopyright", "matcarfer - GPL-3.0-or-later")
            .set("OriginalFilename", "SegaRallyRevo-StutterFix.exe");
        res.compile().expect("failed to embed the Windows resources");
    }
}
