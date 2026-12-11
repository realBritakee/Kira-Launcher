//! The Mods page's engine: Kira's own list of mods (`mods.json`), and for a
//! runtime's program folder a journal of what Kira put there, so every install, update, off switch and
//! removal is undone exactly. Mods are files in VISE's `plugins\`, `scripts\` and `mods\` folders (VISE
//! is the loader, see `vise.rs`); only GitHub releases with a SHA-256 digest are installed.
//!
//! - Journal `%LOCALAPPDATA%\kira\mods\<runtime>.json`: per mod its release tag, every file Kira wrote with
//!   its checksum, and the files it replaced (copies in `kira\mods\backup\<runtime>\<mod>\replaced\`).
//!   The journal is written before each file, so a crash or a failed copy never leaves a file unrecorded.
//! - Remove deletes only files still equal to what Kira wrote, keeps changed ones (and names them), and puts
//!   replaced files back. A file the player changed is also never taken away by an update when the entry
//!   lists it under `settings`; any other changed file is overwritten after a copy in `...\changed\`.
//! - Off moves a mod's files below `plugins\` and `scripts\` into `plugins\.disabled\` and
//!   `scripts\.disabled\` (VISE's own off folders, read 2026-12-09), so VISE's menu agrees. Files in `mods\`
//!   stay (how VISE treats `mods\.disabled` is UNVERIFIED), so a mod with only such files has no off switch.
//! - The caller holds the one-change-at-a-time guard and checks that the game is not running.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::lang::{file_error, tr, trf};
use crate::runtimes::Release;

/// The list the launcher was built with (`launcher/mods.json`); a refreshed copy may come later.
const EMBEDDED: &str = include_str!("../mods.json");
/// The VISE folders a mod may write into.
const FOLDERS: [&str; 3] = ["plugins", "scripts", "mods"];
/// VISE's own off folder, inside `plugins\` and `scripts\`.
const OFF: &str = ".disabled";
const KINDS: [&str; 3] = ["plugin", "script", "files"];

/// One file of a release and where it goes (slash paths; `from` is `*` for a release file that is no zip).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Step {
    pub from: String,
    pub to: String,
}

/// One mod of the list.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Entry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub summary: String,
    /// `owner/name` on GitHub.
    pub repo: String,
    /// The release file's name (one `*` stands for the varying part); a `.zip` is unpacked.
    pub asset: String,
    /// `plugin`, `script` or `files`: how the page describes it.
    pub kind: String,
    /// The runtime ids it works with (`cnf`, `cnf-amd`).
    pub runtimes: Vec<String>,
    pub install: Vec<Step>,
    /// Targets (from `install`) the player edits: an update never overwrites a changed one.
    #[serde(default)]
    pub settings: Vec<String>,
    /// The oldest VISE version it needs.
    #[serde(default)]
    pub needs_vise: Option<String>,
}

#[derive(Deserialize)]
struct List {
    mods: Vec<Entry>,
}

fn safe_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// A `to` path: below `plugins/`, `scripts/` or `mods/`, safe, and never inside VISE's off folder.
fn check_target(path: &str) -> Result<(), String> {
    // i18n: the checks of Kira's own mods.json (tested) speak to whoever edits that file, in English.
    crate::vise::safe_rel(path).map_err(|_| format!("the path {path} is not allowed"))?; // i18n: own mods.json
    let mut parts = path.split('/');
    let top = parts.next().unwrap_or("");
    if !FOLDERS.contains(&top) || path.split('/').count() < 2 || path.split('/').any(|p| p == OFF) {
        return Err(format!("{path} must be a file below plugins/, scripts/ or mods/")); // i18n: own mods.json
    }
    Ok(())
}

impl Entry {
    fn check(&self) -> Result<(), String> {
        let id = &self.id;
        let bad = |why: &str| Err(format!("mods.json, \"{id}\": {why}."));
        if !safe_id(id) {
            return Err(format!("mods.json: \"{id}\" is no usable id (a-z, 0-9, - and _).")); // i18n: own mods.json
        }
        if self.name.trim().is_empty() || self.asset.trim().is_empty() {
            return bad("name and asset are needed"); // i18n: own mods.json
        }
        if !KINDS.contains(&self.kind.as_str()) {
            return bad("kind is plugin, script or files"); // i18n: own mods.json
        }
        if crate::github::file_name(&api(self)).is_none() {
            return bad("repo is owner/name"); // i18n: own mods.json
        }
        if self.runtimes.is_empty() || !self.runtimes.iter().all(|r| safe_id(r)) {
            return bad("runtimes names the runtimes it works with"); // i18n: own mods.json
        }
        if self.install.is_empty() {
            return bad("install is empty"); // i18n: own mods.json
        }
        let zip = self.asset.to_ascii_lowercase().ends_with(".zip");
        if !zip && !(self.install.len() == 1 && self.install[0].from == "*") {
            return bad("a release file that is no zip has one step with from \"*\""); // i18n: own mods.json
        }
        let mut seen = BTreeSet::new();
        for step in &self.install {
            if zip && crate::vise::safe_rel(&step.from).is_err() {
                return bad(&format!("the path {} is not allowed", step.from)); // i18n: own mods.json
            }
            check_target(&step.to).or_else(|e| bad(&e))?;
            if !seen.insert(step.to.as_str()) {
                return bad(&format!("{} is written twice", step.to)); // i18n: own mods.json
            }
        }
        if let Some(stray) = self.settings.iter().find(|s| !seen.contains(s.as_str())) {
            return bad(&format!("settings names {stray}, which install does not write")); // i18n: own mods.json
        }
        if self.needs_vise.as_deref().is_some_and(|v| version_parts(v).is_none()) {
            return bad("needs_vise is a version like 0.3.0"); // i18n: own mods.json
        }
        Ok(())
    }

    /// The mod has files below `plugins/` or `scripts/`, which can be switched off.
    pub fn can_switch(&self) -> bool {
        self.install.iter().any(|s| !s.to.starts_with("mods/"))
    }
}

/// The entries of a `mods.json` text; the first bad entry fails the whole list.
pub fn parse(text: &str) -> Result<Vec<Entry>, String> {
    let list: List = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("mods.json could not be read: {e}"))?; // i18n: own mods.json
    let mut ids = BTreeSet::new();
    for entry in &list.mods {
        entry.check()?;
        if !ids.insert(entry.id.as_str()) {
            return Err(format!("mods.json: the id \"{}\" is used twice.", entry.id)); // i18n: own mods.json
        }
    }
    Ok(list.mods)
}

