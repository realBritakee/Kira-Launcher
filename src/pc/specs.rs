//! The memory sticks and their speed (from the firmware's SMBIOS tables) and the CPU's clock
//! now (the processor's performance against its base clock, as Task Manager reads it). Moved
//! from darner-gpu's `host/specs.rs` (P0): only what the PC check uses, same rules and tests.

use std::sync::{Mutex, OnceLock};

use super::check::wide;

const CPU_KEY: &str = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0";

fn registry_dword(key: &str, value: &str) -> Option<u32> {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
    let (key, value) = (wide(key), wide(value));
    let mut out = 0u32;
    let mut bytes = 4u32;
    // SAFETY: NUL-terminated names and room for a DWORD.
    let status = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), value.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&raw mut out).cast(), &mut bytes)
    };
    (status == 0).then_some(out)
}

/// The firmware's SMBIOS tables, with their 8-byte header.
fn smbios_tables() -> Option<Vec<u8>> {
    use windows_sys::Win32::System::SystemInformation::{GetSystemFirmwareTable, RSMB};
    // SAFETY: a size query, then a buffer of that size.
    let size = unsafe { GetSystemFirmwareTable(RSMB, 0, std::ptr::null_mut(), 0) };
    if size < 8 {
        return None;
    }
    let mut data = vec![0u8; size as usize];
    // SAFETY: as above.
    let got = unsafe { GetSystemFirmwareTable(RSMB, 0, data.as_mut_ptr(), size) };
    data.truncate(got.min(size) as usize);
    Some(data)
}

/// One filled memory slot (SMBIOS type 17).
#[derive(Clone, Debug, Default, PartialEq)]
struct Stick {
    /// Memory type (0x1A DDR4, 0x22 DDR5) and form factor (0x09 DIMM, 0x0D SO-DIMM).
    kind: u8,
    form: u8,
    /// The speed the stick reports and the one it runs at, in MT/s (0: not given).
    rated: u32,
    configured: u32,
    part: String,
    /// Size in MB, maker, slot and bank names.
    size_mb: u32,
    maker: String,
    slot: String,
    bank: String,
}

/// One filled memory slot as the PC details show it (no serial number).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryStick {
    pub size_mb: u32,
    /// 4 or 5 for DDR4 / DDR5, else none.
    pub ddr: Option<u8>,
    /// Desktop stick (DIMM), not a laptop or soldered one.
    pub desktop: bool,
    /// The speed it runs at, and the one it is made for (part number or firmware), in MT/s; 0: not given.
    pub running: u32,
    pub made_for: u32,
    pub maker: String,
    pub part: String,
    pub slot: String,
    pub bank: String,
}

/// This PC's memory sticks, read from the firmware each call.
pub fn memory_sticks() -> Vec<MemoryStick> {
    let Some(tables) = smbios_tables() else { return Vec::new() };
    sticks(tables.get(8..).unwrap_or_default())
        .into_iter()
        .map(|s| MemoryStick {
            size_mb: s.size_mb,
            ddr: match s.kind {
                DDR4 => Some(4),
                DDR5 => Some(5),
                _ => None,
            },
            desktop: s.form == DIMM,
            running: s.configured,
            made_for: part_speed(&s.part).unwrap_or(0).max(s.rated),
            maker: s.maker,
            part: s.part,
            slot: s.slot,
            bank: s.bank,
        })
        .collect()
}

/// SMBIOS type 17's size field (0x0C) in MB: bit 15 means KB, 0x7FFF means "see 0x1C".
fn stick_size_mb(short: u32, extended: u32) -> u32 {
    match short {
        0x7FFF => extended & 0x7FFF_FFFF,
        v if v & 0x8000 != 0 => (v & 0x7FFF) / 1024,
        v => v,
    }
}

const DDR4: u8 = 0x1A;
const DDR5: u8 = 0x22;
const DIMM: u8 = 0x09;

