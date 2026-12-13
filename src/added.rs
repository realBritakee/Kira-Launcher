//! Added builds: any build the Watcher pages list with a GitHub repo
//! that has releases, installed by the player from its card. They are other people's programs
//! that Kira has not checked: Kira asks once before the first install, checks the download's
//! size and GitHub's sha256, has Windows Defender scan it (a finding stops), and keeps each in
//! `%LOCALAPPDATA%\kira\runtimes\<owner>-<repo>`. The list lives in `runtimes.json` beside
//! launcher.json (one entry per added build), so older launchers never see it.
//!
//! Read before building (2026-12-08, the release lists of the 57 GitHub repos named by PortWatch
//! Lab and BuildWatch): 30 have releases; every asset carries GitHub's sha256; the Windows file is
//! a zip or an exe, next to setup programs, Linux files, checksum lists and `.pdb`s; a few have two
//! Windows files (`victory-amd.exe` + a zip); versions and commit ids sit inside the file names.
//! Nearly all are VIctory forks, whose program takes `run <game> --console series-x --execute`
//! (ReVIctory `apps/victory/src/main.rs`), as larp's does; Darner's takes `play <game>`. That is
//! only a guess for a build Kira does not know, so the start command is shown to the player and
//! Play stays off until it was saved once.

use std::os::windows::process::CommandExt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::gpu::Maker;
use crate::lang::{file_error, tr, trf};
use crate::runtimes::{self, Release, Shared, Status};
use crate::update::Phase;

/// One added build, as `runtimes.json` keeps it.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Added {
    /// `owner/name` as GitHub writes it.
    pub repo: String,
    /// The name its Watcher card showed.
    #[serde(default)]
    pub name: String,
    /// The release file installed last; a later release's file is the one most like it.
    #[serde(default)]
    pub asset: String,
    /// The program, relative to the build's folder (found at the first install).
    #[serde(default)]
    pub program: String,
    /// The start command the player saved; none until then (Play stays off).
    #[serde(default)]
    pub start: Option<String>,
    #[serde(default)]
    pub test_releases: bool,
    /// The player's tick "This build has its own launcher"; it wins over what Kira found. None: Kira decides.
    #[serde(default)]
    pub own_launcher: Option<bool>,
    /// It came from a zip the player chose (RU1, `zips.rs`): `repo` is `zip/<manifest id>`, no GitHub
    /// repository, and no release feed to check.
    #[serde(default)]
    pub zip: bool,
    /// Kira built it from the repository's source (GL2, `fork_build.rs`): a newer commit is its update.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub built: Option<Built>,
    /// A zip without `kira-runtime.json`: a start script of its own opens in its own window, since
    /// such scripts may ask questions.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub window: bool,
}

/// What a built-from-source runtime was built from.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Built {
    /// The full commit id.
    pub commit: String,
    /// The build scripts that ran (path, sha256): an update asks again only when one changed.
    #[serde(default)]
    pub scripts: Vec<(String, String)>,
}

#[derive(Default, Deserialize, Serialize)]
struct Stored {
    #[serde(default)]
    added: Vec<Added>,
}

/// The list in memory, read from `runtimes.json` the first time it is needed.
static LIST: Mutex<Option<Vec<Added>>> = Mutex::new(None);

fn file() -> Option<PathBuf> {
    Some(crate::config::data_home()?.join("runtimes.json"))
}

fn read(file: &Path) -> Vec<Added> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let stored: Stored = serde_json::from_str(&text).unwrap_or_default();
    stored.added.into_iter().filter(|a| valid_repo(&a.repo)).collect()
}

/// Every added build, in the order they were added.
pub fn list() -> Vec<Added> {
    let mut list = LIST.lock().unwrap_or_else(|e| e.into_inner());
    list.get_or_insert_with(|| file().map(|f| read(&f)).unwrap_or_default()).clone()
}

/// Changes the list and writes `runtimes.json`.
pub(crate) fn store(change: impl FnOnce(&mut Vec<Added>)) -> Result<(), String> {
    let mut guard = LIST.lock().unwrap_or_else(|e| e.into_inner());
    let list = guard.get_or_insert_with(|| file().map(|f| read(&f)).unwrap_or_default());
    change(list);
    let file = file().ok_or_else(|| tr("err.localappdata"))?;
    let text = serde_json::to_string_pretty(&Stored { added: list.clone() }).map_err(|e| e.to_string())?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| file_error("err.create", dir, e))?;
    }
    std::fs::write(&file, text).map_err(|e| file_error("err.save", &file, e))
}

/// The runtime id of an added build: `owner-name` in lower case, also its folder's name.
pub fn id_of(repo: &str) -> String {
    repo.to_lowercase().replace('/', "-")
}

pub fn find(id: &str) -> Option<Added> {
    list().into_iter().find(|a| id_of(&a.repo) == id)
}

pub fn known(id: &str) -> bool {
    find(id).is_some()
}

/// `owner/name` with GitHub's letters only (it becomes a folder name and part of an address).
pub fn valid_repo(repo: &str) -> bool {
    let parts: Vec<&str> = repo.split('/').collect();
    let part_ok = |p: &&str| {
        !p.is_empty() && *p != "." && *p != ".." && p.len() <= 100 && p.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    };
    parts.len() == 2 && parts.iter().all(part_ok)
}

/// `%LOCALAPPDATA%\kira\runtimes\<owner>-<repo>`.
pub fn dir(id: &str) -> Option<PathBuf> {
    Some(crate::config::data_home()?.join("runtimes").join(id))
}

/// The installed program of added build `id`, when it is there.
pub fn exe(id: &str) -> Option<PathBuf> {
    let a = find(id)?;
    let program = inside(&a.program)?;
    Some(dir(id)?.join(program)).filter(|p| p.is_file())
}

/// The launcher that sits beside `program` (relative to `root`): `<name>-launcher.exe` or `launcher.exe`,
/// the one named like the program first. The program itself is never its own launcher.
pub fn launcher_in(root: &Path, program: &Path) -> Option<PathBuf> {
    let folder = program.parent().unwrap_or(Path::new(""));
    let stem = program.file_stem()?.to_string_lossy().to_lowercase();
    let mut found: Vec<PathBuf> = std::fs::read_dir(root.join(folder))
        .ok()?
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| folder.join(e.file_name()))
        .filter(|p| p != program && is_launcher_name(&p.file_name().unwrap_or_default().to_string_lossy()))
        .collect();
    found.sort_by_key(|p| {
        let name = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
        (!name.starts_with(&stem), name)
    });
    found.into_iter().next()
}

/// `launcher.exe` or a name that ends in `-launcher.exe` / `_launcher.exe`.
fn is_launcher_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower == "launcher.exe" || lower.ends_with("-launcher.exe") || lower.ends_with("_launcher.exe")
}

/// The file Play starts for added build `id` when it has its own launcher: that launcher, or the
/// program itself when only the player's tick says so. None: no own launcher.
pub fn launcher_exe(id: &str) -> Option<PathBuf> {
    let a = find(id)?;
    let program = inside(&a.program)?;
    let folder = dir(id)?;
    let found = launcher_in(&folder, &program);
    if !effective_launcher(a.own_launcher, found.is_some()) {
        return None;
    }
    Some(folder.join(found.unwrap_or(program))).filter(|p| p.is_file())
}

/// Added build `id`'s key file and its folder, when Kira knows how it is written (KB).
pub fn key_file(id: &str) -> Option<(crate::keys::Runtime, PathBuf)> {
    let a = find(id)?;
    let program = exe(id)?;
    let folder = program.parent()?;
    let mut folders = vec![folder.to_path_buf()];
    if folder.file_name().is_some_and(|n| n.eq_ignore_ascii_case("bin")) && folder != dir(id)? {
        folders.extend(folder.parent().map(Path::to_path_buf));
    }
    // A start that names the game's folder runs the game straight; anything else opens the build's own launcher.
    let launches = launcher_exe(id).is_some() || a.start.as_ref().is_none_or(|s| !s.contains("{game"));
    let shared = launches.then(crate::runtimes::revictory_home).flatten();
    crate::keys::added(&a.repo, &folders, shared.as_deref())
}

/// The player's tick wins; without one a launcher beside the program decides.
fn effective_launcher(tick: Option<bool>, found: bool) -> bool {
    tick.unwrap_or(found)
}

/// Sets or clears the tick "This build has its own launcher" of added build `id`.
pub fn set_own_launcher(shared: &Shared, id: &str, on: bool) -> Result<(), String> {
    let entry = find(id).ok_or_else(|| no_build(id))?;
    store(|list| list.iter_mut().filter(|a| a.repo == entry.repo).for_each(|a| a.own_launcher = Some(on)))?;
    set(shared, id, |s| s.own_launcher = on);
    Ok(())
}

