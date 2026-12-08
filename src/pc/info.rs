//! The Stats page's PC details: the CPU, graphics card, memory sticks, motherboard, Windows,
//! pagefile, displays and drives, plus live readings (CPU clock, the card's temperature,
//! clocks, fan and power). Moved from kira.exe's `pc-check` (`apps/darner/src/pcinfo.rs`, P0)
//! with the same ids (`<group>.<key>`), verdicts and texts. Nothing is written, and nothing
//! names the user or the PC (no paths, no serial numbers, no volume labels), so "Copy as text"
//! can go into a bug report as is.
//!
//! Sources are Windows' own (registry, SMBIOS, the graphics kernel, display config, the
//! device tree); no maker library is loaded. Found on the RX 9070 XT test PC (2026-12-06):
//! - The card's PCIe link (`DEVPKEY_PciDevice_*`) reads PCIe 5.0 x16 on a B650 board whose
//!   slot runs 4.0: Radeon cards have a switch on the card, and Windows shows only the link
//!   between that switch and the GPU; the switch ports give no link values. So a card behind
//!   its own maker's switch says "not readable" instead of a wrong number.
//! - The graphics kernel's performance data (as Task Manager reads it) gives the temperature,
//!   memory clock, fan and power; the 3D engine's node gives the GPU clock.
//! - CPU temperature needs a kernel driver, which Kira does not install: "not available".

use std::path::Path;

use super::check::{self as pccheck, Drive};
use super::hw::{self as rig, Hardware};
use super::specs;

/// One detail line.
#[derive(Debug, PartialEq)]
pub(crate) struct Row {
    pub(crate) id: String,
    /// "ok", "warn" or "info".
    pub(crate) verdict: &'static str,
    pub(crate) label: String,
    pub(crate) value: String,
}

impl Row {
    fn info(id: impl Into<String>, label: impl Into<String>, value: impl Into<String>) -> Row {
        Row { id: id.into(), verdict: "info", label: label.into(), value: value.into() }
    }

    fn with(mut self, verdict: &'static str) -> Row {
        self.verdict = verdict;
        self
    }
}

const NOT_GIVEN: &str = "Not available: the driver does not report it";

/// Every detail, group by group.
pub(crate) fn details(hw: &Hardware, game: Option<&Path>, home: Option<&Path>) -> Vec<Row> {
    let mut out = cpu();
    out.extend(gpu(hw));
    out.extend(live());
    out.extend(memory(hw));
    out.extend(board());
    out.extend(windows(hw));
    out.extend(pagefile());
    out.extend(displays());
    out.extend(drives(game, home));
    out
}

/// The live readings: the CPU's clock now and the card's sensors.
pub(crate) fn live() -> Vec<Row> {
    let clock = specs::cpu_clock_now(std::time::Duration::from_millis(250));
    let mut out = vec![Row::info("live.cpuclock", "CPU clock", clock.map_or_else(|| NOT_GIVEN.to_owned(), |c| format!("{} MHz", grouped(c))))];
    out.extend(sensor_rows(rig::gpu_sensors().as_ref()));
    out
}

/// "2,970" for 2970.
pub(crate) fn grouped(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub(crate) fn sensor_rows(s: Option<&rig::GpuSensors>) -> Vec<Row> {
    let s = s.cloned().unwrap_or_default();
    // The clocks now only: the "most" the driver gives (2,520 MHz on the RX 9070 XT test PC)
    // is neither its game nor its boost clock (2,400 / 2,970), so it would only mislead.
    let clock = |now: Option<u32>| now.map_or_else(|| NOT_GIVEN.to_owned(), |n| format!("{} MHz", grouped(n)));
    let fan = match s.fan_rpm {
        Some(0) => "Stopped (the fans stand still while the card is cool)".to_owned(),
        Some(rpm) => format!("{} RPM", grouped(rpm)),
        None => NOT_GIVEN.to_owned(),
    };
    vec![
        Row::info("live.gputemp", "GPU temperature", s.temperature_c.map_or_else(|| NOT_GIVEN.to_owned(), |t| format!("{t:.0} °C"))),
        Row::info("live.gpuclock", "GPU clock", clock(s.clock_mhz)),
        Row::info("live.memclock", "Video memory clock", clock(s.memory_clock_mhz)),
        Row::info("live.fan", "Fan", fan),
        Row::info("live.power", "Power", s.power_percent.map_or_else(|| NOT_GIVEN.to_owned(), |p| format!("{p:.0} % of the card's limit"))),
    ]
}

const CPU_KEY: &str = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0";

fn cpu() -> Vec<Row> {
    let name = pccheck::reg_string(CPU_KEY, "ProcessorNameString").unwrap_or_else(|| "Unknown".to_owned());
    let mut out = vec![Row::info("cpu.name", "Processor", name.split_whitespace().collect::<Vec<_>>().join(" "))];
    if let Some(t) = topology() {
        out.push(Row::info("cpu.cores", "Cores", format!("{} cores, {} threads", t.cores, t.threads)));
        out.push(Row::info("cpu.cache", "L3 cache", l3_text(&t.l3_kb, name.contains("X3D"))));
    }
    if let Some(mhz) = reg_dword(HKLM, CPU_KEY, "~MHz").filter(|&m| m > 0) {
        out.push(Row::info("cpu.base", "Base clock", format!("{:.2} GHz", f64::from(mhz) / 1000.0)));
    }
    out.push(Row::info("cpu.temp", "CPU temperature", "Not available: Windows needs an extra driver to read it, which Kira does not install"));
    out
}

/// Cores, threads and the L3 caches (KB each) of the processors.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Topology {
    pub(crate) cores: u32,
    pub(crate) threads: u32,
    pub(crate) l3_kb: Vec<u32>,
}

