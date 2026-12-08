//! The program icon of an installed runtime (darner.exe, victory.exe, larp.exe) as a PNG,
//! so the sidebar shows each runtime with its own icon instead of letters.

use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDIBits,
    GetObjectW,
};
use windows_sys::Win32::UI::Shell::SHDefExtractIconW;
use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

/// The first icon of `exe` at `size` pixels, as PNG bytes.
pub fn png_of(exe: &Path, size: u32) -> Result<Vec<u8>, String> {
    let (width, height, bgra) = pixels(exe, size)?;
    encode(width, height, &rgba(bgra))
}

/// The icon's colour pixels, top row first, as BGRA.
fn pixels(exe: &Path, size: u32) -> Result<(u32, u32, Vec<u8>), String> {
    let path: Vec<u16> = exe.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let mut icon: HICON = std::ptr::null_mut();
    // SAFETY: a NUL-terminated path; the icon is destroyed below.
    let result = unsafe { SHDefExtractIconW(path.as_ptr(), 0, 0, &mut icon, std::ptr::null_mut(), size) };
    if result != 0 || icon.is_null() {
        return Err(format!("{} has no icon.", exe.display()));
    }
    // SAFETY: a valid icon; its two bitmaps are copies we delete.
    unsafe {
        let mut info: ICONINFO = std::mem::zeroed();
        let read = if GetIconInfo(icon, &mut info) != 0 { colour_bits(info.hbmColor) } else { Err("no icon info".into()) };
        DeleteObject(info.hbmColor);
        DeleteObject(info.hbmMask);
        DestroyIcon(icon);
        read.map_err(|e| format!("The icon of {} could not be read: {e}", exe.display()))
    }
}

/// # Safety
/// `bitmap` is a bitmap handle or null.
unsafe fn colour_bits(bitmap: windows_sys::Win32::Graphics::Gdi::HBITMAP) -> Result<(u32, u32, Vec<u8>), String> {
    if bitmap.is_null() {
        return Err("a black and white icon".into());
    }
    unsafe {
        let mut bm: BITMAP = std::mem::zeroed();
        if GetObjectW(bitmap, size_of::<BITMAP>() as i32, (&mut bm as *mut BITMAP).cast()) == 0 {
            return Err("no bitmap size".into());
        }
        let (w, h) = (bm.bmWidth.max(0) as u32, bm.bmHeight.max(0) as u32);
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32), // top row first
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let mut buf = vec![0u8; (w * h * 4) as usize];
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        let rows = GetDIBits(dc, bitmap, 0, h, buf.as_mut_ptr().cast(), &mut bmi, DIB_RGB_COLORS);
        DeleteDC(dc);
        if rows != h as i32 {
            return Err("the pixels could not be copied".into());
        }
        Ok((w, h, buf))
    }
}

/// BGRA to RGBA. An old icon without an alpha channel (every alpha 0) is drawn fully opaque.
fn rgba(mut bgra: Vec<u8>) -> Vec<u8> {
    let no_alpha = bgra.as_chunks::<4>().0.iter().all(|p| p[3] == 0);
    for p in bgra.as_chunks_mut::<4>().0 {
        p.swap(0, 2);
        if no_alpha {
            p[3] = 255;
        }
    }
    bgra
}

fn encode(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| format!("PNG: {e}"))?;
    writer.write_image_data(rgba).map_err(|e| format!("PNG: {e}"))?;
    writer.finish().map_err(|e| format!("PNG: {e}"))?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_programs_icon_becomes_a_png() {
        // Windows' own Notepad has an icon on every Windows 11.
        let root = std::env::var_os("SystemRoot").map(std::path::PathBuf::from).unwrap();
        let png = png_of(&root.join("notepad.exe"), 64).unwrap();
        assert_eq!(&png[1..4], b"PNG");
        let (w, h, _) = pixels(&root.join("notepad.exe"), 64).unwrap();
        assert_eq!((w, h), (64, 64));
    }

    #[test]
    fn colours_are_swapped_and_a_missing_alpha_made_opaque() {
        assert_eq!(rgba(vec![1, 2, 3, 0, 4, 5, 6, 0]), [3, 2, 1, 255, 6, 5, 4, 255]);
        assert_eq!(rgba(vec![1, 2, 3, 0, 4, 5, 6, 9]), [3, 2, 1, 0, 6, 5, 4, 9]);
    }
}