pub(crate) fn installed_tag(id: &str) -> Option<String> {
    exe(id)?;
    let text = std::fs::read_to_string(dir(id)?.join("version.txt")).ok()?;
    Some(text.lines().next().unwrap_or("").trim().to_owned()).filter(|t| !t.is_empty())
}

/// Kira's guess at an installed added build's start command ([`guess_for`]).
fn guess(id: &str, program: &str) -> Option<String> {
    if program.is_empty() {
        return None;
    }
    let folder = dir(id)?;
    Some(known_start(&folder, find(id)?.repo.as_str(), program).unwrap_or_else(|| guess_for(&folder, program, crate::gpu::maker())))
}

/// The start command Kira knows for `repo` (`starts.json`), when its program is in `folder`.
fn known_start(folder: &Path, repo: &str, program: &str) -> Option<String> {
    let line = crate::starts::start_for(repo, program)?;
    command(folder, &line, Path::new(r"C:\game\game.exe"), "series-x").ok()?;
    Some(line)
}

/// An added build's repository page; a zip has none.
fn repo_link(a: &Added) -> Option<String> {
    (!a.zip).then(|| format!("https://github.com/{}", a.repo))
}

/// `url` is the repository page of an added build: a link its card shows.
pub fn project_link(url: &str) -> bool {
    list().iter().any(|a| repo_link(a).as_deref() == Some(url))
}

/// The Runtimes page's entry of an added build.
pub fn status(a: &Added) -> Status {
    let id = id_of(&a.repo);
    let name = if a.name.trim().is_empty() { a.repo.clone() } else { a.name.trim().to_owned() };
    let found = inside(&a.program).and_then(|p| launcher_in(&dir(&id)?, &p));
    Status {
        own_launcher: effective_launcher(a.own_launcher, found.is_some()),
        launcher: found.and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())),
        installed: installed_tag(&id),
        folder: dir(&id).map(|d| d.display().to_string()),
        page: match (a.zip, &a.built) {
            (true, _) => String::new(),
            (false, Some(_)) => format!("github.com/{}", a.repo),
            (false, None) => format!("github.com/{}/releases", a.repo),
        },
        name,
        feed: !a.zip && a.built.is_none(),
        test_releases: a.test_releases,
        added: true,
        zip: a.zip,
        fault: crate::fork_build::fault(&a.repo),
        links: repo_link(a).into_iter().map(|url| runtimes::Link { label: "GitHub".to_owned(), url }).collect(), // i18n: name
        repo: (!a.zip).then_some(a.repo.clone()),
        start: a.start.clone(),
        guess: guess(&id, &a.program),
        keys: key_file(&id).is_some(),
        id,
        ..Status::default()
    }
}

// --- the release list -------------------------------------------------------------------------

#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Clone, Deserialize)]
struct Asset {
    name: String,
    size: u64,
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}

/// Parts of a file name that mark it as no Windows build to start: setup programs, other systems,
/// sources (lower case).
const NOT_WINDOWS: [&str; 10] = ["setup", "install", "linux", "macos", "darwin", "proton", "flatpak", "appimage", "source", "-src"];

/// A release file that can be the Windows build: a zip or an exe, no setup program, no other system.
pub fn windows_file(name: &str) -> bool {
    let lower = name.to_lowercase();
    (lower.ends_with(".zip") || lower.ends_with(".exe")) && !NOT_WINDOWS.iter().any(|w| lower.contains(w))
}

/// How alike two file names are: the same kind of file first, then the longest shared start and end.
fn likeness(a: &str, b: &str) -> usize {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let ext = |s: &str| s.rsplit_once('.').map(|(_, e)| e.to_owned()).unwrap_or_default();
    if ext(&a) != ext(&b) {
        return 0;
    }
    let start = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
    let end = a.bytes().rev().zip(b.bytes().rev()).take_while(|(x, y)| x == y).count();
    1 + start + end
}

const MAKER_WORDS: [(Maker, &str); 3] = [(Maker::Amd, "amd"), (Maker::Nvidia, "nvidia"), (Maker::Intel, "intel")];

/// The one file to take among a release's Windows files. A zip goes before a bare exe: the exe
/// beside a package is often its program alone, which cannot start without the package's other
/// files (victory-bogdy v1.4.0's `victory-amd.exe` stopped with "no replacement shaders" in a
/// test on 2026-12-08; its notes say "unzip and run scripts\PLAY_AMD.ps1"). Among those: the only one; else
/// the one most like the file installed last (`like`); else the only one naming this PC's card maker,
/// or the only one naming no other maker. `None` when the player has to choose.
fn pick(all: &[&Asset], like: Option<&str>, maker: Option<Maker>) -> Option<String> {
    let zips: Vec<&Asset> = all.iter().copied().filter(|f| f.name.to_lowercase().ends_with(".zip")).collect();
    let files: &[&Asset] = if zips.is_empty() { all } else { &zips };
    if let [one] = files {
        return Some(one.name.clone());
    }
    if let Some(like) = like.filter(|l| !l.is_empty()) {
        let best = files.iter().map(|f| likeness(&f.name, like)).max().unwrap_or(0);
        let top: Vec<&&Asset> = files.iter().filter(|f| likeness(&f.name, like) == best).collect();
        if best > 0 && top.len() == 1 {
            return Some(top[0].name.clone());
        }
    }
    let maker = maker?;
    let names = |m: Maker, f: &Asset| MAKER_WORDS.iter().any(|(k, w)| *k == m && f.name.to_lowercase().contains(w));
    let own: Vec<&&Asset> = files.iter().filter(|f| names(maker, f)).collect();
    if let [one] = own.as_slice() {
        return Some(one.name.clone());
    }
    let others = |f: &Asset| MAKER_WORDS.iter().any(|(k, _)| *k != maker && names(*k, f));
    let neutral: Vec<&&Asset> = files.iter().filter(|f| !others(f)).collect();
    match neutral.as_slice() {
        [one] => Some(one.name.clone()),
        _ => None,
    }
}

/// What the first install's prompt shows, and the release it installs.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Preview {
    pub id: String,
    pub repo: String,
    pub tag: String,
    pub published: String,
    /// The release is a test release (the repo has no other with a Windows file).
    pub test: bool,
    pub files: Vec<FileInfo>,
    /// The file Kira takes; none when the player picks.
    pub picked: Option<String>,
    /// The repository has no release with a Windows file (only source code): nothing to install.
    pub no_download: bool,
    /// A typed link without a release that Kira can build from source (GL2).
    pub source: Option<crate::fork_build::Source>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct FileInfo {
    pub name: String,
    pub size: u64,
}

/// The newest usable release in `json` (no draft; test releases only with `test`) that has a
/// Windows file.
fn newest(json: &str, test: bool) -> Result<Option<Answer>, String> {
    let list: Vec<Answer> = serde_json::from_str(json).map_err(|e| trf("gh.err.parse", &[("error", &e)]))?;
    let mut usable: Vec<Answer> = list
        .into_iter()
        .filter(|r| !r.draft && (test || !r.prerelease) && r.assets.iter().any(|a| windows_file(&a.name)))
        .collect();
    usable.sort_by(|a, b| b.published_at.cmp(&a.published_at));
    Ok(usable.into_iter().next())
}

/// The release the first install takes: the newest stable one, else the newest test release.
pub fn preview_from(repo: &str, json: &str, maker: Option<Maker>) -> Result<Preview, String> {
    let (release, test) = match newest(json, false)? {
        Some(r) => (r, false),
        None => match newest(json, true)? {
            Some(r) => (r, true),
            None => return Ok(Preview { id: id_of(repo), repo: repo.to_owned(), no_download: true, ..Preview::default() }),
        },
    };
    let files: Vec<&Asset> = release.assets.iter().filter(|a| windows_file(&a.name)).collect();
    Ok(Preview {
        id: id_of(repo),
        repo: repo.to_owned(),
        picked: pick(&files, None, maker),
        files: files.iter().map(|a| FileInfo { name: a.name.clone(), size: a.size }).collect(),
        tag: release.tag_name.clone(),
        published: release.published_at.clone().unwrap_or_default(),
        test,
        no_download: false,
        source: None,
    })
}

fn api(repo: &str) -> String {
    format!("https://api.github.com/repos/{repo}/releases?per_page=10")
}

/// GitHub's release list of `repo` (a copy kept less than 15 minutes ago unless `fresh`, github.rs).
fn ask(repo: &str, fresh: bool) -> crate::github::Fetched {
    crate::github::releases(&api(repo), &format!("github.com/{repo}"), fresh)
}

/// The install prompt's message when GitHub's limit is used up (no local clock here: minutes).
fn limit_note(until: Option<u64>) -> Option<String> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let minutes = until?.saturating_sub(now).div_ceil(60).max(1);
    Some(trf("add.err.limit", &[("count", &minutes)]))
}

