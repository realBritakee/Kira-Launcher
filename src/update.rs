//! Full update from the public repository's releases (P1). One release is one
//! version (tag `v<version>`) with one asset `kira-<version>.zip` holding
//! kira-launcher.exe (`launcher/release.ps1` makes it). The list comes from
//! GitHub's API without a sign-in, read and kept like the runtimes' lists (`github.rs`);
//! the zip from its download link by curl, checked against GitHub's sha256. GTAHub holds a backup
//! copy of the repository and its releases; this copy does not read it. When the repository is gone (taken
//! down, renamed) the check says so and this copy keeps working as it is.
//! The installed copy lives in `%LOCALAPPDATA%\kira\app`; a running exe cannot
//! be overwritten but can be renamed, so the old file becomes `.old` and is
//! removed at the next start.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::lang::{file_error, tr, trf};

use serde::{Deserialize, Serialize};

/// The public repository on GitHub.
pub const REPO: &str = "github.com/realBritakee/Kira-Launcher";
pub const API: &str = "https://api.github.com/repos/realBritakee/Kira-Launcher/releases?per_page=20";
/// Release downloads must come from the repository itself.
const DOWNLOADS: &str = "https://github.com/realBritakee/Kira-Launcher/releases/download/";
/// The files of one release, in the zip and in the install folder (kira.exe left with P0/P1).
pub const FILES: [&str; 1] = ["kira-launcher.exe"];
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// `major.minor.patch`, compared as numbers.
pub fn version(text: &str) -> Option<(u32, u32, u32)> {
    let mut parts = text.trim().trim_start_matches('v').split('.').map(|p| p.parse::<u32>().ok());
    let v = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(v)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Release {
    pub tag: String,
    pub version: String,
    pub published: String,
    pub notes: String,
    pub asset: String,
    pub size: u64,
    pub digest: Option<String>,
    /// The zip's download link.
    pub url: String,
}

/// One release as GitHub's API gives it (`/repos/<owner>/<name>/releases`; Gitea's has the same
/// fields without the asset `digest`).
#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<AssetAnswer>,
}

#[derive(Deserialize)]
struct AssetAnswer {
    name: String,
    size: u64,
    #[serde(default)]
    digest: Option<String>,
    browser_download_url: String,
}

/// The release in `answer`, when it is a published version with its `kira-<version>.zip`.
fn release_of(answer: Answer) -> Option<Release> {
    if answer.draft || answer.prerelease {
        return None;
    }
    let v = version(&answer.tag_name)?;
    let shown = format!("{}.{}.{}", v.0, v.1, v.2);
    let wanted = format!("kira-{shown}.zip");
    let asset = answer.assets.into_iter().find(|a| a.name == wanted)?;
    Some(Release {
        tag: answer.tag_name,
        version: shown,
        published: answer.published_at.unwrap_or_default(),
        notes: answer.body.unwrap_or_default(),
        asset: asset.name,
        size: asset.size,
        digest: asset.digest.filter(|d| !d.is_empty()),
        url: asset.browser_download_url,
    })
}

/// The highest version in the release list `json` (test releases, drafts and releases
/// without their zip are skipped).
pub fn parse_releases(json: &str) -> Result<Release, String> {
    let list: Vec<Answer> = serde_json::from_str(json).map_err(|e| trf("gh.err.parse", &[("error", &e)]))?;
    let best = list.into_iter().filter_map(release_of).max_by_key(|r| version(&r.version));
    best.ok_or_else(|| tr("upd.err.none"))
}

fn quiet(cmd: &mut Command) -> &mut Command {
    cmd.stdin(Stdio::null()).creation_flags(CREATE_NO_WINDOW)
}

/// The sentence for a release list that could not be had: a missing repository is said plainly.
fn missing_text(error: &str) -> String {
    if error.contains("HTTP 404") {
        return trf("upd.err.gone", &[("repo", &REPO)]);
    }
    trf("upd.err.keeps", &[("error", &error)])
}