/// "128 MB (96 + 32 MB, with 3D V-Cache)" for a dual-CCD X3D chip.
pub(crate) fn l3_text(l3_kb: &[u32], x3d: bool) -> String {
    let mb = |kb: u32| kb / 1024;
    let total: u32 = l3_kb.iter().map(|&k| mb(k)).sum();
    let mut text = format!("{total} MB");
    if l3_kb.len() > 1 {
        let parts: Vec<String> = l3_kb.iter().map(|&k| mb(k).to_string()).collect();
        text = format!("{text} ({} MB", parts.join(" + "));
        text.push_str(if x3d { ", with 3D V-Cache)" } else { ")" });
    } else if x3d {
        text.push_str(" (with 3D V-Cache)");
    }
    text
}

/// [`Topology`] from `GetLogicalProcessorInformationEx(RelationAll)`'s records: each starts
/// with its kind (0 core, 2 cache) and size; a core's group mask is at 32, a cache's level at
/// 8 and size at 12 (`winnt.h` layouts).
pub(crate) fn topology_of(data: &[u8]) -> Topology {
    let u32_at = |at: usize| data.get(at..at + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let mut t = Topology::default();
    let mut at = 0usize;
    while at + 8 <= data.len() {
        let (kind, size) = (u32_at(at), u32_at(at + 4) as usize);
        if size < 8 || at + size > data.len() {
            break;
        }
        match kind {
            0 => {
                t.cores += 1;
                let mask = data.get(at + 32..at + 40).map_or(0, |b| u64::from_le_bytes(b.try_into().unwrap_or([0; 8])));
                t.threads += mask.count_ones();
            }
            2 if data.get(at + 8) == Some(&3) => t.l3_kb.push(u32_at(at + 12) / 1024),
            _ => {}
        }
        at += size;
    }
    t
}

fn topology() -> Option<Topology> {
    use windows_sys::Win32::System::SystemInformation::{GetLogicalProcessorInformationEx, RelationAll};
    let mut len = 0u32;
    // SAFETY: a size query.
    unsafe { GetLogicalProcessorInformationEx(RelationAll, std::ptr::null_mut(), &mut len) };
    if len == 0 {
        return None;
    }
    // u64 cells keep the records' 8-byte alignment.
    let mut buf = vec![0u64; (len as usize).div_ceil(8)];
    // SAFETY: a buffer of at least `len` bytes.
    let ok = unsafe { GetLogicalProcessorInformationEx(RelationAll, buf.as_mut_ptr().cast(), &mut len) };
    if ok == 0 {
        return None;
    }
    // SAFETY: the u64 cells as the bytes the call wrote.
    let bytes = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), len as usize) };
    Some(topology_of(bytes)).filter(|t| t.cores > 0)
}

fn gpu(hw: &Hardware) -> Vec<Row> {
    let Some(card) = &hw.gpu else {
        return vec![Row::info("gpu.name", "Graphics card", "None found").with("warn")];
    };
    let mut out = vec![
        Row::info("gpu.name", "Graphics card", card.name.clone()),
        Row::info("gpu.vram", "Video memory", format!("{:.0} GB", card.dedicated_mb as f64 / 1024.0)),
    ];
    let driver = match pccheck::read_driver(&card.name) {
        Some(d) => {
            let software = d.software.as_deref().map_or_else(String::new, |v| format!("AMD Software {v}, "));
            let date = d.date_text.as_deref().map_or_else(String::new, |t| format!(", {t}"));
            format!("{software}driver {}{date}", d.version)
        }
        None => "Not found in the registry".to_owned(),
    };
    out.push(Row::info("gpu.driver", "Driver", driver));
    let state = match hw.rebar {
        rig::ResizableBar::On => "On",
        rig::ResizableBar::Off => "Off",
        rig::ResizableBar::Unknown => "Not known",
    };
    let bar = pccheck::bar_check(hw.rebar, &hw.rebar_why);
    out.push(Row::info("gpu.rebar", "Resizable BAR", format!("{state}, {}", hw.rebar_why)).with(bar.verdict_word()));
    out.push(Row::info("gpu.pcie", "PCIe link", link_text(pcie_link(&card.name))));
    let hags = match hw.hags {
        Some(true) => "On",
        Some(false) => "Off",
        None => "Not known",
    };
    out.push(Row::info("gpu.hags", "Hardware-accelerated GPU scheduling", hags));
    out
}

/// The card's PCIe link as Windows gives it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Link {
    /// Generation and lanes, now and most.
    Read { now: (u32, u32), most: (u32, u32) },
    /// The card sits behind a switch of its own maker: the inside link only.
    Hidden { inside: (u32, u32) },
    Unknown,
}

pub(crate) fn link_text(link: Link) -> String {
    let pcie = |(generation, lanes): (u32, u32)| format!("PCIe {generation}.0 x{lanes}");
    match link {
        Link::Read { now, most } if now == most => pcie(now),
        Link::Read { now, most } => format!("{} now, {} at most (the link slows down while the card idles)", pcie(now), pcie(most)),
        Link::Hidden { inside } => format!(
            "Not readable: the card's own switch hides the slot's link from Windows (inside the card: {})",
            pcie(inside)
        ),
        Link::Unknown => "Not known".to_owned(),
    }
}

