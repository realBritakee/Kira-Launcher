//! WATCHER > BuildWatch: the ranking of buildwatch.online, a second fan site that lists GTA VI
//! runtimes (also ones PortWatch does not have, such as GIMZZY, a CNF fork). Its data is one
//! script file (`builds.js`: `window.BUILDWATCH_DATA = { ... };`); the JSON between the first
//! `{` and the last `}` is read. Fetched at most every hour and kept as
//! `%LOCALAPPDATA%\kira\buildwatch.txt` (not `.js`: a virus scanner holds a fresh script file
//! while it reads it, and the copy could not be kept) in the same way as PortWatch's board (portwatch.rs `kept`).
//!
//! BuildWatch's footer says its numbers are estimated with AI-assisted modelling from community
//! posts, and its test rigs are NVIDIA RTX 5060 Ti or RX 7800 XT cards: the page says so above the
//! list. Its top two link to Discord and Fluxer invites; Kira shows them, with
//! the button saying what opens. No pictures (avatars, screenshots): the page policy allows none.
//!
//! Untrusted like PortWatch's data: text is shown as plain text, links count only as
//! `http(s)://`, and `open_link` opens only links of the list last shown. Odd fields are skipped.

use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{Map, Value};

use crate::lang::{tr, trf};
use crate::portwatch::{text, web_link};

pub const SOURCE: &str = "https://buildwatch.online/builds.js";
/// The kept copy in Kira's folder; Kira 1.3 and older kept it as `buildwatch.js` ([`move_old_copy`]).
const KEPT: &str = "buildwatch.txt";
const OLD_KEPT: &str = "buildwatch.js";
const MAX_AGE: Duration = Duration::from_secs(60 * 60);

/// Test rig fields in the order shown, with the keys of our labels; other fields follow under their own key.
const RIG: [(&str, &str); 10] = [
    ("gpu", "bw.rig.gpu"),
    ("cpu", "bw.rig.cpu"),
    ("ram", "bw.rig.ram"),
    ("cpuRam", "bw.rig.cpu.ram"),
    ("resolution", "bw.rig.resolution"),
    ("upscaling", "bw.rig.upscaling"),
    ("frameGen", "bw.rig.frame.gen"),
    ("rayTracing", "bw.rig.ray.tracing"),
    ("consoleProfile", "bw.rig.console"),
    ("runtime", "bw.rig.runtime"),
];

/// Darner's benchmark writes its frame rates as fields instead of bars.
const FPS_FIELDS: [(&str, &str); 4] = [("avgFps", "bw.fps.avg"), ("medianFps", "bw.fps.median"), ("maxFps", "bw.fps.max"), ("minFps", "bw.fps.min")];