/// The newest release of the public repository, and the end of a used-up limit when the answer
/// is the last kept list. `ask`: the player's own check, never the kept copy.
pub fn newest(ask: bool) -> Result<(Release, Option<u64>), String> {
    let fetched = crate::github::releases(API, REPO, ask);
    let json = fetched.json.map_err(|e| missing_text(&e))?;
    Ok((parse_releases(&json)?, fetched.limited_until))
}

/// `%LOCALAPPDATA%\kira\app`, the installed copy.
pub fn app_dir() -> Option<PathBuf> {
    Some(crate::config::kira_home()?.join("app"))
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Whether this launcher is the installed copy.
pub fn running_installed() -> bool {
    let here = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf));
    matches!((here, app_dir()), (Some(h), Some(a)) if same_dir(&h, &a))
}

/// The installed copy's version (`version.txt` written by the install).
pub fn installed_version() -> Option<String> {
    let text = std::fs::read_to_string(app_dir()?.join("version.txt")).ok()?;
    version(&text).map(|v| format!("{}.{}.{}", v.0, v.1, v.2))
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Offer {
    /// Nothing to do.
    Current,
    /// The installed copy replaces itself.
    Update,
    /// Another copy (a build) puts the release into the install folder.
    Install,
}

/// What to offer for `release`, seen from this copy.
pub fn offer(own: &str, running_installed: bool, installed: Option<&str>, release: &str) -> Offer {
    let newer = |than: Option<&str>| match (version(release), than.and_then(version)) {
        (Some(r), Some(t)) => r > t,
        (Some(_), None) => true,
        _ => false,
    };
    if running_installed {
        return if newer(Some(own)) { Offer::Update } else { Offer::Current };
    }
    if newer(installed) { Offer::Install } else { Offer::Current }
}

/// Removes the `.old` files a past update left beside this launcher.
pub fn remove_old_files() {
    let Some(here) = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)) else { return };
    remove_old_in(&here);
}

fn remove_old_in(dir: &Path) {
    for name in FILES {
        let old = dir.join(format!("{name}.old"));
        if old.is_file() {
            let _ = std::fs::remove_file(&old); // still in use: tried again next start
        }
    }
}

/// Moves `names` from `from` into `to`; files already there become `.old`.
/// On any failure everything moved so far goes back.
pub fn swap(from: &Path, to: &Path, names: &[&str]) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| file_error("err.create", to, e))?;
    let mut done: Vec<(&str, bool)> = Vec::new();
    for &name in names {
        let target = to.join(name);
        let old = to.join(format!("{name}.old"));
        let had = target.exists();
        if had && let Err(e) = std::fs::rename(&target, &old) {
            roll_back(to, &done);
            return Err(trf("upd.err.move.old", &[("name", &name), ("error", &e)]));
        }
        if let Err(e) = std::fs::rename(from.join(name), &target) {
            if had {
                let _ = std::fs::rename(&old, &target);
            }
            roll_back(to, &done);
            return Err(trf("upd.err.place", &[("name", &name), ("error", &e)]));
        }
        done.push((name, had));
    }
    Ok(())
}

