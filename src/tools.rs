//! The Stats page's PC check and PC details as the page gets them (`pc` reads them). A dotted
//! id (`cpu.name`) is a PC detail, any other a check; the live readings are `live.*`.

use std::path::Path;

use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Check {
    pub id: String,
    /// "ok", "warn", "bad" or (details only) "info".
    pub verdict: String,
    pub title: String,
    pub detail: String,
}

/// The whole check: the checks, and the PC's details.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Report {
    pub checks: Vec<Check>,
    pub details: Vec<Check>,
}

/// Lines as kira.exe's `pc-check` wrote them, `id<TAB>ok|warn|bad|info<TAB>title<TAB>detail`;
/// the analyzer's tests keep real check output in this form. Lines that are neither checks nor
/// details are left out.
#[cfg(test)]
pub fn parse(text: &str) -> Report {
    let mut report = Report::default();
    for line in text.lines() {
        let mut f = line.trim_end_matches('\r').splitn(4, '\t');
        let (Some(id), Some(verdict), Some(title)) = (f.next(), f.next(), f.next()) else { continue };
        let detail = id.contains('.');
        let known = matches!(verdict, "ok" | "warn" | "bad") || (detail && verdict == "info");
        if id.is_empty() || !known {
            continue;
        }
        let row = Check {
            id: id.to_owned(),
            verdict: verdict.to_owned(),
            title: title.to_owned(),
            detail: f.next().unwrap_or("").to_owned(),
        };
        if detail { report.details.push(row) } else { report.checks.push(row) }
    }
    report
}

/// Runs the check (about a second: the card is asked through Vulkan). An empty `game` is
/// "no game chosen".
pub fn pc_check(game: &Path) -> Result<Report, String> {
    let game = Some(game).filter(|g| !g.as_os_str().is_empty());
    let report = crate::pc::report(game, crate::config::kira_home().as_deref());
    if report.checks.is_empty() {
        return Err("The PC check found nothing to check.".to_owned());
    }
    Ok(report)
}

/// The live readings only (a quarter second), for the refresh while TOOLS is open.
pub fn pc_live() -> Result<Vec<Check>, String> {
    Ok(crate::pc::live())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_are_read_from_tab_separated_lines() {
        let text = "rebar\tok\tResizable BAR is on\ton: 16304 MB\r\n\
                    noise line\n\
                    ssd\tbad\tThe game is on a hard disk (E:)\tMove it.\n\
                    space\tmaybe\tx\ty\n\
                    driver\twarn\tDriver 32.0\n";
        let got = parse(text).checks;
        assert_eq!(got.len(), 3);
        assert_eq!(got[0].detail, "on: 16304 MB");
        assert_eq!(got[1].verdict, "bad");
        assert_eq!((got[2].id.as_str(), got[2].detail.as_str()), ("driver", ""));
    }

    #[test]
    fn dotted_ids_are_details_and_only_they_may_be_info() {
        let text = "rebar\tok\tResizable BAR is on\tx\n\
                    cpu.name\tinfo\tProcessor\tAMD Ryzen 9 9950X3D 16-Core Processor\n\
                    page.size\twarn\tPagefile\t8 GB on C:\n\
                    space\tinfo\tnot a check\tx\n\
                    live.gputemp\tinfo\tGPU temperature\t37 °C\n";
        let got = parse(text);
        assert_eq!(got.checks.len(), 1, "{got:?}");
        let ids: Vec<&str> = got.details.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(ids, ["cpu.name", "page.size", "live.gputemp"]);
        assert_eq!(got.details[2].detail, "37 °C");
    }
}
