//! The graphics card's maker, from Windows' own list of display adapters (the PCI vendor id in
//! each adapter's device id, as `PCI\VEN_1002&DEV_7550...`). It picks a runtime's AMD or NVIDIA
//! build (Original CNF) and which CNF the CNF page recommends. No maker library is loaded.

use std::sync::OnceLock;

use serde::Serialize;
use windows_sys::Win32::Graphics::Gdi::{DISPLAY_DEVICE_PRIMARY_DEVICE, DISPLAY_DEVICEW, EnumDisplayDevicesW};

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Maker {
    Amd,
    Nvidia,
    Intel,
}

/// The maker named by a device id's PCI vendor id.
pub fn maker_of(device_id: &str) -> Option<Maker> {
    let id = device_id.to_ascii_uppercase();
    if id.contains("VEN_1002") {
        return Some(Maker::Amd);
    }
    if id.contains("VEN_10DE") {
        return Some(Maker::Nvidia);
    }
    if id.contains("VEN_8086") {
        return Some(Maker::Intel);
    }
    None
}

/// The maker of the adapter that drives the main display, else of the first known adapter;
/// asked once per launcher run.
pub fn maker() -> Option<Maker> {
    static FOUND: OnceLock<Option<Maker>> = OnceLock::new();
    *FOUND.get_or_init(|| {
        let adapters = adapters();
        let primary = adapters.iter().find(|(_, main)| *main).and_then(|(id, _)| maker_of(id));
        primary.or_else(|| adapters.iter().find_map(|(id, _)| maker_of(id)))
    })
}

/// Each display adapter's device id and whether it drives the main display.
fn adapters() -> Vec<(String, bool)> {
    let mut found = Vec::new();
    for index in 0..16 {
        let mut device = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        // SAFETY: `device` is a writable DISPLAY_DEVICEW with `cb` set; a null device name lists adapters.
        let ok = unsafe { EnumDisplayDevicesW(std::ptr::null(), index, &mut device, 0) };
        if ok == 0 {
            break;
        }
        let end = device.DeviceID.iter().position(|&c| c == 0).unwrap_or(device.DeviceID.len());
        let id = String::from_utf16_lossy(&device.DeviceID[..end]);
        found.push((id, device.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE != 0));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_vendor_id_names_the_maker() {
        assert_eq!(maker_of(r"PCI\VEN_1002&DEV_7550&SUBSYS_24121EAE&REV_C0"), Some(Maker::Amd));
        assert_eq!(maker_of(r"pci\ven_10de&dev_2684"), Some(Maker::Nvidia));
        assert_eq!(maker_of(r"PCI\VEN_8086&DEV_56A0"), Some(Maker::Intel));
        assert_eq!(maker_of(r"ROOT\BasicDisplay"), None);
        assert_eq!(maker_of(""), None);
    }
}