/// The first install's prompt for `repo` (asks GitHub).
pub fn preview(repo: &str) -> Result<Preview, String> {
    if !valid_repo(repo) {
        return Err(trf("add.err.not.repo", &[("repo", &repo)]));
    }
    if runtimes::source(&id_of(repo)).is_some() || find(&id_of(repo)).is_some_and(|a| a.zip) {
        return Err(trf("add.err.own", &[("repo", &repo)]));
    }
    let fetched = ask(repo, false);
    let json = fetched.json.map_err(|e| limit_note(fetched.limited_until).unwrap_or(e))?;
    preview_from(repo, &json, crate::gpu::maker())
}

/// `owner/name` from what the player typed (GL1): a github.com address (any page of the repository)
/// or `owner/name`. None for everything else, other hosts too.
pub fn repo_of(link: &str) -> Option<String> {
    let text = link.trim();
    let scheme = ["https://", "http://"].into_iter().find(|p| starts_with_ignoring_case(text, p));
    let rest = &text[scheme.map_or(0, str::len)..];
    let host = ["github.com/", "www.github.com/"].into_iter().find(|h| starts_with_ignoring_case(rest, h));
    if scheme.is_some() && host.is_none() {
        return None;
    }
    let path = rest[host.map_or(0, str::len)..].split(['?', '#']).next()?.trim_end_matches('/');
    let mut parts = path.split('/');
    let (owner, name) = (parts.next()?, parts.next()?);
    // Without github.com in front: nothing but the two names, and no other host ("gitlab.com/x").
    if host.is_none() && (parts.next().is_some() || owner.contains('.')) {
        return None;
    }
    let repo = format!("{owner}/{}", name.strip_suffix(".git").unwrap_or(name));
    valid_repo(&repo).then_some(repo)
}

fn starts_with_ignoring_case(text: &str, start: &str) -> bool {
    text.get(..start.len()).is_some_and(|t| t.eq_ignore_ascii_case(start))
}

/// Is `repo` the release feed of one of Kira's own runtimes?
fn own_runtimes_repo(repo: &str) -> bool {
    let part = format!("/repos/{}/releases", repo.to_lowercase());
    runtimes::SOURCES.iter().any(|s| s.api.to_lowercase().contains(&part))
}

/// The prompt for a typed link (GL1): as [`preview`], and refuses a build that is there already.
pub fn preview_link(link: &str) -> Result<Preview, String> {
    let repo = repo_of(link).ok_or_else(|| trf("add.err.not.repo", &[("repo", &link.trim())]))?;
    if own_runtimes_repo(&repo) {
        return Err(trf("add.err.own", &[("repo", &repo)]));
    }
    if find(&id_of(&repo)).is_some_and(|a| !a.zip) {
        return Err(trf("add.err.added", &[("repo", &repo)]));
    }
    let mut found = preview(&repo)?;
    if found.no_download {
        found.source = Some(crate::fork_build::look(&repo)?);
    }
    Ok(found)
}

/// The release of `answer`'s file `name`, as the install takes it.
fn release_of(answer: &Answer, name: &str) -> Option<Release> {
    let a = answer.assets.iter().find(|a| a.name == name)?;
    Some(Release {
        tag: answer.tag_name.clone(),
        published: answer.published_at.clone().unwrap_or_default(),
        url: a.browser_download_url.clone(),
        size: a.size,
        digest: a.digest.clone().filter(|d| !d.is_empty()),
        name: a.name.clone(),
        sums: Vec::new(),
    })
}

/// What a release check of an added build found.
#[derive(Debug, PartialEq)]
pub struct Checked {
    pub release: Result<Release, String>,
    /// Nothing was found because the build comes only as test releases, and they are off.
    pub only_test: bool,
}

/// The newest release of `json` for an added build, by its Test releases switch and the file
/// installed last.
pub fn check_from(json: &str, a: &Added, maker: Option<Maker>) -> Checked {
    let found = match newest(json, a.test_releases) {
        Ok(found) => found,
        Err(e) => return Checked { release: Err(e), only_test: false },
    };
    let Some(answer) = found else {
        let only_test = !a.test_releases && matches!(newest(json, true), Ok(Some(_)));
        let key = if only_test { "add.err.only.test" } else { "add.err.no.windows" };
        let said = trf(key, &[("repo", &a.repo)]);
        return Checked { release: Err(said), only_test };
    };
    let files: Vec<&Asset> = answer.assets.iter().filter(|f| windows_file(&f.name)).collect();
    let release = match pick(&files, Some(&a.asset), maker) {
        Some(name) => release_of(&answer, &name).ok_or_else(|| tr("add.err.file.gone")),
        None => {
            let names: Vec<&str> = files.iter().map(|f| f.name.as_str()).collect();
            Err(trf("add.err.several", &[("tag", &answer.tag_name), ("names", &names.join(", "))]))
        }
    };
    Checked { release, only_test: false }
}

// --- the list of statuses -------------------------------------------------------------------

pub(crate) fn slot(shared: &Shared, id: &str) -> Option<usize> {
    let list = shared.lock().unwrap_or_else(|e| e.into_inner());
    list.iter().position(|s| s.added && s.id == id)
}

fn set(shared: &Shared, id: &str, change: impl FnOnce(&mut Status)) {
    if let Some(i) = slot(shared, id) {
        runtimes::set(shared, i, change);
    }
}

/// Asks GitHub for added build `id`'s newest release, on its own thread.
pub fn check_one(shared: &Shared, id: &str, fresh: bool) {
    let Some(a) = find(id) else { return };
    if a.built.is_some() {
        crate::fork_build::check(shared, &a, fresh);
        return;
    }
    if a.zip {
        // No release feed: only the installed version is read again, and a failed install's note is cleared.
        let installed = installed_tag(id);
        set(shared, id, |s| {
            s.installed = installed;
            if s.phase == Phase::Failed {
                s.phase = Phase::Checked;
                s.note = None;
            }
        });
        return;
    }
    set(shared, id, |s| {
        s.phase = Phase::Checking;
        s.note = None;
        s.only_test = false;
        s.test_releases = a.test_releases;
        s.limited_until = None;
    });
    let (shared, id) = (shared.clone(), id.to_owned());
    std::thread::spawn(move || {
        let installed = installed_tag(&id);
        let adopted = adopt_guess(&shared, &id); // a build installed before Kira saved guesses
        let fetched = ask(&a.repo, fresh);
        let limited = fetched.limited_until;
        let checked = fetched.json.map(|json| check_from(&json, &a, crate::gpu::maker()));
        set(&shared, &id, |s| {
            s.installed = installed.clone();
            s.release = None;
            s.update = false;
            s.limited_until = limited;
            match checked {
                Ok(Checked { release: Ok(r), .. }) => {
                    s.update = installed.as_deref().is_some_and(|t| t != r.tag);
                    s.release = Some(r);
                    s.phase = Phase::Checked;
                    s.note = adopted;
                }
                Ok(Checked { release: Err(e), only_test: true }) => {
                    s.only_test = true;
                    s.phase = Phase::Checked;
                    s.note = Some(e);
                }
                Ok(Checked { release: Err(e), .. }) | Err(e) => {
                    s.phase = Phase::Failed;
                    s.note = Some(e);
                }
            }
        });
    });
}

/// The player's Test releases switch of added build `id`.
pub fn set_test_releases(id: &str, on: bool) -> Result<(), String> {
    let repo = find(id).ok_or_else(|| no_build(id))?.repo;
    store(|list| list.iter_mut().filter(|a| a.repo == repo).for_each(|a| a.test_releases = on))
}

/// Adds `repo` (the player accepted the prompt) and installs file `asset` of its newest release.
pub fn add(shared: &Shared, repo: &str, name: &str, asset: &str) -> Result<String, String> {
    let preview = preview(repo)?;
    if !preview.files.iter().any(|f| f.name == asset) {
        return Err(trf("add.err.not.file", &[("asset", &asset), ("repo", &repo), ("tag", &preview.tag)]));
    }
    let fetched = ask(repo, false);
    let json = fetched.json.map_err(|e| limit_note(fetched.limited_until).unwrap_or(e))?;
    let answer = newest(&json, preview.test)?.ok_or_else(|| tr("add.err.release.gone"))?;
    let release = release_of(&answer, asset).ok_or_else(|| tr("add.err.file.gone"))?;
    let id = preview.id.clone();
    let name: String = name.trim().chars().take(60).collect();
    let entry = Added { repo: repo.to_owned(), name, asset: asset.to_owned(), test_releases: preview.test, ..Added::default() };
    store(|list| {
        list.retain(|a| id_of(&a.repo) != id);
        list.push(entry.clone());
    })?;
    {
        let mut list = shared.lock().unwrap_or_else(|e| e.into_inner());
        list.retain(|s| !(s.added && s.id == id));
        let mut status = status(&entry);
        status.release = Some(release);
        status.phase = Phase::Checked;
        list.push(status);
    }
    install(shared, &id)?;
    Ok(id)
}

// --- install, remove, start -------------------------------------------------------------------

