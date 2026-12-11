//! The Stats page's PC check and PC details, read by the launcher itself (P0; until then
//! `kira.exe pc-check` did this, so the launcher needed a Darner program beside it).
//! `check` holds the checks, `info` the details and live readings, `hw` and `specs` what both
//! read from Windows.

mod check;
mod dxdiag;
mod hw;
mod info;
mod specs;

use std::path::Path;

use crate::tools::{Check, Report};

/// Tabs and line breaks inside a text become spaces, as kira.exe's lines had them.
fn clean(s: &str) -> String {
    s.replace(['\t', '\r', '\n'], " ")
}

fn row(r: info::Row) -> Check {
    Check { id: r.id, verdict: r.verdict.to_owned(), title: clean(&r.label), detail: clean(&r.value) }
}

/// Every check, then the PC's details (about a second: the card is asked through Vulkan).
/// `game` is the game's program, `home` Kira's folder.
pub fn report(game: Option<&Path>, home: Option<&Path>) -> Report {
    let hw = hw::detect();
    let checks = check::checks(&hw, game, home)
        .into_iter()
        .map(|c| Check { id: c.id.to_owned(), verdict: c.verdict_word().to_owned(), title: clean(&c.title), detail: clean(&c.detail) })
        .collect();
    let details = info::details(&hw, game, home).into_iter().map(row).collect();
    Report { checks, details }
}

/// The live readings only (CPU clock, the card's temperature, clocks, fan, power).
pub fn live() -> Vec<Check> {
    info::live().into_iter().map(row).collect()
}

/// The short DxDiag.txt for PortWatch Lab > My PC, from this PC (no machine name or id in it).
pub fn dxdiag_text() -> String {
    dxdiag::text(&dxdiag::facts())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_lose_tabs_and_line_breaks() {
        assert_eq!(clean("C:\t20 GB"), "C: 20 GB");
        assert_eq!(clean("two\r\nlines"), "two  lines");
    }

    /// Reads this PC: every check kira.exe gave is there, in its order, and the details carry
    /// their groups (run with `cargo test -- --ignored this_pc`).
    #[test]
    #[ignore = "reads this PC"]
    fn this_pc() {
        let r = report(Some(Path::new(r"C:\Games\Grand Theft Auto VI\game\game_scarlett_master.exe")), crate::config::kira_home().as_deref());
        for c in r.checks.iter().chain(&r.details) {
            println!("{}\t{}\t{}\t{}", c.id, c.verdict, c.title, c.detail);
        }
        let ids: Vec<&str> = r.checks.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(&ids[..3], ["rebar", "driver", "ram"]);
        assert_eq!(ids.last(), Some(&"ssd"));
        for group in ["cpu.", "gpu.", "live.", "ram.", "board.", "win.", "page.", "display.", "drive."] {
            assert!(r.details.iter().any(|d| d.id.starts_with(group)), "no {group} rows");
        }
    }
}