/// The vendor id in a PCI device id (`PCI\VEN_1002&DEV_7550...`).
pub(crate) fn pci_vendor(id: &str) -> Option<&str> {
    let rest = id.strip_prefix("PCI\\VEN_")?;
    rest.get(..4)
}

/// `devpkey.h`: the device's driver description and its PCIe link values.
const DRIVER_DESC: (u128, u32) = (0xa8b865dd_2e3d_4094_ad97_e593a70c75d6, 4);
const LINK_KEY: u128 = 0x3ab22e31_8264_4b4e_9af5_a8d2d8e33e62;
const DISPLAY_CLASS_GUID: &str = "{4d36e968-e325-11ce-bfc1-08002be10318}";

fn dev_key((guid, pid): (u128, u32)) -> windows_sys::Win32::Foundation::DEVPROPKEY {
    windows_sys::Win32::Foundation::DEVPROPKEY { fmtid: windows_sys::core::GUID::from_u128(guid), pid }
}

/// A device property's raw bytes.
fn dev_property(node: u32, key: (u128, u32)) -> Option<Vec<u8>> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{CM_Get_DevNode_PropertyW, CR_SUCCESS};
    let key = dev_key(key);
    let (mut kind, mut buf) = (0u32, vec![0u8; 512]);
    let mut len = buf.len() as u32;
    // SAFETY: a key of ours, a buffer of `len` bytes.
    let status = unsafe { CM_Get_DevNode_PropertyW(node, &key, &mut kind, buf.as_mut_ptr(), &mut len, 0) };
    (status == CR_SUCCESS).then(|| {
        buf.truncate(len as usize);
        buf
    })
}

fn utf16_text(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|&c| u16::from_le_bytes(c)).take_while(|&u| u != 0).collect();
    String::from_utf16_lossy(&units)
}

fn dev_u32(node: u32, pid: u32) -> Option<u32> {
    let b = dev_property(node, (LINK_KEY, pid))?;
    Some(u32::from_le_bytes(b.get(..4)?.try_into().ok()?))
}

fn device_id(node: u32) -> Option<String> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{CM_Get_Device_IDW, CR_SUCCESS};
    let mut buf = [0u16; 256];
    // SAFETY: a buffer of 256 characters.
    let ok = unsafe { CM_Get_Device_IDW(node, buf.as_mut_ptr(), buf.len() as u32, 0) } == CR_SUCCESS;
    ok.then(|| String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(buf.len())]))
}

/// The present display devices' ids.
fn display_devices() -> Vec<String> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        CM_GETIDLIST_FILTER_CLASS, CM_GETIDLIST_FILTER_PRESENT, CM_Get_Device_ID_List_SizeW, CM_Get_Device_ID_ListW, CR_SUCCESS,
    };
    let filter = pccheck::wide(DISPLAY_CLASS_GUID);
    let flags = CM_GETIDLIST_FILTER_CLASS | CM_GETIDLIST_FILTER_PRESENT;
    let mut len = 0u32;
    // SAFETY: a NUL-terminated filter; a size query.
    if unsafe { CM_Get_Device_ID_List_SizeW(&mut len, filter.as_ptr(), flags) } != CR_SUCCESS || len == 0 {
        return Vec::new();
    }
    let mut buf = vec![0u16; len as usize];
    // SAFETY: a buffer of the size asked for.
    if unsafe { CM_Get_Device_ID_ListW(filter.as_ptr(), buf.as_mut_ptr(), len, flags) } != CR_SUCCESS {
        return Vec::new();
    }
    buf.split(|&c| c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy).collect()
}

/// The PCIe link of the card named `card`.
fn pcie_link(card: &str) -> Link {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{CM_Get_Parent, CM_LOCATE_DEVNODE_NORMAL, CM_Locate_DevNodeW, CR_SUCCESS};
    for id in display_devices() {
        let mut node = 0u32;
        let wide_id = pccheck::wide(&id);
        // SAFETY: a NUL-terminated device id.
        if unsafe { CM_Locate_DevNodeW(&mut node, wide_id.as_ptr(), CM_LOCATE_DEVNODE_NORMAL) } != CR_SUCCESS {
            continue;
        }
        let desc = dev_property(node, DRIVER_DESC).map(|b| utf16_text(&b)).unwrap_or_default();
        if !desc.trim().eq_ignore_ascii_case(card.trim()) {
            continue;
        }
        let (Some(now), Some(lanes), Some(most), Some(most_lanes)) = (dev_u32(node, 9), dev_u32(node, 10), dev_u32(node, 11), dev_u32(node, 12)) else {
            return Link::Unknown;
        };
        let mut parent = 0u32;
        // SAFETY: a node found above.
        let parent_id = (unsafe { CM_Get_Parent(&mut parent, node, 0) } == CR_SUCCESS).then(|| device_id(parent)).flatten();
        let own_switch = parent_id.as_deref().and_then(pci_vendor).is_some_and(|v| Some(v) == pci_vendor(&id));
        if own_switch {
            return Link::Hidden { inside: (most, most_lanes) };
        }
        return Link::Read { now: (now, lanes), most: (most, most_lanes) };
    }
    Link::Unknown
}

