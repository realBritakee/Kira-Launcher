//! PORTWATCH page: the port race, news, press headlines and takedowns from PortWatch VI's
//! public data file (`tracker.json`, refreshed by its scout every 3 hours). Windows' curl.exe
//! fetches it when the page asks and the kept copy (`%LOCALAPPDATA%\kira\portwatch.json`) is
//! older than 3 hours; a new copy replaces the old one only when it can be read, so the page
//! still shows the last good board offline.
//!
//! The progress bar is computed here from the method PortWatch publishes on its page (a ladder
//! to Playable at 50 %, then four tracks to 100 %), in our own code: the site's scripts carry
//! no licence. Checked against the real file of 2026-12-05 19:09 UTC: leader 91.3, top-3
//! average 89.3, the same numbers as the site's own `history`.
//!
//! Everything from the file is untrusted: the page shows it as plain text only, a link counts
//! only when it starts with `http://` or `https://`, and `open_link` opens only links that are
//! on the kept board. Fields that are missing or of another shape are skipped, never an error.

use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

use serde::Serialize;
use serde_json::Value;

use crate::lang::{tr, trf};

const SOURCE: &str = "https://portwatch-vi.xyz/data/tracker.json";
/// The site refreshes every 3 hours, so a younger copy is never fetched again.
const MAX_AGE: Duration = Duration::from_secs(3 * 60 * 60);
/// The Lab's scores are rewritten about every 15 minutes.
const LAB_MAX_AGE: Duration = Duration::from_secs(15 * 60);
/// The least time between two refreshes the player asks for (the WATCHER page's button).
pub const REFRESH_GAP: Duration = Duration::from_secs(30);
/// The sites the WATCHER page links to under its refresh button; `open_link` opens these too.
pub const SITES: [&str; 2] = ["https://portwatch-vi.xyz", "https://buildwatch.online"];
/// The sidebar's "Join Fluxer" and "Support Kira" buttons.
pub const SIDE_LINKS: [&str; 2] = ["https://fluxer.gg/oAMTSUhJ", "https://ko-fi.com/britakee"];
/// When the player last refreshed the board.
static LAST_REFRESH: Mutex<Option<Instant>> = Mutex::new(None);

/// The ladder to Playable: (key in `gta`, its mark in %); the names are `MILESTONES` 1 to 5.
const LADDER: [(&str, f64); 5] = [("loads", 10.0), ("boots", 20.0), ("menu", 30.0), ("world", 40.0), ("playable", 50.0)];
/// The groundwork parts that fill the first 10 %, and their weights.
const GROUNDWORK: [(&str, f64); 4] = [("loader", 0.20), ("shaders", 0.28), ("graphics", 0.32), ("proven", 0.20)];
/// The four tracks past Playable and their weights: story, rendering, performance, stability.
const TRACK_WEIGHTS: [f64; 4] = [0.35, 0.25, 0.20, 0.20];
/// A playable build runs at full marks for performance at this average frame rate.
const FULL_FPS: f64 = 30.0;
/// Stability written as a word instead of a number.
const STABILITY_WORDS: [(&str, f64); 6] =
    [("unknown", 0.0), ("constant", 0.0), ("often", 0.25), ("sometimes", 0.55), ("rarely", 0.8), ("stable", 1.0)];

/// Kira's runtimes and where they come from, marked on the board (repo in lower case).
/// Darner continues VIctory-NVIDIA (same author; Darner's docs cite its pull requests).
const KIRA_MARKS: [(&str, &str); 4] = [
    ("trustno1-coder/victory-nvidia", "kira.mark.darner"),
    ("reterrydavis/revictory", "kira.mark.revictory"),
    ("larpcity/larp", "kira.mark.cnf.main"),
    ("gamingwithhomie/larp", "kira.mark.cnf.main"),
];

