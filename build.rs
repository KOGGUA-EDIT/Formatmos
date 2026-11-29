fn main() {
    #[cfg(windows)]
    {
        let icon_path = "assets/icons/formatmos.ico";
        println!("cargo:rerun-if-changed={icon_path}");
        let mut res = winresource::WindowsResource::new();
        res.set_icon(icon_path);
        res.set("ProductName", "Formatmos");
        res.set("FileDescription", "Formatmos — Material Design 3 智能格式转换工作台");
        res.set("LegalCopyright", "© 2026 Formatmos");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Failed to embed Windows .ico resource: {e}");
        }
    }
}
