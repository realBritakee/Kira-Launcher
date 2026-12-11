//! PORTWATCH > Race: PortWatch Lab, the builds that players test and report on (`community.json`,
//! rewritten by the Lab's scoring run about every 15 minutes). Since 2026-11-30 this is the site's
//! own race. Each build has a better mode (ray tracing off or on) and, usually, both modes in full.
//! The Lab's own score is shown as it is (it is the Lab's result, not ours); Kira only reads it.
//!
//! Untrusted like the rest of PortWatch's data: fields of another shape are skipped, the repo
//! becomes a link only as `https://github.com/<owner>/<name>`.

use serde::Serialize;
use serde_json::Value;

use crate::lang::{tr, trf};
use crate::portwatch::{text, web_link};

pub const SOURCE: &str = "https://portwatch-vi.xyz/data/community.json";

/// Kira's runtimes in the Lab, by the build's repo (lower case) or, without a repo, its id:
/// what it is to Kira, and the runtime whose program icon its tile shows. BuildWatch
/// (buildwatch.rs) uses the same list, by name where its link is no GitHub repo ("cnf").
/// Any other build with a GitHub repo can be added from its card (R1, `added.rs`).
const KIRA_BUILDS: [(&str, &str, &str); 7] = [
    // A build with LarpCity's repo is LarpCity, whatever its name; "cnf" without a repo is the author's
    // own CNF (Fluxer posts only), which Kira builds from its source.
    ("larpcity/larp", "kira.mark.larp", "larp"),
    ("gamingwithhomie/larp", "kira.mark.larp", "larp"),
    ("git.larpcity.xyz/larpcity/larp", "kira.mark.larp", "larp"),
    ("cnf", "kira.mark.cnf.original", "cnf"),
    ("iceboerg00/larp-amd", "kira.mark.cnf.amd", "cnf-amd"),
    ("darner", "kira.mark.darner", "darner"),
    ("reterrydavis/revictory", "kira.mark.on.runtimes", "revictory"),
];

/// Own websites of Kira's runtimes (by runtime id), shown as a button beside the code link on both
/// Watcher sources.
const SITES: [(&str, &str); 2] = [("darner", "https://darner.app"), ("larp", "https://larpcity.xyz")];

/// The website button of a Kira runtime, when it has one.
pub fn site(runtime: &str) -> Option<crate::buildwatch::Link> {
    let (_, url) = SITES.iter().find(|(id, _)| *id == runtime)?;
    crate::buildwatch::link(url, false)
}

/// The Lab's step names in its data, in the order of PortWatch's milestones (`portwatch::MILESTONES`).
const STEPS: [&str; 7] = ["groundwork", "loads", "boots", "menu", "world", "playable", "complete"];