#[derive(Clone, Debug, Default, Serialize)]
pub struct Board {
    /// When the site's scout last wrote the file (ISO time, as written).
    pub updated: String,
    /// When this copy was fetched, seconds since 1970.
    pub fetched: u64,
    /// Why the copy is older than 3 hours (the last fetch failed).
    pub note: Option<String>,
    pub leader: Option<Leader>,
    pub top3: f64,
    pub furthest: String,
    pub ports: Vec<Port>,
    pub news: Vec<News>,
    pub headlines: Vec<Press>,
    pub takedowns: Vec<Takedown>,
    /// Builds taken off GitHub (`nukedBuilds`): their cards say so and Install stays off.
    pub nuked: Vec<Nuked>,
    /// PortWatch Lab, the race (lab.rs); `None` when it could not be fetched yet.
    pub lab: Option<crate::lab::Lab>,
    pub lab_note: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Leader {
    pub name: String,
    pub score: f64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Port {
    pub id: String,
    pub name: String,
    pub repo: Option<String>,
    pub url: Option<String>,
    pub byline: String,
    pub gpu: Vec<String>,
    pub approach: String,
    pub summary: String,
    pub highlights: Vec<String>,
    pub blockers: Vec<String>,
    pub stars: Option<u64>,
    pub score: f64,
    pub reached: String,
    /// Index into the milestones (as `Score::step`).
    #[serde(skip)]
    pub step: usize,
    /// Story, rendering, performance and stability (0..1), shown once a build is playable.
    pub tracks: Option<[f64; 4]>,
    pub fps: Option<f64>,
    /// No public code: listed, but not ranked.
    pub private: bool,
    /// Taken offline: the date and the site's note.
    pub gone: Option<String>,
    /// Counts in the headline numbers.
    pub counts: bool,
    pub watchlist: bool,
    /// What it is to Kira, when it is one of Kira's runtimes or their source.
    pub kira: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct News {
    pub id: String,
    pub date: String,
    pub category: String,
    pub title: String,
    pub dek: String,
    pub body: Vec<String>,
    pub sources: Vec<Press>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Press {
    pub title: String,
    pub outlet: String,
    pub url: String,
    pub date: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Takedown {
    pub date: String,
    pub url: String,
    pub repos: u64,
    pub gta6: bool,
    /// Names of the ports on the board that the notice named.
    pub ports: Vec<String>,
}

/// A build taken off GitHub, from tracker.json's `nukedBuilds`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Nuked {
    /// `owner/name` as written.
    pub repo: String,
    pub name: String,
    pub date: String,
    /// `dmca` (copyright notice) or `tos` (GitHub's terms); anything else is shown as written.
    pub cause: String,
    /// The notice, when it is a web link.
    pub url: Option<String>,
}

/// One port's place on the scale.
#[derive(Clone, Debug, PartialEq)]
pub struct Score {
    pub score: f64,
    /// Index into the milestones: 0 groundwork, 1..=5 the ladder, 6 complete.
    pub step: usize,
    pub tracks: [f64; 4],
}

/// The milestones' names (keys): groundwork, the ladder, complete. The Lab (lab.rs) names its steps the same.
pub const MILESTONES: [&str; 7] = ["scale.s0", "ladder.exe", "scale.s2", "scale.s3", "scale.s4", "scale.s5", "lab.step.complete"];

pub fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).map(str::trim).unwrap_or_default().to_owned()
}

fn texts(v: &Value, key: &str) -> Vec<String> {
    let list = v.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    list.iter().filter_map(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect()
}

/// A number from 0 to 1; `true` is 1, anything else that is no number is 0.
fn share(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Bool(true)) => 1.0,
        Some(n) => n.as_f64().filter(|f| f.is_finite()).unwrap_or(0.0).clamp(0.0, 1.0),
        None => 0.0,
    }
}

/// `text` when it is a web link, else nothing.
pub fn web_link(text: &str) -> Option<String> {
    let t = text.trim();
    let web = t.starts_with("https://") || t.starts_with("http://");
    let clean = !t.chars().any(|c| c.is_whitespace() || c.is_control() || c == '"');
    (web && clean && t.len() > 8).then(|| t.to_owned())
}

fn link(v: &Value, key: &str) -> Option<String> {
    web_link(v.get(key)?.as_str()?)
}

/// Addresses a list may still name for a project that is back on GitHub, with its address there:
/// LarpCity used its own site git.larpcity.xyz from 2026-12-10 and releases on GitHub again since
/// 2026-12-11. LarpCity Neo stays on that site, so only these addresses are replaced.
const RETURNED: [(&str, &str); 4] = [
    ("https://github.com/gamingwithhomie/larp", "https://github.com/larpcity/larp"), // the account's old name
    ("https://git.larpcity.xyz", "https://github.com/larpcity/larp"),
    ("https://git.larpcity.xyz/larpcity/larp", "https://github.com/larpcity/larp"),
    ("https://git.larpcity.xyz/larpcity/larp/releases", "https://github.com/larpcity/larp/releases"),
];

/// `url`, or its address on GitHub when the project came back there.
pub fn current_home(url: String) -> String {
    let asked = url.trim_end_matches('/');
    RETURNED.iter().find(|(old, _)| old.eq_ignore_ascii_case(asked)).map_or(url, |(_, now)| (*now).to_owned())
}

/// The code link of GitHub repo `owner/name`.
pub fn repo_link(repo: &str) -> Option<String> {
    web_link(&format!("https://github.com/{repo}")).map(current_home)
}

fn stability(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::String(word)) => STABILITY_WORDS.iter().find(|(w, _)| w == word).map_or(0.0, |(_, s)| *s),
        other => share(other),
    }
}