/// Downloads, checks, scans and installs the release the last check found for added build `id`.
pub fn install(shared: &Shared, id: &str) -> Result<(), String> {
    let i = slot(shared, id).ok_or_else(|| no_build(id))?;
    let release = shared.lock().unwrap_or_else(|e| e.into_inner())[i].release.clone();
    let release = release.ok_or_else(|| tr("rt.err.check.first"))?;
    runtimes::set(shared, i, |s| {
        s.phase = Phase::Downloading;
        s.done = 0;
        s.total = release.size;
        s.note = None;
    });
    let (shared, id) = (shared.clone(), id.to_owned());
    std::thread::spawn(move || {
        let result = install_now(&shared, &id, &release);
        let adopted = if result.is_ok() { adopt_guess(&shared, &id) } else { None };
        let entry = find(&id);
        set(&shared, &id, |s| match result {
            Ok(()) => {
                s.phase = Phase::Checked;
                s.installed = Some(release.tag.clone());
                s.update = false;
                s.note = adopted;
                if let Some(a) = entry {
                    // The files are there now: the card learns the program's guess and a launcher beside it.
                    let now = status(&a);
                    s.own_launcher = now.own_launcher;
                    s.launcher = now.launcher;
                    s.start = now.start;
                    s.guess = now.guess;
                    s.keys = now.keys;
                }
            }
            Err(e) => {
                s.phase = Phase::Failed;
                s.note = Some(e);
            }
        });
    });
    Ok(())
}

fn install_now(shared: &Shared, id: &str, release: &Release) -> Result<(), String> {
    let target = dir(id).ok_or_else(|| tr("err.localappdata"))?;
    let work = target.with_file_name(format!(".download-{id}"));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| file_error("err.create", &work, e))?;
    let result = stage_and_place(shared, id, release, &work, &target);
    let _ = std::fs::remove_dir_all(&work);
    result
}

fn stage_and_place(shared: &Shared, id: &str, release: &Release, work: &Path, target: &Path) -> Result<(), String> {
    let name = Path::new(&release.name).file_name().ok_or_else(|| tr("add.err.no.name"))?;
    let download = work.join(name);
    let i = slot(shared, id).ok_or_else(|| tr("add.err.removed"))?;
    runtimes::download(shared, i, &release.url, &download)?;
    set(shared, id, |s| {
        s.phase = Phase::Installing;
        s.note = Some(tr("rt.p.check.download"));
    });
    runtimes::check_download(&download, release)?;
    let staged = work.join("build");
    if release.name.to_lowercase().ends_with(".zip") {
        runtimes::untar(&download, &[], &staged)?;
        let _ = std::fs::remove_file(&download);
    } else {
        std::fs::create_dir_all(&staged).map_err(|e| file_error("err.create", &staged, e))?;
        std::fs::rename(&download, staged.join(name)).map_err(|e| trf("add.err.move", &[("error", &e)]))?;
    }
    let root = single_folder(&staged);
    set(shared, id, |s| s.note = Some(tr("rt.p.defender")));
    defender_scan(&root)?;
    let entry = find(id).ok_or_else(|| tr("add.err.removed"))?;
    let program = program_in(&root, &entry)?;
    runtimes::is_program(&root.join(&program))?;
    let version = root.join("version.txt");
    std::fs::write(&version, &release.tag).map_err(|e| file_error("err.write", &version, e))?;
    set(shared, id, |s| s.note = Some(tr("rt.p.place")));
    place(&root, target)?;
    let program = program.to_string_lossy().into_owned();
    let asset = release.name.clone();
    store(|list| {
        for a in list.iter_mut().filter(|a| a.repo == entry.repo) {
            a.program = program.clone();
            a.asset = asset.clone();
        }
    })
}

/// A zip whose files all sit in one folder: that folder.
fn single_folder(staged: &Path) -> PathBuf {
    let entries: Vec<PathBuf> = std::fs::read_dir(staged).into_iter().flatten().flatten().map(|e| e.path()).collect();
    match entries.as_slice() {
        [one] if one.is_dir() => one.clone(),
        _ => staged.to_path_buf(),
    }
}

/// Windows Defender's scan of `path` (its MpCmdRun: 0 = nothing found, 2 = a finding). A finding
/// or a scan that could not run stops the install.
pub(crate) fn defender_scan(path: &Path) -> Result<(), String> {
    let files = std::env::var_os("ProgramFiles").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
    let tool = files.join("Windows Defender").join("MpCmdRun.exe");
    if !tool.is_file() {
        return Err(tr("def.err.missing"));
    }
    let out = Command::new(&tool)
        .args(["-Scan", "-ScanType", "3", "-File"])
        .arg(path)
        .arg("-DisableRemediation")
        .stdin(std::process::Stdio::null())
        .creation_flags(crate::launch::CREATE_NO_WINDOW)
        .output()
        .map_err(|e| trf("def.err.run", &[("error", &e)]))?;
    scan_result(out.status.code())
}

fn scan_result(code: Option<i32>) -> Result<(), String> {
    match code {
        Some(0) => Ok(()),
        Some(2) => Err(tr("def.err.threat")),
        other => Err(trf("def.err.unfinished", &[("code", &crate::build_tools::code_text(other))])),
    }
}

/// Every `.exe` under `root`, relative to it, sorted (setup programs left out).
fn programs(root: &Path) -> Vec<PathBuf> {
    fn walk(root: &Path, folder: &Path, depth: usize, found: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(folder) else { return };
        for path in entries.flatten().map(|e| e.path()) {
            if path.is_dir() && depth < 4 {
                walk(root, &path, depth + 1, found);
                continue;
            }
            let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            let skip = ["setup", "install", "unins", "crash", "update"].iter().any(|w| name.contains(w));
            if name.ends_with(".exe") && !skip && let Ok(rel) = path.strip_prefix(root) {
                found.push(rel.to_path_buf());
            }
        }
    }
    let mut found = Vec::new();
    walk(root, root, 0, &mut found);
    found.sort();
    found
}

/// Program names of families Kira knows, best first.
const FAMILY: [&str; 3] = ["darner.exe", "larp.exe", "victory.exe"];

/// The program of a staged build: the one installed before when it is still there; else a known
/// family's program; else the one named like the repo; else the shallowest.
pub(crate) fn program_in(root: &Path, entry: &Added) -> Result<PathBuf, String> {
    if let Some(before) = inside(&entry.program).filter(|p| root.join(p).is_file()) {
        return Ok(before);
    }
    let mut found = programs(root);
    // The game layer is the program; its launcher is found beside it ([`launcher_in`]).
    if found.iter().any(|p| !is_launcher_name(&p.file_name().unwrap_or_default().to_string_lossy())) {
        found.retain(|p| !is_launcher_name(&p.file_name().unwrap_or_default().to_string_lossy()));
    }
    let named =|want: &str| found.iter().find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(want)));
    if let Some(p) = FAMILY.iter().find_map(|f| named(f)) {
        return Ok(p.clone());
    }
    let repo = entry.repo.rsplit('/').next().unwrap_or("").to_lowercase();
    let stem = |p: &PathBuf| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    if let Some(p) = found.iter().find(|p| !stem(p).is_empty() && (repo.contains(&stem(p)) || stem(p).contains(&repo))) {
        return Ok(p.clone());
    }
    found
        .iter()
        .min_by_key(|p| (p.components().count(), p.as_os_str().len()))
        .cloned()
        .ok_or_else(|| tr("add.err.no.program"))
}

/// The new version in place: a first install moves in whole; an update copies its files over the
/// old folder, so the files the build made itself (settings, caches) stay.
pub(crate) fn place(staged: &Path, target: &Path) -> Result<(), String> {
    if !target.exists() {
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| file_error("err.create", parent, e))?;
        }
        return std::fs::rename(staged, target).map_err(|e| trf("add.err.place", &[("error", &e)]));
    }
    copy_over(staged, target)
}

fn copy_over(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| file_error("err.create", to, e))?;
    let entries = std::fs::read_dir(from).map_err(|e| file_error("err.read", from, e))?;
    for path in entries.flatten().map(|e| e.path()) {
        let Some(name) = path.file_name() else { continue };
        if path.is_dir() {
            copy_over(&path, &to.join(name))?;
            continue;
        }
        std::fs::copy(&path, to.join(name)).map_err(|e| file_error("err.copy", &path, e))?;
    }
    Ok(())
}

/// "There is no added build" in Kira's language.
fn no_build(id: &str) -> String {
    trf("add.err.none", &[("id", &id)])
}

/// Removes added build `id`: its whole folder and its entry.
pub fn remove(shared: &Shared, id: &str) -> Result<(), String> {
    let entry = find(id).ok_or_else(|| no_build(id))?;
    let target = dir(id).ok_or_else(|| tr("err.localappdata"))?;
    if target.exists() {
        std::fs::remove_dir_all(&target).map_err(|e| file_error("err.remove", &target, e))?;
    }
    store(|list| list.retain(|a| a.repo != entry.repo))?;
    shared.lock().unwrap_or_else(|e| e.into_inner()).retain(|s| !(s.added && s.id == id));
    Ok(())
}