fn memory(hw: &Hardware) -> Vec<Row> {
    let sticks = specs::memory_sticks();
    let installed: u64 = sticks.iter().map(|s| u64::from(s.size_mb)).sum();
    let usable = hw.ram_mb as f64 / 1024.0;
    let total = if installed > 0 {
        format!("{} GB ({usable:.1} GB usable)", installed / 1024)
    } else {
        format!("{usable:.1} GB usable")
    };
    let speed = pccheck::ram_check(&specs::ram_speed());
    let mut out = vec![
        Row::info("ram.total", "Installed", total),
        Row::info("ram.speed", "Speed", speed.title.clone()).with(speed.verdict_word()),
    ];
    if let Some(n) = channels(&sticks) {
        out.push(Row::info("ram.channels", "Channels", if n == 2 { "2 (dual channel)".to_owned() } else { n.to_string() }));
    }
    for (i, s) in sticks.iter().enumerate() {
        out.push(Row::info(format!("ram.stick{}", i + 1), stick_label(i, s), stick_text(s)));
    }
    out
}

/// The channel letter in a bank name (`P0 CHANNEL A`).
pub(crate) fn channel_of(bank: &str) -> Option<char> {
    let upper = bank.to_ascii_uppercase();
    let at = upper.find("CHANNEL")?;
    upper[at + 7..].trim().chars().next().filter(char::is_ascii_alphanumeric)
}

/// How many channels the sticks fill, when the firmware names them.
pub(crate) fn channels(sticks: &[specs::MemoryStick]) -> Option<usize> {
    let mut seen: Vec<char> = sticks.iter().map(|s| channel_of(&s.bank)).collect::<Option<_>>()?;
    seen.sort_unstable();
    seen.dedup();
    (!seen.is_empty()).then_some(seen.len())
}

pub(crate) fn stick_label(i: usize, s: &specs::MemoryStick) -> String {
    match channel_of(&s.bank) {
        Some(c) => format!("Stick {} (channel {c})", i + 1),
        None if !s.slot.is_empty() => format!("Stick {} ({})", i + 1, s.slot),
        None => format!("Stick {}", i + 1),
    }
}

pub(crate) fn stick_text(s: &specs::MemoryStick) -> String {
    let mut parts = vec![format!("{} GB", s.size_mb / 1024)];
    if let Some(ddr) = s.ddr {
        parts[0].push_str(&format!(" DDR{ddr}"));
    }
    match (s.running, s.made_for) {
        (0, _) => {}
        (r, m) if m > r => parts.push(format!("{r} MT/s (made for {m})")),
        (r, _) => parts.push(format!("{r} MT/s")),
    }
    let name = [s.maker.as_str(), s.part.as_str()].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>().join(" ");
    if !name.is_empty() {
        parts.push(name);
    }
    parts.join(", ")
}

const BIOS_KEY: &str = r"HARDWARE\DESCRIPTION\System\BIOS";

fn board() -> Vec<Row> {
    let get = |v: &str| pccheck::reg_string(BIOS_KEY, v).filter(|s| !s.is_empty());
    let board = [get("BaseBoardManufacturer"), get("BaseBoardProduct")].into_iter().flatten().collect::<Vec<_>>().join(" ");
    let mut out = vec![Row::info("board.board", "Motherboard", if board.is_empty() { "Not known".to_owned() } else { board })];
    if let Some(version) = get("BIOSVersion") {
        let date = get("BIOSReleaseDate").and_then(|d| bios_date(&d)).map_or_else(String::new, |d| format!(", {d}"));
        out.push(Row::info("board.bios", "BIOS", format!("Version {version}{date}")));
    }
    out
}

/// "09/20/2025" as "2025-09-20".
pub(crate) fn bios_date(text: &str) -> Option<String> {
    let mut p = text.trim().split('/');
    let (m, d, y) = (p.next()?.parse::<u32>().ok()?, p.next()?.parse::<u32>().ok()?, p.next()?.parse::<u32>().ok()?);
    ((1..=12).contains(&m) && (1..=31).contains(&d) && y >= 1990).then(|| format!("{y}-{m:02}-{d:02}"))
}

const NT_KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

fn windows(hw: &Hardware) -> Vec<Row> {
    let product = pccheck::reg_string(NT_KEY, "ProductName").unwrap_or_else(|| "Windows".to_owned());
    let display = pccheck::reg_string(NT_KEY, "DisplayVersion").unwrap_or_default();
    let ubr = reg_dword(HKLM, NT_KEY, "UBR");
    let mut out = vec![Row::info("win.version", "Windows", windows_text(&product, &display, hw.windows_build, ubr))];
    // No value: Windows' default, on.
    let game_mode = reg_dword(HKCU, r"Software\Microsoft\GameBar", "AutoGameModeEnabled").is_none_or(|v| v != 0);
    out.push(Row::info("win.gamemode", "Game Mode", if game_mode { "On" } else { "Off" }));
    let integrity = match memory_integrity() {
        Some(true) => "On. It can cost some frame rate in games; it is turned off in Windows Security > Device security > Core isolation (less protection)",
        Some(false) => "Off",
        None => "Not known",
    };
    out.push(Row::info("win.hvci", "Memory integrity", integrity));
    out.push(Row::info("win.power", "Power plan", power_plan()));
    out
}

/// "Windows 11 Pro, 26H2, build 26300.10075": Windows 11 still calls itself "Windows 10" in
/// the registry's product name; build 22000 and later is Windows 11.
pub(crate) fn windows_text(product: &str, display: &str, build: Option<u32>, ubr: Option<u32>) -> String {
    let mut name = product.trim().to_owned();
    if build.is_some_and(|b| b >= 22_000) {
        name = name.replace("Windows 10", "Windows 11");
    }
    if !display.is_empty() {
        name = format!("{name}, {display}");
    }
    match (build, ubr) {
        (Some(b), Some(u)) => format!("{name}, build {b}.{u}"),
        (Some(b), None) => format!("{name}, build {b}"),
        _ => name,
    }
}