fn roll_back(to: &Path, done: &[(&str, bool)]) {
    for &(name, had) in done.iter().rev() {
        let target = to.join(name);
        let _ = std::fs::remove_file(&target);
        if had {
            let _ = std::fs::rename(to.join(format!("{name}.old")), &target);
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    #[default]
    Idle,
    Checking,
    Checked,
    Downloading,
    Installing,
    Restarting,
    Failed,
}

/// What the page shows in the Updates section.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Status {
    pub phase: Phase,
    pub release: Option<Release>,
    pub offer: Option<Offer>,
    pub installed: Option<String>,
    pub running_installed: bool,
    pub app_dir: Option<String>,
    pub done: u64,
    pub total: u64,
    pub note: Option<String>,
    /// GitHub's limit for this PC is used up until then (unix seconds); the release is the last kept one.
    pub limited_until: Option<u64>,
}

pub type Shared = Arc<Mutex<Status>>;

fn set(status: &Shared, change: impl FnOnce(&mut Status)) {
    change(&mut status.lock().unwrap_or_else(|e| e.into_inner()));
}

/// Asks for the newest release on its own thread. `ask`: the player's "Check for updates"
/// (always asks GitHub); the start of the launcher takes a list younger than 15 minutes.
pub fn check(status: &Shared, ask: bool) {
    set(status, |s| {
        s.phase = Phase::Checking;
        s.note = None;
        s.limited_until = None;
    });
    let status = status.clone();
    std::thread::spawn(move || {
        let installed = installed_version();
        let here = running_installed();
        let result = newest(ask);
        set(&status, |s| {
            s.installed = installed.clone();
            s.running_installed = here;
            s.app_dir = app_dir().map(|d| d.display().to_string());
            match result {
                Ok((r, limited)) => {
                    s.limited_until = limited;
                    s.offer = Some(offer(env!("CARGO_PKG_VERSION"), here, installed.as_deref(), &r.version));
                    s.release = Some(r);
                    s.phase = Phase::Checked;
                }
                Err(e) => {
                    s.phase = Phase::Failed;
                    s.note = Some(e);
                }
            }
        });
    });
}

/// Downloads, checks and installs `release`, then starts the installed launcher
/// and closes this one (`exit`).
pub fn install(status: &Shared, release: Release, exit: impl FnOnce() + Send + 'static) {
    set(status, |s| {
        s.phase = Phase::Downloading;
        s.done = 0;
        s.total = release.size;
        s.note = None;
    });
    let status = status.clone();
    std::thread::spawn(move || match install_now(&status, &release) {
        Ok(app) => {
            set(&status, |s| s.phase = Phase::Restarting);
            let started = quiet(Command::new(app.join("kira-launcher.exe")).current_dir(&app)).spawn();
            match started {
                Ok(_) => exit(),
                Err(e) => set(&status, |s| {
                    s.phase = Phase::Failed;
                    s.note = Some(trf("upd.err.restart", &[("error", &e), ("path", &app.display())]));
                }),
            }
        }
        Err(e) => set(&status, |s| {
            s.phase = Phase::Failed;
            s.note = Some(e);
        }),
    });
}

fn install_now(status: &Shared, release: &Release) -> Result<PathBuf, String> {
    let home = crate::config::kira_home().ok_or_else(|| tr("err.localappdata"))?;
    let work = home.join("update").join(&release.tag);
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| file_error("err.create", &work, e))?;
    let zip = download(status, release, &work)?;
    set(status, |s| s.phase = Phase::Installing);
    check_file(&zip, release)?;
    let unpacked = work.join("unpacked");
    unpack(&zip, &unpacked)?;
    let app = app_dir().ok_or_else(|| tr("err.localappdata"))?;
    swap(&unpacked, &app, &FILES)?;
    let version_file = app.join("version.txt");
    std::fs::write(&version_file, &release.version).map_err(|e| file_error("err.write", &version_file, e))?;
    if let Err(e) = start_menu_shortcut(&app.join("kira-launcher.exe")) {
        set(status, |s| s.note = Some(e));
    }
    apps_entry_version(&release.version);
    let _ = std::fs::remove_dir_all(&work);
    Ok(app)
}

/// The setup's entry in Windows "Apps" (`installer/kira.nsi`).
const APPS_ENTRY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\KiraLauncher";

/// After an update the setup's entry in "Apps" names the new version. Copies installed from the
/// zip have no entry and get none; a failed write only leaves the old number shown there.
fn apps_entry_version(version: &str) {
    let reg = |args: &[&str]| {
        quiet(Command::new("reg").args(args)).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
    };
    if reg(&["query", APPS_ENTRY, "/v", "DisplayVersion"]) {
        reg(&["add", APPS_ENTRY, "/v", "DisplayVersion", "/t", "REG_SZ", "/d", version, "/f"]);
    }
}

