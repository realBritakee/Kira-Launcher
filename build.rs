//! Checks what the exe will carry, then runs Tauri's build step. Nothing outside
//! `launcher\` is read.
//! The window icon is `icons\icon.ico` (the Kira logo, written by assets.ps1), or a
//! stand-in drawn here when that file is missing, as in a build from the public source.
//! The fonts (Saira and JetBrains Mono, both SIL Open Font License) and their licence
//! texts are in `ui\fonts\`.
//! Every file in `ui\` is built into the exe, so the build stops on any file that
//! is not Kira's own (P1: no music, no Hitmarker, nothing unknown).

use std::path::{Path, PathBuf};

/// The font files and their licence texts in `ui\fonts\`.
const FONTS: &[&str] = &[
    "saira-latin-wght-normal.woff2",
    "saira-latin-ext-wght-normal.woff2",
    "OFL-Saira.txt",
    "jetbrains-mono-latin-wght-normal.woff2",
    "OFL-JetBrainsMono.txt",
];

/// The files `ui\` may hold, as paths with forward slashes.
const PAGE: &[&str] = &[
    "index.html",
    "app.js",
    "changelog.html",
    "changelog.js",
    "console.html",
    "console.js",
    "setup.html",
    "setup.js",
    "datafolder.js",
    "fps.js",
    "servers.js",
    "keys.js",
    "i18n.js",
    "lang/en.json",
    "lang/de.json",
    "lang/es.json",
    "lang/fr.json",
    "lang/pt-BR.json",
    "lang/pt-PT.json",
    "lang/pl.json",
    "lang/tr.json",
    "lang/ru.json",
    "lang/uk.json",
    "lang/zh-Hans.json",
    "style.css",
    "img/logo.png",
    "img/walls.js",
    "img/gta-logo.png",
    // LarpCity's logo (a small SVG), the icon of LarpCity and LarpCity Neo.
    "larpcity-logo.svg",
    // Darner's and ReVIctory's program icons, shown before either is installed (public/CREDITS.md).
    "darner-icon.png",
    "revictory-icon.png",
];

/// Whether `rel` (a path inside `ui\`) may go into the exe.
fn shipped(rel: &str) -> bool {
    if PAGE.contains(&rel) {
        return true;
    }
    if let Some(font) = rel.strip_prefix("fonts/") {
        return FONTS.contains(&font);
    }
    // Wallpapers from assets.ps1: img/wall-<n>.jpg.
    let wall = rel.strip_prefix("img/wall-").and_then(|r| r.strip_suffix(".jpg"));
    wall.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Every file below `dir`, as paths relative to `root` with forward slashes.
fn files(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(root, &path, out);
            continue;
        }
        let rel = path.strip_prefix(root).unwrap_or(&path);
        out.push(rel.to_string_lossy().replace('\\', "/"));
    }
}

fn check_page(ui: &Path) {
    println!("cargo:rerun-if-changed={}", ui.display());
    let mut all = Vec::new();
    files(ui, ui, &mut all);
    let mut foreign: Vec<&String> = all.iter().filter(|f| !shipped(f)).collect();
    if foreign.is_empty() {
        return;
    }
    foreign.sort();
    let list: Vec<&str> = foreign.iter().map(|f| f.as_str()).collect();
    panic!(
        "launcher\\ui holds files that must not be built into Kira: {}. Remove them (music and Hitmarker are \
         not shipped since P1), or add a file of Kira's own to PAGE in build.rs.",
        list.join(", ")
    );
}

fn main() {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    let icon = here.join("icons").join("icon.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    write_icon(&icon);
    check_page(&here.join("ui"));
    tauri_build::build();
}

/// The stand-in when the logo is missing: a 32x32 orange tile with a dark "K", one 32-bit BMP entry.
fn write_icon(path: &Path) {
    if path.is_file() {
        return;
    }
    const N: usize = 32;
    let mut pixels = Vec::with_capacity(N * N * 4);
    for row in (0..N).rev() {
        for col in 0..N {
            pixels.extend_from_slice(&icon_pixel(col, row, N));
        }
    }
    let mask = vec![0u8; N * 4]; // 32 bits a row, all shown
    let image_len = 40 + pixels.len() + mask.len();
    let mut ico = Vec::new();
    ico.extend_from_slice(&[0, 0, 1, 0, 1, 0]); // icon file, one image
    ico.extend_from_slice(&[N as u8, N as u8, 0, 0, 1, 0, 32, 0]);
    ico.extend_from_slice(&(image_len as u32).to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    ico.extend_from_slice(&40u32.to_le_bytes());
    ico.extend_from_slice(&(N as i32).to_le_bytes());
    ico.extend_from_slice(&((N * 2) as i32).to_le_bytes()); // colour + mask
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&[0; 24]);
    ico.extend_from_slice(&pixels);
    ico.extend_from_slice(&mask);
    if let Err(e) = std::fs::create_dir_all(path.parent().expect("icon has a folder")).and_then(|()| std::fs::write(path, &ico)) {
        panic!("writing {}: {e}", path.display());
    }
}

/// One pixel as BGRA; `row` counts from the top.
fn icon_pixel(col: usize, row: usize, n: usize) -> [u8; 4] {
    let (x, y) = (col as i32, row as i32);
    let edge = n as i32 - 1;
    let corner = |cx: i32, cy: i32| (x - cx).pow(2) + (y - cy).pow(2) > 36;
    let outside = (x < 6 && y < 6 && corner(6, 6))
        || (x > edge - 6 && y < 6 && corner(edge - 6, 6))
        || (x < 6 && y > edge - 6 && corner(6, edge - 6))
        || (x > edge - 6 && y > edge - 6 && corner(edge - 6, edge - 6));
    if outside {
        return [0, 0, 0, 0];
    }
    let in_letter = (7..=24).contains(&y)
        && ((9..=12).contains(&x) || {
            // Arms of the K from the stem's middle to the right corners.
            let d = (y - 16).abs();
            let arm = 12 + d;
            (arm..=arm + 4).contains(&x) && x <= 23
        });
    if in_letter { [0x0f, 0x0d, 0x0d, 0xff] } else { [0x00, 0x64, 0xff, 0xff] }
}