/// The list the launcher was built with.
pub fn list() -> Vec<Entry> {
    parse(EMBEDDED).expect("launcher/mods.json is valid (tested)") // i18n: own mods.json
}

/// `1.2.3` of `v1.2.3-rc1`: the numbers before the first character that is no digit or dot.
fn version_parts(v: &str) -> Option<Vec<u64>> {
    let v = v.trim().trim_start_matches('v');
    let end = v.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(v.len());
    let parts: Option<Vec<u64>> = v[..end].split('.').map(|p| p.parse().ok()).collect();
    parts.filter(|p| !p.is_empty())
}

/// `have` is `want` or newer (missing parts count as 0); an unreadable version is not.
fn version_at_least(have: &str, want: &str) -> bool {
    let (Some(mut have), Some(mut want)) = (version_parts(have), version_parts(want)) else { return false };
    let len = have.len().max(want.len());
    have.resize(len, 0);
    want.resize(len, 0);
    have >= want
}

/// What Kira recorded for one installed mod.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Record {
    version: String,
    #[serde(default)]
    repo: String,
    /// Every file Kira wrote (the slash path as in the entry) and its checksum.
    #[serde(default)]
    files: BTreeMap<String, String>,
    /// Paths whose earlier file is kept in the backup folder.
    #[serde(default)]
    replaced: Vec<String>,
    /// Switched off: the files below `plugins/` and `scripts/` sit in `.disabled\`.
    #[serde(default)]
    disabled: bool,
    /// The last install or update ran to its end.
    #[serde(default)]
    complete: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Journal {
    #[serde(default)]
    mods: BTreeMap<String, Record>,
}

/// What the page shows for one mod.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct State {
    pub installed: bool,
    pub version: Option<String>,
    pub enabled: bool,
    /// False after an install or update that stopped halfway: Remove cleans up.
    pub complete: bool,
    /// Files Kira wrote that are gone (the player deleted them).
    pub missing: Vec<String>,
}

/// A runtime's program folder with Kira's home: where the journal and the backups are.
pub struct Ctx {
    home: PathBuf,
    target: PathBuf,
    runtime: String,
}

fn hash(file: &Path) -> Result<String, String> {
    crate::update::sha256(file).map(|h| h.to_ascii_lowercase())
}

impl Ctx {
    pub fn new(home: &Path, target: &Path, runtime: &str) -> Result<Ctx, String> {
        if !safe_id(runtime) {
            return Err(trf("mod.err.runtime.id", &[("id", &runtime)]));
        }
        Ok(Ctx { home: home.to_path_buf(), target: target.to_path_buf(), runtime: runtime.to_owned() })
    }

    fn journal_file(&self) -> PathBuf {
        self.home.join("mods").join(format!("{}.json", self.runtime))
    }

    fn backup(&self, id: &str, kind: &str, path: &str) -> PathBuf {
        self.home.join("mods").join("backup").join(&self.runtime).join(id).join(kind).join(path)
    }

    /// Where `path` is: in place, or (`off`) in VISE's off folder below `plugins/` or `scripts/`.
    fn at(&self, path: &str, off: bool) -> PathBuf {
        match path.split_once('/') {
            Some((top, rest)) if off && top != "mods" => self.target.join(top).join(OFF).join(rest),
            _ => self.target.join(path),
        }
    }

    fn top(&self, path: &str) -> PathBuf {
        self.target.join(path.split('/').next().unwrap_or(""))
    }

    fn load(&self) -> Result<Journal, String> {
        let file = self.journal_file();
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Journal::default()),
            Err(e) => return Err(file_error("err.read", &file, e)),
        };
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| file_error("mod.err.journal", &file, e))
    }

    fn save(&self, journal: &Journal) -> Result<(), String> {
        let file = self.journal_file();
        let text = serde_json::to_string_pretty(journal).map_err(|e| file_error("err.write", &file, e))?;
        let new = file.with_extension("json.new");
        let fail = |e: std::io::Error| file_error("err.write", &file, e);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).map_err(fail)?;
        }
        std::fs::write(&new, text).and_then(|()| std::fs::rename(&new, &file)).map_err(fail)
    }

    /// Copies `from` into the backup folder; an older copy of the same name stays when `keep_older`.
    fn stash(&self, id: &str, kind: &str, path: &str, from: &Path, keep_older: bool) -> Result<(), String> {
        let to = self.backup(id, kind, path);
        if keep_older && to.exists() {
            return Ok(());
        }
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent).map_err(|e| file_error("err.create", parent, e))?;
        }
        std::fs::copy(from, &to).map(|_| ()).map_err(|e| file_error("err.keep.copy", Path::new(path), e))
    }
}

/// Removes empty folders from `file`'s folder upwards, but never `stop` or anything above it.
fn prune_to(stop: &Path, file: &Path) {
    let mut dir = file.parent();
    while let Some(d) = dir {
        if d == stop || !d.starts_with(stop) || std::fs::remove_dir(d).is_err() {
            break;
        }
        dir = d.parent();
    }
}

fn remove_file(file: &Path) -> Result<(), String> {
    std::fs::remove_file(file).map_err(|e| file_error("err.remove.game", file, e))
}

/// VISE is installed in the folder and new enough for the entry.
fn check_vise(ctx: &Ctx, entry: &Entry) -> Result<(), String> {
    let Some(vise) = crate::vise::installed(&ctx.target) else {
        return Err(tr("mod.err.need.vise"));
    };
    if let Some(want) = &entry.needs_vise
        && !vise.version.as_deref().is_some_and(|have| version_at_least(have, want))
    {
        let have = vise.version.clone().unwrap_or_else(|| tr("mod.vise.unknown"));
        return Err(trf("mod.err.vise.old", &[("want", want), ("have", &have)]));
    }
    Ok(())
}

fn check_allowed(ctx: &Ctx, entry: &Entry) -> Result<(), String> {
    if !entry.runtimes.contains(&ctx.runtime) {
        return Err(trf("mod.err.runtime", &[("name", &entry.name)]));
    }
    check_vise(ctx, entry)
}

/// One file of the release, found, plain and checked.
struct Staged {
    to: String,
    src: PathBuf,
    hash: String,
}

