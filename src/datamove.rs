//! Kira's data folder (FD1b): moves everything Kira keeps in `%LOCALAPPDATA%\kira` to another folder, or
//! back. The fixed entries (`launcher.json` with the pointer, `app\` and `update\`) stay where they are.
//!
//! The move is a check (`check`), then a job on its own thread (`start`): rename each entry when both
//! folders are on one drive, else copy it, compare every file, switch the pointer, and only then delete
//! the old entries, by name. A failure before the switch puts everything back and keeps the old folder in
//! use. Links inside the data (a save profile's folder link) are neither followed nor copied: Kira makes
//! them again when the game starts.

use std::fs::File;
use std::io::{Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use serde::Serialize;

use crate::config::{self, Choices};
use crate::lang::{file_error, tr, trf};

/// What stays in Kira's own folder: the pointer file, the installed copy and its updater.
pub const FIXED: [&str; 3] = ["launcher.json", "app", "update"];

/// Free space that stays free on the new drive after a copy.
const SPARE: u64 = 1 << 30;

const CHUNK: usize = 4 << 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    #[default]
    Idle,
    Copying,
    Verifying,
    Removing,
    Done,
    Failed,
}

/// What the page shows while the data moves.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Status {
    pub phase: Phase,
    /// Bytes copied (or renamed) so far, of `total`.
    pub done: u64,
    pub total: u64,
    /// Why the move stopped, in plain words. Nothing was changed then.
    pub error: Option<String>,
    /// Old entries that could not be deleted after the switch; they are left where they are.
    pub left: Vec<String>,
}

pub type Shared = Arc<Mutex<Status>>;

/// The move's status and where the data lives now, for the page.
#[derive(Clone, Debug, Serialize)]
pub struct View {
    #[serde(flatten)]
    pub status: Status,
    /// The folder Kira keeps its data in now.
    pub folder: Option<String>,
    /// Kira's own folder, where the data lives when no other folder is chosen.
    pub default_folder: Option<String>,
}

/// What a move would do, found out before anything changes.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Plan {
    pub from: String,
    pub to: String,
    pub entries: Vec<String>,
    pub files: u64,
    pub bytes: u64,
    /// Both folders are on one drive: the entries are renamed, not copied.
    pub same_drive: bool,
    /// The target is Kira's own folder: the pointer is removed.
    pub back: bool,
    /// Free bytes on the target's drive, when Windows says.
    pub free: Option<u64>,
    #[serde(skip)]
    sizes: Vec<u64>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn set(shared: &Shared, change: impl FnOnce(&mut Status)) {
    change(&mut lock(shared));
}

/// A check, copy, verify or removal is going on.
pub fn working(shared: &Shared) -> bool {
    matches!(lock(shared).phase, Phase::Copying | Phase::Verifying | Phase::Removing)
}

pub fn view(shared: &Shared) -> View {
    let default_folder = config::kira_home();
    let folder = config::data_home();
    let shown = |p: Option<PathBuf>| p.map(|p| p.display().to_string());
    View { status: lock(shared).clone(), folder: shown(folder), default_folder: shown(default_folder) }
}

/// What moving the data to `target` would do, or why it cannot be done.
pub fn check(target: &str) -> Result<Plan, String> {
    let kira = config::kira_home().ok_or_else(|| tr("err.localappdata"))?;
    let old = config::data_home().unwrap_or_else(|| kira.clone());
    plan(&kira, &old, target, &free_space)
}

fn plan(kira: &Path, old: &Path, target: &str, free_of: &dyn Fn(&Path) -> Option<u64>) -> Result<Plan, String> {
    let target = clean(target)?;
    if same_path(&target, old) {
        return Err(trf("data.err.same", &[("path", &old.display())]));
    }
    if inside(&target, old) || inside(old, &target) {
        return Err(tr("data.err.inside"));
    }
    let back = same_path(&target, kira);
    let entries = entries_of(old);
    let mut sizes = Vec::new();
    let (mut files, mut bytes) = (0, 0);
    for name in &entries {
        let path = old.join(name);
        if std::fs::symlink_metadata(&path).is_ok_and(|m| crate::vise::is_link(&m)) {
            return Err(trf("data.err.link", &[("path", &path.display())]));
        }
        let (f, b) = tally(&path);
        sizes.push(b);
        (files, bytes) = (files + f, bytes + b);
    }
    check_target(&target, &entries, back)?;
    let same_drive = same_drive(old, &target);
    let free = free_of(&target);
    if let Some(error) = free.filter(|_| !same_drive).and_then(|free| space_error(&target, bytes, free)) {
        return Err(error);
    }
    probe_writable(&target)?;
    let (from, to) = (old.display().to_string(), target.display().to_string());
    Ok(Plan { from, to, entries, files, bytes, same_drive, back, free, sizes })
}