/// Memory integrity (HVCI) running now: the kernel's code integrity options, bit 0x400.
fn memory_integrity() -> Option<bool> {
    use windows_sys::Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemCodeIntegrityInformation};
    use windows_sys::Win32::System::WindowsProgramming::SYSTEM_CODEINTEGRITY_INFORMATION;
    let mut info = SYSTEM_CODEINTEGRITY_INFORMATION { Length: size_of::<SYSTEM_CODEINTEGRITY_INFORMATION>() as u32, CodeIntegrityOptions: 0 };
    let mut got = 0u32;
    // SAFETY: a structure of ours with its length set, as the class asks.
    let status = unsafe { NtQuerySystemInformation(SystemCodeIntegrityInformation, (&raw mut info).cast(), info.Length, &mut got) };
    (status == 0).then_some(info.CodeIntegrityOptions & 0x400 != 0)
}

/// The active power plan by its well-known id (the names Windows shows are in its own
/// language), else Windows' name for it.
fn power_plan() -> String {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::System::Power::{PowerGetActiveScheme, PowerReadFriendlyName};
    let mut guid = std::ptr::null_mut();
    // SAFETY: Windows allocates the id; freed below.
    if unsafe { PowerGetActiveScheme(std::ptr::null_mut(), &mut guid) } != 0 || guid.is_null() {
        return "Not known".to_owned();
    }
    // SAFETY: the id Windows returned.
    let id = unsafe { *guid };
    // The inverse of `GUID::from_u128`.
    let id = (u128::from(id.data1) << 96) | (u128::from(id.data2) << 80) | (u128::from(id.data3) << 64) | u128::from(u64::from_be_bytes(id.data4));
    let known = plan_name(id);
    let mut name = [0u16; 128];
    let mut len = std::mem::size_of_val(&name) as u32;
    // SAFETY: the scheme id and a buffer of `len` bytes.
    let read = unsafe { PowerReadFriendlyName(std::ptr::null_mut(), guid, std::ptr::null(), std::ptr::null(), name.as_mut_ptr().cast(), &mut len) };
    // SAFETY: allocated by PowerGetActiveScheme, freed once.
    unsafe { LocalFree(guid.cast()) };
    match known {
        Some(k) => k.to_owned(),
        None if read == 0 => String::from_utf16_lossy(&name[..name.iter().position(|&c| c == 0).unwrap_or(0)]),
        None => "Not known".to_owned(),
    }
}

pub(crate) fn plan_name(id: u128) -> Option<&'static str> {
    match id {
        0x381b4222_f694_41f0_9685_ff5bb260df2e => Some("Balanced"),
        0x8c5e7fda_e8bf_4a96_9a85_a6e23a8c635c => Some("High performance"),
        0xa1841308_3541_4fab_bc81_f71556f20b4a => Some("Power saver"),
        0xe9a42b02_d5df_448d_aa00_03f14749eb61 => Some("Ultimate Performance"),
        _ => None,
    }
}

/// ReVIctory's launcher asks for 32 GB or more (its rule lets 32,000 MB typed by hand pass):
/// with less, the commit limit runs out and the game can crash.
const PAGEFILE_MIN_MB: u64 = 32_000;

fn pagefile() -> Vec<Row> {
    let setting = reg_multi(HKLM, r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management", "PagingFiles");
    let managed = setting.as_ref().is_some_and(|lines| lines.iter().any(|l| managed_line(l)));
    let files: Vec<(char, u64)> = fixed_drives().into_iter().filter_map(|d| pagefile_size(d).map(|s| (d, s))).collect();
    let kinds: Vec<(char, Drive)> = files.iter().map(|&(d, _)| (d, pccheck::drive_kind(d))).collect();
    vec![pagefile_row(&files, &kinds, managed)]
}

/// A `PagingFiles` line Windows sizes itself: `?:\pagefile.sys` (all drives) or a size of `0 0`.
pub(crate) fn managed_line(line: &str) -> bool {
    let line = line.trim();
    line.starts_with("?:") || line.ends_with(" 0 0") || !line.contains(' ')
}

pub(crate) fn pagefile_row(files: &[(char, u64)], kinds: &[(char, Drive)], managed: bool) -> Row {
    if files.is_empty() {
        return Row::info("page.size", "Pagefile", "None. ReVIctory asks for 32 GB or more: without one the game can run out of memory and crash").with("warn");
    }
    let total_mb: u64 = files.iter().map(|&(_, b)| b >> 20).sum();
    let parts: Vec<String> = files
        .iter()
        .map(|&(d, b)| {
            let kind = kinds.iter().find(|(k, _)| *k == d).map_or("", |(_, kind)| drive_word(kind));
            let kind = if kind.is_empty() { String::new() } else { format!(" ({kind})") };
            format!("{} GB on {d}:{kind}", b >> 30)
        })
        .collect();
    let how = if managed { ", size managed by Windows" } else { "" };
    let text = format!("{}{how}", parts.join(", "));
    if total_mb < PAGEFILE_MIN_MB {
        return Row::info("page.size", "Pagefile", format!("{text}. ReVIctory asks for 32 GB or more: the game can run out of memory")).with("warn");
    }
    Row::info("page.size", "Pagefile", text).with("ok")
}

pub(crate) fn drive_word(kind: &Drive) -> &'static str {
    match kind {
        Drive::Ssd { nvme: true } => "NVMe SSD",
        Drive::Ssd { nvme: false } => "SSD",
        Drive::HardDisk => "hard disk",
        Drive::Unknown(_) => "",
    }
}

