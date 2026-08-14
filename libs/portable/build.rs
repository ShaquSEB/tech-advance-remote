fn main() {
    #[cfg(windows)]
    {
        use std::io::Write;
        let mut res = winres::WindowsResource::new();
        res.set_icon("../../res/icon.ico")
            .set("ProductName", "Tech Advance Remote")
            .set("FileDescription", "Tech Advance Remote")
            .set("CompanyName", "Tech Advance – IT Service und Verkauf")
            .set("LegalCopyright", "Based on RustDesk — licensed under AGPL-3.0")
            .set("OriginalFilename", "Tech Advance Remote.exe")
            .set_language(winapi::um::winnt::MAKELANGID(
                winapi::um::winnt::LANG_ENGLISH,
                winapi::um::winnt::SUBLANG_ENGLISH_US,
            ))
            .set_manifest_file("../../res/manifest.xml");
        match res.compile() {
            Err(e) => {
                write!(std::io::stderr(), "{}", e).unwrap();
                std::process::exit(1);
            }
            Ok(_) => {}
        }
    }
}