fn find_source(root: &Path, from: &str) -> Result<PathBuf, String> {
    if from != "*" {
        return Ok(root.join(from));
    }
    let files: Vec<PathBuf> = std::fs::read_dir(root).map_err(|e| file_error("err.read", root, e))?.flatten().map(|e| e.path()).collect();
    match files.as_slice() {
        [one] => Ok(one.clone()),
        _ => Err(tr("mod.err.one.file")),
    }
}

fn stage(root: &Path, entry: &Entry) -> Result<Vec<Staged>, String> {
    let mut out = Vec::new();
    for step in &entry.install {
        let src = find_source(root, &step.from)?;
        let plain = std::fs::symlink_metadata(&src).is_ok_and(|m| m.is_file());
        if !plain {
            return Err(trf("mod.err.no.file", &[("file", &step.from)]));
        }
        let lower = step.to.to_ascii_lowercase();
        if lower.ends_with(".asi") || lower.ends_with(".dll") {
            crate::runtimes::is_program(&src)?;
        }
        out.push(Staged { to: step.to.clone(), hash: hash(&src)?, src });
    }
    Ok(out)
}

/// An old file Kira wrote that the new release no longer has: removed when still unchanged.
/// `false` when the player changed it (it stays).
fn drop_owned(ctx: &Ctx, path: &str, want: &str, off: bool) -> Result<bool, String> {
    let file = ctx.at(path, off);
    if !file.is_file() {
        return Ok(true);
    }
    if hash(&file)? != want {
        return Ok(false);
    }
    remove_file(&file)?;
    prune_to(&ctx.top(path), &file);
    Ok(true)
}

/// Installs or updates `entry` from the unpacked release in `root`. The names of old files that stay
/// (the player changed them) come back with the new state.
pub fn install_files(ctx: &Ctx, root: &Path, entry: &Entry, tag: &str) -> Result<(State, Vec<String>), String> {
    check_allowed(ctx, entry)?;
    let staged = stage(root, entry)?;
    let mut journal = ctx.load()?;
    for (other, rec) in journal.mods.iter().filter(|(other, _)| **other != entry.id) {
        if let Some(s) = staged.iter().find(|s| rec.files.contains_key(&s.to)) {
            return Err(trf("mod.err.taken", &[("path", &s.to), ("other", other)]));
        }
    }
    let old = journal.mods.get(&entry.id).cloned();
    let off = old.as_ref().is_some_and(|r| r.disabled);
    let mut rec = old.clone().unwrap_or_default();
    rec.version = tag.to_owned();
    rec.repo = entry.repo.clone();
    rec.complete = false;
    let wanted: BTreeSet<&str> = staged.iter().map(|s| s.to.as_str()).collect();
    let mut kept = Vec::new();
    for (path, want) in old.map(|r| r.files).unwrap_or_default() {
        if !wanted.contains(path.as_str()) {
            if !drop_owned(ctx, &path, &want, off)? {
                kept.push(path.clone());
            }
            rec.files.remove(&path);
        }
    }
    for s in &staged {
        let dest = ctx.at(&s.to, off);
        match rec.files.get(&s.to) {
            Some(want) if dest.is_file() && hash(&dest)? != *want => {
                if entry.settings.contains(&s.to) {
                    continue; // the player's settings stay
                }
                ctx.stash(&entry.id, "changed", &s.to, &dest, false)?;
            }
            Some(_) => {}
            None if dest.exists() => {
                ctx.stash(&entry.id, "replaced", &s.to, &dest, true)?;
                if !rec.replaced.contains(&s.to) {
                    rec.replaced.push(s.to.clone());
                }
            }
            None => {}
        }
        rec.files.insert(s.to.clone(), s.hash.clone());
        journal.mods.insert(entry.id.clone(), rec.clone());
        ctx.save(&journal)?; // before the file: a failure below still leaves it recorded
        crate::vise::put(&s.src, &dest)?;
    }
    rec.complete = true;
    journal.mods.insert(entry.id.clone(), rec);
    ctx.save(&journal)?;
    Ok((state(ctx, &entry.id)?, kept))
}

/// What the page shows for mod `id`.
pub fn state(ctx: &Ctx, id: &str) -> Result<State, String> {
    let journal = ctx.load()?;
    let Some(rec) = journal.mods.get(id) else { return Ok(State::default()) };
    let missing = rec.files.keys().filter(|p| !ctx.at(p, rec.disabled).is_file()).cloned().collect();
    Ok(State { installed: true, version: Some(rec.version.clone()), enabled: !rec.disabled, complete: rec.complete, missing })
}

/// Switches mod `id` on or off: its files below `plugins/` and `scripts/` move to or from VISE's off folder.
pub fn set_enabled(ctx: &Ctx, id: &str, on: bool) -> Result<(), String> {
    let mut journal = ctx.load()?;
    let rec = journal.mods.get_mut(id).ok_or_else(|| tr("mod.err.not.installed"))?;
    let moving: Vec<String> = rec.files.keys().filter(|p| !p.starts_with("mods/")).cloned().collect();
    if moving.is_empty() {
        return Err(tr("mod.err.no.switch"));
    }
    let to_off = !on;
    if rec.disabled == to_off {
        return Ok(());
    }
    let plan: Vec<(PathBuf, PathBuf)> = moving.iter().map(|p| (ctx.at(p, !to_off), ctx.at(p, to_off))).collect();
    for (from, to) in &plan {
        if from.is_file() && to.exists() {
            return Err(trf("mod.err.there", &[("path", &to.display())]));
        }
    }
    for ((from, to), path) in plan.iter().zip(&moving) {
        if !from.is_file() {
            continue; // already moved, or deleted by the player
        }
        let fail = |e: std::io::Error| file_error("err.move.game", Path::new(path), e);
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent).map_err(fail)?;
        }
        std::fs::rename(from, to).map_err(fail)?;
        prune_to(&ctx.top(path), from);
    }
    rec.disabled = to_off;
    ctx.save(&journal)
}