/// A relative path that stays inside the build's folder.
pub(crate) fn inside(path: &str) -> Option<PathBuf> {
    let p = PathBuf::from(path.trim());
    let ok = !path.trim().is_empty() && p.components().all(|c| matches!(c, Component::Normal(_)));
    ok.then_some(p)
}

/// Names a start script begins with, best first: `play` before `start`, `run` and `launch`.
const SCRIPT_PREFIXES: [&str; 4] = ["play", "start", "run", "launch"];

/// The package's own start script: a `play*`, else a `start*`, `run*` or `launch*` `.ps1`, `.cmd` or
/// `.bat` in its top folder, `scripts\` or `bin\` (victory-bogdy: `scripts\PLAY_AMD.ps1`); with
/// several of the best kind, the one naming this PC's card maker, else the plain one (`play.cmd`
/// before `play-quick.cmd`).
pub(crate) fn play_script(root: &Path, maker: Option<Maker>) -> Option<PathBuf> {
    let mut found: Vec<(usize, bool, PathBuf)> = Vec::new();
    for sub in ["", "scripts", "bin"] {
        let Ok(entries) = std::fs::read_dir(root.join(sub)) else { continue };
        for entry in entries.flatten().filter(|e| e.path().is_file()) {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let script = [".ps1", ".cmd", ".bat"].iter().any(|e| name.ends_with(e));
            let rank = SCRIPT_PREFIXES.iter().position(|p| name.starts_with(p));
            if let (true, Some(rank)) = (script, rank) {
                let longer = name.rsplit_once('.').is_none_or(|(stem, _)| stem != SCRIPT_PREFIXES[rank]);
                found.push((rank, longer, Path::new(sub).join(entry.file_name())));
            }
        }
    }
    let best = found.iter().map(|(rank, ..)| *rank).min()?;
    found.retain(|(rank, ..)| *rank == best);
    found.sort_by(|a, b| (a.1, &a.2).cmp(&(b.1, &b.2)));
    let found: Vec<PathBuf> = found.into_iter().map(|(.., p)| p).collect();
    if found.len() > 1
        && let Some((_, word)) = MAKER_WORDS.iter().find(|(m, _)| Some(*m) == maker)
        && let Some(own) = found.iter().find(|p| p.to_string_lossy().to_lowercase().contains(word))
    {
        return Some(own.clone());
    }
    found.into_iter().next()
}

/// PowerShell parameters a start script may ask for, and what Kira passes.
const SCRIPT_PARAMS: [(&str, &str); 6] = [
    ("GameDirectory", "\"{game_dir}\""),
    ("GameDir", "\"{game_dir}\""),
    ("GameFolder", "\"{game_dir}\""),
    ("GamePath", "\"{game}\""),
    ("GameExe", "\"{game}\""),
    ("Console", "{console}"), // i18n: a script's parameter name
];

/// The arguments for a PowerShell script by the parameters its `param(...)` block names (only one
/// of the game folder's names).
fn script_args(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let Some(start) = lower.find("param(") else { return Vec::new() };
    let block: String = lower[start..].chars().take(4000).collect();
    let named = |name: &str| {
        block.match_indices(&format!("${}", name.to_lowercase())).any(|(i, m)| {
            block[i + m.len()..].chars().next().is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
        })
    };
    let mut args = Vec::new();
    let mut gave_dir = false;
    for (name, value) in SCRIPT_PARAMS {
        let dir = value.contains("game_dir");
        if named(name) && !(dir && gave_dir) {
            gave_dir |= dir;
            args.push(format!("-{name} {value}"));
        }
    }
    args
}

/// Kira's guess at the start command of the build in `root` whose program is `program`: the package's
/// own start script when it has one, else the program as it is when it names itself a launcher,
/// else the program as VIctory forks take it.
pub fn guess_for(root: &Path, program: &str, maker: Option<Maker>) -> String {
    let Some(script) = play_script(root, maker) else {
        return if names_launcher(program) { format!("\"{program}\"") } else { guess_start(program) };
    };
    let shown = script.display().to_string();
    if !shown.to_lowercase().ends_with(".ps1") {
        return format!("\"{shown}\"");
    }
    let text = std::fs::read_to_string(root.join(&script)).unwrap_or_default();
    let args = script_args(&text);
    if args.is_empty() { format!("\"{shown}\"") } else { format!("\"{shown}\" {}", args.join(" ")) }
}

/// The program's own file name says it is a launcher (`vodka-launcher.exe`): it takes no arguments.
fn names_launcher(program: &str) -> bool {
    let stem = Path::new(program).file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    stem.contains("launcher")
}

/// Kira's guess at the start command of a build whose program is `program`.
pub fn guess_start(program: &str) -> String {
    let stem = Path::new(program).file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    if stem == "darner" {
        return format!("\"{program}\" play \"{{game}}\"");
    }
    format!("\"{program}\" run \"{{game}}\" --console {{console}} --execute")
}

/// A command line in words; double quotes keep spaces inside one word.
fn words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let (mut word, mut quoted, mut any) = (String::new(), false, false);
    for c in line.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any {
                    words.push(std::mem::take(&mut word));
                    any = false;
                }
            }
            c => {
                word.push(c);
                any = true;
            }
        }
    }
    if any {
        words.push(word);
    }
    words
}

/// The placeholders of a start command, as the Runtimes page lists them.
fn fill(word: &str, game: &Path, console: &str) -> String {
    let folder = game.parent().map(|p| p.display().to_string()).unwrap_or_default();
    word.replace("{game}", &game.display().to_string()).replace("{game_dir}", &folder).replace("{console}", console)
}

/// The program and arguments of start command `line` for the build in `folder`: the program must
/// be an .exe, .cmd, .bat or .ps1 inside that folder (a .ps1 runs in Windows PowerShell, as the
/// package's own play scripts expect).
pub fn command(folder: &Path, line: &str, game: &Path, console: &str) -> Result<(PathBuf, Vec<String>), String> {
    let mut words = words(line).into_iter();
    let first = words.next().ok_or_else(|| tr("add.err.start.empty"))?;
    let program = inside(&first).ok_or_else(|| trf("add.err.start.outside", &[("program", &first)]))?;
    let lower = first.to_lowercase();
    if ![".exe", ".cmd", ".bat", ".ps1"].iter().any(|e| lower.ends_with(e)) {
        return Err(trf("add.err.start.kind", &[("program", &first)]));
    }
    let exe = folder.join(program);
    if !exe.is_file() {
        return Err(trf("add.err.start.missing", &[("path", &exe.display())]));
    }
    let args: Vec<String> = words.map(|w| fill(&w, game, console)).collect();
    if !lower.ends_with(".ps1") {
        return Ok((exe, args));
    }
    let mut ps = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"].map(str::to_owned).to_vec(); // i18n: command
    ps.push(exe.display().to_string());
    ps.extend(args);
    Ok((crate::package::powershell(), ps))
}

/// Added build `id` starts by a script of a zip without a manifest: it gets its own window.
pub fn own_window(id: &str) -> bool {
    find(id).is_some_and(|a| a.window && a.start.as_deref().is_some_and(starts_a_script) && launcher_exe(id).is_none())
}

/// The start command `line` runs a script, not a program.
fn starts_a_script(line: &str) -> bool {
    let first = words(line).into_iter().next().unwrap_or_default().to_lowercase();
    [".cmd", ".bat", ".ps1"].iter().any(|e| first.ends_with(e))
}

/// The file some packages' scripts read the game's folder from (their own setup writes it).
const GAME_DIR_FILE: &str = "game-dir.txt";

/// Writes `game-dir.txt` into `folder` when one of the package's scripts reads it, so the player does
/// not have to run the package's own setup.
pub fn write_game_dir(folder: &Path, game: &Path) -> Result<(), String> {
    let reads = ["", "scripts", "bin"].iter().any(|sub| {
        std::fs::read_dir(folder.join(sub)).into_iter().flatten().flatten().any(|e| {
            let name = e.file_name().to_string_lossy().to_lowercase();
            [".ps1", ".cmd", ".bat"].iter().any(|x| name.ends_with(x))
                && std::fs::read_to_string(e.path()).is_ok_and(|text| text.contains(GAME_DIR_FILE))
        })
    });
    let Some(dir) = game.parent().filter(|_| reads) else { return Ok(()) };
    let dir = dir.display().to_string();
    // Windows PowerShell reads a file without a byte-order mark as ANSI: mark it when the path needs it.
    let mark = if dir.is_ascii() { "" } else { "\u{feff}" };
    let file = folder.join(GAME_DIR_FILE);
    std::fs::write(&file, format!("{mark}{dir}\r\n")).map_err(|e| file_error("err.write", &file, e))
}

