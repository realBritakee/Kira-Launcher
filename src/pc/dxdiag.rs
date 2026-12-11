//! A short DxDiag.txt for PortWatch Lab > My PC ("Fill in from DxDiag"): the "System Information"
//! block (time, Windows, processor, memory) and one "Display Devices" block per graphics card, in
//! the labels and spacing of Windows' own `dxdiag /t` file. Kira writes it from what it already
//! reads; no machine name and no machine id are in it, and dxdiag itself is not run.

use super::check::reg_string;
use super::{hw, info};

/// What the file says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Facts {
    /// "12/11/2026, 02:07:20" (month first, as dxdiag writes it).
    pub(crate) time: String,
    pub(crate) os: String,
    pub(crate) processor: String,
    /// Installed memory and the part Windows can use, both in MB.
    pub(crate) memory_mb: u64,
    pub(crate) os_memory_mb: u64,
    /// The cards' names, the one the game runs on first.
    pub(crate) cards: Vec<String>,
}

/// One line as dxdiag lays it out: the label right-aligned in `width` columns, then ": ".
fn line(width: usize, label: &str, value: &str) -> String {
    format!("{label:>width$}: {value}\r\n")
}

fn heading(title: &str) -> String {
    let bar = "-".repeat(title.len());
    format!("{bar}\r\n{title}\r\n{bar}\r\n")
}

/// The file's text (CRLF line ends, like Windows' own).
pub(crate) fn text(f: &Facts) -> String {
    let mut out = heading("System Information");
    // i18n: the labels are Windows' own, PortWatch reads them as they are
    out.push_str(&line(25, "Time of this report", &f.time)); // i18n: dxdiag label
    out.push_str(&line(25, "Operating System", &f.os));
    out.push_str(&line(25, "Processor", &f.processor)); // i18n: dxdiag label
    out.push_str(&line(25, "Memory", &format!("{}MB RAM", f.memory_mb))); // i18n: dxdiag label
    out.push_str(&line(25, "Available OS Memory", &format!("{}MB RAM", f.os_memory_mb)));
    for card in &f.cards {
        out.push_str("\r\n");
        out.push_str(&heading("Display Devices"));
        out.push_str(&line(20, "Card name", card)); // i18n: dxdiag label
    }
    out
}

/// "Windows 11 Pro 64-bit (10.0, Build 26300) (26100.ge_release.240331-1435)": Windows 11 still
/// calls itself "Windows 10" in the registry, so a build from 22000 on is named 11, as dxdiag does.
pub(crate) fn os_text(product: &str, build: Option<u32>, label: &str) -> String {
    let mut name = product.trim().to_owned();
    if build.is_some_and(|b| b >= 22_000) {
        name = name.replace("Windows 10", "Windows 11");
    }
    let number = build.map_or_else(String::new, |b| format!(", Build {b}"));
    let label = if label.is_empty() { String::new() } else { format!(" ({label})") };
    format!("{name} 64-bit (10.0{number}){label}")
}

/// "AMD Ryzen 9 9950X3D 16-Core Processor (32 CPUs), ~4.3GHz".
pub(crate) fn processor_text(name: &str, threads: u32, mhz: Option<u32>) -> String {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let speed = mhz.filter(|&m| m > 0).map_or_else(String::new, |m| format!(", ~{:.1}GHz", f64::from(m) / 1000.0));
    format!("{name} ({threads} CPUs){speed}")
}

/// "12/11/2026, 02:07:20" from the local time's parts.
pub(crate) fn time_text(year: u16, month: u16, day: u16, hour: u16, minute: u16, second: u16) -> String {
    format!("{month:02}/{day:02}/{year}, {hour:02}:{minute:02}:{second:02}")
}

const NT_KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
const CPU_KEY: &str = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0";