#[derive(Clone, Debug, Default, Serialize)]
pub struct Lab {
    pub updated: String,
    pub testers: u64,
    pub reports: u64,
    pub builds: Vec<Build>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Build {
    pub id: String,
    pub name: String,
    pub repo: Option<String>,
    pub url: Option<String>,
    pub kira: Option<String>,
    /// The Kira runtime whose icon the tile shows ("larp", "darner", "revictory").
    pub runtime: Option<String>,
    /// The runtime's own website button (`SITES`).
    pub site: Option<crate::buildwatch::Link>,
    /// The better mode: "off" or "on" (ray tracing).
    pub best: String,
    pub off: Option<Mode>,
    pub on: Option<Mode>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Mode {
    pub score: f64,
    pub reached: String,
    /// The step reached: 0 groundwork or none, 1 to 5 the ladder up to Playable, 6 complete.
    pub step: usize,
    pub playable: bool,
    pub testers: u64,
    pub reports: u64,
    pub with_evidence: Option<u64>,
    /// Share of tested PCs on which the furthest step works.
    pub works: Option<f64>,
    pub crashes: Option<f64>,
    pub fps: Option<f64>,
    pub fps_range: Option<[f64; 2]>,
    /// How right the picture looks, 0..1.
    pub picture: Option<f64>,
    /// The Lab's memory track, 0..1 (higher = needs less).
    pub memory: Option<f64>,
    pub vram: Option<f64>,
    pub ram: Option<f64>,
    /// "over" the shown amount (the report's top answer).
    pub vram_more: bool,
    pub ram_more: bool,
    /// Graphics card makers with reports, most reports first.
    pub makers: Vec<Maker>,
    pub systems: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Maker {
    pub name: String,
    pub reports: u64,
    pub fps: Option<f64>,
}

fn num(v: &Value, key: &str) -> Option<f64> {
    v.get(key)?.as_f64().filter(|f| f.is_finite())
}

fn count(v: &Value, key: &str) -> u64 {
    v.get(key).and_then(Value::as_u64).unwrap_or(0)
}

/// The step's place and its name in Kira's language.
fn step_of(key: &str) -> (usize, String) {
    match STEPS.iter().position(|k| *k == key) {
        Some(at) => (at, tr(crate::portwatch::MILESTONES[at])),
        None => (0, tr("lab.step.none")),
    }
}

fn makers(v: &Value) -> Vec<Maker> {
    let Some(map) = v.get("byVendor").and_then(Value::as_object) else { return Vec::new() };
    let mut list: Vec<Maker> = map
        .iter()
        .map(|(name, m)| Maker { name: name.trim().to_owned(), reports: count(m, "reports"), fps: num(m, "fps") })
        .filter(|m| !m.name.is_empty() && m.reports > 0)
        .collect();
    list.sort_by_key(|m| std::cmp::Reverse(m.reports));
    list
}

fn systems(v: &Value) -> Vec<String> {
    let Some(map) = v.get("byOs").and_then(Value::as_object) else { return Vec::new() };
    map.iter().filter(|(_, s)| count(s, "reports") > 0).map(|(name, _)| name.trim().to_owned()).collect()
}

/// One mode from a block that holds `lab`, `gta` and the counts (the build itself, or a full entry
/// of `modes`); a short `modes` entry has only score, testers, fps and the picture.
fn mode(v: &Value) -> Option<Mode> {
    let empty = Value::Null;
    let gta = v.get("gta").unwrap_or(&empty);
    let lab = v.get("lab").unwrap_or(&empty);
    let score = num(lab, "score").or_else(|| num(v, "score"))?;
    let reached = text(lab, "reached");
    let (step, reached_name) = step_of(&reached);
    let range = v.get("fpsRange").and_then(Value::as_array).filter(|r| r.len() == 2);
    let at_least = v.get("memoryAtLeast").unwrap_or(&empty);
    Some(Mode {
        score: score.clamp(0.0, 100.0),
        playable: lab.get("playable") == Some(&Value::Bool(true)) || reached == "playable" || reached == "complete",
        reached: reached_name,
        step,
        testers: count(v, "testers"),
        reports: count(v, "reports"),
        with_evidence: v.get("withEvidence").and_then(Value::as_u64),
        works: num(v, "worksShare").map(|s| s.clamp(0.0, 1.0)),
        crashes: num(v, "crashesPerHour").filter(|c| *c >= 0.0),
        fps: num(gta, "fps").or_else(|| num(v, "fps")).filter(|f| *f > 0.0),
        fps_range: range.and_then(|r| Some([r[0].as_f64()?, r[1].as_f64()?])),
        picture: num(gta, "render").or_else(|| num(v, "render")).map(|p| p.clamp(0.0, 1.0)),
        memory: lab.get("tracks").and_then(|t| num(t, "memory")).map(|m| m.clamp(0.0, 1.0)),
        vram: num(gta, "vramGb"),
        ram: num(gta, "ramGb"),
        vram_more: at_least.get("vram") == Some(&Value::Bool(true)),
        ram_more: at_least.get("ram") == Some(&Value::Bool(true)),
        makers: makers(v),
        systems: systems(v),
    })
}

/// The build in `want` mode: the build's own block when that is its better mode, else its
/// entry in `modes` (only when someone tested that mode).
fn mode_of(b: &Value, best: &str, want: &str) -> Option<Mode> {
    if best == want {
        let mut m = mode(b)?;
        if let Some(t) = b.get("modes").and_then(|ms| ms.get(want)).and_then(|e| e.get("testers")).and_then(Value::as_u64) {
            m.testers = t; // the build's own count covers both modes; this one is the mode's alone
        }
        return Some(m);
    }
    let entry = b.get("modes")?.get(want)?;
    mode(entry).filter(|m| m.testers > 0)
}

pub fn kira_build(id: &str, repo: Option<&str>) -> Option<(String, Option<String>)> {
    let key = repo.map_or_else(|| id.to_lowercase(), str::to_lowercase);
    let (_, said, runtime) = KIRA_BUILDS.iter().find(|(k, _, _)| *k == key)?;
    Some((tr(said), Some((*runtime).to_owned()).filter(|r| !r.is_empty())))
}

/// The web link of a repo that is not on GitHub, written as `host/owner/name` (LarpCity's
/// `git.larpcity.xyz/larpcity/larp` since 2026-12-10); `owner/name` stays a GitHub repo.
fn off_github(repo: &str) -> Option<String> {
    let parts: Vec<&str> = repo.split('/').collect();
    let fits = parts.len() == 3 && parts[0].contains('.') && parts.iter().all(|p| !p.is_empty());
    if !fits {
        return None;
    }
    web_link(&format!("https://{repo}"))
}

fn build(id: &str, b: &Value, gone: &[String]) -> Option<Build> {
    if !b.is_object() || text(b, "status").as_str() != "testing" && b.get("status").is_some() {
        return None; // a build on hold or retired has left the race
    }
    if gone.iter().any(|g| g == id) {
        return None; // taken off GitHub: it leaves before the Lab's next run drops it
    }
    let best = match text(b, "rt").as_str() {
        "on" => "on",
        _ => "off",
    };
    let raw = text(b, "repo");
    let repo = Some(raw.clone()).filter(|r| r.split('/').count() == 2 && !r.contains(char::is_whitespace));
    let elsewhere = off_github(&raw);
    let key = if elsewhere.is_some() { Some(raw.as_str()) } else { repo.as_deref() };
    let (kira, runtime) = kira_build(id, key).unzip();
    let name = Some(text(b, "name")).filter(|n| !n.is_empty()).unwrap_or_else(|| id.to_owned());
    let (off, on) = (mode_of(b, best, "off"), mode_of(b, best, "on"));
    if off.is_none() && on.is_none() {
        return None; // no score in either mode
    }
    Some(Build {
        id: id.to_owned(),
        name,
        url: repo.as_deref().and_then(crate::portwatch::repo_link).or(elsewhere),
        repo,
        kira,
        site: runtime.clone().flatten().as_deref().and_then(site),
        runtime: runtime.flatten(),
        best: best.to_owned(),
        off,
        on,
    })
}

/// The Lab from `community.json`'s text; builds taken off GitHub (`gone`, tracker.json's
/// `nukedBuilds`) are left out. Best score first.
pub fn parse(json: &str, gone: &[String]) -> Result<Lab, String> {
    let root: Value = serde_json::from_str(json).map_err(|e| trf("lab.err.parse", &[("error", &e)]))?;
    let builds = root.get("builds").and_then(Value::as_object).ok_or_else(|| tr("lab.err.no.builds"))?;
    let mut list: Vec<Build> = builds.iter().filter_map(|(id, b)| build(id, b, gone)).collect();
    let best_score = |b: &Build| if b.best == "on" { &b.on } else { &b.off }.as_ref().map_or(0.0, |m| m.score);
    list.sort_by(|a, b| best_score(b).total_cmp(&best_score(a)));
    let totals = root.get("totals").unwrap_or(&Value::Null);
    Ok(Lab { updated: text(&root, "updated"), testers: count(totals, "testers"), reports: count(totals, "reports"), builds: list })
}

/// The Lab ids of builds taken off GitHub, from tracker.json's `nukedBuilds`.
pub fn gone(tracker: &Value) -> Vec<String> {
    let list = tracker.get("nukedBuilds").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    list.iter().map(|n| text(n, "lab")).filter(|id| !id.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real file's shapes (2026-12-05 21:24 UTC), trimmed, with odd entries added on purpose.
    const SAMPLE: &str = r#"{
      "updated": "2026-12-05T21:24:09.921Z",
      "totals": {"testers": 2996, "reports": 5316},
      "builds": {
        "darner": {"name": "Darner", "repo": null, "status": "testing", "rt": "off",
          "gta": {"loads": 1, "playable": 1, "render": 0.68, "fps": 19.5, "vramGb": 12, "ramGb": 26},
          "lab": {"score": 75.3, "reached": "playable", "tracks": {"memory": 0.61}, "playable": true},
          "testers": 737, "reports": 627, "withEvidence": 87, "fpsRange": [19, 20], "worksShare": 0.89,
          "crashesPerHour": 0.45, "memoryAtLeast": {"vram": false, "ram": true},
          "byVendor": {"NVIDIA": {"reports": 400, "fps": 19}, "AMD": {"reports": 150, "fps": 21}},
          "byOs": {"Windows": {"reports": 500}, "Linux": {"reports": 20}},
          "modes": {"off": {"testers": 600}, "on": {"score": 60.1, "testers": 137, "fps": 14, "render": 0.8}}},
        "cnf": {"name": "CNF", "repo": "gamingwithhomie/larp", "status": "testing", "rt": "off",
          "gta": {"fps": 27.1, "render": 0.78}, "lab": {"score": 88.8, "reached": "playable", "playable": true},
          "testers": 143, "reports": 57, "worksShare": 0.78, "crashesPerHour": 1.05,
          "modes": {"off": {"testers": 57},
                    "on": {"score": 85.2, "gta": {"fps": 22, "render": 0.88}, "lab": {"score": 85.2, "reached": "playable", "playable": true},
                           "testers": 90, "reports": 90, "crashesPerHour": 1.29, "byVendor": {"AMD": {"reports": 11, "fps": 26.5}}}}},
        "rtonly": {"name": "", "repo": "a/b", "status": "testing", "rt": "on",
          "lab": {"score": 40, "reached": "boots"}, "testers": 12, "modes": {"off": {"score": 0, "testers": 0}}},
        "held": {"name": "Held", "status": "on hold", "lab": {"score": 99}},
        "nuked": {"name": "Nuked", "status": "testing", "lab": {"score": 98}},
        "odd": "not a build",
        "noscore": {"name": "No score", "status": "testing", "lab": {}}
      }
    }"#;

    fn lab() -> Lab {
        parse(SAMPLE, &["nuked".to_owned()]).unwrap()
    }

    fn by_id<'a>(lab: &'a Lab, id: &str) -> &'a Build {
        lab.builds.iter().find(|b| b.id == id).unwrap()
    }

    #[test]
    fn builds_keep_the_labs_score_best_first() {
        let lab = lab();
        let ids: Vec<&str> = lab.builds.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids, ["cnf", "darner", "rtonly"]); // held, nuked, odd and the one without a score are out
        assert_eq!((lab.testers, lab.reports), (2996, 5316));
        let off = by_id(&lab, "darner").off.as_ref().unwrap();
        assert_eq!((off.score, off.reached.as_str(), off.testers, off.fps), (75.3, "Playable", 600, Some(19.5)));
        assert_eq!((off.works, off.crashes, off.fps_range), (Some(0.89), Some(0.45), Some([19.0, 20.0])));
        assert_eq!((off.vram, off.ram, off.vram_more, off.ram_more), (Some(12.0), Some(26.0), false, true));
        assert_eq!(off.makers.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["NVIDIA", "AMD"]);
        assert_eq!(off.systems.len(), 2);
    }