/// The track values (story, rendering, performance, stability) from a port's `gta` block.
fn tracks(gta: &Value) -> [f64; 4] {
    let fps = gta.get("fps").and_then(Value::as_f64).filter(|f| f.is_finite()).unwrap_or(0.0);
    [share(gta.get("story")), share(gta.get("render")), (fps / FULL_FPS).clamp(0.0, 1.0), stability(gta.get("stability"))]
}

/// A port's place on the scale, by the published method: groundwork fills 0-10 %; each
/// ladder step needs the one before it, a partial step counts its share of the way to its
/// mark; past Playable the four weighted tracks fill 50-100 %. A score the site sets by hand
/// (`manualScore`) wins.
pub fn score(gta: &Value, groundwork: &Value, manual: Option<f64>) -> Score {
    let gw: f64 = GROUNDWORK.iter().map(|(key, weight)| weight * share(groundwork.get(*key))).sum();
    let mut score = LADDER[0].1 * gw;
    let mut mark = score;
    let mut step = 0;
    for (i, (key, at)) in LADDER.iter().enumerate() {
        let v = share(gta.get(*key));
        if v >= 1.0 {
            (score, mark, step) = (*at, *at, i + 1);
            continue;
        }
        if v > 0.0 {
            score = score.max(mark + v * (at - mark));
        }
        break;
    }
    let tracks = tracks(gta);
    if step == LADDER.len() {
        let quality: f64 = tracks.iter().zip(TRACK_WEIGHTS).map(|(t, w)| t * w).sum();
        score = 50.0 + quality * 50.0;
        if quality >= 1.0 {
            step = MILESTONES.len() - 1;
        }
    }
    if let Some(manual) = manual.filter(|m| m.is_finite()) {
        score = manual.clamp(0.0, 100.0);
    }
    Score { score: (score * 10.0).round() / 10.0, step, tracks }
}

fn kira_mark(repo: Option<&str>, related: &[String]) -> Option<String> {
    let mut repos = repo.into_iter().chain(related.iter().map(String::as_str));
    repos.find_map(|r| {
        let r = r.to_lowercase();
        KIRA_MARKS.iter().find(|(m, _)| *m == r).map(|(_, said)| tr(said))
    })
}

fn gone(e: &Value) -> Option<(String, bool)> {
    let nuked = e.get("nuked").filter(|n| n.is_object())?;
    let said = [text(nuked, "at"), text(nuked, "note")].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>();
    let keep = nuked.get("keepScore") == Some(&Value::Bool(true));
    Some((if said.is_empty() { tr("pw.gone.offline") } else { said.join(": ") }, keep))
}

fn port(e: &Value) -> Option<Port> {
    let name = Some(text(e, "name")).filter(|n| !n.is_empty()).or_else(|| Some(text(e, "id")).filter(|i| !i.is_empty()))?;
    let repo = Some(text(e, "repo")).filter(|r| r.contains('/'));
    let empty = Value::Null;
    let gta = e.get("gta").unwrap_or(&empty);
    let s = score(gta, e.get("groundwork").unwrap_or(&empty), e.get("manualScore").and_then(Value::as_f64));
    let playable = s.step >= LADDER.len();
    let gone = gone(e);
    Some(Port {
        id: text(e, "id"),
        url: repo.as_deref().and_then(repo_link),
        kira: kira_mark(repo.as_deref(), &texts(e, "related")),
        private: repo.is_none(),
        repo,
        name,
        byline: text(e, "byline"),
        gpu: texts(e, "gpu"),
        approach: text(e, "approach"),
        summary: text(e, "summary"),
        highlights: texts(e, "highlights"),
        blockers: texts(e, "blockers"),
        stars: e.get("stats").and_then(|s| s.get("stars")).and_then(Value::as_u64),
        score: s.score,
        reached: tr(MILESTONES[s.step]),
        step: s.step,
        tracks: playable.then_some(s.tracks),
        fps: gta.get("fps").and_then(Value::as_f64).filter(|f| *f > 0.0 && playable),
        counts: gone.as_ref().is_none_or(|(_, keep)| *keep),
        gone: gone.map(|(said, _)| said),
        watchlist: text(e, "tier") == "watchlist",
    })
}

fn press(v: &Value) -> Option<Press> {
    let title = text(v, "title");
    let url = link(v, "url").or_else(|| link(v, "link"))?;
    (!title.is_empty()).then(|| Press { title, outlet: text(v, "outlet"), url, date: text(v, "date") })
}

fn news(v: &Value) -> Option<News> {
    let title = text(v, "title");
    if title.is_empty() {
        return None;
    }
    let sources = v.get("sources").and_then(Value::as_array).map(|l| l.iter().filter_map(press).collect());
    Some(News {
        id: text(v, "id"),
        date: Some(text(v, "publishedAt")).filter(|d| !d.is_empty()).unwrap_or_else(|| text(v, "date")),
        category: text(v, "category"),
        title,
        dek: text(v, "dek"),
        body: texts(v, "body"),
        sources: sources.unwrap_or_default(),
    })
}

