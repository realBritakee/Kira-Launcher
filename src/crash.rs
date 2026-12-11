//! The Crash page: what a game's exit code means, the crashes Kira saw, the common problems and
//! the text "Copy error report" puts into the clipboard.
//!
//! A run that ends with a code other than 0, and not by Stop, adds one line to
//! `%LOCALAPPDATA%\kira\logs\crashes.log`: `seconds since 1970<TAB>build<TAB>code<TAB>log file`.
//! The code table is Microsoft's: NTSTATUS values (MS-ERREF 2.3.1, learn.microsoft.com
//! /openspecs/windows_protocols/ms-erref) and DXGI errors (learn.microsoft.com/windows/win32/
//! direct3ddxgi/dxgi-error), read 2026-12-09. The wording is Kira's own; a code without that
//! source is not in the table.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::lang::{tr, trf};

/// Lines kept in `crashes.log`; older ones are dropped.
const KEEP_LINES: usize = 200;
/// Log lines in the error report.
pub const REPORT_LINES: usize = 40;

/// What one exit code means, and what to try (both as keys of `ui/lang/<code>.json`).
pub struct Known {
    pub code: u32,
    /// Microsoft's name of the code.
    pub name: &'static str,
    pub meaning: &'static str,
    pub fix: &'static str,
}

const fn known(code: u32, name: &'static str, meaning: &'static str, fix: &'static str) -> Known {
    Known { code, name, meaning, fix }
}

const TABLE: &[Known] = &[
    known(0xC000_0005, "STATUS_ACCESS_VIOLATION", "crash.m.access_violation", "crash.f.access_violation"),
    known(0xC000_0006, "STATUS_IN_PAGE_ERROR", "crash.m.in_page_error", "crash.f.in_page_error"),
    known(0xC000_0017, "STATUS_NO_MEMORY", "crash.m.no_memory", "crash.f.no_memory"),
    known(0xC000_001D, "STATUS_ILLEGAL_INSTRUCTION", "crash.m.illegal_instruction", "crash.f.illegal_instruction"),
    known(0xC000_00FD, "STATUS_STACK_OVERFLOW", "crash.m.stack_overflow", "crash.f.without_mods"),
    known(0xC000_0135, "STATUS_DLL_NOT_FOUND", "crash.m.dll_not_found", "crash.f.dll_not_found"),
    known(0xC000_007B, "STATUS_INVALID_IMAGE_FORMAT", "crash.m.invalid_image", "crash.f.reinstall"),
    known(0xC000_0142, "STATUS_DLL_INIT_FAILED", "crash.m.dll_init_failed", "crash.f.dll_init_failed"),
    known(0xC000_0374, "STATUS_HEAP_CORRUPTION", "crash.m.heap_corruption", "crash.f.without_mods"),
    known(0xC000_0409, "STATUS_STACK_BUFFER_OVERRUN", "crash.m.stack_buffer_overrun", "crash.f.without_mods"),
    known(0x887A_0005, "DXGI_ERROR_DEVICE_REMOVED", "crash.m.device_removed", "crash.f.device_removed"),
    known(0x887A_0006, "DXGI_ERROR_DEVICE_HUNG", "crash.m.device_hung", "crash.f.device_hung"),
    known(0x887A_0007, "DXGI_ERROR_DEVICE_RESET", "crash.m.device_reset", "crash.f.device_reset"),
    known(0x887A_0020, "DXGI_ERROR_DRIVER_INTERNAL_ERROR", "crash.m.driver_internal", "crash.f.driver_internal"),
];

/// The table's entry for `code`.
pub fn lookup(code: u32) -> Option<&'static Known> {
    TABLE.iter().find(|k| k.code == code)
}

/// `0xC0000005`, as Windows tools write a code.
pub fn hex(code: u32) -> String {
    format!("0x{code:08X}")
}

/// A code as the player types it: `3221225477`, `-1073741819`, `0xC0000005` (a bare `C0000005` with a
/// letter in it counts as hex too).
pub fn parse_code(text: &str) -> Result<u32, String> {
    let text = text.trim();
    let bad = || trf("crash.code.bad", &[("text", &text)]);
    if text.is_empty() {
        return Err(tr("crash.code.empty"));
    }
    let digits = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X"));
    if let Some(h) = digits {
        return u32::from_str_radix(h, 16).map_err(|_| bad());
    }
    if text.chars().all(|c| c.is_ascii_digit()) {
        return text.parse::<u32>().map_err(|_| bad());
    }
    if let Some(n) = text.strip_prefix('-') {
        let n: i64 = n.parse().map_err(|_| bad())?;
        return i32::try_from(-n).map(|v| v as u32).map_err(|_| bad());
    }
    if text.chars().all(|c| c.is_ascii_hexdigit()) {
        return u32::from_str_radix(text, 16).map_err(|_| bad());
    }
    Err(bad())
}

