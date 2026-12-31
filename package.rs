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
    let mut qr = String::new();
    for (file, license) in [
        ("qrcode.js", "qrcode.LICENSE"),
        ("jsQR.js", "jsQR.LICENSE"),
        ("sha256.js", "sha256.LICENSE"),
    ] {
        let notice = fs::read_to_string(format!("ui/vendor/{license}"))?;
        let source = fs::read_to_string(format!("ui/vendor/{file}"))?;
        qr.push_str(&format!("/*! {file}\n{notice}\n*/\n{source}\n;\n"));
    }
    let mut html = fs::read_to_string("ui/index.html")?
        .replace("/*QRLIB*/", &qr)
        .replace("/*VAULTCSS*/", &fs::read_to_string("ui/vault.css")?)
        .replace("/*JOINCSS*/", &fs::read_to_string("ui/join.css")?)
        .replace("/*CSS*/", &fs::read_to_string("ui/style.css")?)
        .replace("/*SCENES*/", &fs::read_to_string("ui/scenes.css")?)
        .replace("/*TOUR*/", &fs::read_to_string("ui/tour.css")?)
        .replace("/*DESK*/", &fs::read_to_string("ui/desk.css")?)
        .replace("/*SOCIAL*/", &fs::read_to_string("ui/forum.css")?)
        .replace("/*GROUP*/", &fs::read_to_string("ui/group.css")?)
        .replace("/*JS*/", &fs::read_to_string("ui/bridge.js")?)
        .replace("/*VAULT*/", &fs::read_to_string("ui/vault.js")?)
        .replace(
            "/*JOINGROUP*/",
            &fs::read_to_string("ui/join.js")?
                .replace("/*GALLERY*/", &fs::read_to_string("ui/gallery.js")?),
        )
        .replace("/*ASSISTANT*/", &fs::read_to_string("ui/assistant.js")?);
    for (tag, file) in [
        ("__LOGO__", "assets/logo.svg"),
        ("__HOLIDAY__", "assets/holiday.png"),
        ("__CAT__", "assets/cat.webp"),
        ("__WASM__", "target/wasm32-unknown-unknown/release/ihw.wasm"),
    ] {
        assert!(html.contains(tag));
        html = html.replace(tag, &base64(&fs::read(file)?));
    }
    fs::write("index.html", &html)?;
    // Standalone copy that opens directly in the full client, even after renaming.
    let direct = html
        .replacen("<html lang=", "<html data-product lang=", 1)
        .replace(
            "<title>I Hate WeChat · 22 个瞬间</title>",
            "<title>I Hate WeChat · 离线聊天</title>",
        );
    fs::write("product.html", direct)?;
    println!("Open index.html for the tour or product.html for the offline client");
    Ok(())
}
