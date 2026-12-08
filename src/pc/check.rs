//! The Stats page's setup checks (Resizable BAR, graphics driver, RAM speed, free disk space,
//! game on an SSD). Moved from kira.exe's `pc-check` (`apps/darner/src/pccheck.rs`, P0) with
//! the same ids, verdicts and texts. Nothing is written.
//!
//! Why these four: on the RX 9070 XT test PC (2026-12-04) the game on an E: hard disk read
//! files in 7 ms against 0.17 ms on the C: SSD, with late textures and 2-3 s freezes; the
//! GPU upload heaps the AMD guard picks need a Resizable BAR; the pipeline cache, frame captures
//! (~6-10 GB each) and updates need room on the drive Kira keeps its folder on.

use std::path::{Component, Path, Prefix};

use super::hw::{Hardware, ResizableBar};
use super::specs::{self, RamSpeed};

/// How a check came out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    Ok,
    Warn,
    Bad,
}

impl Verdict {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Verdict::Ok => "ok",
            Verdict::Warn => "warn",
            Verdict::Bad => "bad",
        }
    }
}

/// One check's result, as one line.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Check {
    pub(crate) id: &'static str,
    pub(crate) verdict: Verdict,
    pub(crate) title: String,
    pub(crate) detail: String,
}

impl Check {
    fn new(id: &'static str, verdict: Verdict, title: impl Into<String>, detail: impl Into<String>) -> Check {
        Check { id, verdict, title: title.into(), detail: detail.into() }
    }

    pub(crate) fn verdict_word(&self) -> &'static str {
        self.verdict.word()
    }
}

/// Free space below this is a problem, below [`SPACE_WARN_GB`] a warning.
const SPACE_BAD_GB: u64 = 10;
const SPACE_WARN_GB: u64 = 30;
/// A driver older than this many days gets a warning.
const DRIVER_OLD_DAYS: i64 = 180;

/// Every check: `game` is the game's program, `home` Kira's folder.
pub(crate) fn checks(hw: &Hardware, game: Option<&Path>, home: Option<&Path>) -> Vec<Check> {
    let mut out = vec![bar(hw), driver(hw), ram_check(&specs::ram_speed())];
    out.extend(space(game, home));
    out.push(ssd(game));
    out
}

fn bar(hw: &Hardware) -> Check {
    bar_check(hw.rebar, &hw.rebar_why)
}

pub(crate) fn bar_check(state: ResizableBar, why: &str) -> Check {
    match state {
        ResizableBar::On => Check::new("rebar", Verdict::Ok, "Resizable BAR is on", why),
        ResizableBar::Off => Check::new(
            "rebar",
            Verdict::Bad,
            "Resizable BAR is off",
            format!("{why}. Turn on Smart Access Memory (Resizable BAR, Above 4G Decoding) in the BIOS."),
        ),
        ResizableBar::Unknown => Check::new("rebar", Verdict::Warn, "Resizable BAR is not known", why),
    }
}

/// The card's driver, from its entry in the registry.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Driver {
    /// AMD Software's own version ("26.11.2"), when the driver is AMD's.
    pub(crate) software: Option<String>,
    /// Windows' driver version ("32.0.21037.1004").
    pub(crate) version: String,
    /// The driver's date as days since 1970-01-01.
    pub(crate) date: Option<i64>,
    pub(crate) date_text: Option<String>,
}

fn driver(hw: &Hardware) -> Check {
    let Some(gpu) = &hw.gpu else {
        return Check::new("driver", Verdict::Warn, "No graphics card found", "Windows lists no card the game can use.");
    };
    driver_check(&gpu.name, read_driver(&gpu.name).as_ref(), today())
}