/// The size of a drive's `pagefile.sys` (open by Windows, so read from its directory entry).
fn pagefile_size(letter: char) -> Option<u64> {
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::Storage::FileSystem::{FindClose, FindFirstFileW, WIN32_FIND_DATAW};
    let path = pccheck::wide(&format!(r"{letter}:\pagefile.sys"));
    // SAFETY: plain data the call fills in.
    let mut data: WIN32_FIND_DATAW = unsafe { std::mem::zeroed() };
    // SAFETY: a NUL-terminated path and room for the entry.
    let find = unsafe { FindFirstFileW(path.as_ptr(), &mut data) };
    if find == INVALID_HANDLE_VALUE {
        return None;
    }
    // SAFETY: the search opened above, closed once.
    unsafe { FindClose(find) };
    Some((u64::from(data.nFileSizeHigh) << 32) | u64::from(data.nFileSizeLow))
}

fn fixed_drives() -> Vec<char> {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    use windows_sys::Win32::System::WindowsProgramming::DRIVE_FIXED;
    // SAFETY: no arguments.
    let mask = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|i| mask & (1 << i) != 0)
        .map(|i| char::from(b'A' + i))
        .filter(|&d| {
            let root = pccheck::wide(&format!(r"{d}:\"));
            // SAFETY: a NUL-terminated root.
            unsafe { GetDriveTypeW(root.as_ptr()) == DRIVE_FIXED }
        })
        .collect()
}

/// One active display: its name, mode, refresh rate and HDR state.
#[derive(Debug, PartialEq)]
pub(crate) struct Display {
    pub(crate) name: String,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) refresh: (u32, u32),
    pub(crate) main: bool,
    /// Some(on) when the display can do HDR; None when it cannot.
    pub(crate) hdr: Option<bool>,
}

pub(crate) fn hz_text((num, den): (u32, u32)) -> String {
    if den == 0 {
        return "refresh rate not known".to_owned();
    }
    let hz = f64::from(num) / f64::from(den);
    if (hz - hz.round()).abs() < 0.05 { format!("{:.0} Hz", hz.round()) } else { format!("{hz:.2} Hz") }
}

pub(crate) fn display_text(d: &Display) -> String {
    let hdr = match d.hdr {
        Some(true) => "HDR on",
        Some(false) => "HDR off",
        None => "no HDR",
    };
    let name = if d.name.is_empty() { String::new() } else { format!("{}, ", d.name) };
    let main = if d.main { " (main display)" } else { "" };
    format!("{name}{} x {}, {}, {hdr}{main}", d.width, d.height, hz_text(d.refresh))
}

fn displays() -> Vec<Row> {
    let found = active_displays();
    if found.is_empty() {
        return vec![Row::info("display.1", "Display", "Not known")];
    }
    found.iter().enumerate().map(|(i, d)| Row::info(format!("display.{}", i + 1), format!("Display {}", i + 1), display_text(d))).collect()
}

fn active_displays() -> Vec<Display> {
    use windows_sys::Win32::Devices::Display::{
        DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE, DISPLAYCONFIG_PATH_INFO, GetDisplayConfigBufferSizes,
        QDC_ONLY_ACTIVE_PATHS, QueryDisplayConfig,
    };
    let (mut paths, mut modes) = (0u32, 0u32);
    // SAFETY: counts into our own integers.
    if unsafe { GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut paths, &mut modes) } != 0 {
        return Vec::new();
    }
    // SAFETY: plain data (all zero is a valid value).
    let mut path: Vec<DISPLAYCONFIG_PATH_INFO> = vec![unsafe { std::mem::zeroed() }; paths as usize];
    // SAFETY: as above.
    let mut mode: Vec<DISPLAYCONFIG_MODE_INFO> = vec![unsafe { std::mem::zeroed() }; modes as usize];
    // SAFETY: arrays of the sizes asked for, and their lengths.
    if unsafe { QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut paths, path.as_mut_ptr(), &mut modes, mode.as_mut_ptr(), std::ptr::null_mut()) } != 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for p in &path[..paths as usize] {
        // SAFETY: without virtual modes asked for, the union holds the mode's index.
        let index = unsafe { p.sourceInfo.Anonymous.modeInfoIdx } as usize;
        let Some(m) = mode.get(index).filter(|m| m.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE) else { continue };
        // SAFETY: a source mode, as its type says.
        let source = unsafe { m.Anonymous.sourceMode };
        let r = p.targetInfo.refreshRate;
        out.push(Display {
            name: target_name(p),
            width: source.width,
            height: source.height,
            refresh: (r.Numerator, r.Denominator),
            main: source.position.x == 0 && source.position.y == 0,
            hdr: hdr_state(p),
        });
    }
    out
}

