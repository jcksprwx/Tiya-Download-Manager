fn main() {
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=../app/assets/icons/app/tdm.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../app/assets/icons/app/tdm.ico")
            .set("ProductName", "Tiya Download Manager")
            .set(
                "FileDescription",
                "Tiya Download Manager Browser Native Messaging Host",
            )
            .set("CompanyName", "Rituraj")
            .set(
                "LegalCopyright",
                "Copyright (C) 2026 Rituraj. GPL-3.0-or-later.",
            );
        if let Err(e) = res.compile() {
            println!("cargo:warning=exe icon/version info not embedded: {e}");
        }
    }
}