pub(crate) fn driver_check(card: &str, driver: Option<&Driver>, today: i64) -> Check {
    let Some(d) = driver else {
        return Check::new("driver", Verdict::Warn, format!("{card}: driver not found"), "The card's driver entry was not found in the registry.");
    };
    let title = match &d.software {
        Some(v) => format!("AMD Software {v}"),
        None => format!("Driver {}", d.version),
    };
    let dated = d.date_text.as_deref().map_or_else(String::new, |t| format!(", from {t}"));
    let detail = format!("{card}, driver {}{dated}", d.version);
    match d.date.map(|day| today - day) {
        Some(age) if age > DRIVER_OLD_DAYS => Check::new(
            "driver",
            Verdict::Warn,
            title,
            format!("{detail}. It is {} months old: a newer driver may run the game better.", age / 30),
        ),
        _ => Check::new("driver", Verdict::Ok, title, detail),
    }
}

/// The memory's speed against what its sticks are made for (Darner d91d8e4 + ebf846a + 3600356:
/// XMP/EXPO left off in the BIOS cost players about 2-3 fps).
pub(crate) fn ram_check(speed: &RamSpeed) -> Check {
    match *speed {
        RamSpeed::Unknown => Check::new("ram", Verdict::Warn, "RAM speed not known", "The firmware lists no memory sticks."),
        RamSpeed::NotChecked { running, sticks } => {
            let at = running.map_or_else(String::new, |v| format!(" at {v} MT/s"));
            Check::new(
                "ram",
                Verdict::Ok,
                format!("RAM: {sticks} {}{at}", if sticks == 1 { "stick" } else { "sticks" }),
                "Laptop memory or memory of another type: its speed is fixed, so it is not checked.",
            )
        }
        RamSpeed::Desktop { ddr, running, made_for, sticks } => {
            let kit = format!("DDR{ddr}, {sticks} {}", if sticks == 1 { "stick" } else { "sticks" });
            if speed.slow() {
                Check::new(
                    "ram",
                    Verdict::Warn,
                    format!("RAM runs at {running} MT/s, made for {made_for}"),
                    format!("{kit}. Turn on EXPO (AMD) or XMP (Intel) in the BIOS: players saw 2-3 fps more."),
                )
            } else {
                Check::new("ram", Verdict::Ok, format!("RAM runs at {running} MT/s"), format!("{kit}, made for {made_for} MT/s."))
            }
        }
    }
}

/// Days since 1970-01-01 of a calendar date (Howard Hinnant's `days_from_civil`).
pub(crate) fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// A `DriverDate` value ("11-18-2026", month-day-year) as days and as "2026-11-18".
pub(crate) fn driver_date(text: &str) -> Option<(i64, String)> {
    let mut parts = text.trim().split('-').map(|p| p.parse::<i64>().ok());
    let (month, day, year) = (parts.next()??, parts.next()??, parts.next()??);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || year < 1990 {
        return None;
    }
    Some((days_from_civil(year, month, day), format!("{year}-{month:02}-{day:02}")))
}

pub(crate) fn today() -> i64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    (secs / 86_400) as i64
}

/// The drive letter a path is on.
pub(crate) fn drive_of(path: &Path) -> Option<char> {
    match path.components().next()? {
        Component::Prefix(p) => match p.kind() {
            Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => Some((letter as char).to_ascii_uppercase()),
            _ => None,
        },
        _ => None,
    }
}

/// The game's drive and Kira's drive, each once.
fn space(game: Option<&Path>, home: Option<&Path>) -> Vec<Check> {
    let mut drives: Vec<(char, &'static str)> = Vec::new();
    for (path, what) in [(game, "the game"), (home, "Kira's folder")] {
        let Some(letter) = path.and_then(drive_of) else { continue };
        match drives.iter_mut().find(|(l, _)| *l == letter) {
            Some(entry) => entry.1 = "the game and Kira's folder",
            None => drives.push((letter, what)),
        }
    }
    drives
        .into_iter()
        .map(|(letter, what)| space_check(letter, what, free_space(letter)))
        .collect()
}

pub(crate) fn space_check(letter: char, what: &str, free: Option<(u64, u64)>) -> Check {
    let Some((free, total)) = free else {
        return Check::new("space", Verdict::Warn, format!("{letter}: free space not known"), format!("Drive {letter}: holds {what}."));
    };
    let gb = |b: u64| b / (1 << 30);
    let title = format!("{letter}: {} GB free of {} GB", gb(free), gb(total));
    let holds = format!("Holds {what}.");
    match gb(free) {
        g if g < SPACE_BAD_GB => Check::new("space", Verdict::Bad, title, format!("{holds} Under {SPACE_BAD_GB} GB: the pipeline cache, saves and updates can fail. Free some space.")),
        g if g < SPACE_WARN_GB => Check::new("space", Verdict::Warn, title, format!("{holds} Under {SPACE_WARN_GB} GB: frame captures and updates need room.")),
        _ => Check::new("space", Verdict::Ok, title, holds),
    }
}

/// What kind of drive the game is on.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Drive {
    Ssd { nvme: bool },
    HardDisk,
    Unknown(String),
}

