fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/aether.ico");
        res.set("ProductName", "Aether Browser");
        res.set("FileDescription", "Aether — Pure-Rust Desktop Browser");
        res.set("LegalCopyright", "Aether Contributors (MIT)");
        if let Err(e) = res.compile() {
            println!("cargo:warning=winresource icon embedding skipped: {e}");
        }
    }
}