/// The filled memory slots in `tables` (after the 8-byte header).
fn sticks(tables: &[u8]) -> Vec<Stick> {
    let word = |s: &[u8], at: usize| s.get(at..at + 2).map_or(0, |b| u32::from(u16::from_le_bytes([b[0], b[1]])));
    let dword = |s: &[u8], at: usize| s.get(at..at + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let mut out = Vec::new();
    let mut at = 0usize;
    while at + 4 <= tables.len() {
        let (kind, length) = (tables[at], usize::from(tables[at + 1]));
        if length < 4 || at + length > tables.len() {
            break;
        }
        // The strings after the formatted part, each NUL-ended, the set ended by a second NUL.
        let mut end = at + length;
        while end + 1 < tables.len() && !(tables[end] == 0 && tables[end + 1] == 0) {
            end += 1;
        }
        let strings = &tables[at + length..end.min(tables.len())];
        let s = &tables[at..at + length];
        if kind == 17 {
            let size = word(s, 0x0C);
            if size != 0 && size != 0xFFFF && s.len() > 0x1A {
                // 0xFFFF: the speed is in the extended field (SMBIOS 3.3).
                let speed = |short: usize, long: usize| match word(s, short) {
                    0xFFFF => dword(s, long),
                    v => v,
                };
                let text = |at: usize| match s.get(at).copied().unwrap_or(0) {
                    0 => String::new(),
                    n => strings
                        .split(|&b| b == 0)
                        .nth(usize::from(n) - 1)
                        .map(|b| String::from_utf8_lossy(b).trim().to_owned())
                        .unwrap_or_default(),
                };
                out.push(Stick {
                    kind: s[0x12],
                    form: s[0x0E],
                    rated: speed(0x15, 0x54),
                    configured: if s.len() >= 0x22 { speed(0x20, 0x58) } else { 0 },
                    part: text(0x1A),
                    size_mb: stick_size_mb(size, dword(s, 0x1C)),
                    maker: text(0x17),
                    slot: text(0x10),
                    bank: text(0x11),
                });
            }
        }
        if kind == 127 {
            break;
        }
        at = end + 2;
    }
    out
}

/// The speed (MT/s) a stick's part number says it is made for, where the maker writes it
/// there: G.Skill `F5-6000J3038F16G`, Corsair `CMK32GX4M2E3200C16`, TeamGroup
/// `FF3D516G6000HC38A`, Kingston Fury `KF560C36BBE-16` (gen, then hundreds), Crucial
/// Ballistix `BL2K8G36C16U4B` (hundreds before the CAS latency).
fn part_speed(part: &str) -> Option<u32> {
    let p = part.to_ascii_uppercase();
    let b = p.as_bytes();
    let plausible = |v: u32| (2400..=10000).contains(&v);
    let digits = |from: usize, n: usize| -> Option<u32> {
        let d = b.get(from..from + n)?;
        d.iter().all(u8::is_ascii_digit).then(|| d.iter().fold(0u32, |a, &c| a * 10 + u32::from(c - b'0')))
    };
    let hundreds = |v: u32| match v {
        26 => 2666,
        29 => 2933,
        34 => 3466,
        v => v * 100,
    };
    let mut best = None::<u32>;
    let mut take = |v: u32| {
        if plausible(v) {
            best = Some(best.map_or(v, |b| b.max(v)));
        }
    };
    // Non-hundred DDR4 XMP speeds (`3333`, `3733`) only in documented G.Skill (`F4-3733C17...`)
    // and Corsair (`CM...GX4M...3333C16...`) rate fields, not arbitrary SKU digits.
    let ddr4_vendor_rate = |i: usize, v: u32| {
        matches!(v, 3333 | 3733)
            && b.get(i + 4) == Some(&b'C')
            && digits(i + 5, 2).is_some()
            && b.get(i + 7).is_none_or(|c| !c.is_ascii_digit())
            && ((i == 3 && p.starts_with("F4-"))
                || (i >= 4
                    && p.starts_with("CM")
                    && b[i - 1].is_ascii_alphabetic()
                    && b[..i].windows(4).any(|w| w == b"GX4M")))
    };
    // Four digits standing alone (not part of a longer number).
    for i in 0..b.len() {
        let alone = (i == 0 || !b[i - 1].is_ascii_digit()) && b.get(i + 4).is_none_or(|c| !c.is_ascii_digit());
        if alone
            && let Some(v) = digits(i, 4)
            && (v % 100 == 0 || matches!(v, 2666 | 2933 | 3466 | 4266) || ddr4_vendor_rate(i, v))
        {
            take(v);
        }
    }
    // Kingston Fury: KF + gen (4 or 5) + two digits.
    if let Some(at) = p.find("KF")
        && matches!(b.get(at + 2), Some(b'4' | b'5'))
        && let Some(v) = digits(at + 3, 2)
        && b.get(at + 5).is_none_or(|c| !c.is_ascii_digit())
    {
        take(hundreds(v));
    }
    // Crucial Ballistix: two digits, then C and the latency (BL...G36C16...).
    if p.starts_with("BL") {
        for i in 1..b.len() {
            if b[i - 1] == b'G'
                && let Some(v) = digits(i, 2)
                && b.get(i + 2) == Some(&b'C')
                && digits(i + 3, 2).is_some()
            {
                take(hundreds(v));
            }
        }
    }
    best
}

/// The memory's speed as the PC check shows it. The game copies a lot of memory each frame, so
/// XMP or EXPO left off in the BIOS costs frame rate: players saw 2-3 fps (Darner d91d8e4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RamSpeed {
    /// The firmware lists no filled memory slots.
    Unknown,
    /// Laptop memory (SO-DIMM, soldered), sticks of another type, or no speed given: not judged.
    NotChecked { running: Option<u32>, sticks: usize },
    /// Desktop DDR4/DDR5: the speed it runs at and the speed its sticks are made for, in MT/s.
    Desktop { ddr: u8, running: u32, made_for: u32, sticks: usize },
}