fn ssd(game: Option<&Path>) -> Check {
    let Some(game) = game else {
        return Check::new("ssd", Verdict::Warn, "Game drive not checked", "No game program given.");
    };
    let Some(letter) = drive_of(game) else {
        return Check::new("ssd", Verdict::Warn, "Game drive not known", format!("{} is not on a drive letter.", game.display()));
    };
    ssd_check(letter, &drive_kind(letter))
}

pub(crate) fn ssd_check(letter: char, drive: &Drive) -> Check {
    match drive {
        Drive::Ssd { nvme: true } => Check::new("ssd", Verdict::Ok, format!("The game is on an NVMe SSD ({letter}:)"), "Fast reads: textures arrive in time."),
        Drive::Ssd { nvme: false } => Check::new("ssd", Verdict::Ok, format!("The game is on an SSD ({letter}:)"), "Fast reads: textures arrive in time."),
        Drive::HardDisk => Check::new(
            "ssd",
            Verdict::Bad,
            format!("The game is on a hard disk ({letter}:)"),
            "Reads take ~40x longer than on an SSD: late, blurry textures and freezes of 2-3 s. Move the game to an SSD.",
        ),
        Drive::Unknown(why) => Check::new("ssd", Verdict::Warn, format!("Drive {letter}: kind not known"), why.clone()),
    }
}

pub(crate) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// `(free for this user, total)` bytes on a drive.
pub(crate) fn free_space(letter: char) -> Option<(u64, u64)> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let root = wide(&format!("{letter}:\\"));
    let (mut free, mut total, mut all_free) = (0u64, 0u64, 0u64);
    // SAFETY: a NUL-terminated root and three numbers the call fills in.
    let ok = unsafe { GetDiskFreeSpaceExW(root.as_ptr(), &mut free, &mut total, &mut all_free) };
    (ok != 0).then_some((free, total))
}

/// A registry string under `HKEY_LOCAL_MACHINE`.
pub(crate) fn reg_string(key: &str, value: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    let (key, value) = (wide(key), wide(value));
    let mut out = [0u16; 512];
    let mut bytes = std::mem::size_of_val(&out) as u32;
    // SAFETY: NUL-terminated names and room for a string of 511 characters.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            out.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if status != 0 {
        return None;
    }
    let len = out.iter().position(|&c| c == 0).unwrap_or(out.len());
    Some(String::from_utf16_lossy(&out[..len]).trim().to_owned())
}

/// The display adapters' class key; each card has a numbered entry (`0000`, `0001`, ...).
const DISPLAY_CLASS: &str = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";

/// The driver of the card named `card`: the class entry whose `DriverDesc` is that name.
pub(crate) fn read_driver(card: &str) -> Option<Driver> {
    (0..32).find_map(|n| {
        let key = format!(r"{DISPLAY_CLASS}\{n:04}");
        let desc = reg_string(&key, "DriverDesc")?;
        if !desc.eq_ignore_ascii_case(card.trim()) {
            return None;
        }
        let dated = reg_string(&key, "DriverDate").and_then(|t| driver_date(&t));
        Some(Driver {
            software: reg_string(&key, "RadeonSoftwareVersion").filter(|v| !v.is_empty()),
            version: reg_string(&key, "DriverVersion").unwrap_or_else(|| "unknown".to_owned()),
            date: dated.as_ref().map(|d| d.0),
            date_text: dated.map(|d| d.1),
        })
    })
}