    #[test]
    fn both_modes_are_read_and_an_untested_mode_is_none() {
        let lab = lab();
        let darner_on = by_id(&lab, "darner").on.as_ref().unwrap();
        assert_eq!((darner_on.score, darner_on.testers, darner_on.fps, darner_on.picture), (60.1, 137, Some(14.0), Some(0.8)));
        assert!(darner_on.makers.is_empty());
        let cnf_on = by_id(&lab, "cnf").on.as_ref().unwrap();
        assert_eq!((cnf_on.score, cnf_on.crashes, cnf_on.makers[0].name.as_str()), (85.2, Some(1.29), "AMD"));
        let rtonly = by_id(&lab, "rtonly");
        assert_eq!((rtonly.best.as_str(), rtonly.name.as_str()), ("on", "rtonly"));
        assert!(rtonly.off.is_none());
        assert_eq!((rtonly.on.as_ref().unwrap().reached.as_str(), rtonly.on.as_ref().unwrap().step), ("First frame", 2));
    }

    #[test]
    fn steps_and_kira_marks_come_in_kiras_language() {
        let keys = crate::portwatch::MILESTONES.iter().chain(KIRA_BUILDS.iter().map(|(_, key, _)| key)).chain(&["lab.step.none"]);
        for key in keys {
            for code in crate::lang::CODES {
                crate::lang::within(code, || assert!(tr(key) != *key, "{key} is missing in {code}.json"));
            }
        }
        let de = |f: fn() -> (usize, String)| crate::lang::within("de", f);
        assert_eq!(de(|| step_of("menu")), (3, "Hauptmenü".to_owned()));
        assert_eq!(de(|| step_of("someday")), (0, "Noch nicht erreicht".to_owned()));
        assert_eq!(crate::lang::english(|| step_of("complete")), (6, "Complete".to_owned()));
        let (said, runtime) = crate::lang::within("de", || kira_build("x", Some("iceboerg00/larp-amd"))).unwrap();
        assert_eq!((said.as_str(), runtime.as_deref()), ("CNF AMD-optimiert, unter Runtimes", Some("cnf-amd")));
        let bad = crate::lang::within("de", || parse("{}", &[])).unwrap_err();
        assert_eq!(bad, "Die Datei von PortWatch Lab enthält keine Builds.");
    }