#[derive(Clone, Debug, Default, Serialize)]
pub struct Watch {
    pub updated: String,
    /// When this copy was fetched, seconds since 1970.
    pub fetched: u64,
    /// Why the copy is older than an hour (the last fetch failed).
    pub note: Option<String>,
    pub builds: Vec<Build>,
    pub low_end: Vec<LowEnd>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Build {
    pub name: String,
    pub author: String,
    pub score: Option<f64>,
    pub status: String,
    pub makers: Vec<String>,
    pub system: String,
    pub verified: bool,
    pub updated: String,
    pub desc: String,
    pub details: String,
    /// BuildWatch's own figures as it writes them ("95%"); `None` for "N/A".
    pub story: Option<String>,
    pub stability: Option<String>,
    pub graphics: Option<String>,
    pub fps: Option<String>,
    pub pros: Vec<String>,
    pub cons: Vec<String>,
    pub links: Vec<Link>,
    pub kira: Option<String>,
    pub runtime: Option<String>,
    /// The `owner/name` of its GitHub link (lower case): an added build's card (R1).
    pub repo: Option<String>,
    pub bench: Option<Bench>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Link {
    /// What opens: "GitHub", "Discord invite", "Fluxer invite", "Code (host)", "Website".
    pub label: String,
    pub url: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Fact {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Bar {
    pub label: String,
    pub value: f64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Bench {
    pub title: String,
    pub verdict: String,
    pub rig: Vec<Fact>,
    pub fps: Vec<Bar>,
    pub target_fps: Option<f64>,
    pub footer: String,
    pub frames: Vec<Fact>,
    pub memory: Vec<Fact>,
    pub note: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct LowEnd {
    pub name: String,
    pub score: Option<f64>,
    pub link: Link,
}

fn num(v: &Value, key: &str) -> Option<f64> {
    v.get(key)?.as_f64().filter(|f| f.is_finite())
}

fn texts(v: &Value, key: &str) -> Vec<String> {
    let list = v.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    list.iter().filter_map(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect()
}

/// A figure as written, or a number as text; "N/A" and empty are none.
fn figure(v: &Value, key: &str) -> Option<String> {
    let said = match v.get(key)? {
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.trim().to_owned(),
        _ => return None,
    };
    (!said.is_empty() && !said.eq_ignore_ascii_case("n/a")).then_some(said)
}

/// A number without needless decimals: 26 -> "26", 34.06 -> "34.06".
fn decimals(n: f64) -> String {
    format!("{}", (n * 100.0).round() / 100.0)
}

fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    rest.split(['/', '?', '#']).next().unwrap_or_default()
}

/// The `owner/name` of a GitHub repo link.
fn github_repo(url: &str) -> Option<String> {
    let host = host(url).to_lowercase();
    if host != "github.com" && host != "www.github.com" {
        return None;
    }
    let path: Vec<&str> = url.split('/').skip(3).filter(|p| !p.is_empty()).take(2).collect();
    (path.len() == 2).then(|| path.join("/"))
}

/// A link button named by what it opens.
pub fn link(url: &str, releases: bool) -> Option<Link> {
    let url = web_link(url)?;
    let h = host(&url).to_lowercase();
    let label = if releases {
        trf("bw.link.releases", &[("host", &h)])
    } else if github_repo(&url).is_some() {
        "GitHub".to_owned()
    } else if h == "discord.gg" || h.ends_with("discord.com") {
        tr("bw.link.discord")
    } else if h == "fluxer.gg" || h.ends_with(".fluxer.gg") {
        tr("bw.link.fluxer")
    } else if h == "git.gtahub.st" {
        "GTAHub".to_owned()
    } else if h.starts_with("git.") {
        trf("bw.link.code", &[("host", &h)])
    } else {
        tr("bw.link.website")
    };
    Some(Link { label, url })
}

fn rig(specs: &Map<String, Value>) -> Vec<Fact> {
    let fact = |label: &str, v: &Value| v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(|s| Fact { label: label.to_owned(), value: s.to_owned() });
    let known = RIG.iter().filter_map(|(key, label)| fact(&tr(label), specs.get(*key)?));
    let others = specs.iter().filter(|(k, _)| !RIG.iter().any(|(r, _)| r == k)).filter_map(|(k, v)| fact(k, v));
    known.chain(others).collect()
}

fn fps_bars(perf: &Value) -> Vec<Bar> {
    if let Some(bars) = perf.get("bars").and_then(Value::as_array) {
        let bar = |b: &Value| Some(Bar { label: Some(text(b, "label")).filter(|l| !l.is_empty())?, value: num(b, "value")? });
        return bars.iter().filter_map(bar).collect();
    }
    FPS_FIELDS.iter().filter_map(|(key, label)| Some(Bar { label: tr(label), value: num(perf, key)? })).collect()
}

fn footer(perf: &Value) -> String {
    let readings = perf.get("activeReadings").and_then(Value::as_u64).map(|n| trf("bw.readings", &[("count", &n)]));
    let parts = [Some(text(perf, "footerLeft")), Some(text(perf, "footerRight")), readings, Some(text(perf, "duration"))];
    parts.into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")
}

fn frames(ft: &Value) -> Vec<Fact> {
    let ms = [("medianMs", "bw.ft.median"), ("p90Ms", "bw.ft.p90"), ("p99Ms", "bw.ft.p99"), ("longestMs", "bw.ft.longest")];
    let counts = [("over50Ms", "bw.ft.over50"), ("over100Ms", "bw.ft.over100"), ("totalFrames", "bw.ft.total")];
    let ms = ms.iter().filter_map(|(k, l)| Some(Fact { label: tr(l), value: format!("{} ms", decimals(num(ft, k)?)) }));
    let counts = counts.iter().filter_map(|(k, l)| Some(Fact { label: tr(l), value: ft.get(*k)?.as_u64()?.to_string() }));
    ms.chain(counts).collect()
}

/// Memory as Darner's benchmark (`memory`, in MB) or the table form (`memoryTables`).
fn memory(b: &Value) -> Vec<Fact> {
    let mut facts = Vec::new();
    if let Some(m) = b.get("memory") {
        let mb = |k: &str| num(m, k).map(|v| format!("{} MB", decimals(v)));
        if let Some(peak) = mb("peakVramMb") {
            let value = mb("budgetVramMb").map_or_else(|| peak.clone(), |total| trf("bw.mem.of", &[("peak", &peak), ("total", &total)]));
            facts.push(Fact { label: tr("bw.mem.peak.vram"), value });
        }
        if let Some(free) = mb("minFreeRamMb") {
            facts.push(Fact { label: tr("bw.mem.low.ram"), value: free });
        }
    }
    let tables = b.get("memoryTables").unwrap_or(&Value::Null);
    for rows in ["ramRows", "vramRows"] {
        for row in tables.get(rows).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
            let parts = [("bw.mem.average", "avg"), ("bw.mem.peak", "peak"), ("bw.mem.lowest", "min")];
            let said: Vec<String> = parts.iter().map(|(w, k)| (w, text(row, k))).filter(|(_, v)| !v.is_empty()).map(|(w, v)| trf(w, &[("value", &v)])).collect();
            let label = text(row, "label");
            if !label.is_empty() && !said.is_empty() {
                facts.push(Fact { label, value: said.join(" · ") });
            }
        }
    }
    facts
}

fn bench(b: &Value) -> Option<Bench> {
    if !b.is_object() {
        return None;
    }
    let empty = Value::Null;
    let perf = b.get("performance").unwrap_or(&empty);
    Some(Bench {
        title: text(b, "title"),
        verdict: text(b, "verdict"),
        rig: b.get("specs").and_then(Value::as_object).map(rig).unwrap_or_default(),
        fps: fps_bars(perf),
        target_fps: num(perf, "targetFps"),
        footer: footer(perf),
        frames: frames(b.get("frameTime").unwrap_or(&empty)),
        memory: memory(b),
        note: text(b, "note"),
    })
}

/// Graphics card makers: one word or a list ("nvidia", ["nvidia", "amd"]).
fn makers(v: Option<&Value>) -> Vec<String> {
    let name = |s: &str| match s.trim().to_lowercase().as_str() {
        "nvidia" => Some("NVIDIA".to_owned()),
        "amd" => Some("AMD".to_owned()),
        "intel" => Some("Intel".to_owned()), // i18n: a maker's name
        "" => None,
        other => Some(other.to_owned()),
    };
    match v {
        Some(Value::String(s)) => name(s).into_iter().collect(),
        Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).filter_map(name).collect(),
        _ => Vec::new(),
    }
}

fn system(v: &Value) -> String {
    match text(v, "os").to_lowercase().as_str() {
        "windows" => "Windows".into(),
        "linux" => "Linux".into(),
        other => other.to_owned(),
    }
}

fn build(p: &Value) -> Option<Build> {
    let name = text(p, "name");
    if name.is_empty() {
        return None;
    }
    let main = p.get("url").and_then(Value::as_str).and_then(|u| link(u, false));
    let releases = p.get("releasesUrl").and_then(Value::as_str).and_then(|u| link(u, true));
    let repo = main.as_ref().and_then(|l| github_repo(&l.url)).map(|r| r.to_lowercase());
    // A repo that left GitHub (portwatch.rs `moved`): code and releases from its new home.
    let (main, releases) = match repo.as_deref().and_then(crate::portwatch::moved) {
        Some(home) => (link(home, false), link(&format!("{home}/releases"), true)),
        None => (main, releases),
    };
    let (kira, runtime) = crate::lab::kira_build(&name.to_lowercase(), repo.as_deref()).unzip();
    let metrics = p.get("metrics").unwrap_or(&Value::Null);
    Some(Build {
        author: text(p, "author"),
        score: num(p, "score").map(|s| s.clamp(0.0, 100.0)),
        status: text(p, "status"),
        makers: makers(p.get("vendor")),
        system: system(p),
        verified: p.get("verified") == Some(&Value::Bool(true)),
        updated: text(p, "updated"),
        desc: text(p, "desc"),
        details: text(p, "details"),
        story: figure(metrics, "story"),
        stability: figure(metrics, "stability"),
        graphics: figure(metrics, "graphics"),
        fps: figure(metrics, "fps"),
        pros: texts(p, "pros"),
        cons: texts(p, "cons"),
        links: main.into_iter().chain(releases).chain(runtime.clone().flatten().as_deref().and_then(crate::lab::site)).collect(),
        kira,
        runtime: runtime.flatten(),
        repo,
        bench: p.get("benchmark").and_then(bench),
        name,
    })
}

/// The low-end list names builds only by link: the name comes from the list when it is there.
fn low_end(v: &Value, builds: &[Build]) -> Option<LowEnd> {
    let link = link(v.get("url")?.as_str()?, false)?;
    let listed = builds.iter().find(|b| b.links.iter().any(|l| l.url.eq_ignore_ascii_case(&link.url)));
    let name = listed.map(|b| b.name.clone()).or_else(|| github_repo(&link.url)).unwrap_or_else(|| link.url.clone());
    Some(LowEnd { name, score: num(v, "score"), link })
}

/// BuildWatch's list from `builds.js`'s text: the object between the first `{` and the last `}`.
pub fn parse(script: &str) -> Result<Watch, String> {
    let (Some(start), Some(end)) = (script.find('{'), script.rfind('}')) else {
        return Err(tr("bw.err.no.data"));
    };
    if end < start {
        return Err(tr("bw.err.no.data"));
    }
    let root: Value = serde_json::from_str(&script[start..=end]).map_err(|e| trf("bw.err.parse", &[("error", &e)]))?;
    let projects = root.get("projects").and_then(Value::as_array).ok_or_else(|| tr("bw.err.no.projects"))?;
    let mut builds: Vec<Build> = projects.iter().filter_map(build).collect();
    builds.sort_by(|a, b| b.score.unwrap_or(-1.0).total_cmp(&a.score.unwrap_or(-1.0)));
    let low = root.get("lowEndRanking").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let low_end = low.iter().filter_map(|v| low_end(v, &builds)).collect();
    Ok(Watch { updated: text(&root, "updated"), builds, low_end, ..Watch::default() })
}

/// One fetch at a time.
static FETCHING: Mutex<()> = Mutex::new(());
/// The list last given to the page: `open_link` opens only its links.
static SHOWN: Mutex<Option<Watch>> = Mutex::new(None);

/// When the player last refreshed the list.
static LAST_REFRESH: Mutex<Option<Instant>> = Mutex::new(None);

/// The list, fetched again only when the kept copy is an hour old; a failed fetch keeps the old
/// copy and says why. `refresh` (the player's button) fetches now, at most once per
/// [`crate::portwatch::REFRESH_GAP`].
pub fn watch(refresh: bool) -> Result<Watch, String> {
    let _one = FETCHING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(home) = crate::config::kira_home() {
        move_old_copy(&home);
    }
    let now = refresh && crate::portwatch::refresh_allowed(&LAST_REFRESH, Instant::now());
    let max_age = if now { Duration::ZERO } else { MAX_AGE };
    let (script, note, fetched) = crate::portwatch::kept(KEPT, SOURCE, max_age, |t| parse(t).map(drop));
    let script = script.ok_or_else(|| note.clone().unwrap_or_else(|| tr("bw.not.fetched")))?;
    let mut watch = parse(&script)?;
    watch.fetched = fetched;
    watch.note = note;
    *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = Some(watch.clone());
    Ok(watch)
}

/// The old `buildwatch.js` in `home` becomes `buildwatch.txt` once, keeping its date, so the list
/// shows at once without a new fetch; when the new copy is already there, the old one goes.
fn move_old_copy(home: &Path) {
    let (old, new) = (home.join(OLD_KEPT), home.join(KEPT));
    if !old.is_file() {
        return;
    }
    if new.is_file() || crate::config::rename_soon(&old, &new).is_err() {
        let _ = std::fs::remove_file(&old); // still held: the next start tries again, nothing reads it
    }
}

pub fn on_list(watch: &Watch, url: &str) -> bool {
    let builds = watch.builds.iter().flat_map(|b| b.links.iter());
    builds.chain(watch.low_end.iter().map(|l| &l.link)).any(|l| l.url == url)
}

/// `url` is a link of the list last shown.
pub fn shown(url: &str) -> bool {
    SHOWN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|w| on_list(w, url))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_js_copy_becomes_the_txt_copy_once() {
        let home = std::env::temp_dir().join(format!("kira-launcher-bwcopy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        std::fs::write(home.join(OLD_KEPT), "old list").unwrap();
        move_old_copy(&home);
        assert_eq!(std::fs::read_to_string(home.join(KEPT)).unwrap(), "old list");
        assert!(!home.join(OLD_KEPT).exists());
        move_old_copy(&home);
        assert_eq!(std::fs::read_to_string(home.join(KEPT)).unwrap(), "old list", "nothing to move twice");
        std::fs::write(home.join(OLD_KEPT), "older list").unwrap();
        move_old_copy(&home);
        assert_eq!(std::fs::read_to_string(home.join(KEPT)).unwrap(), "old list", "a newer txt copy stays");
        assert!(!home.join(OLD_KEPT).exists(), "the old copy goes");
        std::fs::remove_dir_all(&home).unwrap();
    }

    /// The real file's shapes (2026-12-05 19:02 UTC), trimmed, with odd entries added on purpose.
    const SAMPLE: &str = r##"window.BUILDWATCH_DATA = {
      "updated": "2026-12-04T17:14:28Z",
      "lowEndRanking": [
        {"url": "https://github.com/lmaoroflexe/victory-lowmem", "score": 74},
        {"url": "https://github.com/someone/not-listed", "score": 50},
        {"url": "javascript:alert(1)", "score": 99}
      ],
      "projects": [
        {"name": "CNF", "author": "CNF", "avatar": "https://example.com/a.webp", "score": 92, "status": "Playable",
         "vendor": "nvidia", "os": "windows", "verified": true, "url": "https://fluxer.gg/4DO7J7CJ", "repoPopup": true,
         "metrics": {"story": "N/A", "stability": "90%", "graphics": "92%", "fps": "16"},
         "pros": ["Best picture.", 3, ""], "cons": ["Slow."],
         "benchmark": {"title": "CNF report", "verdict": "#1 Visual Parity",
           "specs": {"consoleProfile": "Xbox Series X", "gpu": "NVIDIA RTX 5060 Ti 16GB", "ram": "32 GB", "odd": 5, "extra": "Yes"},
           "performance": {"targetFps": 60, "bars": [{"label": "Average", "value": 16.3}, {"label": "", "value": 1}, {"label": "Max", "value": "x"}],
                           "footerLeft": "6,340 logged frames", "footerRight": "~9 minutes"},
           "frameTime": {"totalFrames": 6340, "medianMs": 63.8, "p99Ms": 108, "over50Ms": 1150, "longestMs": 182.8}}},
        {"name": "GIMZZY", "author": "GIMZZY", "score": 94, "status": "Playable", "vendor": "nvidia", "os": "windows",
         "verified": true, "url": "https://discord.gg/CCP2ej65yg", "gimzzyPopup": true,
         "metrics": {"story": "N/A", "stability": "95%", "graphics": "90%", "fps": "26"}, "pros": [], "cons": []},
        {"name": "Darner", "author": "tyr0nsur", "score": 83, "vendor": "nvidia", "os": "windows",
         "url": "https://git.gtahub.st/TrustNo1/Darner", "metrics": {"fps": 17},
         "benchmark": {"verdict": "Experimental", "performance": {"avgFps": 17.1, "medianFps": 18.1, "minFps": 0.4,
           "activeReadings": 76, "duration": "Approximately 7 minutes"},
           "memory": {"peakVramMb": 13004, "budgetVramMb": 14816, "minFreeRamMb": 778}}},
        {"name": "ReVIctory", "author": "ReTerryDavis", "score": 82, "vendor": "amd", "os": "windows",
         "url": "https://github.com/ReTerryDavis/ReVIctory", "metrics": {}},
        {"name": "JAXE", "score": 72, "vendor": ["nvidia", "amd", 4], "os": "windows", "url": "https://git.gtahub.st/MrEikka/jaxe"},
        {"name": "mandy", "score": 79, "vendor": "nvidia", "os": "linux", "url": "https://git.leonida.now/leonida/mandy/releases",
         "releasesUrl": "https://git.leonida.now/leonida/mandy/releases",
         "benchmark": {"memoryTables": {"ramRows": [{"label": "Working set", "avg": "31.84 GB", "peak": "37.15 GB", "min": "—"}, {"label": "", "avg": "1"}]}}},
        {"name": "Whiplash", "score": 55, "status": "In-Game", "url": "#", "verified": false},
        {"name": "victory-lowmem", "score": 68, "url": "https://github.com/lmaoroflexe/victory-lowmem"},
        {"name": "No score", "url": "https://github.com/a/b"},
        {"name": ""},
        "not a project"
      ]
    };"##;

    fn watch() -> Watch {
        parse(SAMPLE).unwrap()
    }

    fn by_name<'a>(w: &'a Watch, name: &str) -> &'a Build {
        w.builds.iter().find(|b| b.name == name).unwrap()
    }

    #[test]
    fn benchmark_labels_come_in_kiras_language() {
        for (_, key) in RIG.iter().chain(&FPS_FIELDS) {
            for code in crate::lang::CODES {
                crate::lang::within(code, || assert!(tr(key) != *key, "{key} is missing in {code}.json"));
            }
        }
        let w = crate::lang::within("de", watch);
        let cnf = by_name(&w, "CNF").bench.as_ref().unwrap();
        assert_eq!(cnf.rig[0].label, "Grafikkarte");
        let darner = by_name(&w, "Darner").bench.as_ref().unwrap();
        assert_eq!(darner.fps[0].label, "Durchschnitt");
        assert_eq!(darner.footer, "76 Messungen · Approximately 7 minutes", "BuildWatch's own words stay");
        assert_eq!(darner.memory[0], Fact { label: "Höchster Grafikspeicher".into(), value: "13004 MB von 14816 MB".into() });
        let mandy = by_name(&w, "mandy").bench.as_ref().unwrap();
        assert_eq!(mandy.memory[0].value, "Schnitt 31.84 GB · Spitze 37.15 GB · Tiefstwert —");
        assert_eq!(crate::lang::within("de", || parse("no data")).unwrap_err(), "Die Datei von BuildWatch wurde nicht verstanden: kein Datenobjekt.");
        assert_eq!(crate::lang::english(|| trf("bw.readings", &[("count", &1)])), "1 reading");
    }

    #[test]
    fn builds_are_read_best_score_first() {
        let w = watch();
        let names: Vec<&str> = w.builds.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, ["GIMZZY", "CNF", "Darner", "ReVIctory", "mandy", "JAXE", "victory-lowmem", "Whiplash", "No score"]);
        let cnf = by_name(&w, "CNF");
        assert_eq!((cnf.score, cnf.status.as_str(), cnf.system.as_str(), cnf.verified), (Some(92.0), "Playable", "Windows", true));
        assert_eq!((cnf.story.as_deref(), cnf.stability.as_deref(), cnf.fps.as_deref()), (None, Some("90%"), Some("16")));
        assert_eq!(cnf.pros, ["Best picture."]);
        assert_eq!(by_name(&w, "Darner").fps.as_deref(), Some("17")); // a number where text was expected
        assert_eq!(by_name(&w, "JAXE").makers, ["NVIDIA", "AMD"]);
        assert_eq!(by_name(&w, "mandy").system, "Linux");
        assert!(by_name(&w, "No score").score.is_none());
    }

    #[test]
    fn links_say_what_they_open() {
        let w = crate::lang::english(watch);
        let label = |name: &str| by_name(&w, name).links.iter().map(|l| l.label.as_str()).collect::<Vec<_>>();
        assert_eq!(label("GIMZZY"), ["Discord invite"]);
        assert_eq!(label("CNF"), ["Fluxer invite"]);
        assert_eq!(label("Darner"), ["GTAHub", "Website"]);
        assert_eq!(label("ReVIctory"), ["GitHub"]);
        assert_eq!(label("mandy"), ["Code (git.leonida.now)", "Releases (git.leonida.now)"]);
        assert_eq!(crate::lang::english(|| link("https://buildwatch.online/x", false)).unwrap().label, "Website");
        let de = crate::lang::within("de", watch);
        let de_label = |name: &str| by_name(&de, name).links.iter().map(|l| l.label.clone()).collect::<Vec<_>>();
        assert_eq!(de_label("GIMZZY"), ["Discord-Einladung"]);
        assert_eq!(de_label("Darner"), ["GTAHub", "Webseite"], "names of sites stay");
        assert_eq!(de_label("mandy"), ["Code (git.leonida.now)", "Releases (git.leonida.now)"]);
        assert!(label("Whiplash").is_empty()); // "#" is no link
        assert_eq!(github_repo("https://github.com/ReTerryDavis/ReVIctory/releases").as_deref(), Some("ReTerryDavis/ReVIctory"));
        assert!(github_repo("https://github.com/only").is_none() && github_repo("https://evil.com/github.com/a/b").is_none());
    }

    #[test]
    fn larpcitys_github_links_point_to_its_own_site() {
        let p: Value = serde_json::from_str(r#"{"name": "LarpCity", "score": 80, "url": "https://github.com/larpcity/larp",
            "releasesUrl": "https://github.com/larpcity/larp/releases"}"#).unwrap();
        let b = build(&p).unwrap();
        let links: Vec<(&str, &str)> = b.links.iter().map(|l| (l.label.as_str(), l.url.as_str())).collect();
        assert_eq!(links, [
            ("Code (git.larpcity.xyz)", "https://git.larpcity.xyz/larpcity/larp"),
            ("Releases (git.larpcity.xyz)", "https://git.larpcity.xyz/larpcity/larp/releases"),
            ("Website", "https://larpcity.xyz"),
        ]);
        assert_eq!(b.runtime.as_deref(), Some("larp"), "still known as Kira's LarpCity by its old repo");
    }

    #[test]
    fn kiras_runtimes_are_marked() {
        let w = watch();
        assert_eq!(by_name(&w, "CNF").runtime.as_deref(), Some("cnf"), "the author's CNF (a Fluxer link, no repo)");
        assert_eq!(by_name(&w, "Darner").kira.as_deref(), Some("Darner, on Runtimes"));
        assert_eq!(by_name(&w, "ReVIctory").runtime.as_deref(), Some("revictory"));
        assert!(by_name(&w, "GIMZZY").kira.is_none());
    }

    #[test]
    fn benchmarks_in_both_shapes() {
        let w = watch();
        let cnf = by_name(&w, "CNF").bench.as_ref().unwrap();
        assert_eq!(cnf.verdict, "#1 Visual Parity");
        let rig: Vec<(&str, &str)> = cnf.rig.iter().map(|f| (f.label.as_str(), f.value.as_str())).collect();
        assert_eq!(rig, [("Graphics card", "NVIDIA RTX 5060 Ti 16GB"), ("RAM", "32 GB"), ("Console profile", "Xbox Series X"), ("extra", "Yes")]);
        assert_eq!(cnf.fps, [Bar { label: "Average".into(), value: 16.3 }]);
        assert_eq!((cnf.target_fps, cnf.footer.as_str()), (Some(60.0), "6,340 logged frames · ~9 minutes"));
        let frames: Vec<&str> = cnf.frames.iter().map(|f| f.value.as_str()).collect();
        assert_eq!(frames, ["63.8 ms", "108 ms", "182.8 ms", "1150", "6340"]);
        let darner = by_name(&w, "Darner").bench.as_ref().unwrap();
        let fps: Vec<(&str, f64)> = darner.fps.iter().map(|b| (b.label.as_str(), b.value)).collect();
        assert_eq!(fps, [("Average", 17.1), ("Median", 18.1), ("Min", 0.4)]);
        assert_eq!(darner.footer, "76 readings · Approximately 7 minutes");
        assert_eq!(darner.memory[0], Fact { label: "Peak video memory".into(), value: "13004 MB of 14816 MB".into() });
        assert_eq!(darner.memory[1].value, "778 MB");
        let mandy = by_name(&w, "mandy").bench.as_ref().unwrap();
        assert_eq!(mandy.memory, [Fact { label: "Working set".into(), value: "average 31.84 GB · peak 37.15 GB · lowest —".into() }]);
        assert!(by_name(&w, "GIMZZY").bench.is_none());
    }

    #[test]
    fn low_end_list_and_only_shown_links_open() {
        let w = watch();
        let low: Vec<(&str, Option<f64>)> = w.low_end.iter().map(|l| (l.name.as_str(), l.score)).collect();
        assert_eq!(low, [("victory-lowmem", Some(74.0)), ("someone/not-listed", Some(50.0))]);
        assert!(on_list(&w, "https://discord.gg/CCP2ej65yg"));
        assert!(on_list(&w, "https://github.com/someone/not-listed"));
        assert!(!on_list(&w, "https://example.com/a.webp")); // avatars are never links
        assert!(parse("window.X = 1;").is_err() && parse("} {").is_err() && parse("{\"projects\": 1}").is_err());
    }

    /// The whole real file, when `KIRA_BUILDWATCH_SAMPLE` names a copy (never committed).
    #[test]
    fn the_real_file_reads() {
        let Some(path) = std::env::var_os("KIRA_BUILDWATCH_SAMPLE") else { return };
        let w = parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert!(w.builds.len() > 10 && !w.low_end.is_empty());
        assert!(w.builds.iter().filter(|b| b.bench.is_some()).all(|b| !b.bench.as_ref().unwrap().fps.is_empty()));
        assert!(w.builds.iter().any(|b| b.name == "Darner" && b.kira.is_some()));
    }
}
