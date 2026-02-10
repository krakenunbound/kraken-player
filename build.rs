fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("kraken_player.ico");
        res.set("ProductName", "Kraken Player");
        res.set("FileDescription", "Kraken Player - Audio & Video Player");
        res.set("LegalCopyright", "Kraken");
        res.compile().expect("Failed to compile Windows resources");
    }
}