/// What the page shows for a code (also for one not in the table), in Kira's language.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Meaning {
    pub code: u32,
    pub hex: String,
    pub name: Option<&'static str>,
    pub meaning: Option<String>,
    pub fix: Option<String>,
}

pub fn meaning(code: u32) -> Meaning {
    let known = lookup(code);
    Meaning { code, hex: hex(code), name: known.map(|k| k.name), meaning: known.map(|k| tr(k.meaning)), fix: known.map(|k| tr(k.fix)) }
}

/// One crash Kira saw.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Crash {
    /// Seconds since 1970.
    pub at: u64,
    /// The build that ran ("CNF AMD optimized").
    pub run: String,
    #[serde(flatten)]
    pub what: Meaning,
    /// The run's log file name; empty when it had none.
    pub log: String,
}

fn file(dir: &Path) -> PathBuf {
    dir.join("crashes.log")
}

fn parse_line(line: &str) -> Option<Crash> {
    let mut parts = line.split('\t');
    let at = parts.next()?.parse().ok()?;
    let run = parts.next()?.to_owned();
    let code = parts.next()?.parse().ok()?;
    let log = parts.next().unwrap_or("").to_owned();
    Some(Crash { at, run, what: meaning(code), log })
}

/// Adds a crash to `dir\crashes.log` and keeps the newest [`KEEP_LINES`] lines.
pub fn record(dir: &Path, at: u64, run: &str, code: u32, log: &str) -> Result<(), String> {
    let path = file(dir);
    let fail = |e: std::io::Error| crate::lang::file_error("err.write", &path, e);
    std::fs::create_dir_all(dir).map_err(fail)?;
    let clean = |s: &str| s.replace(['\t', '\r', '\n'], " ");
    let line = format!("{at}\t{}\t{code}\t{}\n", clean(run), clean(log));
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&path).map_err(fail)?;
    file.write_all(line.as_bytes()).map_err(fail)?;
    drop(file);
    let text = std::fs::read_to_string(&path).map_err(fail)?;
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() > KEEP_LINES {
        let kept = lines[lines.len() - KEEP_LINES..].join("\n") + "\n";
        std::fs::write(&path, kept).map_err(fail)?;
    }
    Ok(())
}

/// The newest `count` crashes, newest first (a line that does not parse is skipped).
pub fn recent(dir: &Path, count: usize) -> Vec<Crash> {
    let Ok(text) = std::fs::read_to_string(file(dir)) else { return Vec::new() };
    text.lines().rev().filter_map(parse_line).take(count).collect()
}

/// A problem players meet often, and where in Kira it is fixed (texts as keys of `ui/lang/<code>.json`).
pub struct Common {
    pub title: &'static str,
    pub signs: &'static str,
    pub fix: &'static str,
    /// The page that helps (`stats`, `mods`, `runtimes`, `cnfset`).
    pub page: &'static str,
    pub page_name: &'static str,
}