fn takedown(v: &Value, ports: &[Port]) -> Option<Takedown> {
    let url = link(v, "url")?;
    let named = texts(v, "tracked");
    let names = named.iter().map(|id| ports.iter().find(|p| &p.id == id).map_or(id.clone(), |p| p.name.clone()));
    Some(Takedown {
        date: text(v, "date"),
        url,
        repos: v.get("repoCount").and_then(Value::as_u64).unwrap_or(0),
        gta6: v.get("gta6") == Some(&Value::Bool(true)),
        ports: names.collect(),
    })
}

/// One `nukedBuilds` entry; without a repository (`owner/name`) it cannot mark a card and is skipped.
fn nuked(v: &Value) -> Option<Nuked> {
    let repo = Some(text(v, "repo")).filter(|r| r.split('/').count() == 2 && !r.contains(char::is_whitespace))?;
    let name = Some(text(v, "name")).filter(|n| !n.is_empty()).unwrap_or_else(|| repo.clone());
    Some(Nuked { name, date: text(v, "at"), cause: text(v, "cause"), url: link(v, "url"), repo })
}

fn list<T>(root: &Value, key: &str, each: impl Fn(&Value) -> Option<T>) -> Vec<T> {
    root.get(key).and_then(Value::as_array).map(|l| l.iter().filter_map(each).collect()).unwrap_or_default()
}

/// Leader, top-3 average and the furthest milestone, over the ports that count.
fn headline(board: &mut Board) {
    let counted: Vec<&Port> = board.ports.iter().filter(|p| p.counts).collect();
    board.leader = counted.first().map(|p| Leader { name: p.name.clone(), score: p.score });
    let top: Vec<f64> = counted.iter().take(3).map(|p| p.score).collect();
    board.top3 = if top.is_empty() { 0.0 } else { (top.iter().sum::<f64>() / top.len() as f64 * 10.0).round() / 10.0 };
    let furthest = counted.iter().map(|p| p.step).max().unwrap_or(0);
    board.furthest = tr(MILESTONES[furthest]);
}

/// The board from `tracker.json`'s text; an error only when it is no JSON object at all.
pub fn parse(json: &str) -> Result<Board, String> {
    let root: Value = serde_json::from_str(json).map_err(|e| trf("pw.err.parse", &[("error", &e)]))?;
    if !root.is_object() {
        return Err(tr("pw.err.no.object"));
    }
    let mut ports = list(&root, "efforts", port);
    ports.sort_by(|a, b| b.score.total_cmp(&a.score).then(b.stars.unwrap_or(0).cmp(&a.stars.unwrap_or(0))));
    let mut news = list(&root, "news", news);
    news.sort_by(|a, b| b.date.cmp(&a.date));
    let mut headlines = list(&root, "headlines", press);
    headlines.sort_by(|a, b| b.date.cmp(&a.date));
    let mut takedowns = list(&root, "dmca", |v| takedown(v, &ports));
    takedowns.sort_by(|a, b| b.date.cmp(&a.date));
    let nuked = list(&root, "nukedBuilds", nuked);
    let mut board = Board { updated: text(&root, "updated"), ports, news, headlines, takedowns, nuked, ..Board::default() };
    headline(&mut board);
    Ok(board)
}

/// `%LOCALAPPDATA%\kira\<name>`: `portwatch.json` (tracker) and `portwatch-lab.json` (the Lab).
fn cache_file(name: &str) -> Result<PathBuf, String> {
    Ok(crate::config::data_home().ok_or_else(|| tr("err.localappdata"))?.join(name))
}

fn made_at(file: &Path) -> Option<SystemTime> {
    std::fs::metadata(file).and_then(|m| m.modified()).ok()
}

/// A copy made at `made` is still fresh at `now` (a clock that went back counts as fresh).
/// A `max_age` of zero means "fetch again": no copy is fresh.
pub fn fresh(made: Option<SystemTime>, now: SystemTime, max_age: Duration) -> bool {
    !max_age.is_zero() && made.is_some_and(|m| now.duration_since(m).map_or(true, |age| age < max_age))
}

/// A refresh asked at `now` may run when none ran in the last [`REFRESH_GAP`]; a run is noted in
/// `last`. A second ask inside the gap is refused and the page shows the kept copy.
pub fn refresh_allowed(last: &Mutex<Option<Instant>>, now: Instant) -> bool {
    let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
    if last.is_some_and(|at| now.saturating_duration_since(at) < REFRESH_GAP) {
        return false;
    }
    *last = Some(now);
    true
}