/// Removes mod `id`: files still equal to what Kira wrote go, changed ones stay (their names come back),
/// and a file the install replaced is put back.
pub fn remove(ctx: &Ctx, id: &str) -> Result<Vec<String>, String> {
    let mut journal = ctx.load()?;
    let rec = journal.mods.get(id).cloned().ok_or_else(|| tr("mod.err.not.installed"))?;
    let mut kept = Vec::new();
    for (path, want) in &rec.files {
        for off in [false, true] {
            let file = ctx.at(path, off);
            if !file.is_file() {
                continue;
            }
            if hash(&file)? == *want {
                remove_file(&file)?;
                prune_to(&ctx.top(path), &file);
            } else if !kept.contains(path) {
                kept.push(path.clone());
            }
        }
    }
    let backup_top = ctx.home.join("mods").join("backup");
    for path in &rec.replaced {
        let saved = ctx.backup(id, "replaced", path);
        if !saved.is_file() {
            continue;
        }
        let dest = ctx.at(path, false);
        if dest.exists() {
            if !kept.contains(path) {
                kept.push(path.clone()); // a changed file of the mod sits there: the old one stays in the backup
            }
            continue;
        }
        crate::vise::put(&saved, &dest)?;
        remove_file(&saved)?;
        prune_to(&backup_top, &saved);
    }
    journal.mods.remove(id);
    ctx.save(&journal)?;
    Ok(kept)
}

/// Files in `plugins\` and `scripts\` (also in their off folders) that neither Kira nor VISE put there.
pub fn untracked(ctx: &Ctx) -> Result<Vec<String>, String> {
    let journal = ctx.load()?;
    let ours: BTreeSet<&str> = journal.mods.values().flat_map(|r| r.files.keys().map(String::as_str)).collect();
    let vise = crate::vise::own_files(&ctx.target);
    let mut out = Vec::new();
    for top in ["plugins", "scripts"] {
        for (dir, prefix) in [(ctx.target.join(top), top.to_owned()), (ctx.target.join(top).join(OFF), format!("{top}/{OFF}"))] {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for entry in entries.flatten().filter(|e| e.path().is_file()) {
                let name = entry.file_name().to_string_lossy().into_owned();
                let plain = format!("{top}/{name}");
                if name.ends_with(".kira-new") || ours.contains(plain.as_str()) || vise.contains(&plain) {
                    continue;
                }
                out.push(format!("{prefix}/{name}"));
            }
        }
    }
    out.sort();
    Ok(out)
}

/// The entry's release list.
fn api(entry: &Entry) -> String {
    format!("https://api.github.com/repos/{}/releases?per_page=10", entry.repo)
}

/// The newest release of the entry's repository with its file, and when GitHub's limit is used up until when.
pub fn newest(entry: &Entry, ask: bool) -> (Result<Release, String>, Option<u64>) {
    let page = format!("github.com/{}", entry.repo);
    let fetched = crate::github::releases(&api(entry), &page, ask);
    let release = fetched.json.and_then(|json| crate::runtimes::parse_newest(&json, &entry.asset, false));
    (release, fetched.limited_until)
}

/// The mod has a newer release than the one installed.
pub fn update_available(state: &State, release: &Release) -> bool {
    state.installed && state.version.as_deref() != Some(release.tag.as_str())
}

/// Mods come only from releases that carry a SHA-256 digest.
fn check_release(release: &Release) -> Result<(), String> {
    match release.digest.as_deref() {
        Some(d) if d.starts_with("sha256:") && d.len() > "sha256:".len() => Ok(()),
        _ => Err(tr("mod.err.no.checksum")),
    }
}

/// The folder a zip unpacked to, or its one folder when everything sits in it.
fn unpacked_root(dir: &Path) -> PathBuf {
    let entries: Vec<PathBuf> = std::fs::read_dir(dir).map(|r| r.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    match entries.as_slice() {
        [one] if one.is_dir() => one.clone(),
        _ => dir.to_path_buf(),
    }
}

/// Downloads `release`, checks it (size, digest, no links) and installs or updates `entry`.
pub fn install_release(ctx: &Ctx, entry: &Entry, release: &Release) -> Result<(State, Vec<String>), String> {
    check_allowed(ctx, entry)?;
    check_release(release)?;
    let work = ctx.home.join(".download-mod");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| file_error("err.create", &work, e))?;
    let result = install_from(ctx, entry, release, &work);
    let _ = std::fs::remove_dir_all(&work);
    result
}

