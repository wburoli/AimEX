use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use image::{ImageFormat, Rgba, RgbaImage};
use std::io::Cursor;
use std::path::{Path, PathBuf};

/// Monochrome 24x24 pixelated Target + Bullet logo ('.'=transparent, 'B'=#0A0A0A, 'W'=#FFFFFF)
pub const LOGO_BITMAP_24: [&str; 24] = [
    "..BBBBBBBBBBBBBBBBBBBB..",
    ".BBBBBBBBBBBBBBBBBBBBBB.",
    "BBBBBBBBBBBBBBBBBBBBBBBB",
    "BBBBBBBBWWBBBBBBBBBBBBBB",
    "BBBBBWWWWWWWWBBBBBBBBBBB",
    "BBBBWWBBWWBBWWBBBBBBBBBB",
    "BBBWWBBBBBBBBWWBBBBBBBBB",
    "BBWWBBBBBBBBBBWWBBBBBBBB",
    "BBWWBBBBBBBBBBBBBBBBBBBB",
    "BBWWBBBBBBBBBBBBBBBBBBBB",
    "BBWWBBBBBBBBBBWWWWWWBWBB",
    "BWWWWBBBWWBBWWWWWWWWBWBB",
    "BWWWWBBBWWBBWWWWWWWWBWBB",
    "BBWWBBBBBBBBBBWWWWWWBWBB",
    "BBWWBBBBBBBBBBBBBBBBBBBB",
    "BBWWBBBBBBBBBBBBBBBBBBBB",
    "BBWWBBBBBBBBBBWWBBBBBBBB",
    "BBBWWBBBBBBBBWWBBBBBBBBB",
    "BBBBWWBBWWBBWWBBBBBBBBBB",
    "BBBBBWWWWWWWWBBBBBBBBBBB",
    "BBBBBBBBWWBBBBBBBBBBBBBB",
    "BBBBBBBBBBBBBBBBBBBBBBBB",
    ".BBBBBBBBBBBBBBBBBBBBBB.",
    "..BBBBBBBBBBBBBBBBBBBB..",
];

/// Render the monochrome pixelated Target + Bullet logo at any size using nearest-neighbor.
pub fn create_logo_rgba_image(size: u32) -> RgbaImage {
    let mut base = RgbaImage::new(24, 24);
    for (y, row) in LOGO_BITMAP_24.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            let px = match ch {
                b'B' => Rgba([10, 10, 10, 255]),
                b'W' => Rgba([255, 255, 255, 255]),
                _ => Rgba([0, 0, 0, 0]),
            };
            base.put_pixel(x as u32, y as u32, px);
        }
    }
    if size == 24 {
        base
    } else {
        image::imageops::resize(&base, size, size, image::imageops::FilterType::Nearest)
    }
}

/// Write %APPDATA%\Aimex\logo.ico for the Win32 tray icon and window icon.
pub fn ensure_logo_ico(appdata_dir: &Path) -> PathBuf {
    let ico_path = appdata_dir.join("logo.ico");
    let img = create_logo_rgba_image(64);
    let mut buf = Cursor::new(Vec::new());
    if image::DynamicImage::ImageRgba8(img)
        .write_to(&mut buf, ImageFormat::Ico)
        .is_ok()
    {
        let _ = std::fs::write(&ico_path, buf.into_inner());
    }
    ico_path
}

/// Build an inline crisp-edge black & white pixel-art SVG matching LOGO_BITMAP_24.
pub fn get_logo_svg(px_size: u32) -> String {
    let mut rects = String::from(r##"<rect x="0" y="0" width="24" height="24" rx="3" fill="#0a0a0a"/>"##);
    for (y, row) in LOGO_BITMAP_24.iter().enumerate() {
        let bytes = row.as_bytes();
        let mut x = 0;
        while x < bytes.len() {
            if bytes[x] == b'W' {
                let start = x;
                while x < bytes.len() && bytes[x] == b'W' {
                    x += 1;
                }
                rects.push_str(&format!(
                    r##"<rect x="{start}" y="{y}" width="{}" height="1" fill="#ffffff"/>"##,
                    x - start
                ));
            } else {
                x += 1;
            }
        }
    }
    format!(
        r##"<svg width="{px_size}" height="{px_size}" viewBox="0 0 24 24" shape-rendering="crispEdges" xmlns="http://www.w3.org/2000/svg">{rects}</svg>"##
    )
}

/// Return a base64 PNG data URI of the monochrome logo for the web favicon.
pub fn get_logo_data_uri() -> String {
    let img = create_logo_rgba_image(48);
    let mut buf = Cursor::new(Vec::new());
    if image::DynamicImage::ImageRgba8(img)
        .write_to(&mut buf, ImageFormat::Png)
        .is_ok()
    {
        format!("data:image/png;base64,{}", BASE64.encode(buf.into_inner()))
    } else {
        String::new()
    }
}
