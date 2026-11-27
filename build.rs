use std::io;

fn main() -> io::Result<()> {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("build_assets/app_icon.ico");
        res.set("ProductName", "Galaga (1981)");
        res.set("FileDescription", "Galaga (1981)");
        res.set("OriginalFilename", "galaga.exe");
        res.set("CompanyName", "walkerad03");
        res.set("Comments", "If you're reading this you're really cool <3");
        res.compile()?;
    }
    Ok(())
}
