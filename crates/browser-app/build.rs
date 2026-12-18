fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/samarium.ico");
        res.set("ProductName", "Samarium Browser");
        res.set("FileDescription", "Samarium — Pure-Rust Desktop Browser");
        res.set("LegalCopyright", "Samarium Contributors (MIT)");
        if let Err(e) = res.compile() {
            println!("cargo:warning=winresource icon embedding skipped: {e}");
        }
    }
}