    #[test]
    fn kiras_runtimes_are_marked_with_their_icon() {
        let lab = lab();
        assert_eq!(by_id(&lab, "darner").kira.as_deref(), Some("Darner, on Runtimes"));
        assert_eq!(by_id(&lab, "darner").runtime.as_deref(), Some("darner"));
        assert_eq!(by_id(&lab, "cnf").runtime.as_deref(), Some("larp"));
        // LarpCity left GitHub (2026-12-10): its code link and website are its own site's.
        assert_eq!(by_id(&lab, "cnf").url.as_deref(), Some("https://git.larpcity.xyz/larpcity/larp"));
        assert!(by_id(&lab, "darner").url.is_none() && by_id(&lab, "rtonly").kira.is_none());
        assert_eq!(by_id(&lab, "darner").site.as_ref().map(|s| s.label.as_str()), Some("Website"));
        assert_eq!(by_id(&lab, "cnf").site.as_ref().map(|s| s.url.as_str()), Some("https://larpcity.xyz"));
        let amd = kira_build("larp-amd", Some("iceboerg00/larp-amd")).unwrap();
        assert_eq!(amd.1.as_deref(), Some("cnf-amd"), "larp-amd is CNF AMD optimized, so its card gets Install / Play");
    }

    #[test]
    fn a_repo_off_github_is_read_with_its_host() {
        // community.json on 2026-12-10: the Lab's "cnf" entry is LarpCity on its own site.
        let b = serde_json::json!({"name": "LarpCity", "repo": "git.larpcity.xyz/larpcity/larp", "status": "testing",
            "lab": {"score": 90.7, "reached": "playable", "playable": true}, "testers": 636});
        let lab = build("cnf", &b, &[]).unwrap();
        assert_eq!(lab.runtime.as_deref(), Some("larp"), "LarpCity, not the author's CNF Original");
        assert_eq!(lab.url.as_deref(), Some("https://git.larpcity.xyz/larpcity/larp"));
        assert!(lab.repo.is_none(), "no GitHub repo to add as a build");
        assert_eq!(off_github("larpcity/larp"), None);
        assert_eq!(off_github("a/b/c"), None, "the first part must be a host");
        assert_eq!(off_github("git.x.y//c"), None);
    }

    #[test]
    fn taken_down_builds_come_from_the_tracker() {
        let tracker = serde_json::json!({"nukedBuilds": [{"lab": "victory-nvidia"}, {"lab": ""}, {"effort": "x"}]});
        assert_eq!(gone(&tracker), ["victory-nvidia"]);
        assert!(parse("{}", &[]).is_err() && parse("nope", &[]).is_err());
    }

    /// The whole real file, when `KIRA_LAB_SAMPLE` names a copy (never committed).
    #[test]
    fn the_real_file_reads() {
        let Some(path) = std::env::var_os("KIRA_LAB_SAMPLE") else { return };
        let lab = parse(&std::fs::read_to_string(path).unwrap(), &[]).unwrap();
        assert!(lab.builds.len() > 10);
        let first = &lab.builds[0];
        let best = if first.best == "on" { &first.on } else { &first.off };
        assert!(best.as_ref().unwrap().score > 50.0);
        assert!(lab.builds.iter().any(|b| b.id == "darner" && b.kira.is_some()));
    }
}