const fn common(key: [&'static str; 3], page: &'static str, page_name: &'static str) -> Common {
    Common { title: key[0], signs: key[1], fix: key[2], page, page_name }
}

/// Facts Kira already holds: its settings analyzer's crash notes (from CNF's own setting texts),
/// the PC check, the pagefile row, the CNF Original card (crashes on Radeon cards, tested
/// 2026-12-07) and the "Without mods" button.
pub const PROBLEMS: &[Common] = &[
    common(["crash.p.radeon.title", "crash.p.radeon.signs", "crash.p.radeon.fix"], "cnfset", "crash.page.cnfset"),
    common(["crash.p.original.title", "crash.p.original.signs", "crash.p.original.fix"], "runtimes", "crash.page.runtimes"),
    common(["crash.p.mod.title", "crash.p.mod.signs", "crash.p.mod.fix"], "mods", "crash.page.mods"),
    common(["crash.p.memory.title", "crash.p.memory.signs", "crash.p.memory.fix"], "stats", "crash.page.stats"),
    common(["crash.p.start.title", "crash.p.start.signs", "crash.p.start.fix"], "stats", "crash.page.stats"),
];

/// A common problem as the page shows it, in Kira's language.
#[derive(Serialize)]
pub struct Problem {
    pub title: String,
    pub signs: String,
    pub fix: String,
    pub page: &'static str,
    pub page_name: String,
}

pub fn problems() -> Vec<Problem> {
    PROBLEMS
        .iter()
        .map(|p| Problem { title: tr(p.title), signs: tr(p.signs), fix: tr(p.fix), page: p.page, page_name: tr(p.page_name) })
        .collect()
}

/// Replaces the Windows user name in `text`: in a path (`C:\Users\<name>\`, either slash, any
/// case) and wherever `user` itself stands.
pub fn scrub(text: &str, user: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let lower = text.to_ascii_lowercase();
    let mut at = 0;
    while let Some(found) = ["\\users\\", "/users/"].iter().filter_map(|p| lower[at..].find(p).map(|i| (i, p.len()))).min() {
        let name_from = at + found.0 + found.1;
        let name_len = text[name_from..].find(['\\', '/', '"', '\'', ' ', '\t', '\r', '\n']).unwrap_or(text.len() - name_from);
        out.push_str(&text[at..name_from]);
        out.push_str("<user>");
        at = name_from + name_len;
    }
    out.push_str(&text[at..]);
    if user.chars().count() < 3 {
        return out; // a short name would hit ordinary words
    }
    replace_ci(&out, user, "<user>")
}

fn replace_ci(text: &str, from: &str, to: &str) -> String {
    let (lower, find) = (text.to_ascii_lowercase(), from.to_ascii_lowercase());
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(i) = lower[at..].find(&find) {
        out.push_str(&text[at..at + i]);
        out.push_str(to);
        at += i + find.len();
    }
    out.push_str(&text[at..]);
    out
}

/// What goes into the report besides the log.
pub struct ReportInput<'a> {
    pub version: &'a str,
    /// The build chosen on PLAY ("CNF AMD optimized").
    pub build: &'a str,
    pub last: Option<&'a Crash>,
    /// PC detail lines and PC check warnings, one per line.
    pub pc: &'a [String],
    /// "VISE 0.3.2, on" or "VISE not installed".
    pub vise: &'a str,
    pub mods: &'a [String],
    /// The newest log lines, oldest first.
    pub log: &'a [String],
    pub user: &'a str,
}

/// The error report as text, with the user name replaced everywhere.
pub fn report(input: &ReportInput) -> String {
    let mut text = format!("Kira Launcher {}\nBuild: {}\n", input.version, input.build);
    match input.last {
        Some(c) => {
            text += &format!("Last crash: {} ended with code {} ({})", c.run, c.what.code, c.what.hex); // i18n: error report
            if let Some(name) = c.what.name {
                text += &format!(", {name}");
            }
            text += &format!(", at {} UTC\n", utc(c.at));
        }
        None => text += "Last crash: none recorded\n", // i18n: error report
    }
    text += &format!("{}\n", input.vise);
    if input.mods.is_empty() {
        text += "Mods: none installed by Kira\n"; // i18n: error report
    } else {
        text += &format!("Mods: {}\n", input.mods.join(", "));
    }
    text += "\nPC\n";
    for line in input.pc {
        text += &format!("{line}\n");
    }
    let shown = &input.log[input.log.len().saturating_sub(REPORT_LINES)..];
    text += &format!("\nLast {} log lines\n", shown.len()); // i18n: error report
    for line in shown {
        text += &format!("{line}\n");
    }
    scrub(&text, input.user)
}