fn install_from(ctx: &Ctx, entry: &Entry, release: &Release, work: &Path) -> Result<(State, Vec<String>), String> {
    let file = work.join("download");
    let out = crate::runtimes::curl().arg("--output").arg(&file).arg(&release.url).output().map_err(|e| trf("err.curl", &[("error", &e)]))?;
    if !out.status.success() {
        let said = String::from_utf8_lossy(&out.stderr);
        return Err(crate::runtimes::curl_failed(&said, |said| trf("dl.failed", &[("error", &said)])));
    }
    crate::runtimes::check_download(&file, release)?;
    let unpacked = work.join("unpacked");
    let root = if release.name.to_ascii_lowercase().ends_with(".zip") {
        crate::runtimes::untar(&file, &[], &unpacked)?;
        crate::vise::check_no_links(&unpacked)?;
        unpacked_root(&unpacked)
    } else {
        let name = Path::new(&release.name).file_name().ok_or_else(|| tr("mod.err.no.name"))?;
        std::fs::create_dir_all(&unpacked).map_err(|e| file_error("err.create", &unpacked, e))?;
        std::fs::rename(&file, unpacked.join(name)).map_err(|e| trf("dl.stage", &[("error", &e)]))?;
        unpacked
    };
    install_files(ctx, &root, entry, &release.tag)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A temporary folder that goes away with the test.
    struct Tmp(PathBuf);

    impl Tmp {
        fn new(name: &str) -> Tmp {
            let dir = std::env::temp_dir().join(format!("kira-launcher-mods-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Tmp(dir)
        }

        fn dir(&self, name: &str) -> PathBuf {
            let dir = self.0.join(name);
            std::fs::create_dir_all(&dir).unwrap();
            dir
        }
    }

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn write(root: &Path, path: &str, text: &str) {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    fn read(root: &Path, path: &str) -> String {
        std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    const ENTRY: &str = r#"{"mods":[{"id":"hello-mod","name":"Hello","author":"someone","summary":"s","repo":"someone/hello","asset":"hello-*.zip","kind":"plugin","runtimes":["cnf","cnf-amd"],"install":[{"from":"hello/hello.asi","to":"plugins/hello.asi"},{"from":"hello/hello.ini","to":"plugins/hello.ini"},{"from":"hello/hello.luau","to":"scripts/hello-mod.luau"},{"from":"hello/data.bin","to":"mods/hello/data.bin"}],"settings":["plugins/hello.ini"],"needs_vise":"0.3.0"}]}"#;

    fn entry() -> Entry {
        parse(ENTRY).unwrap().remove(0)
    }

    /// An unpacked release; `marker` tells two versions apart.
    fn release(root: &Path, marker: &str) {
        write(root, "hello/hello.asi", &format!("MZ-{marker}"));
        write(root, "hello/hello.ini", &format!("ini-{marker}"));
        write(root, "hello/hello.luau", &format!("lua-{marker}"));
        write(root, "hello/data.bin", &format!("data-{marker}"));
    }

    /// A program folder with VISE 0.3.2 in it, Kira's home and the context.
    fn setup(tmp: &Tmp) -> (Ctx, PathBuf) {
        let bin = tmp.dir("bin");
        write(&bin, "vise_core.dll", "core");
        write(&bin, "vise-bundle.json", r#"{"version":"0.3.2"}"#);
        (Ctx::new(&tmp.dir("home"), &bin, "cnf-amd").unwrap(), bin)
    }

    #[test]
    fn mod_errors_come_in_kiras_language() {
        let tmp = Tmp::new("german");
        let (ctx, _) = setup(&tmp);
        let de = |f: &dyn Fn() -> Result<(), String>| crate::lang::within("de", f).unwrap_err();
        assert_eq!(de(&|| set_enabled(&ctx, "nope", true)), "Diese Mod ist hier nicht installiert.");
        assert_eq!(de(&|| Ctx::new(&tmp.0, &tmp.0, "A B").map(drop)), "„A B“ ist keine Runtime-ID.");
        let mut entry = entry();
        entry.runtimes = vec!["darner".into()];
        assert_eq!(de(&|| check_allowed(&ctx, &entry)), format!("{} funktioniert nicht mit dieser Runtime.", entry.name));
        assert_eq!(crate::lang::english(|| remove(&ctx, "nope")).unwrap_err(), "This mod is not installed here.");
    }

    #[test]
    fn the_built_in_list_is_valid() {
        let list = list();
        assert!(list.iter().all(|e| e.check().is_ok()));
    }

    #[test]
    fn a_good_entry_is_read() {
        let e = entry();
        assert_eq!((e.id.as_str(), e.kind.as_str(), e.install.len()), ("hello-mod", "plugin", 4));
        assert_eq!(e.needs_vise.as_deref(), Some("0.3.0"));
        assert!(e.can_switch());
        let single = ENTRY.replace(r#""asset":"hello-*.zip""#, r#""asset":"hello.asi""#);
        assert!(parse(&single).is_err(), "a release file that is no zip needs one step with from *");
        let ok = r#"{"mods":[{"id":"a","name":"A","repo":"x/y","asset":"a.asi","kind":"plugin","runtimes":["cnf"],"install":[{"from":"*","to":"plugins/a.asi"}]}]}"#;
        let a = parse(ok).unwrap().remove(0);
        assert!(a.settings.is_empty() && a.needs_vise.is_none() && a.author.is_empty());
        assert_eq!(api(&a), "https://api.github.com/repos/x/y/releases?per_page=10");
    }

    #[test]
    fn bad_entries_are_refused() {
        let cases = [
            (r#""id":"hello-mod""#, r#""id":"Bad Id""#),
            (r#""from":"hello/hello.asi""#, r#""from":"../hello.asi""#),
            (r#""to":"plugins/hello.asi""#, r#""to":"plugins/../hello.asi""#),
            (r#""to":"plugins/hello.asi""#, r#""to":"other/hello.asi""#),
            (r#""to":"plugins/hello.asi""#, r#""to":"plugins/.disabled/hello.asi""#),
            (r#""to":"plugins/hello.asi""#, r#""to":"plugins""#),
            (r#""to":"plugins/hello.asi""#, r#""to":"C:/hello.asi""#),
            (r#""to":"scripts/hello-mod.luau""#, r#""to":"plugins/hello.asi""#),
            (r#""settings":["plugins/hello.ini"]"#, r#""settings":["plugins/other.ini"]"#),
            (r#""repo":"someone/hello""#, r#""repo":"someone/../hello""#),
            (r#""repo":"someone/hello""#, r#""repo":"nobody""#),
            (r#""kind":"plugin""#, r#""kind":"weird""#),
            (r#""runtimes":["cnf","cnf-amd"]"#, r#""runtimes":[]"#),
            (r#""needs_vise":"0.3.0""#, r#""needs_vise":"new""#),
        ];
        for (from, to) in cases {
            let text = ENTRY.replace(from, to);
            assert_ne!(text, ENTRY, "{from}");
            assert!(parse(&text).is_err(), "{to}");
        }
        let twice = ENTRY.replace(r#""0.3.0"}]}"#, r#""0.3.0"},{"id":"hello-mod","name":"B","repo":"a/b","asset":"b.zip","kind":"files","runtimes":["cnf"],"install":[{"from":"x","to":"mods/x"}]}]}"#);
        assert!(parse(&twice).unwrap_err().contains("used twice"));
        assert!(parse("{}").is_err() && parse("nonsense").is_err());
    }

    #[test]
    fn versions_compare_by_their_numbers() {
        assert!(version_at_least("0.3.2", "0.3.0") && version_at_least("v0.3.0", "0.3.0") && version_at_least("1.0", "0.9.9"));
        assert!(version_at_least("0.3.0-rc1", "0.3.0") && version_at_least("0.3", "0.3.0"));
        assert!(!version_at_least("0.2.9", "0.3") && !version_at_least("abc", "0.1") && !version_at_least("0.3.0", "x"));
    }

    #[test]
    fn a_fresh_install_writes_the_files_and_the_journal() {
        let tmp = Tmp::new("fresh");
        let (ctx, bin) = setup(&tmp);
        let root = tmp.dir("rel");
        release(&root, "a");
        let (state, kept) = install_files(&ctx, &root, &entry(), "v1.0").unwrap();
        assert_eq!(state, State { installed: true, version: Some("v1.0".into()), enabled: true, complete: true, missing: vec![] });
        assert!(kept.is_empty());
        assert_eq!(read(&bin, "plugins/hello.asi"), "MZ-a");
        assert_eq!(read(&bin, "scripts/hello-mod.luau"), "lua-a");
        assert_eq!(read(&bin, "mods/hello/data.bin"), "data-a");
        assert!(ctx.journal_file().is_file());
        assert_eq!(state_of(&ctx, "other"), State::default());
    }

    fn state_of(ctx: &Ctx, id: &str) -> State {
        state(ctx, id).unwrap()
    }

    #[test]
    fn an_update_keeps_changed_settings_and_replaces_the_rest() {
        let tmp = Tmp::new("update");
        let (ctx, bin) = setup(&tmp);
        let (one, two) = (tmp.dir("r1"), tmp.dir("r2"));
        release(&one, "a");
        release(&two, "b");
        install_files(&ctx, &one, &entry(), "v1").unwrap();
        write(&bin, "plugins/hello.ini", "the player's settings");
        write(&bin, "scripts/hello-mod.luau", "edited by the player");
        let (state, kept) = install_files(&ctx, &two, &entry(), "v2").unwrap();
        assert_eq!(state.version.as_deref(), Some("v2"));
        assert!(kept.is_empty());
        assert_eq!(read(&bin, "plugins/hello.asi"), "MZ-b");
        assert_eq!(read(&bin, "plugins/hello.ini"), "the player's settings", "changed settings stay");
        assert_eq!(read(&bin, "scripts/hello-mod.luau"), "lua-b", "a changed program file is replaced ...");
        assert_eq!(read(&ctx.home.join("mods"), "backup/cnf-amd/hello-mod/changed/scripts/hello-mod.luau"), "edited by the player", "... after a copy");
        // Unchanged settings take the new default.
        let three = tmp.dir("r3");
        release(&three, "c");
        std::fs::remove_file(bin.join("plugins/hello.ini")).unwrap();
        install_files(&ctx, &three, &entry(), "v3").unwrap();
        assert_eq!(read(&bin, "plugins/hello.ini"), "ini-c", "a missing settings file is written again");
        install_files(&ctx, &two, &entry(), "v4").unwrap();
        assert_eq!(read(&bin, "plugins/hello.ini"), "ini-b", "unchanged settings take the new default");
    }

    #[test]
    fn an_update_drops_files_the_new_release_no_longer_has() {
        let tmp = Tmp::new("obsolete");
        let (ctx, bin) = setup(&tmp);
        let root = tmp.dir("rel");
        release(&root, "a");
        install_files(&ctx, &root, &entry(), "v1").unwrap();
        write(&bin, "mods/hello/data.bin", "changed data");
        let mut smaller = entry();
        smaller.install.retain(|s| s.to == "plugins/hello.asi");
        smaller.settings.clear();
        let (state, kept) = install_files(&ctx, &root, &smaller, "v2").unwrap();
        assert!(!bin.join("scripts/hello-mod.luau").exists() && !bin.join("plugins/hello.ini").exists());
        assert_eq!(kept, vec!["mods/hello/data.bin".to_owned()], "the changed file stays and is named");
        assert!(bin.join("mods/hello/data.bin").is_file() && state.missing.is_empty());
    }

    #[test]
    fn remove_deletes_what_kira_wrote_and_keeps_what_the_player_changed() {
        let tmp = Tmp::new("remove");
        let (ctx, bin) = setup(&tmp);
        let root = tmp.dir("rel");
        release(&root, "a");
        install_files(&ctx, &root, &entry(), "v1").unwrap();
        write(&bin, "plugins/hello.ini", "the player's settings");
        write(&bin, "plugins/third-party.asi", "theirs");
        let kept = remove(&ctx, "hello-mod").unwrap();
        assert_eq!(kept, vec!["plugins/hello.ini".to_owned()]);
        for gone in ["plugins/hello.asi", "scripts/hello-mod.luau", "mods/hello/data.bin", "mods/hello"] {
            assert!(!bin.join(gone).exists(), "{gone}");
        }
        assert_eq!(read(&bin, "plugins/hello.ini"), "the player's settings");
        assert_eq!(read(&bin, "plugins/third-party.asi"), "theirs");
        assert!(bin.join("plugins").is_dir() && !state_of(&ctx, "hello-mod").installed);
        assert!(remove(&ctx, "hello-mod").is_err(), "nothing left to remove");
    }

    #[test]
    fn a_replaced_file_comes_back_on_remove() {
        let tmp = Tmp::new("replaced");
        let (ctx, bin) = setup(&tmp);
        let root = tmp.dir("rel");
        release(&root, "a");
        write(&bin, "plugins/hello.asi", "MZ-the original");
        install_files(&ctx, &root, &entry(), "v1").unwrap();
        assert_eq!(read(&bin, "plugins/hello.asi"), "MZ-a");
        // An update must not mistake the first file for the mod's own backup.
        install_files(&ctx, &root, &entry(), "v2").unwrap();
        assert!(remove(&ctx, "hello-mod").unwrap().is_empty());
        assert_eq!(read(&bin, "plugins/hello.asi"), "MZ-the original");
        assert!(!ctx.home.join("mods").join("backup").join("cnf-amd").exists(), "the empty backup folders are gone");
    }

    #[test]
    fn two_mods_never_write_the_same_file() {
        let tmp = Tmp::new("conflict");
        let (ctx, bin) = setup(&tmp);
        let root = tmp.dir("rel");
        release(&root, "a");
        install_files(&ctx, &root, &entry(), "v1").unwrap();
        let mut other = entry();
        other.id = "other-mod".into();
        let err = install_files(&ctx, &root, &other, "v1").unwrap_err();
        assert!(err.contains("already installed by the mod \"hello-mod\""), "{err}");
        assert_eq!(read(&bin, "plugins/hello.asi"), "MZ-a");
        assert!(!state_of(&ctx, "other-mod").installed);
    }

    #[test]
    fn off_and_on_move_the_files_vise_loads() {
        let tmp = Tmp::new("switch");
        let (ctx, bin) = setup(&tmp);
        let (one, two) = (tmp.dir("r1"), tmp.dir("r2"));
        release(&one, "a");
        release(&two, "b");
        install_files(&ctx, &one, &entry(), "v1").unwrap();
        set_enabled(&ctx, "hello-mod", false).unwrap();
        assert!(!bin.join("plugins/hello.asi").exists());
        assert_eq!(read(&bin, "plugins/.disabled/hello.asi"), "MZ-a");
        assert_eq!(read(&bin, "scripts/.disabled/hello-mod.luau"), "lua-a");
        assert_eq!(read(&bin, "mods/hello/data.bin"), "data-a", "loose mods files stay");
        assert!(!state_of(&ctx, "hello-mod").enabled);
        set_enabled(&ctx, "hello-mod", false).unwrap();
        // An update while off stays off.
        install_files(&ctx, &two, &entry(), "v2").unwrap();
        assert_eq!(read(&bin, "plugins/.disabled/hello.asi"), "MZ-b");
        assert!(!bin.join("plugins/hello.asi").exists() && state_of(&ctx, "hello-mod").missing.is_empty());
        set_enabled(&ctx, "hello-mod", true).unwrap();
        assert_eq!(read(&bin, "plugins/hello.asi"), "MZ-b");
        assert!(!bin.join("plugins/.disabled").exists(), "the empty off folder is gone");
        assert!(state_of(&ctx, "hello-mod").enabled);
    }

    #[test]
    fn switching_on_never_overwrites_a_file_that_appeared() {
        let tmp = Tmp::new("switch-clash");
        let (ctx, bin) = setup(&tmp);
        let root = tmp.dir("rel");
        release(&root, "a");
        install_files(&ctx, &root, &entry(), "v1").unwrap();
        set_enabled(&ctx, "hello-mod", false).unwrap();
        write(&bin, "plugins/hello.asi", "MZ-somebody else's");
        assert!(set_enabled(&ctx, "hello-mod", true).unwrap_err().contains("already there"));
        assert_eq!(read(&bin, "plugins/hello.asi"), "MZ-somebody else's");
        assert_eq!(read(&bin, "plugins/.disabled/hello.asi"), "MZ-a");
        assert!(!state_of(&ctx, "hello-mod").enabled);
    }

    #[test]
    fn remove_works_while_the_mod_is_off() {
        let tmp = Tmp::new("remove-off");
        let (ctx, bin) = setup(&tmp);
        let root = tmp.dir("rel");
        release(&root, "a");
        install_files(&ctx, &root, &entry(), "v1").unwrap();
        set_enabled(&ctx, "hello-mod", false).unwrap();
        assert!(remove(&ctx, "hello-mod").unwrap().is_empty());
        assert!(!bin.join("plugins/.disabled").exists() && !bin.join("scripts/.disabled").exists() && !bin.join("mods/hello").exists());
    }

    #[test]
    fn a_mod_with_only_loose_files_has_no_off_switch() {
        let tmp = Tmp::new("loose");
        let (ctx, _bin) = setup(&tmp);
        let root = tmp.dir("rel");
        release(&root, "a");
        let mut loose = entry();
        loose.install.retain(|s| s.to.starts_with("mods/"));
        loose.settings.clear();
        assert!(!loose.can_switch());
        install_files(&ctx, &root, &loose, "v1").unwrap();
        assert!(set_enabled(&ctx, "hello-mod", false).unwrap_err().contains("no off switch"));
        assert!(set_enabled(&ctx, "unknown", false).is_err());
    }

    #[test]
    fn a_mod_needs_vise_in_the_folder_and_a_fitting_runtime() {
        let tmp = Tmp::new("needs");
        let (ctx, bin) = setup(&tmp);
        let root = tmp.dir("rel");
        release(&root, "a");
        let mut newer = entry();
        newer.needs_vise = Some("0.4.0".into());
        assert!(install_files(&ctx, &root, &newer, "v1").unwrap_err().contains("needs VISE 0.4.0"));
        std::fs::remove_file(bin.join("vise_core.dll")).unwrap();
        assert!(install_files(&ctx, &root, &entry(), "v1").unwrap_err().contains("Install VISE first"));
        write(&bin, "vise_core.dll", "core");
        let darner = Ctx::new(&ctx.home, &bin, "darner").unwrap();
        assert!(install_files(&darner, &root, &entry(), "v1").unwrap_err().contains("does not work with this runtime"));
        assert!(!bin.join("plugins").exists() && !ctx.journal_file().exists(), "nothing was written");
    }

    #[test]
    fn a_release_that_is_wrong_writes_nothing() {
        let tmp = Tmp::new("wrong");
        let (ctx, bin) = setup(&tmp);
        let root = tmp.dir("rel");
        release(&root, "a");
        write(&root, "hello/hello.asi", "not a program");
        assert!(install_files(&ctx, &root, &entry(), "v1").unwrap_err().contains("Windows program"));
        release(&root, "a");
        std::fs::remove_file(root.join("hello/hello.ini")).unwrap();
        assert!(install_files(&ctx, &root, &entry(), "v1").unwrap_err().contains("hello/hello.ini"));
        assert!(!bin.join("plugins").exists() && !ctx.journal_file().exists());
    }

    #[test]
    fn a_failure_halfway_leaves_a_journal_that_remove_can_undo() {
        let tmp = Tmp::new("crash");
        let (ctx, bin) = setup(&tmp);
        let root = tmp.dir("rel");
        release(&root, "a");
        write(&bin, "plugins/hello.asi", "MZ-the original");
        write(&bin, "scripts", "a file where the folder should be"); // the third file cannot be written
        let err = install_files(&ctx, &root, &entry(), "v1").unwrap_err();
        assert!(err.contains("Could not write"), "{err}");
        let half = state_of(&ctx, "hello-mod");
        assert!(half.installed && !half.complete, "{half:?}");
        assert_eq!(read(&bin, "plugins/hello.asi"), "MZ-a");
        std::fs::remove_file(bin.join("scripts")).unwrap();
        assert!(remove(&ctx, "hello-mod").unwrap().is_empty());
        assert_eq!(read(&bin, "plugins/hello.asi"), "MZ-the original");
        assert!(!bin.join("plugins/hello.ini").exists() && !bin.join("mods/hello").exists());
        assert!(!state_of(&ctx, "hello-mod").installed);
    }

    #[test]
    fn a_journal_that_cannot_be_read_is_kept_not_replaced() {
        let tmp = Tmp::new("corrupt");
        let (ctx, bin) = setup(&tmp);
        let root = tmp.dir("rel");
        release(&root, "a");
        write(&ctx.home, "mods/cnf-amd.json", "{oops");
        let err = install_files(&ctx, &root, &entry(), "v1").unwrap_err();
        assert!(err.contains("could not be read"), "{err}");
        assert_eq!(read(&ctx.home, "mods/cnf-amd.json"), "{oops");
        assert!(!bin.join("plugins").exists());
    }

    #[test]
    fn files_nobody_journaled_are_listed_but_vises_own_are_not() {
        let tmp = Tmp::new("untracked");
        let (ctx, bin) = setup(&tmp);
        let root = tmp.dir("rel");
        release(&root, "a");
        install_files(&ctx, &root, &entry(), "v1").unwrap();
        write(&bin, "plugins/third.asi", "theirs");
        write(&bin, "plugins/.disabled/off.asi", "theirs");
        write(&bin, "scripts/own.luau", "mine");
        write(&bin, "plugins/vise-menu.asi", "vise");
        write(&bin, "plugins/half.asi.kira-new", "x");
        write(&bin, "vise-kira.txt", &format!("{}  plugins/vise-menu.asi\n", "a".repeat(64)));
        let got = untracked(&ctx).unwrap();
        assert_eq!(got, vec!["plugins/.disabled/off.asi".to_owned(), "plugins/third.asi".to_owned(), "scripts/own.luau".to_owned()]);
        set_enabled(&ctx, "hello-mod", false).unwrap();
        assert_eq!(untracked(&ctx).unwrap(), got, "a mod's own disabled files are not listed either");
    }

    #[test]
    fn only_releases_with_a_digest_are_installed() {
        let mut r = Release { tag: "v1".into(), published: String::new(), url: "https://x/y".into(), size: 1, digest: None, name: "y.zip".into(), sums: Vec::new() };
        assert!(check_release(&r).is_err());
        r.digest = Some("md5:abc".into());
        assert!(check_release(&r).is_err());
        r.digest = Some("sha256:".into());
        assert!(check_release(&r).is_err());
        r.digest = Some("sha256:0041".into());
        assert!(check_release(&r).is_ok());
        let state = State { installed: true, version: Some("v1".into()), ..State::default() };
        assert!(!update_available(&state, &r));
        r.tag = "v2".into();
        assert!(update_available(&state, &r) && !update_available(&State::default(), &r));
    }

    #[test]
    fn a_zip_with_one_folder_is_read_from_inside_it() {
        let tmp = Tmp::new("root");
        let (flat, nested) = (tmp.dir("flat"), tmp.dir("nested"));
        write(&flat, "a.asi", "x");
        write(&flat, "b.ini", "x");
        write(&nested, "pack/a.asi", "x");
        assert_eq!(unpacked_root(&flat), flat);
        assert_eq!(unpacked_root(&nested), nested.join("pack"));
    }

    #[test]
    fn a_single_release_file_is_the_one_a_star_step_names() {
        let tmp = Tmp::new("single");
        let (ctx, bin) = setup(&tmp);
        let root = tmp.dir("rel");
        write(&root, "hello-1.2.asi", "MZ-single");
        let ok = r#"{"mods":[{"id":"single","name":"S","repo":"x/y","asset":"hello-*.asi","kind":"plugin","runtimes":["cnf-amd"],"install":[{"from":"*","to":"plugins/single.asi"}]}]}"#;
        let single = parse(ok).unwrap().remove(0);
        install_files(&ctx, &root, &single, "v1.2").unwrap();
        assert_eq!(read(&bin, "plugins/single.asi"), "MZ-single");
        write(&root, "second.asi", "MZ-two");
        assert!(install_files(&ctx, &root, &single, "v1.3").unwrap_err().contains("one file"));
    }

    /// Our own test mod (realBritakee/kira-test-mod): one script that writes a line to VISE's log. It was the
    /// built-in list's first entry until 1.2.0 and is now kept for this test only.
    const TEST_MOD: &str = r#"{"mods":[{"id":"kira-test-mod","name":"Kira test mod","author":"Britakee Studios",
        "summary":"Test mod: one script that writes a line to VISE's log. It changes nothing in the game.",
        "repo":"realBritakee/kira-test-mod","asset":"kira-test-mod-*.zip","kind":"script","runtimes":["cnf","cnf-amd"],
        "install":[{"from":"kira_test_mod.luau","to":"scripts/kira_test_mod.luau"}],"needs_vise":"0.3.0"}]}"#;

    #[test]
    fn the_test_mod_entry_is_valid() {
        let entry = parse(TEST_MOD).unwrap().remove(0);
        assert!(entry.check().is_ok());
    }

    /// Downloads the real test mod (a few hundred bytes) from its public release into a test folder. Run by hand:
    /// `$env:LOCALAPPDATA='...\launcher\target\m2c'; cargo test --release -- --ignored --nocapture real_test_mod`
    #[test]
    #[ignore]
    fn real_test_mod_installs_updates_switches_and_goes() {
        let home = crate::config::kira_home().unwrap();
        let real = PathBuf::from(std::env::var("USERPROFILE").unwrap()).join(r"AppData\Local\kira");
        assert!(!home.to_string_lossy().eq_ignore_ascii_case(&real.to_string_lossy()), "LOCALAPPDATA must be a test folder");
        let entry = parse(TEST_MOD).unwrap().remove(0);
        let (release, limited) = newest(&entry, true);
        let release = release.unwrap_or_else(|e| panic!("{e} (limited until {limited:?})"));
        println!("release {} {} bytes {}", release.tag, release.size, release.name);
        let tmp = Tmp::new("real");
        let bin = tmp.dir("bin");
        write(&bin, "vise_core.dll", "core");
        write(&bin, "vise-bundle.json", r#"{"version":"0.3.2"}"#);
        let ctx = Ctx::new(&home, &bin, "cnf-amd").unwrap();
        let (got, notes) = install_release(&ctx, &entry, &release).unwrap();
        println!("installed {got:?} {notes:?}");
        assert_eq!((got.version.as_deref(), got.enabled, got.complete), (Some(release.tag.as_str()), true, true));
        let script = read(&bin, "scripts/kira_test_mod.luau");
        assert!(script.contains("is running"), "{script}");
        set_enabled(&ctx, &entry.id, false).unwrap();
        assert!(!bin.join("scripts/kira_test_mod.luau").exists() && bin.join("scripts/.disabled/kira_test_mod.luau").is_file());
        set_enabled(&ctx, &entry.id, true).unwrap();
        assert!(bin.join("scripts/kira_test_mod.luau").is_file());
        let kept = remove(&ctx, &entry.id).unwrap();
        println!("kept after remove: {kept:?}");
        assert!(!state(&ctx, &entry.id).unwrap().installed && !bin.join("scripts/kira_test_mod.luau").exists());
        assert!(!home.join(".download-mod").exists(), "the work folder is gone");
    }
}