/// The guess an installed added build takes as its start command: only while none is saved.
fn to_adopt(saved: Option<&str>, installed: bool, guess: Option<String>) -> Option<String> {
    if saved.is_some() || !installed {
        return None;
    }
    guess.filter(|g| !g.trim().is_empty())
}

/// `saved` is only Kira's earlier VIctory-form guess, and a known command of `repo` differs from it: the
/// player never wrote it, so the known command replaces it.
fn is_old_guess(saved: &str, repo: &str, program: &str, now: Option<&str>) -> bool {
    crate::starts::lookup(repo).is_some() && saved == guess_start(program) && now.is_some_and(|n| n != saved)
}

/// Saves Kira's guess as added build `id`'s start command when none is saved yet and its program is
/// there, so PLAY works right after the install; the player can change it on the Runtimes page.
/// Returns the card's note when it did.
pub(crate) fn adopt_guess(shared: &Shared, id: &str) -> Option<String> {
    let entry = find(id)?;
    if launcher_exe(id).is_some() {
        return None; // its own launcher starts it: no start command to guess
    }
    let guess = guess(id, &entry.program);
    let saved = entry.start.as_deref().filter(|s| !is_old_guess(s, &entry.repo, &entry.program, guess.as_deref()));
    let line = to_adopt(saved, installed_tag(id).is_some(), guess)?;
    save_start(shared, id, &line).ok()?;
    Some(trf("add.note.guess", &[("line", &line)]))
}