/// The zip from its download link by curl, with the file's growing size as progress.
fn download(status: &Shared, release: &Release, to: &Path) -> Result<PathBuf, String> {
    if !release.url.starts_with(DOWNLOADS) {
        return Err(trf("upd.err.link", &[("repo", &REPO), ("url", &release.url)]));
    }
    let file = to.join(&release.asset);
    let mut child = crate::runtimes::curl()
        .arg("--output")
        .arg(&file)
        .arg(&release.url)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| trf("err.curl", &[("error", &e)]))?;
    let ended = loop {
        let size = std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
        set(status, |s| s.done = size);
        match child.try_wait() {
            Ok(Some(code)) => break code,
            Ok(None) => std::thread::sleep(Duration::from_millis(200)),
            Err(e) => return Err(trf("dl.lost", &[("error", &e)])),
        }
    };
    if !ended.success() {
        let mut said = String::new();
        if let Some(mut err) = child.stderr.take() {
            let _ = std::io::Read::read_to_string(&mut err, &mut said);
        }
        return Err(crate::runtimes::curl_failed(&said, |said| trf("dl.failed", &[("error", &said)])));
    }
    set(status, |s| s.done = release.size);
    Ok(file)
}

/// The downloaded zip has the release's size and, when the server gives one, its SHA-256.
fn check_file(zip: &Path, release: &Release) -> Result<(), String> {
    let size = std::fs::metadata(zip).map_err(|e| trf("dl.missing", &[("error", &e)]))?.len();
    if size != release.size {
        return Err(trf("dl.size", &[("size", &size), ("want", &release.size)]));
    }
    let Some(want) = release.digest.as_deref().and_then(|d| d.strip_prefix("sha256:")) else { return Ok(()) };
    let got = sha256(zip)?;
    if !got.eq_ignore_ascii_case(want) {
        return Err(tr("dl.checksum"));
    }
    Ok(())
}

/// SHA-256 by Windows' certutil (its other lines are in the PC's language).
pub fn sha256(file: &Path) -> Result<String, String> {
    file_hash(file, "SHA256", 64)
}

/// The SHA-512 of `file` in hex (nuget.org publishes its packages' checksums so).
pub fn sha512(file: &Path) -> Result<String, String> {
    file_hash(file, "SHA512", 128)
}

fn file_hash(file: &Path, algorithm: &str, digits: usize) -> Result<String, String> {
    let out = quiet(Command::new("certutil").arg("-hashfile").arg(file).arg(algorithm))
        .output()
        .map_err(|e| trf("err.certutil", &[("error", &e)]))?;
    hash_line(&String::from_utf8_lossy(&out.stdout), digits).ok_or_else(|| tr("err.certutil.none"))
}

fn hash_line(text: &str, digits: usize) -> Option<String> {
    text.lines()
        .map(|l| l.chars().filter(|c| !c.is_whitespace()).collect::<String>())
        .find(|l| l.len() == digits && l.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Unpacks with Windows' own tar.exe, then checks both programs are there.
fn unpack(zip: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| file_error("err.create", to, e))?;
    let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let status = quiet(Command::new(root.join("System32").join("tar.exe")).arg("-xf").arg(zip).arg("-C").arg(to))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| trf("err.tar", &[("error", &e)]))?;
    if !status.success() {
        return Err(tr("dl.unpack"));
    }
    match FILES.iter().find(|f| !to.join(f).is_file()) {
        Some(missing) => Err(trf("upd.err.no.file", &[("name", missing)])),
        None => Ok(()),
    }
}

