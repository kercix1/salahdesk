fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/salahdesk.ico");
        res.set("ProductName", "salahdesk");
        res.set("FileDescription", "salahdesk");
        res.set("InternalName", "salahdesk");
        res.set("OriginalFilename", "salahdesk.exe");
        res.set("CompanyName", "salahdesk");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Could not embed Windows resource: {}", e);
        }
    }
}