/// The drive of `target` has less room than a copy of `bytes` needs, with `SPARE` left over.
fn space_error(target: &Path, bytes: u64, free: u64) -> Option<String> {
    let need = bytes + SPARE;
    let (have, need_text) = (gigabytes(free), gigabytes(need));
    (free < need).then(|| trf("data.err.space", &[("path", &target.display()), ("free", &have), ("need", &need_text)]))
}

/// The target as a clean absolute folder path that is not a whole drive.
fn clean(text: &str) -> Result<PathBuf, String> {
    let path = Path::new(text.trim());
    if !path.is_absolute() || path.components().any(|c| c == Component::ParentDir) {
        return Err(tr("data.err.relative"));
    }
    let path: PathBuf = path.components().filter(|c| *c != Component::CurDir).collect();
    if !path.components().any(|c| matches!(c, Component::Normal(_))) {
        return Err(tr("data.err.root"));
    }
    Ok(path)
}

/// Every entry of the data folder that moves, by name.
fn entries_of(old: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(old)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !FIXED.iter().any(|f| f.eq_ignore_ascii_case(n)))
        .collect();
    names.sort_unstable();
    names
}

/// A new folder, an empty one, or (moving back) Kira's own folder without an entry of the same name.
fn check_target(target: &Path, entries: &[String], back: bool) -> Result<(), String> {
    if !target.exists() {
        return Ok(());
    }
    if !target.is_dir() {
        return Err(trf("err.file.not.folder", &[("path", &target.display())]));
    }
    if !back {
        let empty = std::fs::read_dir(target).map_err(|e| file_error("err.read", target, e))?.next().is_none();
        return if empty { Ok(()) } else { Err(trf("data.err.not.empty", &[("path", &target.display())])) };
    }
    match entries.iter().find(|n| target.join(n).exists()) {
        Some(name) => Err(trf("data.err.collide", &[("path", &target.join(name).display())])),
        None => Ok(()),
    }
}

/// The folder can be made and written to. Folders made for the test are removed again.
fn probe_writable(target: &Path) -> Result<(), String> {
    let mut missing = Vec::new();
    let mut dir = target;
    while !dir.exists() {
        missing.push(dir.to_path_buf());
        match dir.parent() {
            Some(parent) => dir = parent,
            None => break,
        }
    }
    let result = std::fs::create_dir_all(target).map_err(|e| file_error("err.create", target, e)).and_then(|()| {
        let probe = target.join(".kira-write-test");
        std::fs::write(&probe, b"x").map_err(|e| file_error("err.write", &probe, e))?;
        let _ = std::fs::remove_file(&probe);
        Ok(())
    });
    for dir in &missing {
        let _ = std::fs::remove_dir(dir); // deepest first; only an empty one goes
    }
    result
}

fn key(path: &Path) -> Vec<String> {
    path.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect()
}

fn same_path(a: &Path, b: &Path) -> bool {
    key(a) == key(b)
}

/// `inner` is below `outer`.
fn inside(inner: &Path, outer: &Path) -> bool {
    let (inner, outer) = (key(inner), key(outer));
    inner.len() > outer.len() && inner.starts_with(&outer)
}

fn same_drive(a: &Path, b: &Path) -> bool {
    key(a).first() == key(b).first()
}

fn gigabytes(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / (1u64 << 30) as f64)
}