impl RamSpeed {
    /// Desktop memory running well under its sticks' speed: XMP or EXPO is off.
    pub fn slow(&self) -> bool {
        // 200 MT/s of slack: boards round (3466 for 3600), and small gaps are not worth a note.
        matches!(*self, RamSpeed::Desktop { running, made_for, .. } if made_for >= running + 200)
    }
}

/// [`RamSpeed`] of this PC's memory sticks, read from the firmware each call.
pub fn ram_speed() -> RamSpeed {
    match smbios_tables() {
        Some(tables) => ram_speed_of(&sticks(tables.get(8..).unwrap_or_default())),
        None => RamSpeed::Unknown,
    }
}

/// [`RamSpeed`] of the sticks found.
fn ram_speed_of(sticks: &[Stick]) -> RamSpeed {
    if sticks.is_empty() {
        return RamSpeed::Unknown;
    }
    // The slowest stick's speed is the one they all run at.
    let running = sticks.iter().map(|s| s.configured).filter(|&v| v > 0).min();
    let desktop = sticks.iter().all(|s| s.form == DIMM && matches!(s.kind, DDR4 | DDR5));
    let Some(running) = running.filter(|_| desktop) else {
        return RamSpeed::NotChecked { running, sticks: sticks.len() };
    };
    // What all of them are made for: the lowest any one of them says.
    let made_for = sticks.iter().map(|s| part_speed(&s.part).unwrap_or(0).max(s.rated)).min().unwrap_or(0);
    let ddr = if sticks[0].kind == DDR5 { 5 } else { 4 };
    RamSpeed::Desktop { ddr, running, made_for: made_for.max(running), sticks: sticks.len() }
}

/// The processors' performance now against their base clock, in percent
/// (`\Processor Information(_Total)\% Processor Performance`); none at the
/// first call, which starts the count.
fn performance() -> Option<f64> {
    use windows_sys::Win32::System::Performance::{
        PDH_FMT_COUNTERVALUE, PDH_FMT_DOUBLE, PdhAddEnglishCounterW, PdhCollectQueryData, PdhGetFormattedCounterValue, PdhOpenQueryW,
    };
    struct Query(usize, usize);
    static QUERY: OnceLock<Option<Mutex<Query>>> = OnceLock::new();
    let query = QUERY.get_or_init(|| {
        let (mut q, mut c) = (std::ptr::null_mut(), std::ptr::null_mut());
        let path = wide("\\Processor Information(_Total)\\% Processor Performance");
        // SAFETY: room for the handles; a NUL-terminated path.
        unsafe {
            if PdhOpenQueryW(std::ptr::null(), 0, &mut q) != 0 || PdhAddEnglishCounterW(q, path.as_ptr(), 0, &mut c) != 0 {
                return None;
            }
            PdhCollectQueryData(q);
        }
        Some(Mutex::new(Query(q as usize, c as usize)))
    });
    let q = query.as_ref()?.lock().ok()?;
    let mut value = PDH_FMT_COUNTERVALUE::default();
    // SAFETY: the query's own handles, kept for the process's life.
    unsafe {
        if PdhCollectQueryData(q.0 as _) != 0 {
            return None;
        }
        if PdhGetFormattedCounterValue(q.1 as _, PDH_FMT_DOUBLE, std::ptr::null_mut(), &mut value) != 0 || value.CStatus > 1 {
            return None;
        }
        Some(value.Anonymous.doubleValue)
    }
}

