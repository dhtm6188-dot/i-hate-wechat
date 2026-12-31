// Build one portable file, including the Rust engine and all original artwork.
use std::{fs, process::Command};
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().fold(0u32, |n, b| (n << 8) + *b as u32) << ((3 - chunk.len()) * 8);
        for i in 0..4 {
            out.push(if i > chunk.len() {
                '='
            } else {
                ALPHABET[((n >> (18 - i * 6)) & 63) as usize] as char
            });
        }
    }
    out
}
fn main() -> std::io::Result<()> {
    let ok = Command::new(env!("CARGO"))
        .args([
            "build",
            "--lib",
            "--offline",
            "--locked",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
            "--target-dir",
            "target",
        ])
        .status()?;
    if !ok.success() {
        std::process::exit(1)
    }
    let mut html = fs::read_to_string("ui/index.html")?
        .replace("/*CSS*/", &fs::read_to_string("ui/style.css")?)
        .replace("/*SCENES*/", &fs::read_to_string("ui/scenes.css")?)
        .replace("/*TOUR*/", &fs::read_to_string("ui/tour.css")?)
        .replace("/*JS*/", &fs::read_to_string("ui/bridge.js")?);
    for (tag, file) in [
        ("__LOGO__", "assets/logo.svg"),
        ("__HOLIDAY__", "assets/holiday.png"),
        ("__CAT__", "assets/cat.webp"),
        ("__WASM__", "target/wasm32-unknown-unknown/release/ihw.wasm"),
    ] {
        assert!(html.contains(tag));
        html = html.replace(tag, &base64(&fs::read(file)?));
    }
    fs::write("index.html", html)?;
    println!("Open index.html");
    Ok(())
}