/// Free bytes on the drive that holds `path` (or its nearest existing folder).
pub(crate) fn free_space(path: &Path) -> Option<u64> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let mut dir = path;
    while !dir.exists() {
        dir = dir.parent()?;
    }
    let wide: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let (mut free, mut total, mut all_free) = (0u64, 0u64, 0u64);
    // SAFETY: a NUL-terminated path and three numbers the call fills in.
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, &mut total, &mut all_free) };
    (ok != 0).then_some(free)
}

/// `(files, bytes)` under `path`; a link counts for nothing and is not followed.
fn tally(path: &Path) -> (u64, u64) {
    let Ok(meta) = std::fs::symlink_metadata(path) else { return (0, 0) };
    if crate::vise::is_link(&meta) {
        return (0, 0);
    }
    if !meta.is_dir() {
        return (1, meta.len());
    }
    let children = std::fs::read_dir(path).into_iter().flatten().flatten();
    children.map(|e| tally(&e.path())).fold((0, 0), |(f, b), (cf, cb)| (f + cf, b + cb))
}

#[derive(Clone, Copy, PartialEq)]
enum How {
    Renamed,
    Copied,
}

/// Starts the move on its own thread. `plan` comes from `check`.
pub fn start(shared: &Shared, choices: &Arc<Mutex<Choices>>, plan: Plan) -> Result<(), String> {
    {
        let mut status = lock(shared);
        if matches!(status.phase, Phase::Copying | Phase::Verifying | Phase::Removing) {
            return Err(tr("data.err.moving"));
        }
        *status = Status { phase: Phase::Copying, total: plan.bytes, ..Status::default() };
    }
    let (shared, choices) = (shared.clone(), choices.clone());
    std::thread::spawn(move || {
        let switch = |back: bool, target: &Path| switch_pointer(&choices, back, target);
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&shared, &plan, &switch)));
        let result = ran.unwrap_or_else(|_| Err(tr("data.err.stopped")));
        set(&shared, |s| match result {
            Ok(left) => {
                s.phase = Phase::Done;
                s.done = s.total;
                s.left = left;
            }
            Err(error) => {
                s.phase = Phase::Failed;
                s.error = Some(error);
            }
        });
    });
    Ok(())
}

/// The pointer in `launcher.json`, saved and kept in memory: the target, or none when moving back.
fn switch_pointer(choices: &Arc<Mutex<Choices>>, back: bool, target: &Path) -> Result<(), String> {
    let mut choices = lock(choices);
    let before = choices.data_folder.take();
    choices.data_folder = (!back).then(|| target.display().to_string());
    config::save_choices(&choices).inspect_err(|_| choices.data_folder = before)
}

/// Moves the entries, checks them, switches and removes the old ones. The old entries that stayed.
fn run(
    shared: &Shared,
    plan: &Plan,
    switch: &dyn Fn(bool, &Path) -> Result<(), String>,
) -> Result<Vec<String>, String> {
    let (old, target) = (PathBuf::from(&plan.from), PathBuf::from(&plan.to));
    let started = SystemTime::now();
    let made = !target.exists();
    std::fs::create_dir_all(&target).map_err(|e| file_error("err.create", &target, e))?;
    let mut done: Vec<(String, How)> = Vec::new();
    let moved = transfer(shared, plan, started, &mut done).and_then(|()| switch(plan.back, &target));
    if let Err(error) = moved {
        return Err(undo(&old, &target, &done, made, error));
    }
    set(shared, |s| s.phase = Phase::Removing);
    let mut left = Vec::new();
    for (name, _) in done.iter().filter(|(_, how)| *how == How::Copied) {
        let path = old.join(name);
        if let Err(error) = remove_entry(&path) {
            crate::log_line(&format!("Data move: could not remove {}: {error}", path.display()));
            left.push(path.display().to_string());
        }
    }
    let _ = std::fs::remove_dir(&old); // the old folder of a move back, when nothing is left in it
    Ok(left)
}