fn local_time() -> String {
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY: plain data the call fills in.
    let mut t = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    time_text(t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}

/// The installed memory in MB (what the sticks add up to), else the part Windows can use.
fn installed_mb(usable: u64) -> u64 {
    use windows_sys::Win32::System::SystemInformation::GetPhysicallyInstalledSystemMemory;
    let mut kb = 0u64;
    // SAFETY: a plain number the call fills in.
    let ok = unsafe { GetPhysicallyInstalledSystemMemory(&mut kb) } != 0;
    if ok && kb > 0 { kb >> 10 } else { usable }
}

fn logical_processors() -> u32 {
    use windows_sys::Win32::System::Threading::GetActiveProcessorCount;
    // SAFETY: 0xFFFF is "all processor groups".
    unsafe { GetActiveProcessorCount(0xFFFF) }
}

/// Reads this PC.
pub(crate) fn facts() -> Facts {
    let build = reg_string(NT_KEY, "CurrentBuildNumber").and_then(|b| b.parse().ok());
    let product = reg_string(NT_KEY, "ProductName").unwrap_or_else(|| "Windows".to_owned());
    let label = reg_string(NT_KEY, "BuildLab").unwrap_or_default();
    let cpu = reg_string(CPU_KEY, "ProcessorNameString").unwrap_or_default();
    let mhz = info::reg_dword(info::HKLM, CPU_KEY, "~MHz");
    let usable = hw::ram_mb();
    Facts {
        time: local_time(),
        os: os_text(&product, build, &label),
        processor: processor_text(&cpu, logical_processors(), mhz),
        memory_mb: installed_mb(usable),
        os_memory_mb: usable,
        cards: hw::card_names(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts_of_a_pc() -> Facts {
        Facts {
            time: time_text(2026, 12, 11, 2, 7, 20),
            os: os_text("Windows 10 Pro", Some(26300), "26100.ge_release.240331-1435"),
            processor: processor_text("AMD Ryzen 9 9950X3D 16-Core Processor   ", 32, Some(4300)),
            memory_mb: 32768,
            os_memory_mb: 32418,
            cards: vec!["AMD Radeon RX 9070 XT".to_owned()],
        }
    }

    /// The same labels, spacing and values as a real dxdiag file (read 2026-12-11 from a short file with the
    /// two blocks PortWatch needs), without the machine name and the machine id.
    #[test]
    fn the_file_reads_like_windows_own() {
        let want = [
            "------------------",
            "System Information",
            "------------------",
            "      Time of this report: 12/11/2026, 02:07:20",
            "         Operating System: Windows 11 Pro 64-bit (10.0, Build 26300) (26100.ge_release.240331-1435)",
            "                Processor: AMD Ryzen 9 9950X3D 16-Core Processor (32 CPUs), ~4.3GHz",
            "                   Memory: 32768MB RAM",
            "      Available OS Memory: 32418MB RAM",
            "",
            "---------------",
            "Display Devices",
            "---------------",
            "           Card name: AMD Radeon RX 9070 XT",
            "",
        ]
        .join("\r\n");
        assert_eq!(text(&facts_of_a_pc()), want);
    }

    #[test]
    fn the_file_names_no_machine() {
        let out = text(&facts_of_a_pc()).to_lowercase();
        assert!(!out.contains("machine name") && !out.contains("machine id"));
    }

    #[test]
    fn every_card_gets_its_own_block() {
        let mut f = facts_of_a_pc();
        f.cards.push("AMD Radeon(TM) Graphics".to_owned());
        let out = text(&f);
        assert_eq!(out.matches("Display Devices").count(), 2);
        assert!(out.find("RX 9070 XT").unwrap() < out.find("Radeon(TM)").unwrap());
        f.cards.clear();
        assert!(!text(&f).contains("Display Devices"));
    }

    #[test]
    fn windows_names_follow_the_build() {
        assert_eq!(os_text("Windows 10 Pro", Some(19045), ""), "Windows 10 Pro 64-bit (10.0, Build 19045)");
        assert_eq!(os_text("Windows 10 Home", Some(22631), "x"), "Windows 11 Home 64-bit (10.0, Build 22631) (x)");
        assert_eq!(os_text("Windows", None, ""), "Windows 64-bit (10.0)");
    }

    #[test]
    fn the_processor_line_has_its_threads_and_speed() {
        assert_eq!(processor_text("Intel(R) Core(TM) i7  CPU", 16, None), "Intel(R) Core(TM) i7 CPU (16 CPUs)");
        assert_eq!(processor_text("X", 8, Some(3600)), "X (8 CPUs), ~3.6GHz");
    }

    /// Reads this PC (run with `cargo test --release -- --ignored this_pc_dxdiag --nocapture`).
    #[test]
    #[ignore = "reads this PC"]
    fn this_pc_dxdiag() {
        let f = facts();
        println!("{}", text(&f));
        assert!(f.os.starts_with("Windows"));
        assert!(f.memory_mb >= f.os_memory_mb && f.os_memory_mb > 0);
        assert!(!f.cards.is_empty());
    }
}