fn target_name(p: &windows_sys::Win32::Devices::Display::DISPLAYCONFIG_PATH_INFO) -> String {
    use windows_sys::Win32::Devices::Display::{DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, DISPLAYCONFIG_TARGET_DEVICE_NAME, DisplayConfigGetDeviceInfo};
    let mut name = DISPLAYCONFIG_TARGET_DEVICE_NAME::default();
    name.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME;
    name.header.size = size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32;
    name.header.adapterId = p.targetInfo.adapterId;
    name.header.id = p.targetInfo.id;
    // SAFETY: a request of its own size.
    if unsafe { DisplayConfigGetDeviceInfo(&mut name.header) } != 0 {
        return String::new();
    }
    let n = &name.monitorFriendlyDeviceName;
    String::from_utf16_lossy(&n[..n.iter().position(|&c| c == 0).unwrap_or(n.len())]).trim().to_owned()
}

/// HDR on the display (bits as `host/hdr.rs` reads them: 0 supported, 1 enabled, 2 wide colour
/// only, which is Windows' colour management on an SDR display, not HDR).
fn hdr_state(p: &windows_sys::Win32::Devices::Display::DISPLAYCONFIG_PATH_INFO) -> Option<bool> {
    use windows_sys::Win32::Devices::Display::{
        DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO, DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO, DisplayConfigGetDeviceInfo,
    };
    let mut colour = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO::default();
    colour.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO;
    colour.header.size = size_of::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>() as u32;
    colour.header.adapterId = p.targetInfo.adapterId;
    colour.header.id = p.targetInfo.id;
    // SAFETY: a request of its own size.
    if unsafe { DisplayConfigGetDeviceInfo(&mut colour.header) } != 0 {
        return None;
    }
    // SAFETY: the union's only member.
    let bits = unsafe { colour.Anonymous.value };
    let (supported, enabled, wide_only) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
    match (supported, enabled && !wide_only) {
        (_, true) => Some(true),
        (true, false) => Some(false),
        (false, false) => None,
    }
}

fn drives(game: Option<&Path>, home: Option<&Path>) -> Vec<Row> {
    let game_drive = game.and_then(pccheck::drive_of);
    let home_drive = home.and_then(pccheck::drive_of);
    fixed_drives()
        .into_iter()
        .map(|d| {
            let holds = match (game_drive == Some(d), home_drive == Some(d)) {
                (true, true) => "Holds the game and Kira's folder.",
                (true, false) => "Holds the game.",
                (false, true) => "Holds Kira's folder.",
                (false, false) => "",
            };
            Row::info(format!("drive.{}", d.to_ascii_lowercase()), format!("Drive {d}"), drive_text(&pccheck::drive_kind(d), pccheck::free_space(d), holds))
        })
        .collect()
}

pub(crate) fn drive_text(kind: &Drive, space: Option<(u64, u64)>, holds: &str) -> String {
    let mut parts = Vec::new();
    let word = drive_word(kind);
    parts.push(if word.is_empty() { "Kind not known".to_owned() } else { first_upper(word) });
    if let Some((free, total)) = space {
        parts.push(format!("{} GB, {} GB free", total >> 30, free >> 30));
    }
    let text = parts.join(", ");
    if holds.is_empty() { format!("{text}.") } else { format!("{text}. {holds}") }
}

fn first_upper(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().collect::<String>() + c.as_str())
}

const HKLM: windows_sys::Win32::System::Registry::HKEY = windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE;
const HKCU: windows_sys::Win32::System::Registry::HKEY = windows_sys::Win32::System::Registry::HKEY_CURRENT_USER;

fn reg_dword(root: windows_sys::Win32::System::Registry::HKEY, key: &str, value: &str) -> Option<u32> {
    use windows_sys::Win32::System::Registry::{RRF_RT_REG_DWORD, RegGetValueW};
    let (key, value) = (pccheck::wide(key), pccheck::wide(value));
    let (mut out, mut bytes) = (0u32, 4u32);
    // SAFETY: NUL-terminated names and room for a DWORD.
    let status = unsafe { RegGetValueW(root, key.as_ptr(), value.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&raw mut out).cast(), &mut bytes) };
    (status == 0).then_some(out)
}