fn transfer(shared: &Shared, plan: &Plan, started: SystemTime, done: &mut Vec<(String, How)>) -> Result<(), String> {
    let (old, target) = (Path::new(&plan.from), Path::new(&plan.to));
    for (name, size) in plan.entries.iter().zip(&plan.sizes) {
        let (from, to) = (old.join(name), target.join(name));
        if plan.same_drive && config::rename_soon(&from, &to).is_ok() {
            done.push((name.clone(), How::Renamed));
            set(shared, |s| s.done += size);
            continue;
        }
        done.push((name.clone(), How::Copied)); // before the copy: a partial copy is removed too
        copy_tree(shared, &from, &to)?;
    }
    set(shared, |s| s.phase = Phase::Verifying);
    for (name, _) in done.iter().filter(|(_, how)| *how == How::Copied) {
        verify(shared, &old.join(name), &target.join(name), started)?;
    }
    Ok(())
}

/// Puts everything back after a failure before the switch. The error to show: `error`, and the entries
/// that could not be put back.
fn undo(old: &Path, target: &Path, done: &[(String, How)], made: bool, error: String) -> String {
    let mut text = error;
    for (name, how) in done.iter().rev() {
        let (from, to) = (target.join(name), old.join(name));
        match how {
            How::Renamed => {
                if config::rename_soon(&from, &to).is_err() {
                    text = format!("{text} {}", trf("data.err.undo", &[("path", &from.display())]));
                }
            }
            How::Copied => {
                if let Err(e) = remove_entry(&from) {
                    crate::log_line(&format!("Data move: could not remove the copy {}: {e}", from.display()));
                }
            }
        }
    }
    if made {
        let _ = std::fs::remove_dir(target);
    }
    text
}

fn add_done(shared: &Shared, bytes: u64) {
    set(shared, |s| s.done += bytes);
}

/// `from` copied to `to`, folder by folder. A link inside is left out.
fn copy_tree(shared: &Shared, from: &Path, to: &Path) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(from).map_err(|e| file_error("err.read", from, e))?;
    if crate::vise::is_link(&meta) {
        return Ok(());
    }
    if !meta.is_dir() {
        return copy_file(shared, from, to);
    }
    std::fs::create_dir_all(to).map_err(|e| file_error("err.create", to, e))?;
    for entry in std::fs::read_dir(from).map_err(|e| file_error("err.read", from, e))?.flatten() {
        copy_tree(shared, &entry.path(), &to.join(entry.file_name()))?;
    }
    Ok(())
}

fn copy_file(shared: &Shared, from: &Path, to: &Path) -> Result<(), String> {
    let mut src = File::open(from).map_err(|e| file_error("err.copy", from, e))?;
    let mut dst = File::create(to).map_err(|e| file_error("err.copy", to, e))?;
    let mut buffer = vec![0u8; CHUNK];
    loop {
        let n = src.read(&mut buffer).map_err(|e| file_error("err.copy", from, e))?;
        if n == 0 {
            break;
        }
        dst.write_all(&buffer[..n]).map_err(|e| file_error("err.copy", to, e))?;
        add_done(shared, n as u64);
    }
    if let Ok(time) = src.metadata().and_then(|m| m.modified()) {
        let _ = dst.set_modified(time);
    }
    Ok(())
}

/// Every file under `from` is under `to` with the same size. Kira writes small files (a log, a list of
/// releases) while it copies: a file changed since `started` is copied again; any other difference stops
/// the move.
fn verify(shared: &Shared, from: &Path, to: &Path, started: SystemTime) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(from).map_err(|e| file_error("err.read", from, e))?;
    if crate::vise::is_link(&meta) {
        return Ok(());
    }
    let changed = meta.modified().is_ok_and(|t| t >= started);
    if !meta.is_dir() {
        let same = std::fs::metadata(to).is_ok_and(|m| m.len() == meta.len());
        return match (same, changed) {
            (true, _) => Ok(()),
            (false, true) => copy_file(shared, from, to),
            (false, false) => Err(trf("data.err.mismatch", &[("path", &from.display())])),
        };
    }
    if !to.is_dir() {
        return if changed { copy_tree(shared, from, to) } else { Err(trf("data.err.mismatch", &[("path", &from.display())])) };
    }
    for entry in std::fs::read_dir(from).map_err(|e| file_error("err.read", from, e))?.flatten() {
        verify(shared, &entry.path(), &to.join(entry.file_name()), started)?;
    }
    Ok(())
}