/// The CPU's clock now in MHz: two samples of the processors' performance `wait` apart, times
/// the base clock, as Task Manager shows it.
pub fn cpu_clock_now(wait: std::time::Duration) -> Option<u32> {
    let base = registry_dword(CPU_KEY, "~MHz").unwrap_or(0);
    performance();
    std::thread::sleep(wait);
    let percent = performance()?;
    (base > 0 && percent > 0.0).then(|| (f64::from(base) * percent / 100.0).round() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_numbers_say_their_speed() {
        assert_eq!(part_speed("F5-6000J3038F16G"), Some(6000));
        assert_eq!(part_speed("F4-3600C16-16GTZNC"), Some(3600));
        assert_eq!(part_speed("CMK32GX4M2E3200C16"), Some(3200));
        assert_eq!(part_speed("CMH32GX5M2B6000C30"), Some(6000));
        assert_eq!(part_speed("FF3D516G6000HC38ABK"), Some(6000));
        assert_eq!(part_speed("KF560C36BBE-16"), Some(6000));
        assert_eq!(part_speed("KF432C16BB/8"), Some(3200));
        assert_eq!(part_speed("KF426C16BB/8"), Some(2666));
        assert_eq!(part_speed("BL2K8G36C16U4B"), Some(3600));
        // No speed in it: Samsung, SK hynix, Micron OEM sticks, Kingston ValueRAM.
        assert_eq!(part_speed("M378A2K43EB1-CWE"), None);
        assert_eq!(part_speed("HMCG88AGBUA081N"), None);
        assert_eq!(part_speed("MTC8C1084S1UC48BA1"), None);
        assert_eq!(part_speed("KVR32N22S8/8"), None);
        assert_eq!(part_speed(""), None);
    }

    fn stick(kind: u8, form: u8, rated: u32, configured: u32, part: &str) -> Stick {
        Stick { kind, form, rated, configured, part: part.to_owned(), ..Stick::default() }
    }

    /// Desktop memory running well under its sticks' speed, as (running, made for) in MT/s.
    fn slow_sticks(sticks: &[Stick]) -> Option<(u32, u32)> {
        match ram_speed_of(sticks) {
            speed @ RamSpeed::Desktop { running, made_for, .. } if speed.slow() => Some((running, made_for)),
            _ => None,
        }
    }

    #[test]
    fn slow_desktop_memory_is_found() {
        // XMP off: a 6000 kit at its 4800 JEDEC speed.
        let off = [stick(DDR5, DIMM, 4800, 4800, "F5-6000J3038F16G"), stick(DDR5, DIMM, 4800, 4800, "F5-6000J3038F16G")];
        assert_eq!(slow_sticks(&off), Some((4800, 6000)));
        // XMP on.
        let on = [stick(DDR5, DIMM, 4800, 6000, "F5-6000J3038F16G"), stick(DDR5, DIMM, 4800, 6000, "F5-6000J3038F16G")];
        assert_eq!(slow_sticks(&on), None);
        // A board rounding 3600 to 3466 is not worth a note.
        assert_eq!(slow_sticks(&[stick(DDR4, DIMM, 2133, 3466, "F4-3600C16-16GTZNC")]), None);
        // OEM sticks with nothing in the name, at their own speed.
        assert_eq!(slow_sticks(&[stick(DDR4, DIMM, 3200, 3200, "M378A2K43EB1-CWE")]), None);
        // Firmware that reports the rated speed itself.
        assert_eq!(slow_sticks(&[stick(DDR4, DIMM, 3200, 2133, "")]), Some((2133, 3200)));
        // Mixed kits: the slowest stick's rating counts.
        let mixed = [stick(DDR4, DIMM, 2133, 2133, "F4-3600C16-16GTZNC"), stick(DDR4, DIMM, 2133, 2133, "M378A2K43EB1-CWE")];
        assert_eq!(slow_sticks(&mixed), None);
        // Laptops (SO-DIMM, soldered LPDDR) are left alone.
        assert_eq!(slow_sticks(&[stick(DDR5, 0x0D, 4800, 4800, "KF560S40IB-16")]), None);
        assert_eq!(slow_sticks(&[stick(0x23, 0x0B, 6400, 6400, "")]), None);
        assert_eq!(slow_sticks(&[]), None);
    }

    #[test]
    fn the_pc_check_gets_the_speed_of_every_kind_of_memory() {
        let kit = [stick(DDR5, DIMM, 4800, 6000, "F5-6000J3038F16G"), stick(DDR5, DIMM, 4800, 6000, "F5-6000J3038F16G")];
        let on = ram_speed_of(&kit);
        assert_eq!(on, RamSpeed::Desktop { ddr: 5, running: 6000, made_for: 6000, sticks: 2 });
        assert!(!on.slow());
        let off = ram_speed_of(&[stick(DDR4, DIMM, 2133, 2133, "F4-3600C16-16GTZNC")]);
        assert_eq!(off, RamSpeed::Desktop { ddr: 4, running: 2133, made_for: 3600, sticks: 1 });
        assert!(off.slow());
        // A stick that says less than it runs at: made for at least what it runs at.
        assert_eq!(
            ram_speed_of(&[stick(DDR4, DIMM, 2133, 3200, "M378A2K43EB1-CWE")]),
            RamSpeed::Desktop { ddr: 4, running: 3200, made_for: 3200, sticks: 1 }
        );
        assert_eq!(
            ram_speed_of(&[stick(DDR5, 0x0D, 4800, 4800, "KF560S40IB-16")]),
            RamSpeed::NotChecked { running: Some(4800), sticks: 1 }
        );
        assert_eq!(ram_speed_of(&[stick(DDR5, DIMM, 0, 0, "")]), RamSpeed::NotChecked { running: None, sticks: 1 });
        assert_eq!(ram_speed_of(&[]), RamSpeed::Unknown);
    }

    #[test]
    fn non_round_ddr4_xmp_part_numbers_are_found() {
        // Real Corsair and G.Skill DDR4 kits whose XMP rate is not a multiple of 100.
        for (part, rate) in [("CMK16GX4M2B3333C16", 3333), ("F4-3733C17D-16GTZA", 3733)] {
            assert_eq!(part_speed(part), Some(rate));
            assert_eq!(slow_sticks(&[stick(DDR4, DIMM, 2133, 2133, part), stick(DDR4, DIMM, 2133, 2133, part)]), Some((2133, rate)));
            assert_eq!(slow_sticks(&[stick(DDR4, DIMM, 2133, rate, part)]), None);
        }
        // Unrelated OEM/numeric identifiers, DDR5 prefix, and unrecognised digits must not match.
        for part in ["M378A3333EB1-CWE", "CMK16GX5M2B3333C16", "CMK16GX4M2B3334C16", "F4-3735C17D-16GTZA"] {
            assert_eq!(part_speed(part), None);
        }
        assert_eq!(slow_sticks(&[stick(DDR4, DIMM, 2133, 2133, "M378A3333EB1-CWE")]), None);
    }

    #[test]
    fn sticks_of_a_table() {
        let mut t = Vec::new();
        for (size, part) in [(16384u16, 2u8), (0, 0), (16384, 2)] {
            let mut s = vec![0u8; 0x5C];
            s[0] = 17;
            s[1] = 0x5C;
            s[0x0C..0x0E].copy_from_slice(&size.to_le_bytes());
            s[0x0E] = DIMM;
            s[0x12] = DDR5;
            s[0x15..0x17].copy_from_slice(&4800u16.to_le_bytes());
            s[0x1A] = part;
            // configured speed in the extended field
            s[0x20..0x22].copy_from_slice(&0xFFFFu16.to_le_bytes());
            s[0x58..0x5C].copy_from_slice(&4800u32.to_le_bytes());
            t.extend(s);
            t.extend(b"DIMM_A1\0F5-6000J3038F16G\0\0");
        }
        t.extend([127, 4, 0, 0, 0, 0]);
        let found = sticks(&t);
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!(found[0], Stick { size_mb: 16384, ..stick(DDR5, DIMM, 4800, 4800, "F5-6000J3038F16G") });
        assert_eq!(slow_sticks(&found), Some((4800, 6000)));
    }

    #[test]
    fn stick_sizes_and_names_are_read() {
        assert_eq!(stick_size_mb(16384, 0), 16384);
        assert_eq!(stick_size_mb(0x8000 | 8192, 0), 8);
        assert_eq!(stick_size_mb(0x7FFF, 65536), 65536);
        let mut s = vec![0u8; 0x5C];
        (s[0], s[1]) = (17, 0x5C);
        s[0x0C..0x0E].copy_from_slice(&16384u16.to_le_bytes());
        (s[0x0E], s[0x12]) = (DIMM, DDR5);
        (s[0x10], s[0x11], s[0x17], s[0x18], s[0x1A]) = (1, 2, 3, 4, 5);
        let mut t = s;
        t.extend(b"DIMM 1\0P0 CHANNEL A\0Corsair\0SERIAL123\0CMK32GX5M2D6000C36\0\0");
        t.extend([127, 4, 0, 0, 0, 0]);
        let got = &sticks(&t)[0];
        assert_eq!((got.slot.as_str(), got.bank.as_str(), got.maker.as_str()), ("DIMM 1", "P0 CHANNEL A", "Corsair"));
        assert_eq!(got.part, "CMK32GX5M2D6000C36");
        assert!(!format!("{got:?}").contains("SERIAL"), "the serial number is never kept");
    }
}