/// One `IOCTL_STORAGE_QUERY_PROPERTY` of the drive `letter` into `out`; the bytes returned.
fn storage_query(letter: char, property: i32, out: &mut [u8]) -> Result<u32, String> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
    use windows_sys::Win32::System::IO::DeviceIoControl;
    use windows_sys::Win32::System::Ioctl::{IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery, STORAGE_PROPERTY_QUERY};
    let name = wide(&format!(r"\\.\{letter}:"));
    // SAFETY: a NUL-terminated device name; no access asked, so no administrator rights needed.
    let handle = unsafe {
        CreateFileW(name.as_ptr(), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, std::ptr::null(), OPEN_EXISTING, 0, std::ptr::null_mut())
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(format!("drive {letter}: could not be opened ({})", std::io::Error::last_os_error()));
    }
    let query = STORAGE_PROPERTY_QUERY { PropertyId: property, QueryType: PropertyStandardQuery, AdditionalParameters: [0] };
    let mut got = 0u32;
    // SAFETY: the handle opened above, a query of ours and room for the answer.
    let ok = unsafe {
        DeviceIoControl(
            handle,
            IOCTL_STORAGE_QUERY_PROPERTY,
            (&raw const query).cast(),
            size_of::<STORAGE_PROPERTY_QUERY>() as u32,
            out.as_mut_ptr().cast(),
            out.len() as u32,
            &mut got,
            std::ptr::null_mut(),
        )
    };
    let failed = std::io::Error::last_os_error();
    // SAFETY: the handle opened above, closed once.
    unsafe { CloseHandle(handle) };
    if ok == 0 {
        return Err(format!("drive {letter}: Windows did not say its kind ({failed})"));
    }
    Ok(got)
}