/// A `REG_MULTI_SZ` value's lines.
fn reg_multi(root: windows_sys::Win32::System::Registry::HKEY, key: &str, value: &str) -> Option<Vec<String>> {
    use windows_sys::Win32::System::Registry::{RRF_RT_REG_MULTI_SZ, RegGetValueW};
    let (key, value) = (pccheck::wide(key), pccheck::wide(value));
    let mut out = [0u16; 1024];
    let mut bytes = std::mem::size_of_val(&out) as u32;
    // SAFETY: NUL-terminated names and room for 1024 characters.
    let status = unsafe { RegGetValueW(root, key.as_ptr(), value.as_ptr(), RRF_RT_REG_MULTI_SZ, std::ptr::null_mut(), out.as_mut_ptr().cast(), &mut bytes) };
    if status != 0 {
        return None;
    }
    let used = (bytes as usize / 2).min(out.len());
    Some(out[..used].split(|&c| c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stick(bank: &str, running: u32, made_for: u32) -> specs::MemoryStick {
        specs::MemoryStick {
            size_mb: 16384,
            ddr: Some(5),
            desktop: true,
            running,
            made_for,
            maker: "Corsair".into(),
            part: "CMK32GX5M2D6000C36".into(),
            slot: "DIMM 1".into(),
            bank: bank.into(),
        }
    }

    #[test]
    fn processor_records_give_cores_threads_and_l3() {
        let mut data = Vec::new();
        for _ in 0..2 {
            let mut core = vec![0u8; 48];
            core[0..4].copy_from_slice(&0u32.to_le_bytes());
            core[4..8].copy_from_slice(&48u32.to_le_bytes());
            core[32..40].copy_from_slice(&0b11u64.to_le_bytes());
            data.extend(core);
        }
        for kb in [96 * 1024u32, 32 * 1024] {
            let mut cache = vec![0u8; 48];
            cache[0..4].copy_from_slice(&2u32.to_le_bytes());
            cache[4..8].copy_from_slice(&48u32.to_le_bytes());
            cache[8] = 3;
            cache[12..16].copy_from_slice(&(kb * 1024).to_le_bytes());
            data.extend(cache);
        }
        let t = topology_of(&data);
        assert_eq!((t.cores, t.threads), (2, 4));
        assert_eq!(l3_text(&t.l3_kb, true), "128 MB (96 + 32 MB, with 3D V-Cache)");
        assert_eq!(l3_text(&[32 * 1024], false), "32 MB");
    }

    #[test]
    fn a_card_behind_its_own_switch_says_its_slot_link_is_not_readable() {
        assert_eq!(pci_vendor(r"PCI\VEN_1002&DEV_7550&SUBSYS_06451043"), Some("1002"));
        assert_eq!(pci_vendor(r"ACPI\PNP0A08"), None);
        assert!(link_text(Link::Hidden { inside: (5, 16) }).starts_with("Not readable"));
        assert_eq!(link_text(Link::Read { now: (4, 16), most: (4, 16) }), "PCIe 4.0 x16");
        assert!(link_text(Link::Read { now: (1, 16), most: (4, 16) }).contains("idles"));
    }

    #[test]
    fn sticks_show_their_channel_size_speed_and_part() {
        let kit = [stick("P0 CHANNEL A", 6000, 6000), stick("P0 CHANNEL B", 6000, 6000)];
        assert_eq!(channels(&kit), Some(2));
        assert_eq!(stick_label(0, &kit[0]), "Stick 1 (channel A)");
        assert_eq!(stick_text(&kit[0]), "16 GB DDR5, 6000 MT/s, Corsair CMK32GX5M2D6000C36");
        assert_eq!(stick_text(&stick("BANK 0", 4800, 6000)), "16 GB DDR5, 4800 MT/s (made for 6000), Corsair CMK32GX5M2D6000C36");
        assert_eq!(channels(&[stick("BANK 0", 1, 1)]), None);
        assert_eq!(stick_label(0, &stick("BANK 0", 1, 1)), "Stick 1 (DIMM 1)");
    }

    #[test]
    fn windows_11_is_named_so_and_dates_read_month_first() {
        assert_eq!(windows_text("Windows 10 Pro", "26H2", Some(26300), Some(10075)), "Windows 11 Pro, 26H2, build 26300.10075");
        assert_eq!(windows_text("Windows 10 Home", "22H2", Some(19045), None), "Windows 10 Home, 22H2, build 19045");
        assert_eq!(bios_date("09/20/2025").as_deref(), Some("2025-09-20"));
        assert_eq!(bios_date("20.09.2025"), None);
        assert_eq!(plan_name(0x381b4222_f694_41f0_9685_ff5bb260df2e), Some("Balanced"));
    }

    #[test]
    fn a_pagefile_under_32_gb_is_a_warning() {
        let gb = 1u64 << 30;
        let big = pagefile_row(&[('D', 40 * gb)], &[('D', Drive::HardDisk)], true);
        assert_eq!((big.verdict, big.value.as_str()), ("ok", "40 GB on D: (hard disk), size managed by Windows"));
        assert_eq!(pagefile_row(&[('C', 8 * gb)], &[('C', Drive::Ssd { nvme: true })], false).verdict, "warn");
        assert_eq!(pagefile_row(&[], &[], false).verdict, "warn");
        assert!(managed_line(r"?:\pagefile.sys"));
        assert!(managed_line(r"C:\pagefile.sys 0 0"));
        assert!(!managed_line(r"C:\pagefile.sys 16384 32768"));
    }

    #[test]
    fn displays_and_drives_read_plainly() {
        let d = Display { name: "Odyssey G5".into(), width: 2560, height: 1440, refresh: (143_998, 1000), main: true, hdr: Some(false) };
        assert_eq!(display_text(&d), "Odyssey G5, 2560 x 1440, 144 Hz, HDR off (main display)");
        assert_eq!(hz_text((60_000, 1001)), "59.94 Hz");
        let gb = 1u64 << 30;
        assert_eq!(drive_text(&Drive::Ssd { nvme: true }, Some((84 * gb, 782 * gb)), "Holds the game."), "NVMe SSD, 782 GB, 84 GB free. Holds the game.");
        assert_eq!(drive_text(&Drive::HardDisk, None, ""), "Hard disk.");
    }

    #[test]
    fn live_readings_say_not_available_instead_of_zero() {
        let rows = sensor_rows(None);
        assert_eq!(rows.len(), 5);
        assert!(rows.iter().all(|r| r.value.starts_with("Not available")), "{rows:?}");
        let s = rig::GpuSensors { temperature_c: Some(52.4), clock_mhz: Some(2450), max_clock_mhz: Some(2970), fan_rpm: Some(0), ..Default::default() };
        let rows = sensor_rows(Some(&s));
        assert_eq!(rows[0].value, "52 °C");
        assert_eq!(rows[1].value, "2,450 MHz");
        assert!(rows[3].value.starts_with("Stopped"));
        assert_eq!(grouped(1_234_567), "1,234,567");
    }
}