/// Fetches `source` to `<file>.new` and keeps it only when `check` can read it.
fn fetch(file: &Path, source: &str, check: fn(&str) -> Result<(), String>) -> Result<(), String> {
    let folder = file.parent().ok_or_else(|| trf("err.no.folder", &[("path", &file.display())]))?;
    std::fs::create_dir_all(folder).map_err(|e| crate::lang::file_error("err.create", folder, e))?;
    let new = file.with_extension("json.new");
    let out = crate::runtimes::curl()
        .args(["--max-time", "30", "--max-filesize", "20000000", "--output"])
        .arg(&new)
        .arg(source)
        .output()
        .map_err(|e| trf("err.curl", &[("error", &e)]))?;
    if !out.status.success() {
        let _ = std::fs::remove_file(&new); // a half file is worthless; the kept copy stays
        let said = String::from_utf8_lossy(&out.stderr);
        return Err(crate::runtimes::curl_failed(&said, |said| trf("gh.err.no.answer", &[("page", &source), ("said", &said)])));
    }
    let checked = std::fs::read_to_string(&new).map_err(|e| e.to_string()).and_then(|t| check(&t));
    if let Err(e) = checked {
        let _ = std::fs::remove_file(&new);
        return Err(e);
    }
    crate::config::rename_soon(&new, file).map_err(|e| crate::lang::file_error("err.keep", file, e))
}

/// One fetch at a time: the PLAY page's cards and the PORTWATCH page ask at the same start.
static FETCHING: Mutex<()> = Mutex::new(());

/// The board last given to the page: `open_link` opens only its links.
static SHOWN: Mutex<Option<Board>> = Mutex::new(None);