/// `2026-12-09 21:30:05` for seconds since 1970 (UTC).
fn utc(secs: u64) -> String {
    let stamp = crate::profiles::stamp_of(secs);
    format!("{}-{}-{} {}:{}:{}", &stamp[0..4], &stamp[4..6], &stamp[6..8], &stamp[9..11], &stamp[11..13], &stamp[13..15])
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Tmp(PathBuf);

    impl Tmp {
        fn new(name: &str) -> Tmp {
            let dir = std::env::temp_dir().join(format!("kira-launcher-crash-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Tmp(dir)
        }
    }

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_code_is_read_in_every_way_a_player_writes_it() {
        assert_eq!(parse_code("3221225477"), Ok(0xC000_0005));
        assert_eq!(parse_code("0xC0000005"), Ok(0xC000_0005));
        assert_eq!(parse_code("0Xc0000005"), Ok(0xC000_0005));
        assert_eq!(parse_code(" C0000005 "), Ok(0xC000_0005));
        assert_eq!(parse_code("-1073741819"), Ok(0xC000_0005));
        assert_eq!(parse_code("0"), Ok(0));
        assert_eq!(parse_code("1"), Ok(1));
        assert_eq!(parse_code("12345678"), Ok(12_345_678), "eight digits are decimal without 0x");
        assert!(parse_code("").is_err());
        assert!(parse_code("0xZZ").is_err());
        assert!(parse_code("4294967296").is_err(), "one more than a 32-bit code");
        assert!(parse_code("-4294967296").is_err());
        assert!(parse_code("crash").is_err());
    }

    #[test]
    fn the_table_has_unique_codes_and_the_codes_microsoft_names() {
        for (i, k) in TABLE.iter().enumerate() {
            assert!(TABLE[i + 1..].iter().all(|o| o.code != k.code), "{} twice", k.name);
            assert!(!k.meaning.is_empty() && !k.fix.is_empty() && !k.name.is_empty());
        }
        // Names as read in MS-ERREF and the DXGI error page (2026-12-09).
        let expect = [
            (0xC000_0005, "STATUS_ACCESS_VIOLATION"),
            (0xC000_0135, "STATUS_DLL_NOT_FOUND"),
            (0xC000_007B, "STATUS_INVALID_IMAGE_FORMAT"),
            (0xC000_0409, "STATUS_STACK_BUFFER_OVERRUN"),
            (0x887A_0005, "DXGI_ERROR_DEVICE_REMOVED"),
            (0x887A_0006, "DXGI_ERROR_DEVICE_HUNG"),
            (0x887A_0007, "DXGI_ERROR_DEVICE_RESET"),
        ];
        for (code, name) in expect {
            assert_eq!(lookup(code).map(|k| k.name), Some(name));
        }
        assert!(lookup(0xDEAD_BEEF).is_none());
        assert_eq!(hex(0xC000_0005), "0xC0000005");
        assert_eq!(hex(1), "0x00000001");
    }

    #[test]
    fn a_code_outside_the_table_is_still_answered() {
        let m = meaning(1);
        assert_eq!((m.hex.as_str(), m.name, m.meaning, m.fix), ("0x00000001", None, None, None));
    }

    #[test]
    fn crashes_are_written_read_newest_first_and_capped() {
        let tmp = Tmp::new("log");
        assert!(recent(&tmp.0, 5).is_empty(), "no file yet");
        record(&tmp.0, 100, "CNF AMD optimized", 0xC000_0005, "play.log").unwrap();
        record(&tmp.0, 200, "Odd\tname\n", 1, "").unwrap();
        let got = recent(&tmp.0, 5);
        assert_eq!(got.len(), 2);
        assert_eq!((got[0].at, got[0].run.as_str(), got[0].what.code), (200, "Odd name ", 1));
        assert_eq!((got[1].run.as_str(), got[1].log.as_str(), got[1].what.name), ("CNF AMD optimized", "play.log", Some("STATUS_ACCESS_VIOLATION")));
        for i in 0..KEEP_LINES + 20 {
            record(&tmp.0, 1_000 + i as u64, "x", 2, "").unwrap();
        }
        let text = std::fs::read_to_string(file(&tmp.0)).unwrap();
        assert_eq!(text.lines().count(), KEEP_LINES);
        assert_eq!(recent(&tmp.0, 1)[0].at, 1_000 + KEEP_LINES as u64 + 19, "the newest stays");
        assert_eq!(recent(&tmp.0, 3).len(), 3);
    }

    #[test]
    fn a_broken_line_is_skipped() {
        let tmp = Tmp::new("broken");
        std::fs::write(file(&tmp.0), "garbage\n5\tA\t1\t\nnot\tnumbers\there\n").unwrap();
        let got = recent(&tmp.0, 10);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].at, 5);
    }

    #[test]
    fn a_user_name_never_stays_in_a_text() {
        assert_eq!(scrub(r"C:\Users\Player1\AppData\Local\kira", "x"), r"C:\Users\<user>\AppData\Local\kira");
        assert_eq!(scrub("c:/users/Player1/Downloads", "x"), "c:/users/<user>/Downloads");
        assert_eq!(scrub(r"PATH=C:\USERS\Sam Smith\x", "x"), r"PATH=C:\USERS\<user> Smith\x", "a name stops at a space; the user name itself is replaced next");
        assert_eq!(scrub("hello Player1, Player1", "player1"), "hello <user>, <user>");
        assert_eq!(scrub(r"D:\Games\GTA", "Player1"), r"D:\Games\GTA", "nothing to hide");
        assert_eq!(scrub("a bc", "bc"), "a bc", "a name under three letters would hit ordinary words");
        assert_eq!(scrub(r"C:\Users\Player1 and \Users\Other\x", "Player1"), r"C:\Users\<user> and \Users\<user>\x");
    }

    #[test]
    fn the_report_names_the_crash_the_pc_and_only_the_newest_log_lines() {
        let crash = Crash { at: 1_796_851_805, run: "CNF AMD optimized".into(), what: meaning(0xC000_0005), log: String::new() };
        let log: Vec<String> = (0..60).map(|i| format!("line {i} C:\\Users\\Player1\\x")).collect();
        let pc = vec!["GPU: Radeon RX 9070 XT".to_owned(), "Pagefile: warn".to_owned()];
        let mods = vec!["kira-test-mod 0.0.2".to_owned()];
        let text = report(&ReportInput {
            version: "1.1.0",
            build: "CNF AMD optimized",
            last: Some(&crash),
            pc: &pc,
            vise: "VISE 0.3.2, on",
            mods: &mods,
            log: &log,
            user: "Player1",
        });
        assert!(text.starts_with("Kira Launcher 1.1.0\nBuild: CNF AMD optimized\n"));
        assert!(text.contains("Last crash: CNF AMD optimized ended with code 3221225477 (0xC0000005), STATUS_ACCESS_VIOLATION, at 2026-12-"));
        assert!(text.contains("VISE 0.3.2, on\nMods: kira-test-mod 0.0.2\n"));
        assert!(text.contains("GPU: Radeon RX 9070 XT\nPagefile: warn\n"));
        assert!(text.contains("line 59 C:\\Users\\<user>\\x"));
        assert!(text.contains("line 20 ") && !text.contains("line 19 "), "the newest {REPORT_LINES} lines");
        assert!(!text.contains("Player1"));
        let none = report(&ReportInput { version: "1.1.0", build: "B", last: None, pc: &[], vise: "VISE not installed", mods: &[], log: &[], user: "" });
        assert!(none.contains("Last crash: none recorded\nVISE not installed\nMods: none installed by Kira\n"));
    }

    #[test]
    fn every_problem_points_at_a_page_of_the_launcher() {
        for p in PROBLEMS {
            assert!(["stats", "mods", "runtimes", "cnfset"].contains(&p.page), "{}", p.title);
        }
        assert_eq!(problems().len(), PROBLEMS.len());
    }

    /// Every key of the table and the problems, in every language Kira lists.
    fn keys() -> Vec<&'static str> {
        let mut keys: Vec<&str> = TABLE.iter().flat_map(|k| [k.meaning, k.fix]).collect();
        keys.extend(PROBLEMS.iter().flat_map(|p| [p.title, p.signs, p.fix, p.page_name]));
        keys
    }

    #[test]
    fn crash_texts_come_in_kiras_language() {
        for code in crate::lang::CODES {
            crate::lang::within(code, || {
                for key in keys() {
                    let text = tr(key);
                    assert!(text != key && !text.is_empty(), "{key} is missing in {code}.json");
                }
            });
        }
        let de = crate::lang::within("de", || meaning(0xC000_0005));
        let en = crate::lang::english(|| meaning(0xC000_0005));
        assert_eq!(de.name, Some("STATUS_ACCESS_VIOLATION"), "Microsoft's name stays");
        assert!(de.meaning != en.meaning && de.fix != en.fix, "German differs from English");
        assert!(en.meaning.as_deref().unwrap().starts_with("The game used memory"));
        let de = crate::lang::within("de", problems);
        assert_eq!(de[3].page, "stats");
        assert_eq!(de[3].page_name, crate::lang::within("de", || tr("nav.stats")), "the page name as the menu shows it");
        let empty = crate::lang::within("de", || parse_code(" "));
        assert!(empty.is_err() && empty != crate::lang::english(|| parse_code(" ")));
        let bad = crate::lang::english(|| parse_code("crash")).unwrap_err();
        assert_eq!(bad, "\"crash\" is not an exit code. Write it as 3221225477 or 0xC0000005.");
    }
}