/// A file, or a folder with everything in it. A link inside goes, and what it points to stays.
fn remove_entry(path: &Path) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(path).map_err(|e| file_error("err.remove", path, e))?;
    if crate::vise::is_link(&meta) {
        let gone = std::fs::remove_dir(path).or_else(|_| std::fs::remove_file(path));
        return gone.map_err(|e| file_error("err.remove", path, e));
    }
    if !meta.is_dir() {
        return std::fs::remove_file(path).map_err(|e| file_error("err.remove", path, e));
    }
    // rmdir does not follow a junction; remove_dir_all of older Rust versions did.
    let status = Command::new("cmd")
        .args(["/c", "rmdir", "/s", "/q"])
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(crate::launch::CREATE_NO_WINDOW)
        .status()
        .map_err(|e| file_error("err.remove", path, e))?;
    if status.success() && !path.exists() {
        return Ok(());
    }
    Err(file_error("err.remove", path, status))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kira-datamove-{name}-{}", std::process::id()));
        let _ = remove_entry(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// A fake Kira folder with data and the three fixed entries.
    fn fake_kira(root: &Path) -> PathBuf {
        let kira = root.join("kira");
        write(&kira.join("launcher.json"), "{}");
        write(&kira.join(r"app\kira.exe"), "program");
        write(&kira.join(r"update\new.zip"), "zip");
        write(&kira.join(r"runtimes\cnf\game.exe"), "exe exe exe");
        write(&kira.join(r"runtimes\cnf\data\a.bin"), "0123456789");
        write(&kira.join(r"profiles\Default\saves\slot1.sav"), "save");
        write(&kira.join("playtime.json"), "{\"total\":5}");
        std::fs::create_dir_all(kira.join("cache")).unwrap();
        kira
    }

    fn plenty(_: &Path) -> Option<u64> {
        Some(u64::MAX)
    }

    fn files_below(dir: &Path) -> Vec<String> {
        fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, base, out);
                } else {
                    out.push(p.strip_prefix(base).unwrap().display().to_string());
                }
            }
        }
        let mut out = Vec::new();
        walk(dir, dir, &mut out);
        out.sort();
        out
    }

    fn run_plan(plan: &Plan, switch: &dyn Fn(bool, &Path) -> Result<(), String>) -> Result<Vec<String>, String> {
        let shared = Shared::default();
        set(&shared, |s| s.total = plan.bytes);
        run(&shared, plan, switch)
    }

    #[test]
    fn a_move_to_another_drive_copies_verifies_switches_and_removes() {
        let root = temp("copy");
        let kira = fake_kira(&root);
        let target = root.join("on D");
        let mut plan = plan(&kira, &kira, target.to_str().unwrap(), &plenty).unwrap();
        assert_eq!(plan.entries, ["cache", "playtime.json", "profiles", "runtimes"], "the fixed entries stay");
        assert_eq!((plan.files, plan.bytes), (4, 11 + 10 + 4 + 11), "files and bytes of the data");
        plan.same_drive = false; // both fake folders are on one drive: take the copy way
        let calls = RefCell::new(Vec::new());
        let left = run_plan(&plan, &|back, to| {
            assert!(files_below(&target).contains(&r"runtimes\cnf\game.exe".to_owned()), "copied before the switch");
            assert!(kira.join("runtimes").is_dir(), "the old copy is still there at the switch");
            calls.borrow_mut().push((back, to.to_path_buf()));
            Ok(())
        })
        .unwrap();
        assert!(left.is_empty());
        assert_eq!(*calls.borrow(), [(false, target.clone())], "switched once, to the target");
        assert_eq!(std::fs::read_to_string(target.join("playtime.json")).unwrap(), "{\"total\":5}");
        assert!(target.join("cache").is_dir(), "an empty folder moves too");
        for gone in ["cache", "playtime.json", "profiles", "runtimes"] {
            assert!(!kira.join(gone).exists(), "{gone} was removed from the old folder");
        }
        for stays in ["launcher.json", r"app\kira.exe", r"update\new.zip"] {
            assert!(kira.join(stays).is_file(), "{stays} stays");
        }
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn on_one_drive_the_entries_are_renamed() {
        let root = temp("rename");
        let kira = fake_kira(&root);
        let target = root.join("elsewhere").join("kira data");
        let plan = plan(&kira, &kira, target.to_str().unwrap(), &plenty).unwrap();
        assert!(plan.same_drive);
        assert!(!target.exists(), "the check leaves nothing behind");
        assert!(!root.join("elsewhere").exists(), "not even the folder it made to test writing");
        run_plan(&plan, &|_, _| Ok(())).unwrap();
        assert!(target.join(r"runtimes\cnf\game.exe").is_file() && !kira.join("runtimes").exists());
        assert!(kira.join("launcher.json").is_file());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_failure_before_the_switch_puts_everything_back() {
        for same_drive in [true, false] {
            let root = temp(if same_drive { "undo-rename" } else { "undo-copy" });
            let kira = fake_kira(&root);
            let before = files_below(&kira);
            let target = root.join("new place");
            let mut plan = plan(&kira, &kira, target.to_str().unwrap(), &plenty).unwrap();
            plan.same_drive = same_drive;
            let error = run_plan(&plan, &|_, _| Err("the pointer could not be saved".to_owned())).unwrap_err();
            assert_eq!(error, "the pointer could not be saved");
            assert_eq!(files_below(&kira), before, "the old folder is as it was (same_drive: {same_drive})");
            assert!(!target.exists(), "the folder the move made is gone again");
            std::fs::remove_dir_all(&root).unwrap();
        }
    }

    #[test]
    fn moving_back_clears_the_pointer_and_leaves_the_fixed_entries() {
        let root = temp("back");
        let kira = fake_kira(&root);
        let away = root.join("far away");
        let mut plan1 = plan(&kira, &kira, away.to_str().unwrap(), &plenty).unwrap();
        plan1.same_drive = false;
        run_plan(&plan1, &|_, _| Ok(())).unwrap();
        let back = plan(&kira, &away, kira.to_str().unwrap(), &plenty).unwrap();
        assert!(back.back && back.same_drive);
        let calls = RefCell::new(Vec::new());
        run_plan(&back, &|b, _| {
            calls.borrow_mut().push(b);
            Ok(())
        })
        .unwrap();
        assert_eq!(*calls.borrow(), [true], "moving back says so, so the pointer is removed");
        assert!(kira.join(r"runtimes\cnf\game.exe").is_file() && kira.join("launcher.json").is_file());
        assert!(!away.exists(), "the empty old folder is removed");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_check_refuses_what_cannot_work() {
        let root = temp("refuse");
        let kira = fake_kira(&root);
        let go = |target: &str| plan(&kira, &kira, target, &plenty).unwrap_err();
        assert_eq!(go(r"data"), tr("data.err.relative"));
        assert_eq!(go(r"D:data"), tr("data.err.relative"), "a drive and a relative path");
        assert_eq!(go(&format!(r"{}\..\x", root.display())), tr("data.err.relative"));
        assert_eq!(go(r"D:\"), tr("data.err.root"), "a whole drive");
        assert!(go(&kira.display().to_string().to_uppercase()).contains("kira"), "the folder it is in");
        assert_eq!(go(&kira.join("inner").display().to_string()), tr("data.err.inside"));
        assert_eq!(go(&root.display().to_string()), tr("data.err.inside"), "a folder that holds the old one");
        let full = root.join("full");
        write(&full.join("x.txt"), "x");
        assert!(go(&full.display().to_string()).contains("full"), "a folder with files in it");
        let file = root.join("file.txt");
        write(&file, "x");
        assert!(go(&file.display().to_string()).contains("file.txt"), "a file");
        let target = root.join("small");
        let error = space_error(&target, 5 << 30, 5 << 30).unwrap();
        assert!(error.contains("small") && error.contains("5.0 GB") && error.contains("6.0 GB"), "{error}");
        assert!(space_error(&target, 5 << 30, 7 << 30).is_none(), "room for the data and 1 GB more");
        let small = |_: &Path| Some(100u64);
        let one_drive = plan(&kira, &kira, target.to_str().unwrap(), &small);
        assert!(one_drive.is_ok(), "a rename needs no space");
        // moving back into a folder that has an entry of the same name
        let away = root.join("away");
        write(&away.join(r"runtimes\a.txt"), "a");
        let error = plan(&kira, &away, kira.to_str().unwrap(), &plenty).unwrap_err();
        assert!(error.contains("runtimes"), "a name that is already in Kira's folder: {error}");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_link_inside_is_neither_followed_nor_copied_and_what_it_points_to_stays() {
        let root = temp("junction");
        let kira = fake_kira(&root);
        let outside = root.join("outside");
        write(&outside.join("precious.txt"), "do not delete");
        let link = kira.join(r"runtimes\cnf\saves");
        let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&link).arg(&outside).output().unwrap();
        assert!(made.status.success(), "a junction can be made: {made:?}");
        let target = root.join("target");
        let mut plan = plan(&kira, &kira, target.to_str().unwrap(), &plenty).unwrap();
        assert_eq!(plan.files, 4, "the files behind the link are not counted");
        plan.same_drive = false;
        let left = run_plan(&plan, &|_, _| Ok(())).unwrap();
        assert!(left.is_empty(), "{left:?}");
        assert!(!target.join(r"runtimes\cnf\saves").exists(), "the link is not copied");
        assert!(target.join(r"runtimes\cnf\game.exe").is_file());
        assert!(!kira.join("runtimes").exists(), "the old folder is gone");
        assert_eq!(std::fs::read_to_string(outside.join("precious.txt")).unwrap(), "do not delete");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_link_at_the_top_of_the_data_is_refused() {
        let root = temp("toplink");
        let kira = fake_kira(&root);
        let elsewhere = root.join("elsewhere");
        write(&elsewhere.join("x.txt"), "x");
        let link = kira.join("sound");
        let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&link).arg(&elsewhere).output().unwrap();
        assert!(made.status.success());
        let error = plan(&kira, &kira, root.join("t").to_str().unwrap(), &plenty).unwrap_err();
        assert!(error.contains("sound"), "{error}");
        remove_entry(&link).unwrap();
        assert!(elsewhere.join("x.txt").is_file(), "removing the link leaves its folder");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_file_that_changed_during_the_copy_is_copied_again_but_a_wrong_copy_stops_the_move() {
        let root = temp("verify");
        let shared = Shared::default();
        let (from, to) = (root.join("from"), root.join("to"));
        write(&from.join("log.txt"), "one line\n");
        write(&to.join("log.txt"), "one line\n");
        write(&from.join("keep.bin"), "123456");
        write(&to.join("keep.bin"), "123456");
        let started = SystemTime::now() - std::time::Duration::from_secs(60);
        write(&from.join("log.txt"), "one line\nand a second\n"); // written after the start
        verify(&shared, &from, &to, started).unwrap();
        assert_eq!(std::fs::read_to_string(to.join("log.txt")).unwrap(), "one line\nand a second\n");
        write(&from.join(r"new\later.txt"), "a file made after the start");
        verify(&shared, &from, &to, started).unwrap();
        assert!(to.join(r"new\later.txt").is_file());
        // a wrong file that was not written during the move
        write(&to.join("keep.bin"), "12");
        let old = std::fs::File::options().write(true).open(from.join("keep.bin")).unwrap();
        old.set_modified(SystemTime::now() - std::time::Duration::from_secs(3600)).unwrap();
        let error = verify(&shared, &from, &to, SystemTime::now() - std::time::Duration::from_secs(60)).unwrap_err();
        assert!(error.contains("keep.bin"), "{error}");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_second_move_does_not_start_while_one_runs() {
        let shared = Shared::default();
        set(&shared, |s| s.phase = Phase::Copying);
        assert!(working(&shared));
        let plan = Plan {
            from: "x".into(),
            to: "y".into(),
            entries: Vec::new(),
            files: 0,
            bytes: 0,
            same_drive: true,
            back: false,
            free: None,
            sizes: Vec::new(),
        };
        let choices = Arc::new(Mutex::new(Choices::default()));
        assert_eq!(start(&shared, &choices, plan).unwrap_err(), tr("data.err.moving"));
    }

    #[test]
    fn the_free_space_of_this_drive_is_known() {
        let free = free_space(&std::env::temp_dir().join("a folder that is not there yet"));
        assert!(free.is_some_and(|f| f > 0));
        assert!(gigabytes(3 << 29) == "1.5 GB");
    }
}