/// "Kira Launcher" in the Start menu, pointing at the installed copy.
fn start_menu_shortcut(exe: &Path) -> Result<(), String> {
    let programs = std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join(r"Microsoft\Windows\Start Menu\Programs"));
    let link = programs.ok_or_else(|| tr("err.appdata"))?.join("Kira Launcher.lnk");
    let q = |p: &Path| p.display().to_string().replace('\'', "''");
    let dir = exe.parent().unwrap_or(exe);
    let script = format!(
        "$s = (New-Object -ComObject WScript.Shell).CreateShortcut('{}'); $s.TargetPath = '{}'; $s.WorkingDirectory = '{}'; $s.Save()",
        q(&link),
        q(exe),
        q(dir)
    );
    let status = quiet(Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &script]))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| trf("upd.err.menu", &[("error", &e)]))?;
    if status.success() { Ok(()) } else { Err(tr("upd.err.menu.short")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kira-launcher-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert_eq!(version("v0.10.2"), Some((0, 10, 2)));
        assert!(version("0.10.0") > version("0.9.9"));
        assert_eq!(version("1.2"), None);
        assert_eq!(version("1.2.3.4"), None);
        assert_eq!(version("v1.x.3"), None);
    }

    fn answer(tag: &str, draft: bool, pre: bool, zip: &str, digest: &str) -> String {
        // Field names and shapes of GitHub's real list for v0.7.0 (2026-12-08), shortened.
        // `digest` "null" leaves the field out, as Gitea does.
        let base = "https://github.com/realBritakee/Kira-Launcher/releases/download";
        let digest = if digest == "null" { String::new() } else { format!(r#","digest":{digest}"#) };
        format!(
            r#"{{"url":"https://api.github.com/repos/realBritakee/Kira-Launcher/releases/474223172","id":474223172,
            "html_url":"https://github.com/realBritakee/Kira-Launcher/releases/tag/{tag}","author":{{"login":"realBritakee","id":127439938}},
            "tag_name":"{tag}","target_commitish":"main","name":"Kira","draft":{draft},"immutable":false,"prerelease":{pre},
            "created_at":"2026-12-08T18:53:42Z","updated_at":"2026-12-08T19:23:34Z","published_at":"2026-12-08T19:23:34Z","assets":[
            {{"id":10,"name":"notes.txt","label":"","content_type":"text/plain","state":"uploaded","size":3,"download_count":0,"browser_download_url":"{base}/{tag}/notes.txt"}},
            {{"id":851935808,"name":"{zip}","label":"","content_type":"application/x-zip-compressed","state":"uploaded","size":9000,"download_count":0,"browser_download_url":"{base}/{tag}/{zip}"{digest}}}],
            "body":"Notes."}}"#
        )
    }

    #[test]
    fn the_newest_published_release_with_its_zip_is_taken() {
        let list = format!(
            "[{},{},{},{},{}]",
            answer("v1.1.0", false, true, "kira-1.1.0.zip", "\"sha256:aa\""),
            answer("v1.0.2", true, false, "kira-1.0.2.zip", "null"),
            answer("v1.0.1", false, false, "kira-1.0.1.zip", "\"sha256:cd34\""),
            answer("v1.0.3", false, false, "other.zip", "null"),
            answer("v0.9.0", false, false, "kira-0.9.0.zip", "null"),
        );
        let r = parse_releases(&list).unwrap();
        assert_eq!((r.tag.as_str(), r.version.as_str(), r.size), ("v1.0.1", "1.0.1", 9000));
        assert_eq!(r.digest.as_deref(), Some("sha256:cd34"));
        assert_eq!(r.url, format!("{DOWNLOADS}v1.0.1/kira-1.0.1.zip"));
        let no_digest = format!("[{}]", answer("v1.0.0", false, false, "kira-1.0.0.zip", "null"));
        assert_eq!(parse_releases(&no_digest).unwrap().digest, None);
        assert_eq!(parse_releases("[]").unwrap_err(), "No release has been published yet.");
        assert!(parse_releases("{\"message\":\"Not Found\"}").is_err());
    }

    #[test]
    fn a_missing_repository_is_said_plainly() {
        let gone = missing_text("github.com/realBritakee/Kira-Launcher did not answer (HTTP 404: Not Found).");
        assert!(gone.contains("taken down") && gone.ends_with("keeps working as it is."), "{gone}");
        let other = missing_text("github.com/x did not answer (Could not resolve host).");
        assert!(other.starts_with("github.com/x did not answer") && other.ends_with("keeps working as it is."));
    }

    #[test]
    fn a_missing_repository_is_said_plainly_in_every_language() {
        use crate::lang::within;
        let raw = "HTTP/1.1 404 Not Found\r\n\r\n{\"message\":\"Not Found\"}";
        let said = within("de", || {
            let error = crate::github::outcome(raw, "github.com/a/b", None, 0).0.json.unwrap_err();
            assert_eq!(error, "github.com/a/b hat nicht geantwortet (HTTP 404: Not Found).");
            missing_text(&error)
        });
        assert!(said.starts_with(REPO) && said.contains("entfernt") && said.ends_with("läuft weiter wie bisher."), "{said}");
        assert_eq!(within("de", || parse_releases("[]").unwrap_err()), "Es wurde noch kein Release veröffentlicht.");
        let text = String::new;
        let release = Release { tag: text(), version: text(), published: text(), notes: text(), asset: text(), size: 10, digest: None, url: text() };
        let missing = within("de", || check_file(Path::new(r"C:\no-such-kira-file.zip"), &release).unwrap_err());
        assert!(missing.starts_with("Der Download fehlt: "), "{missing}");
    }

    #[test]
    fn the_installed_copy_updates_and_a_build_installs() {
        assert_eq!(offer("0.3.0", true, Some("0.3.0"), "0.3.1"), Offer::Update);
        assert_eq!(offer("0.3.1", true, Some("0.3.1"), "0.3.1"), Offer::Current);
        assert_eq!(offer("0.3.0", false, None, "0.3.0"), Offer::Install);
        assert_eq!(offer("0.4.0", false, Some("0.3.0"), "0.3.1"), Offer::Install);
        assert_eq!(offer("0.3.0", false, Some("0.3.1"), "0.3.1"), Offer::Current);
    }

    #[test]
    fn a_swap_keeps_the_old_files_and_rolls_back_when_one_is_missing() {
        let dir = temp("swap");
        let (new, app) = (dir.join("new"), dir.join("app"));
        std::fs::create_dir_all(&new).unwrap();
        std::fs::create_dir_all(&app).unwrap();
        let names = ["kira-launcher.exe", "second.exe"];
        std::fs::write(app.join("second.exe"), "old second").unwrap();
        std::fs::write(new.join("kira-launcher.exe"), "new launcher").unwrap();
        // second.exe is missing in `new`: the launcher moved in first must go back out.
        assert!(swap(&new, &app, &names).is_err());
        assert!(!app.join("kira-launcher.exe").exists());
        assert_eq!(std::fs::read_to_string(app.join("second.exe")).unwrap(), "old second");
        std::fs::write(app.join("kira-launcher.exe"), "old launcher").unwrap();
        std::fs::write(new.join("kira-launcher.exe"), "new launcher").unwrap();
        swap(&new, &app, &FILES).unwrap();
        assert_eq!(std::fs::read_to_string(app.join("kira-launcher.exe")).unwrap(), "new launcher");
        assert_eq!(std::fs::read_to_string(app.join("kira-launcher.exe.old")).unwrap(), "old launcher");
        remove_old_in(&app);
        assert!(!app.join("kira-launcher.exe.old").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_checksum_is_found_in_certutils_lines_in_any_language() {
        let german = "SHA256-Hash von x:\r\nd028311f469798fd865fe80a2699c69b5980ff3404275937eae02839ee3c5a5f\r\nCertUtil: -hashfile-Befehl wurde erfolgreich ausgef\u{fc}hrt.\r\n";
        assert_eq!(hash_line(german, 64).unwrap(), "d028311f469798fd865fe80a2699c69b5980ff3404275937eae02839ee3c5a5f");
        let spaced = "SHA256 hash of x:\nd0 28 31 1f 46 97 98 fd 86 5f e8 0a 26 99 c6 9b 5c 98 0f f3 40 42 75 93 7e ae 02 83 9e e3 c5 a5\n";
        assert_eq!(hash_line(spaced, 64).map(|h| h.len()), Some(64));
        assert_eq!(hash_line(spaced, 128), None, "a SHA-256 is no SHA-512");
    }
}
