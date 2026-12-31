// Shared by the Wasm client and the optional site. Group messages use a separate protocol.
pub fn attachment_limit(mime: &str) -> usize {
    let mib = match mime {
        "image/jpeg" | "image/png" | "image/webp" | "image/heic" | "image/heif" => 64,
        "video/mp4" | "video/webm" | "video/quicktime" => 512,
        "application/pdf" | "text/plain" => 16,
        _ => 0,
    };
    mib * 1024 * 1024
}