/// SSD or hard disk, from the drive's seek penalty; NVMe from its bus type.
pub(crate) fn drive_kind(letter: char) -> Drive {
    use windows_sys::Win32::Storage::FileSystem::BusTypeNvme;
    use windows_sys::Win32::System::Ioctl::{
        DEVICE_SEEK_PENALTY_DESCRIPTOR, STORAGE_DEVICE_DESCRIPTOR, StorageDeviceProperty, StorageDeviceSeekPenaltyProperty,
    };
    let mut penalty = [0u8; size_of::<DEVICE_SEEK_PENALTY_DESCRIPTOR>()];
    let seeks = match storage_query(letter, StorageDeviceSeekPenaltyProperty, &mut penalty) {
        Ok(got) if got as usize >= penalty.len() => penalty[8] != 0,
        Ok(_) => return Drive::Unknown(format!("drive {letter}: a short answer about its kind")),
        Err(why) => return Drive::Unknown(why),
    };
    if seeks {
        return Drive::HardDisk;
    }
    // Room for the descriptor and the strings after it; only the bus type is read.
    let mut device = [0u8; 1024];
    let nvme = match storage_query(letter, StorageDeviceProperty, &mut device) {
        Ok(got) if got as usize >= size_of::<STORAGE_DEVICE_DESCRIPTOR>() => {
            // SAFETY: at least one whole descriptor was written; read unaligned from bytes.
            let desc = unsafe { std::ptr::read_unaligned(device.as_ptr().cast::<STORAGE_DEVICE_DESCRIPTOR>()) };
            desc.BusType == BusTypeNvme
        }
        _ => false,
    };
    Drive::Ssd { nvme }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_is_bad_when_off_and_a_warning_when_unknown() {
        assert_eq!(bar_check(ResizableBar::On, "16304 MB").verdict, Verdict::Ok);
        assert_eq!(bar_check(ResizableBar::Off, "256 MB").verdict, Verdict::Bad);
        assert_eq!(bar_check(ResizableBar::Unknown, "no Vulkan").verdict, Verdict::Warn);
    }

    #[test]
    fn slow_ram_is_a_warning_with_the_bios_setting_to_turn_on() {
        let on = ram_check(&RamSpeed::Desktop { ddr: 5, running: 6000, made_for: 6000, sticks: 2 });
        assert_eq!(on.verdict, Verdict::Ok);
        assert_eq!(on.title, "RAM runs at 6000 MT/s");
        assert_eq!(on.detail, "DDR5, 2 sticks, made for 6000 MT/s.");
        let off = ram_check(&RamSpeed::Desktop { ddr: 5, running: 4800, made_for: 6000, sticks: 2 });
        assert_eq!(off.verdict, Verdict::Warn);
        assert_eq!(off.title, "RAM runs at 4800 MT/s, made for 6000");
        assert!(off.detail.contains("EXPO") && off.detail.contains("XMP"), "{}", off.detail);
        let laptop = ram_check(&RamSpeed::NotChecked { running: Some(5600), sticks: 1 });
        assert_eq!((laptop.verdict, laptop.title.as_str()), (Verdict::Ok, "RAM: 1 stick at 5600 MT/s"));
        assert_eq!(ram_check(&RamSpeed::Unknown).verdict, Verdict::Warn);
    }

    #[test]
    fn driver_dates_are_month_day_year() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        let (days, text) = driver_date("11-18-2026").unwrap();
        assert_eq!(text, "2026-11-18");
        assert_eq!(days, days_from_civil(2026, 11, 18));
        assert_eq!(driver_date("18-11-2026"), None);
        assert_eq!(driver_date("nonsense"), None);
    }

    #[test]
    fn an_amd_driver_shows_its_software_version_and_warns_when_old() {
        let (day, text) = driver_date("11-18-2026").unwrap();
        let d = Driver {
            software: Some("26.11.2".into()),
            version: "32.0.21037.1004".into(),
            date: Some(day),
            date_text: Some(text),
        };
        let fresh = driver_check("AMD Radeon RX 9070 XT", Some(&d), day + 17);
        assert_eq!(fresh.verdict, Verdict::Ok);
        assert_eq!(fresh.title, "AMD Software 26.11.2");
        assert!(fresh.detail.contains("2026-11-18"));
        assert_eq!(driver_check("card", Some(&d), day + 200).verdict, Verdict::Warn);
        assert_eq!(driver_check("card", None, day).verdict, Verdict::Warn);
    }

    #[test]
    fn drive_letters_come_from_plain_and_verbatim_paths() {
        assert_eq!(drive_of(Path::new(r"C:\Games\game.exe")), Some('C'));
        assert_eq!(drive_of(Path::new(r"\\?\e:\Games")), Some('E'));
        assert_eq!(drive_of(Path::new(r"\\server\share\x")), None);
        assert_eq!(drive_of(Path::new("relative")), None);
    }

    #[test]
    fn free_space_is_bad_under_ten_and_a_warning_under_thirty_gigabytes() {
        let gb = 1u64 << 30;
        assert_eq!(space_check('C', "the game", Some((5 * gb, 900 * gb))).verdict, Verdict::Bad);
        assert_eq!(space_check('C', "the game", Some((20 * gb, 900 * gb))).verdict, Verdict::Warn);
        let ok = space_check('C', "the game", Some((216 * gb, 931 * gb)));
        assert_eq!((ok.verdict, ok.title.as_str()), (Verdict::Ok, "C: 216 GB free of 931 GB"));
        assert_eq!(space_check('C', "the game", None).verdict, Verdict::Warn);
    }

    #[test]
    fn a_hard_disk_is_bad_and_an_ssd_fine() {
        assert_eq!(ssd_check('E', &Drive::HardDisk).verdict, Verdict::Bad);
        assert_eq!(ssd_check('C', &Drive::Ssd { nvme: true }).title, "The game is on an NVMe SSD (C:)");
        assert_eq!(ssd_check('C', &Drive::Unknown("x".into())).verdict, Verdict::Warn);
    }
}