/// The kept copy `name` (fetched first from `source` when older than `max_age` or missing) and
/// the fetch error, when there was one. BuildWatch (buildwatch.rs) keeps its copy the same way.
pub fn kept(name: &str, source: &str, max_age: Duration, check: fn(&str) -> Result<(), String>) -> (Option<String>, Option<String>, u64) {
    let Ok(file) = cache_file(name) else { return (None, Some(tr("err.localappdata")), 0) };
    let note = if fresh(made_at(&file), SystemTime::now(), max_age) { None } else { fetch(&file, source, check).err() };
    let made = made_at(&file).and_then(|m| m.duration_since(SystemTime::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    (std::fs::read_to_string(&file).ok(), note, made)
}

/// The board: the tracker (3 hours) and the Lab (15 minutes), each fetched again only when its
/// kept copy is that old; a failed fetch keeps the old copy and says why. `refresh` (the player's
/// button) fetches both now, at most once per [`REFRESH_GAP`].
pub fn board(refresh: bool) -> Result<Board, String> {
    let _one = FETCHING.lock().unwrap_or_else(|e| e.into_inner());
    let now = refresh && refresh_allowed(&LAST_REFRESH, Instant::now());
    let (max_age, lab_max_age) = if now { (Duration::ZERO, Duration::ZERO) } else { (MAX_AGE, LAB_MAX_AGE) };
    let (tracker, note, fetched) = kept("portwatch.json", SOURCE, max_age, |t| parse(t).map(drop));
    let tracker = tracker.ok_or_else(|| note.clone().unwrap_or_else(|| tr("pw.not.fetched")))?;
    let mut board = parse(&tracker)?;
    board.fetched = fetched;
    board.note = note;
    let gone = serde_json::from_str::<Value>(&tracker).map(|t| crate::lab::gone(&t)).unwrap_or_default();
    let (lab, lab_note, _) = kept("portwatch-lab.json", crate::lab::SOURCE, lab_max_age, |t| crate::lab::parse(t, &[]).map(drop));
    board.lab_note = lab_note;
    match lab.map(|text| crate::lab::parse(&text, &gone)) {
        Some(Ok(lab)) => board.lab = Some(lab),
        Some(Err(e)) => board.lab_note = Some(e),
        None => {}
    }
    *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = Some(board.clone());
    Ok(board)
}

/// Every link the board shows.
fn links(board: &Board) -> impl Iterator<Item = &str> {
    let ports = board.ports.iter().filter_map(|p| p.url.as_deref());
    let sources = board.news.iter().flat_map(|n| n.sources.iter().map(|s| s.url.as_str()));
    let press = board.headlines.iter().map(|h| h.url.as_str());
    let lab = board.lab.iter().flat_map(|l| l.builds.iter().flat_map(|b| b.url.as_deref().into_iter().chain(b.site.as_ref().map(|s| s.url.as_str()))));
    let notices = board.nuked.iter().filter_map(|n| n.url.as_deref());
    ports.chain(sources).chain(press).chain(board.takedowns.iter().map(|t| t.url.as_str())).chain(notices).chain(lab)
}

pub fn on_board(board: &Board, url: &str) -> bool {
    links(board).any(|l| l == url)
}

/// Opens `url` in the default browser, when it is one of the links Kira shows (PortWatch's board,
/// BuildWatch's list, the sites under the refresh button, the sidebar's buttons, AmericasM's download page, a runtime's pages).
pub fn open_link(url: &str) -> Result<(), String> {
    let on_pw = SHOWN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|b| on_board(b, url));
    let fixed = SITES.contains(&url) || SIDE_LINKS.contains(&url) || url == crate::servers::DOWNLOAD;
    let known = on_pw || fixed ||crate::buildwatch::shown(url) || crate::runtimes::project_link(url) || crate::added::project_link(url);
    if web_link(url).is_none() || !known {
        return Err(tr("pw.err.link"));
    }
    shell_open(url)
}

/// Opens `url` in the default browser. The caller has already checked that the link may open.
pub fn shell_open(url: &str) -> Result<(), String> {
    let wide = |s: &str| std::ffi::OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (verb, target) = (wide("open"), wide(url));
    // SAFETY: NUL-terminated strings that live through the call; no window, folder or parameters.
    let done = unsafe {
        windows_sys::Win32::UI::Shell::ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL,
        )
    };
    // ShellExecuteW answers a number above 32 when it worked.
    if done as usize > 32 { Ok(()) } else { Err(trf("err.open.url", &[("url", &url)])) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_back_on_github_links_there() {
        let home = |url: &str| current_home(url.to_owned());
        assert_eq!(home("https://git.larpcity.xyz/"), "https://github.com/larpcity/larp");
        assert_eq!(home("https://git.larpcity.xyz/larpcity/larp/releases"), "https://github.com/larpcity/larp/releases");
        let neo = "https://git.larpcity.xyz/larpcity/larpcity-neo/releases";
        assert_eq!(home(neo), neo, "Neo stays on LarpCity's own site");
        assert_eq!(repo_link("larpcity/larp").as_deref(), Some("https://github.com/larpcity/larp"));
    }

    #[test]
    fn the_sidebars_links_are_web_links() {
        assert!(SIDE_LINKS.iter().all(|url| web_link(url).as_deref() == Some(*url)));
    }

    /// The real file's field shapes (2026-12-05), trimmed, with odd entries added on purpose.
    const SAMPLE: &str = r#"{
      "updated": "2026-12-05T19:09:13.737Z",
      "efforts": [
        {"id": "belobug", "name": "Belobug", "repo": null, "tier": "tracked", "gpu": ["AMD"],
         "gta": {"loads": 1, "boots": 1, "menu": 1, "world": 1, "playable": 1, "story": 0.8, "render": 0.8, "fps": 22, "stability": 1},
         "groundwork": null, "nuked": {"at": "2026-11-27", "note": "Removed by GitHub.", "keepScore": true}},
        {"id": "victory-nvidia", "name": "VIctory-NVIDIA", "repo": "trustno1-coder/VIctory-NVIDIA", "tier": "tracked",
         "gta": {"loads": 1, "boots": 1, "menu": 1, "world": 1, "playable": 1, "story": 0.8, "render": 0.75, "fps": 20, "stability": 1},
         "nuked": {"at": "2026-12-01", "note": "Disabled by a DMCA notice."}, "stats": {"stars": 11369}},
        {"id": "cgbj", "name": "CGBJ", "repo": null, "gpu": null,
         "gta": {"loads": 1, "boots": 1, "menu": 1, "world": 1, "playable": 1, "story": 0.8, "render": 0.7, "fps": 25, "stability": 0.85}},
        {"id": "notnozy", "name": "NotNozy", "repo": null,
         "gta": {"loads": 1, "boots": 1, "menu": 1, "world": 1, "playable": 1, "story": 0.8, "render": 0.7, "fps": 16, "stability": 0.9}},
        {"id": "kelvaroq", "name": "Kelvaroq", "repo": "stellarr-studio/kelvaroq", "approach": "Compatibility layer",
         "highlights": ["Public source", 7, ""], "blockers": ["CPU submission"], "stats": {"stars": 703},
         "gta": {"loads": 1, "boots": 1, "menu": 1, "world": 1, "playable": 1, "story": 0.25, "render": 0.25, "fps": 10, "stability": 0.8}},
        {"id": "xcl", "name": "XCL", "repo": "xcl-dev/xcl", "tier": "tracked",
         "gta": {"loads": 1, "boots": 1, "menu": 1, "world": 0.5, "playable": 0, "fps": 0, "stability": "unknown"},
         "groundwork": {"loader": 0.9, "shaders": 0.9, "graphics": 0.85, "proven": 0.9}},
        {"id": "keylime", "name": "keylime", "repo": "ethan00013/keylime", "tier": "watchlist",
         "gta": {"loads": 0}, "groundwork": {"loader": 0.5, "shaders": "lots", "graphics": true}},
        {"id": "", "name": ""},
        "not an effort"
      ],
      "news": [
        {"id": "older", "date": "2026-12-01", "category": "Takedown", "title": "Older", "body": ["One.", 2, "Three."],
         "sources": [{"outlet": "GitHub", "title": "Notice", "url": "https://github.com/github/dmca/blob/master/a.md"},
                     {"outlet": "Bad", "title": "Script", "url": "javascript:alert(1)"}]},
        {"id": "newer", "publishedAt": "2026-12-04T10:00:00Z", "category": "Port", "title": "Newer", "dek": "Short.", "body": "not a list"},
        {"title": ""}
      ],
      "headlines": [
        {"title": "A", "outlet": "X", "link": "https://example.com/a", "date": "2026-12-05T13:59:26.000Z"},
        {"title": "B", "outlet": "Y", "link": "ftp://example.com/b", "date": "2026-12-05T14:00:00.000Z"}
      ],
      "dmca": [
        {"url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-03-take-two.md", "date": "2026-12-03",
         "repoCount": 1, "gta6": true, "tracked": ["kelvaroq", "unknown-id"]}
      ]
    }"#;

    fn board() -> Board {
        parse(SAMPLE).unwrap()
    }

    fn port<'a>(b: &'a Board, id: &str) -> &'a Port {
        b.ports.iter().find(|p| p.id == id).unwrap()
    }

    #[test]
    fn scores_follow_the_published_method() {
        let b = board();
        assert_eq!(port(&b, "belobug").score, 91.3);
        assert_eq!(port(&b, "victory-nvidia").score, 90.0);
        assert_eq!(port(&b, "notnozy").score, 87.1);
        assert_eq!(port(&b, "kelvaroq").score, 68.8);
        // Menu reached, the world half way: 30 + 0.5 x 10; groundwork no longer counts.
        assert_eq!(port(&b, "xcl").score, 35.0);
        assert_eq!(port(&b, "xcl").reached, "Main menu");
        assert!(port(&b, "xcl").tracks.is_none());
        // Groundwork only: 10 x (0.2 x 0.5 + 0.32 x 1); a word where a number belongs counts 0.
        assert_eq!(port(&b, "keylime").score, 4.2);
        assert_eq!(port(&b, "keylime").reached, "Groundwork");
    }

    #[test]
    fn partial_steps_words_and_hand_set_scores() {
        let partial = serde_json::json!({"loads": 1, "boots": 0.5, "menu": 1});
        assert_eq!(score(&partial, &Value::Null, None).score, 15.0); // a later step never skips a gap
        let rare = serde_json::json!({"loads": true, "boots": 1, "menu": 1, "world": 1, "playable": 1, "stability": "rarely"});
        assert_eq!(score(&rare, &Value::Null, None).score, 58.0); // 50 + 50 x 0.2 x 0.8
        let done = serde_json::json!({"loads": 1, "boots": 1, "menu": 1, "world": 1, "playable": 1, "story": 1, "render": 1, "fps": 60, "stability": "stable"});
        assert_eq!(score(&done, &Value::Null, None), Score { score: 100.0, step: 6, tracks: [1.0; 4] });
        assert_eq!(score(&Value::Null, &Value::Null, Some(120.0)).score, 100.0);
    }

    #[test]
    fn builds_taken_off_github_come_from_nuked_builds_and_odd_entries_are_skipped() {
        let json = serde_json::json!({"nukedBuilds": [
            {"lab": "victory-nvidia", "name": "VIctory-NVIDIA", "repo": "trustno1-coder/VIctory-NVIDIA", "at": "2026-12-01",
             "cause": "dmca", "url": "https://github.com/github/dmca/blob/master/2026/12/x.md", "last": {"score": 60.6}},
            {"name": "No repo", "at": "2026-12-01"},
            {"repo": "no-slash"},
            {"repo": "a/b/c"},
            {"repo": "owner/Plain", "cause": "tos", "url": "javascript:alert(1)"},
            "text", 5, null
        ]});
        let b = parse(&json.to_string()).unwrap();
        assert_eq!(b.nuked.len(), 2);
        let first = &b.nuked[0];
        assert_eq!((first.repo.as_str(), first.date.as_str(), first.cause.as_str()), ("trustno1-coder/VIctory-NVIDIA", "2026-12-01", "dmca"));
        assert_eq!(first.url.as_deref(), Some("https://github.com/github/dmca/blob/master/2026/12/x.md"));
        let plain = &b.nuked[1];
        assert_eq!((plain.name.as_str(), plain.cause.as_str(), plain.url.as_deref()), ("owner/Plain", "tos", None));
        assert!(on_board(&b, first.url.as_deref().unwrap()), "the notice link may be opened");
        assert!(parse("{}").unwrap().nuked.is_empty());
    }

    #[test]
    fn the_headline_leaves_out_taken_down_ports_unless_kept() {
        let b = board();
        assert_eq!(b.ports[0].id, "belobug");
        assert!(port(&b, "belobug").counts && !port(&b, "victory-nvidia").counts);
        let leader = b.leader.as_ref().unwrap();
        assert_eq!((leader.name.as_str(), leader.score), ("Belobug", 91.3));
        assert_eq!(b.top3, 89.3); // Belobug 91.3, CGBJ 89.6, NotNozy 87.1
        assert_eq!(b.furthest, "Playable");
        assert_eq!(port(&b, "victory-nvidia").gone.as_deref(), Some("2026-12-01: Disabled by a DMCA notice."));
    }

    #[test]
    fn odd_fields_are_skipped_and_only_web_links_kept() {
        let b = board();
        assert_eq!(b.ports.len(), 7); // the empty and the string entry are gone
        assert_eq!(port(&b, "kelvaroq").highlights, ["Public source"]);
        assert!(port(&b, "cgbj").gpu.is_empty() && port(&b, "cgbj").private && port(&b, "cgbj").url.is_none());
        assert_eq!(port(&b, "kelvaroq").url.as_deref(), Some("https://github.com/stellarr-studio/kelvaroq"));
        assert_eq!(port(&b, "victory-nvidia").kira.as_deref(), Some("Darner, on Runtimes"));
        assert_eq!(b.news.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["newer", "older"]);
        assert_eq!(b.news[1].body, ["One.", "Three."]);
        assert!(b.news[0].body.is_empty());
        assert_eq!(b.news[1].sources.len(), 1);
        assert_eq!(b.headlines.len(), 1);
        assert_eq!(b.takedowns[0].ports, ["Kelvaroq", "unknown-id"]);
        assert!(parse("[]").is_err() && parse("not json").is_err());
        assert!(web_link("https://a.b/c d").is_none() && web_link(" https://a.b/c ").is_some());
    }

    #[test]
    fn only_links_on_the_board_open() {
        let b = board();
        assert!(on_board(&b, "https://example.com/a"));
        assert!(on_board(&b, "https://github.com/github/dmca/blob/master/a.md"));
        assert!(!on_board(&b, "https://example.com/elsewhere"));
    }

    #[test]
    fn a_copy_is_fetched_again_after_three_hours() {
        let now = SystemTime::now();
        assert!(fresh(Some(now - Duration::from_secs(2 * 3600)), now, MAX_AGE));
        assert!(!fresh(Some(now - Duration::from_secs(3 * 3600)), now, MAX_AGE));
        assert!(fresh(Some(now + Duration::from_secs(60)), now, MAX_AGE));
        assert!(!fresh(None, now, MAX_AGE));
        assert!(!fresh(Some(now - Duration::from_secs(16 * 60)), now, LAB_MAX_AGE));
    }

    #[test]
    fn a_refresh_makes_every_copy_old() {
        let now = SystemTime::now();
        assert!(!fresh(Some(now), now, Duration::ZERO));
        assert!(!fresh(Some(now + Duration::from_secs(60)), now, Duration::ZERO));
    }

    #[test]
    fn a_refresh_runs_once_per_thirty_seconds() {
        let last = Mutex::new(None);
        let start = Instant::now();
        assert!(refresh_allowed(&last, start));
        assert!(!refresh_allowed(&last, start + Duration::from_secs(10)));
        assert!(!refresh_allowed(&last, start + REFRESH_GAP - Duration::from_secs(1)));
        assert!(refresh_allowed(&last, start + REFRESH_GAP));
        assert!(!refresh_allowed(&last, start + REFRESH_GAP + Duration::from_secs(5)));
    }

    #[test]
    fn the_two_site_links_are_web_links_the_page_may_open() {
        for site in SITES {
            assert!(web_link(site).is_some(), "{site}");
        }
        let app = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/ui/app.js")).unwrap();
        for site in SITES {
            assert!(app.contains(&format!("'{site}'")), "app.js must open {site}");
        }
    }

    /// The whole real file, when `KIRA_PORTWATCH_SAMPLE` names a copy (never committed):
    /// our leader and top 3 must equal the site's own newest `history` entry.
    #[test]
    fn the_real_file_gives_the_sites_own_numbers() {
        let Some(path) = std::env::var_os("KIRA_PORTWATCH_SAMPLE") else { return };
        let text = std::fs::read_to_string(path).unwrap();
        let b = parse(&text).unwrap();
        let root: Value = serde_json::from_str(&text).unwrap();
        let newest = root["history"].as_array().unwrap().last().unwrap();
        assert_eq!(b.leader.unwrap().score, newest["leader"].as_f64().unwrap());
        assert_eq!(b.top3, newest["top3"].as_f64().unwrap());
        assert!(!b.news.is_empty() && !b.headlines.is_empty() && !b.takedowns.is_empty());
    }
}
