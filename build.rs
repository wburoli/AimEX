fn main() {
    #[cfg(windows)]
    {
        let ico = std::path::Path::new("assets/aimex.ico");
        if ico.exists() {
            println!("cargo:rerun-if-changed=assets/aimex.ico");
            let mut res = winres::WindowsResource::new();
            res.set_icon("assets/aimex.ico");
            let _ = res.compile();
        }
    }
}