/// Saves added build `id`'s start command after checking that its program is there.
pub fn save_start(shared: &Shared, id: &str, line: &str) -> Result<(), String> {
    let entry = find(id).ok_or_else(|| no_build(id))?;
    let folder = dir(id).ok_or_else(|| tr("err.localappdata"))?;
    let line = line.trim().to_owned();
    command(&folder, &line, Path::new(r"C:\game\game.exe"), "series-x")?;
    store(|list| list.iter_mut().filter(|a| a.repo == entry.repo).for_each(|a| a.start = Some(line.clone())))?;
    set(shared, id, |s| s.start = Some(line));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guess_is_adopted_only_while_no_start_command_is_saved() {
        let g = || Some(r#""vodka.exe" "{game}""#.to_owned());
        assert_eq!(to_adopt(None, true, g()), g(), "installed, nothing saved: the guess is taken");
        assert_eq!(to_adopt(Some("\"own.exe\""), true, g()), None, "the player's own command stays");
        assert_eq!(to_adopt(None, false, g()), None, "not installed yet");
        assert_eq!(to_adopt(None, true, Some("  ".into())), None);
        assert_eq!(to_adopt(None, true, None), None);
    }

    fn asset(name: &str) -> Asset {
        Asset { name: name.into(), size: 1, browser_download_url: format!("https://x/{name}"), digest: Some("sha256:ab".into()) }
    }

    // Shapes of real release lists read on 2026-12-08 (fields cut to the ones read).
    const BOGDY: &str = r#"[{"tag_name":"v1.4.0","draft":false,"prerelease":false,"published_at":"2026-12-07T10:00:00Z","assets":[
        {"name":"build-info.json","size":1,"browser_download_url":"https://x/a","digest":"sha256:01"},
        {"name":"SHA256SUMS.txt","size":1,"browser_download_url":"https://x/b","digest":"sha256:02"},
        {"name":"victory-amd.exe","size":110,"browser_download_url":"https://x/victory-amd.exe","digest":"sha256:03"},
        {"name":"victory-bogdy-v1.4.0-windows-x64-x86-64-v3.zip","size":50,"browser_download_url":"https://x/v.zip","digest":"sha256:04"}]}]"#;
    const SIXMOON: &str = r#"[{"tag_name":"v1.3.11","draft":false,"prerelease":false,"published_at":"2026-12-07T10:00:00Z","assets":[
        {"name":"sixmoon-1.3.11-windows.zip","size":9,"browser_download_url":"https://x/s.zip","digest":"sha256:05"},
        {"name":"sixmoon-setup.exe","size":9,"browser_download_url":"https://x/setup.exe","digest":"sha256:06"}]}]"#;
    const VICTORYX: &str = r#"[
        {"tag_name":"2026.12.08-r8","draft":false,"prerelease":true,"published_at":"2026-12-08T09:00:00Z","assets":[
          {"name":"VictoryX-AMD-2026.12.08-r8-df9a8bd-Setup.exe","size":9,"browser_download_url":"https://x/s.exe"},
          {"name":"VictoryX-AMD-2026.12.08-r8-df9a8bd.zip","size":9,"browser_download_url":"https://x/r8.zip"}]},
        {"tag_name":"2026.12.08-r7","draft":false,"prerelease":true,"published_at":"2026-12-08T08:00:00Z","assets":[
          {"name":"VictoryX-AMD-2026.12.08-r7-382641d.zip","size":9,"browser_download_url":"https://x/r7.zip"}]}]"#;
    const NORTHSTAR: &str = r#"[{"tag_name":"v0.1.2","draft":false,"prerelease":true,"published_at":"2026-12-08T09:00:00Z","assets":[
        {"name":"Northstar-Launcher_0.1.2_amd64.AppImage","size":9,"browser_download_url":"https://x/a"},
        {"name":"Northstar-Launcher_0.1.2_x64-setup.exe","size":9,"browser_download_url":"https://x/b"},
        {"name":"Northstar-Launcher_0.1.2_x86_64.flatpak","size":9,"browser_download_url":"https://x/c"}]}]"#;

    #[test]
    fn only_zips_and_programs_that_are_no_setup_or_other_system_count() {
        for yes in ["victory.exe", "Orla-0.3.3-win-x64.zip", "kilo-nvidia-landing11-win64.zip", "VIctory-SandBar-0.3.2-5f53e6a5.zip"] {
            assert!(windows_file(yes), "{yes}");
        }
        for no in ["sixmoon-setup.exe", "Flint-VI-v0.1.1-linux-proton.zip", "victory.pdb", "MiniXS.exe.sha256", "SHA256SUMS.txt",
            "ReVictory-RDNA3-Setup.zip", "xmemlauncher-x86_64.flatpak", "Northstar-Launcher_0.1.2_x64-setup.exe"] {
            assert!(!windows_file(no), "{no}");
        }
    }

    #[test]
    fn the_first_install_takes_the_one_windows_file_or_lets_the_player_choose() {
        let six = preview_from("srmooon/sixmoon", SIXMOON, Some(Maker::Amd)).unwrap();
        assert_eq!(six.picked.as_deref(), Some("sixmoon-1.3.11-windows.zip"), "the setup program is left out");
        assert_eq!((six.id.as_str(), six.test, six.files.len()), ("srmooon-sixmoon", false, 1));
        // The package zip goes before the bare victory-amd.exe, which cannot start without it (a test
        // on 2026-12-08: "no replacement shaders"), also on an AMD card; both stay in the prompt's list.
        let zip = Some("victory-bogdy-v1.4.0-windows-x64-x86-64-v3.zip");
        for maker in [Some(Maker::Amd), Some(Maker::Nvidia), None] {
            let p = preview_from("ByBogdy/victory-bogdy", BOGDY, maker).unwrap();
            assert_eq!((p.picked.as_deref(), p.files.len()), (zip, 2), "{maker:?}");
        }
        assert_eq!(preview_from("ByBogdy/victory-bogdy", BOGDY, None).unwrap().id, "bybogdy-victory-bogdy");
        // One package per card maker: by the card, and the player picks when Windows names none.
        let files = [asset("Build-AMD-1.0.zip"), asset("Build-NVIDIA-1.0.zip"), asset("build.exe")];
        let refs: Vec<&Asset> = files.iter().collect();
        assert_eq!(pick(&refs, None, Some(Maker::Nvidia)).as_deref(), Some("Build-NVIDIA-1.0.zip"));
        assert_eq!(pick(&refs, None, None), None, "unknown card: the player picks");
    }

    #[test]
    fn the_guess_is_the_packages_own_play_script_with_the_parameters_it_asks_for() {
        let root = std::env::temp_dir().join(format!("kira-added-script-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("scripts")).unwrap();
        // victory-bogdy v1.4.0's scripts\PLAY_AMD.ps1 begins so (read from its repo, shortened).
        std::fs::write(root.join("scripts").join("PLAY_AMD.ps1"), "[CmdletBinding()]\r\nparam([string]$GameDirectory, [string]$Executable, \
            [string]$LogDirectory,\r\n    [ValidateSet('series-x','series-s')][string]$Console='series-x',\r\n    [switch]$Intro)\r\n").unwrap();
        std::fs::write(root.join("scripts").join("BUILD_AMD.ps1"), "param([string]$GameDirectory)").unwrap();
        std::fs::write(root.join("victory-amd.exe"), b"MZ").unwrap();
        let guess = guess_for(&root, "victory-amd.exe", Some(Maker::Amd));
        assert_eq!(guess, r#""scripts\PLAY_AMD.ps1" -GameDirectory "{game_dir}" -Console {console}"#);
        let game = Path::new(r"C:\Games\GTA VI\game\game_scarlett_master.exe");
        let (exe, args) = command(&root, &guess, game, "series-x").unwrap();
        assert!(exe.ends_with(r"WindowsPowerShell\v1.0\powershell.exe"));
        let script = root.join(r"scripts\PLAY_AMD.ps1").display().to_string();
        let want = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", &script, "-GameDirectory", r"C:\Games\GTA VI\game", "-Console", "series-x"];
        assert_eq!(args, want);
        assert_eq!(script_args("param([string]$GameDirectoryName)"), Vec::<String>::new(), "only whole names");
        std::fs::remove_dir_all(root.join("scripts")).unwrap();
        assert_eq!(guess_for(&root, "victory-amd.exe", None), guess_start("victory-amd.exe"), "no script: the program");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_fallback_guess_takes_any_start_script_then_a_launcher_program_as_it_is() {
        let root = std::env::temp_dir().join(format!("kira-added-fallback-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("scripts")).unwrap();
        std::fs::write(root.join("tool.exe"), b"MZ").unwrap();
        std::fs::write(root.join("install.cmd"), "echo no").unwrap();
        assert_eq!(guess_for(&root, "tool.exe", None), guess_start("tool.exe"), "an install script is no start script");
        std::fs::write(root.join("Run-It.cmd"), "echo run").unwrap();
        assert_eq!(guess_for(&root, "tool.exe", None), "\"Run-It.cmd\"", "a run script is taken");
        std::fs::write(root.join("scripts").join("Start.bat"), "echo start").unwrap();
        assert_eq!(guess_for(&root, "tool.exe", None), r#""scripts\Start.bat""#, "start comes before run");
        std::fs::write(root.join("play.cmd"), "echo play").unwrap();
        assert_eq!(guess_for(&root, "tool.exe", None), "\"play.cmd\"", "play comes first");
        std::fs::remove_file(root.join("play.cmd")).unwrap();
        std::fs::remove_file(root.join("Run-It.cmd")).unwrap();
        std::fs::remove_file(root.join("scripts").join("Start.bat")).unwrap();
        assert_eq!(guess_for(&root, "vodka-launcher.exe", None), "\"vodka-launcher.exe\"", "a launcher takes no arguments");
        assert!(guess_for(&root, "vodka.exe", None).contains("--console"), "other programs keep the VIctory form");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_known_build_starts_by_its_known_command_while_its_program_is_there() {
        let root = std::env::temp_dir().join(format!("kira-added-known-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let revive = "VictoryX-dev/VictoryX";
        assert_eq!(known_start(&root, revive, "revive.exe"), None, "its program is not there yet");
        std::fs::write(root.join("revive.exe"), b"MZ").unwrap();
        let line = known_start(&root, revive, "revive.exe").unwrap();
        assert_eq!(line, r#""revive.exe" --play --console {console}"#);
        let (exe, args) = command(&root, &line, Path::new(r"C:\g\game.exe"), "series-s").unwrap();
        assert!(exe.ends_with("revive.exe"));
        assert_eq!(args, ["--play", "--console", "series-s"]);
        assert_eq!(known_start(&root, "someone/else", "revive.exe"), None, "an unknown build keeps the guess");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn only_kiras_own_old_guess_is_replaced_by_a_known_command() {
        let old = guess_start("revive.exe");
        let new = Some(r#""revive.exe" --play --console {console}"#);
        let repo = "VictoryX-dev/VictoryX";
        assert!(is_old_guess(&old, repo, "revive.exe", new), "the VIctory-form guess is Kira's, not the player's");
        assert!(!is_old_guess("\"revive.exe\" --launch", repo, "revive.exe", new), "the player's own command stays");
        assert!(!is_old_guess(&old, "someone/else", "revive.exe", new), "no known entry");
        assert!(!is_old_guess(&old, repo, "revive.exe", Some(&old)), "nothing better to take");
    }

    #[test]
    fn a_repo_with_only_test_releases_offers_its_newest_and_one_without_windows_files_none() {
        let x = preview_from("VictoryX-dev/VictoryX", VICTORYX, Some(Maker::Amd)).unwrap();
        assert_eq!((x.tag.as_str(), x.test), ("2026.12.08-r8", true));
        assert_eq!(x.picked.as_deref(), Some("VictoryX-AMD-2026.12.08-r8-df9a8bd.zip"));
        let none = preview_from("Zetsukae/Northstar", NORTHSTAR, Some(Maker::Amd)).unwrap();
        assert!(none.no_download && none.files.is_empty() && none.tag.is_empty(), "{none:?}");
        assert_eq!(none.id, "zetsukae-northstar");
        assert!(!x.no_download);
    }

    #[test]
    fn a_later_release_takes_the_file_most_like_the_one_installed() {
        let files = [asset("victory-amd.exe"), asset("victory-bogdy-v1.5.0-windows-x64-x86-64-v3.zip")];
        let refs: Vec<&Asset> = files.iter().collect();
        let like = Some("victory-bogdy-v1.4.0-windows-x64-x86-64-v3.zip");
        assert_eq!(pick(&refs, like, Some(Maker::Amd)).as_deref(), Some("victory-bogdy-v1.5.0-windows-x64-x86-64-v3.zip"));
        let a = Added { repo: "VictoryX-dev/VictoryX".into(), asset: "VictoryX-AMD-2026.12.08-r7-382641d.zip".into(), test_releases: true, ..Added::default() };
        let r = check_from(VICTORYX, &a, Some(Maker::Nvidia)).release.unwrap();
        assert_eq!((r.tag.as_str(), r.name.as_str()), ("2026.12.08-r8", "VictoryX-AMD-2026.12.08-r8-df9a8bd.zip"));
        let off = Added { test_releases: false, ..a };
        let found = check_from(VICTORYX, &off, Some(Maker::Amd));
        assert!(found.only_test && found.release.unwrap_err().contains("only as test releases"));
    }

    #[test]
    fn a_card_links_its_repository_and_a_zip_has_no_link() {
        let added = Added { repo: "m0rsec/vodka-amd".into(), ..Added::default() };
        assert_eq!(repo_link(&added).as_deref(), Some("https://github.com/m0rsec/vodka-amd"));
        let zip = Added { repo: "zip/gimzzylarp".into(), zip: true, ..Added::default() };
        assert_eq!(repo_link(&zip), None);
        for id in ["darner", "revictory"] {
            let source = runtimes::source(id).unwrap();
            assert!(source.links.iter().all(|(_, url)| url.ends_with("/releases") && runtimes::project_link(url)), "{id}");
            assert_eq!(source.links.len(), 1, "{id}");
        }
    }

    #[test]
    fn the_plain_start_script_wins_over_its_variants() {
        let root = std::env::temp_dir().join(format!("kira-added-test-{}-scripts", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        for name in ["play-quick.cmd", "play-safe.cmd", "play.cmd"] {
            std::fs::write(root.join(name), "").unwrap();
        }
        assert_eq!(play_script(&root, Some(Maker::Amd)), Some(PathBuf::from("play.cmd")));
        assert!(starts_a_script("\"play.cmd\"") && starts_a_script("play.ps1 -x") && !starts_a_script("\"a.exe\" run"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_game_folder_file_is_written_only_when_a_script_reads_it() {
        let root = std::env::temp_dir().join(format!("kira-added-test-{}-game-dir", std::process::id()));
        std::fs::create_dir_all(root.join("bin")).unwrap();
        let file = root.join(GAME_DIR_FILE);
        std::fs::write(root.join("play.cmd"), "rem nothing").unwrap();
        write_game_dir(&root, Path::new(r"D:\GTA6\game.exe")).unwrap();
        assert!(!file.exists());
        std::fs::write(root.join("bin").join("launch.ps1"), "Join-Path $here 'game-dir.txt'").unwrap();
        write_game_dir(&root, Path::new(r"D:\GTA6\game.exe")).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "D:\\GTA6\r\n");
        write_game_dir(&root, Path::new("D:\\Spiele\\Gr\u{fc}n\\game.exe")).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "\u{feff}D:\\Spiele\\Gr\u{fc}n\r\n");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn repos_become_safe_ids_and_odd_names_are_refused() {
        assert!(valid_repo("mahanytt/victory-ma") && valid_repo("Kiloutre/kilo-nvidia"));
        for bad in ["a", "a/b/c", "../x", "a/..", "a b/c", "a/", "a\\b/c"] {
            assert!(!valid_repo(bad), "{bad}");
        }
        assert_eq!(id_of("TShadoFR/Leila"), "tshadofr-leila");
        assert!(preview("not a repo").unwrap_err().contains("no GitHub repository"));
    }

    #[test]
    fn a_typed_link_names_a_github_repository_or_nothing() {
        for link in [
            "https://github.com/skuza-oss/vodka",
            " http://www.GitHub.com/skuza-oss/vodka/ ",
            "github.com/skuza-oss/vodka.git",
            "https://github.com/skuza-oss/vodka/releases/tag/v1?x=1#y",
            "skuza-oss/vodka",
        ] {
            assert_eq!(repo_of(link).as_deref(), Some("skuza-oss/vodka"), "{link}");
        }
        for link in ["", "vodka", "https://gitlab.com/a/b", "gitlab.com/a", "https://git.gtahub.st/a/b", "a/b/c", "https://github.com/a", "github.com/../x", "ä/ö"] {
            assert_eq!(repo_of(link), None, "{link}");
        }
        assert!(preview_link("https://gitlab.com/a/b").unwrap_err().contains("no GitHub repository"));
        assert!(preview_link("LarpCity/larp").unwrap_err().contains("own runtimes"));
    }

    #[test]
    fn the_start_command_is_guessed_split_and_kept_inside_the_folder() {
        assert_eq!(guess_start("victory.exe"), "\"victory.exe\" run \"{game}\" --console {console} --execute");
        assert_eq!(guess_start(r"bin\darner.exe"), "\"bin\\darner.exe\" play \"{game}\"");
        assert_eq!(words(r#""bin\my build.exe" run "{game}"  --execute"#), [r"bin\my build.exe", "run", "{game}", "--execute"]);
        let folder = std::env::temp_dir().join(format!("kira-added-test-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("bin")).unwrap();
        std::fs::write(folder.join("bin").join("larp.exe"), b"MZ").unwrap();
        let game = Path::new(r"C:\Games\GTA VI\game_scarlett_master.exe");
        let (exe, args) = command(&folder, &guess_start(r"bin\larp.exe"), game, "series-s").unwrap();
        assert_eq!(exe, folder.join("bin").join("larp.exe"));
        assert_eq!(args, ["run", r"C:\Games\GTA VI\game_scarlett_master.exe", "--console", "series-s", "--execute"]);
        assert!(command(&folder, r#""..\evil.exe" run"#, game, "series-x").unwrap_err().contains("inside"));
        assert!(command(&folder, r#"C:\Windows\System32\cmd.exe /c x"#, game, "series-x").unwrap_err().contains("inside"));
        assert!(command(&folder, "bin\\larp.dll", game, "series-x").unwrap_err().contains(".exe, .cmd, .bat or .ps1"));
        assert!(command(&folder, "", game, "series-x").is_err());
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_program_is_found_by_family_repo_name_or_depth() {
        let root = std::env::temp_dir().join(format!("kira-added-prog-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for f in [r"bin\larp.exe", "Launcher.exe", r"tools\setup-helper.exe"] {
            let p = root.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, b"MZ").unwrap();
        }
        let entry = Added { repo: "ricerboy/dropitlikeitshot".into(), ..Added::default() };
        assert_eq!(program_in(&root, &entry).unwrap(), PathBuf::from(r"bin\larp.exe"));
        std::fs::remove_file(root.join(r"bin\larp.exe")).unwrap();
        assert_eq!(program_in(&root, &entry).unwrap(), PathBuf::from("Launcher.exe"), "setup programs are never taken");
        std::fs::write(root.join("dropitlikeitshot.exe"), b"MZ").unwrap();
        assert_eq!(program_in(&root, &entry).unwrap(), PathBuf::from("dropitlikeitshot.exe"));
        let kept = Added { program: "Launcher.exe".into(), ..entry };
        assert_eq!(program_in(&root, &kept).unwrap(), PathBuf::from("Launcher.exe"), "the program installed before stays");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_launcher_beside_the_program_is_found_and_the_game_layer_stays_the_program() {
        // The shape of the VODKA zip (read 2026-12-11): vodka.exe next to vodka-launcher.exe.
        let root = std::env::temp_dir().join(format!("kira-added-launcher-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for f in ["vodka.exe", "vodka-launcher.exe", r"sub\other-launcher.exe", "README.md"] {
            let p = root.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, b"MZ").unwrap();
        }
        let entry = Added { repo: "owner/vodka".into(), ..Added::default() };
        assert_eq!(program_in(&root, &entry).unwrap(), PathBuf::from("vodka.exe"), "not the launcher");
        assert_eq!(launcher_in(&root, Path::new("vodka.exe")), Some(PathBuf::from("vodka-launcher.exe")));
        assert_eq!(launcher_in(&root, Path::new(r"sub\game.exe")), Some(PathBuf::from(r"sub\other-launcher.exe")), "beside the program only");
        assert_eq!(launcher_in(&root, Path::new("vodka-launcher.exe")), None, "a program is not its own launcher");
        std::fs::remove_file(root.join("vodka-launcher.exe")).unwrap();
        assert_eq!(launcher_in(&root, Path::new("vodka.exe")), None, "the one in a sub folder is not beside it");
        assert!(is_launcher_name("Launcher.exe") && is_launcher_name("ReVictory_Launcher.EXE") && !is_launcher_name("launcher.dll"));
        assert!(!is_launcher_name("launcherx.exe") && !is_launcher_name("vodka.exe"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_players_tick_wins_over_what_kira_found() {
        assert!(effective_launcher(None, true), "found beside the program: own launcher");
        assert!(!effective_launcher(None, false));
        assert!(!effective_launcher(Some(false), true), "unticked although one was found");
        assert!(effective_launcher(Some(true), false), "ticked although none was found");
    }

    #[test]
    fn an_old_entry_without_the_tick_still_loads() {
        let list = read_text(r#"{"added":[{"repo":"a/b","program":"b.exe"},{"repo":"c/d","own_launcher":true}]}"#);
        assert_eq!(list[0].own_launcher, None);
        assert_eq!(list[1].own_launcher, Some(true));
    }

    fn read_text(text: &str) -> Vec<Added> {
        serde_json::from_str::<Stored>(text).unwrap().added
    }

    #[test]
    fn an_update_keeps_the_files_the_build_made() {
        let base = std::env::temp_dir().join(format!("kira-added-place-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (new, target) = (base.join("new"), base.join("target"));
        std::fs::create_dir_all(new.join("bin")).unwrap();
        std::fs::write(new.join("bin").join("a.exe"), b"new").unwrap();
        place(&new, &target).unwrap();
        assert!(target.join("bin").join("a.exe").is_file() && !new.exists(), "a first install moves in whole");
        std::fs::write(target.join("settings.ini"), b"mine").unwrap();
        std::fs::create_dir_all(new.join("bin")).unwrap();
        std::fs::write(new.join("bin").join("a.exe"), b"newer").unwrap();
        place(&new, &target).unwrap();
        assert_eq!(std::fs::read(target.join("bin").join("a.exe")).unwrap(), b"newer");
        assert_eq!(std::fs::read(target.join("settings.ini")).unwrap(), b"mine");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_defender_finding_or_a_failed_scan_stops_the_install() {
        assert!(scan_result(Some(0)).is_ok());
        assert!(scan_result(Some(2)).unwrap_err().contains("found a threat"));
        let unfinished = crate::lang::within("de", || scan_result(None).unwrap_err());
        assert_eq!(unfinished, "Der Scan von Windows Defender wurde nicht fertig (Code keiner), daher wurde der Build nicht installiert.");
        assert!(scan_result(Some(1)).unwrap_err().contains("did not finish"));
        assert!(scan_result(None).is_err());
    }

    #[test]
    fn added_build_errors_come_in_kiras_language() {
        use crate::lang::within;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let soon = within("de", || limit_note(Some(now + 30)).unwrap());
        assert_eq!(soon, "GitHubs Limit für diesen PC ist aufgebraucht: Versuche es in 1 Minute erneut.");
        let later = within("en", || limit_note(Some(now + 600)).unwrap());
        assert!(later.ends_with("try again in 10 minutes."), "{later}");
        let empty = within("de", || command(Path::new(r"C:\b"), "  ", Path::new(r"C:\g\g.exe"), "series-x").unwrap_err());
        assert_eq!(empty, "Der Startbefehl ist leer.");
        assert_eq!(within("de", || preview("not a repo").unwrap_err()), "„not a repo“ ist kein GitHub-Repository.");
    }

    #[test]
    fn runtimes_json_keeps_its_entries_and_skips_broken_ones() {
        let file = std::env::temp_dir().join(format!("kira-added-json-{}.json", std::process::id()));
        std::fs::write(&file, r#"{"added":[{"repo":"mahanytt/victory-ma","name":"Victory MA","asset":"victory.exe",
            "program":"victory.exe","start":null,"test_releases":false},{"repo":"../bad"},{"repo":"a/b","future_field":1}]}"#).unwrap();
        let list = read(&file);
        assert_eq!(list.len(), 2);
        assert_eq!((list[0].name.as_str(), list[0].program.as_str()), ("Victory MA", "victory.exe"));
        assert_eq!(list[1].repo, "a/b");
        std::fs::write(&file, "not json").unwrap();
        assert!(read(&file).is_empty());
        let _ = std::fs::remove_file(&file);
    }
}
