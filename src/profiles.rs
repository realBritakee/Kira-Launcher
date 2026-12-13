//! Save profiles for both CNF builds. A profile is the folder
//! `%LOCALAPPDATA%\kira\profiles\cnf\<name>\saves`, laid out like the game's own save folder and
//! like the save library's zips (`saves/0009000000000001/...`). At each start the chosen profile is
//! linked in as the build's `data\7952987A\saves` (a folder junction, which needs no admin rights),
//! so the game writes straight into the profile and nothing is copied back. Since L1c-2b a profile
//! also keeps each build's settings files, copied in at a start and back when the game ends.

use std::fs::Metadata;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::lang::{file_error, tr, trf};
use crate::runtimes;

/// The protected profile: it cannot be renamed or deleted.
pub const DEFAULT: &str = "Default"; // i18n: a folder name (data)
/// GTA VI's title id: larp keeps a title's data in `<data>\<title>\` (`saves`, `settings.ini`).
const TITLE: &str = "7952987A";
/// The default save library folder; changeable on the profiles page.
pub const DEFAULT_LIBRARY: &str = r"C:\Games\Grand Theft Auto VI\saves";
/// Zip copies made before saves are moved or replaced.
const BACKUPS: &str = ".backups";
/// A zip is unpacked here first and moved into place only when it is complete.
const INCOMING: &str = ".incoming";
const MAX_NAME: usize = 60;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Profile {
    pub name: String,
    pub default: bool,
    /// Made by the settings analyzer (L1c-3): the only profile its Apply writes into.
    pub analyzer: bool,
    pub files: u64,
    pub bytes: u64,
    /// The newest save file's change time, seconds since 1970.
    pub changed: Option<u64>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct LibraryZip {
    pub file: String,
    /// The file name without `.zip`: the profile it loads into.
    pub name: String,
    pub bytes: u64,
    pub changed: Option<u64>,
}

/// `%LOCALAPPDATA%\kira\profiles\cnf`.
pub fn root() -> Option<PathBuf> {
    Some(crate::config::data_home()?.join("profiles").join("cnf"))
}

/// The removed Kira runtime's saves (`%LOCALAPPDATA%\kira\data\7952987A\saves`), copied once by `first_use`.
pub fn old_kira() -> Option<PathBuf> {
    Some(crate::config::data_home()?.join("data").join(TITLE).join("saves"))
}

/// LarpCity's own data folder `%LOCALAPPDATA%\larp\data\7952987A`: Kira before 1.0.0 started LarpCity
/// without `LARP_DATA_DIR`, so its settings and saves went there (read once by `take_old_larp`).
pub fn old_larp() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty())?;
    Some(PathBuf::from(local).join("larp").join("data").join(TITLE))
}

/// Marks a LarpCity build whose old data was taken over (`<build>\data\.kira-took-old-larp`).
const TOOK_OLD_LARP: &str = ".kira-took-old-larp";

/// Once per LarpCity build: the files of LarpCity's old data folder `old` (settings.ini and the like,
/// not `saves` or `temp`) are copied into `<build>\data\7952987A` where the build has none, and the
/// saves there are copied into a new profile "LarpCity saves". `old` is only read. One line per thing
/// it did.
pub fn take_old_larp(root: &Path, old: &Path, build: &Path) -> Result<Vec<String>, String> {
    let data = build.join("data");
    let mark = data.join(TOOK_OLD_LARP);
    if mark.exists() {
        return Ok(Vec::new());
    }
    let mut did = Vec::new();
    if is_real_dir(old) {
        if copy_missing(old, &data.join(TITLE), &["saves", "temp"])? > 0 {
            did.push(trf("prof.line.larp.settings", &[("path", &old.display())]));
        }
        if has_files(&old.join("saves")) {
            let name = unique(root, "LarpCity saves"); // i18n: a folder name (data)
            copy_tree(&old.join("saves"), &root.join(&name).join("saves"))?;
            did.push(trf("prof.line.larp.saves", &[("path", &old.display()), ("name", &name)]));
        }
    }
    std::fs::create_dir_all(&data).map_err(|e| file_error("err.create", &data, e))?;
    std::fs::write(&mark, "LarpCity's old data folder was taken over by Kira.\n") // i18n: a mark file's content
        .map_err(|e| file_error("err.write", &mark, e))?;
    Ok(did)
}

/// Copies every file under `from` that `to` lacks; links are skipped, and so are the top-level
/// entries named in `skip`. The number of files copied.
fn copy_missing(from: &Path, to: &Path, skip: &[&str]) -> Result<usize, String> {
    let entries = std::fs::read_dir(from).map_err(|e| file_error("err.read", from, e))?;
    let mut copied = 0;
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        let name = entry.file_name();
        if kind.is_symlink() || skip.iter().any(|s| name.eq_ignore_ascii_case(s)) {
            continue;
        }
        let (src, dst) = (entry.path(), to.join(&name));
        if kind.is_dir() {
            copied += copy_missing(&src, &dst, &[])?;
        } else if !dst.exists() {
            copy_file(&src, &dst)?;
            copied += 1;
        }
    }
    Ok(copied)
}

/// A build's save folder: `<build>\data\7952987A\saves` (larp's `LARP_DATA_DIR` is `<build>\data`).
pub fn saves_of(build: &Path) -> PathBuf {
    build.join("data").join(TITLE).join("saves")
}

pub fn is_default(name: &str) -> bool {
    name.eq_ignore_ascii_case(DEFAULT)
}

/// A profile name that is also a valid Windows folder name, trimmed.
pub fn check_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(tr("prof.err.name.empty"));
    }
    if name.chars().count() > MAX_NAME {
        return Err(trf("prof.err.name.long", &[("max", &MAX_NAME)]));
    }
    if let Some(c) = name.chars().find(|c| r#"<>:"/\|?*"#.contains(*c) || c.is_control()) {
        return Err(trf("prof.err.name.char", &[("char", &c)]));
    }
    if name.starts_with('.') || name.ends_with('.') {
        return Err(tr("prof.err.name.dot"));
    }
    let stem = name.split('.').next().unwrap_or(name).trim_end().to_ascii_uppercase();
    let numbered = (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.len() == 4;
    if ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || (numbered && stem.as_bytes()[3].is_ascii_digit()) {
        return Err(trf("prof.err.name.windows", &[("name", &name)]));
    }
    Ok(name.to_owned())
}

/// Every profile, Default first, then by name.
pub fn list(root: &Path) -> Vec<Profile> {
    let Ok(entries) = std::fs::read_dir(root) else { return Vec::new() };
    let mut list: Vec<Profile> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !n.starts_with('.'))
        .map(|name| {
            let (files, bytes, changed) = tally(&root.join(&name).join("saves"));
            Profile { default: is_default(&name), analyzer: is_analyzer(root, &name), name, files, bytes, changed }
        })
        .collect();
    list.sort_by_key(|p| (!p.default, p.name.to_lowercase()));
    list
}

/// Every file under `dir`; links are not followed, `links` counts them.
fn walk(dir: &Path, found: &mut Vec<Metadata>, links: &mut usize) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_symlink() {
            *links += 1;
        } else if kind.is_dir() {
            walk(&entry.path(), found, links);
        } else if let Ok(meta) = entry.metadata() {
            found.push(meta);
        }
    }
}

fn secs(time: Option<SystemTime>) -> Option<u64> {
    time?.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs())
}

/// Files, bytes and the newest change under `dir`.
fn tally(dir: &Path) -> (u64, u64, Option<u64>) {
    let (mut found, mut links) = (Vec::new(), 0);
    walk(dir, &mut found, &mut links);
    let bytes = found.iter().map(Metadata::len).sum();
    let changed = found.iter().filter_map(|m| secs(m.modified().ok())).max();
    (found.len() as u64, bytes, changed)
}

fn has_files(dir: &Path) -> bool {
    tally(dir).0 > 0
}

/// A folder that is not a link.
fn is_real_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
}

/// Days since 1970-01-01 as (year, month, day) (H. Hinnant's `civil_from_days`).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

/// `YYYYMMDD-HHMMSS` in UTC, for backup names (and the launcher's own log, `main.rs`).
pub fn stamp() -> String {
    stamp_of(secs(Some(SystemTime::now())).unwrap_or(0))
}

/// [`stamp`] for `now` seconds since 1970.
pub fn stamp_of(now: u64) -> String {
    let (y, m, d) = civil((now / 86_400) as i64);
    let t = now % 86_400;
    format!("{y:04}{m:02}{d:02}-{:02}{:02}{:02}", t / 3600, t % 3600 / 60, t % 60)
}

/// `base`, else `base 2`, `base 3` ... whichever is free in `root`.
fn unique(root: &Path, base: &str) -> String {
    let mut name = base.to_owned();
    let mut n = 2;
    while root.join(&name).exists() {
        name = format!("{base} {n}");
        n += 1;
    }
    name
}

/// Zips `<parent>\saves` as `out`, in the library's layout (`saves/...`).
fn zip(parent: &Path, out: &Path) -> Result<(), String> {
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| file_error("err.create", dir, e))?;
    }
    let status = runtimes::tar()
        .arg("-a")
        .arg("-cf")
        .arg(out)
        .arg("-C")
        .arg(parent)
        .arg("saves")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| trf("err.tar", &[("error", &e)]))?;
    if !status.success() {
        let _ = std::fs::remove_file(out); // a half-written zip is of no use
        return Err(trf("err.write.short", &[("path", &out.display())]));
    }
    Ok(())
}

/// A zip copy of `<parent>\saves` in `.backups`, when it holds any file.
fn backup(root: &Path, parent: &Path, label: &str) -> Result<(), String> {
    if !has_files(&parent.join("saves")) {
        return Ok(());
    }
    zip(parent, &root.join(BACKUPS).join(format!("{label}-{}.zip", stamp())))
}

/// Removes `dir` when it holds only empty folders.
fn remove_empty(dir: &Path) -> Result<(), String> {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|t| t.is_dir() && !t.is_symlink()) {
                remove_empty(&entry.path())?;
            }
        }
    }
    std::fs::remove_dir(dir).map_err(|e| file_error("err.remove.empty", dir, e))
}

/// Moves a build's own save folder (not a link) into a new profile named after `base`, after a
/// zip copy in `.backups`; an empty one is removed. The new profile's name, when there were saves.
fn adopt(root: &Path, saves: &Path, base: &str) -> Result<Option<String>, String> {
    if !has_files(saves) {
        remove_empty(saves)?;
        return Ok(None);
    }
    let parent = saves.parent().ok_or_else(|| tr("prof.err.no.parent"))?;
    let name = unique(root, base);
    backup(root, parent, &name)?;
    let to = root.join(&name);
    std::fs::create_dir_all(&to).map_err(|e| file_error("err.create", &to, e))?;
    std::fs::rename(saves, to.join("saves"))
        .map_err(|e| trf("prof.err.move", &[("path", &saves.display()), ("name", &name), ("error", &e)]))?;
    Ok(Some(name))
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| file_error("err.create", to, e))?;
    let entries = std::fs::read_dir(from).map_err(|e| file_error("err.read", from, e))?;
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            copy_tree(&src, &dst)?;
        } else {
            std::fs::copy(&src, &dst).map_err(|e| file_error("err.copy", &src, e))?;
        }
    }
    Ok(())
}

/// First use (no Default yet): the first build's own saves become "Default", another build's
/// become "<label> saves", and the removed Kira runtime's saves are copied (never moved) into
/// "Old Kira saves". Returns one line per thing it did.
pub fn first_use(root: &Path, builds: &[(&str, PathBuf)], old_kira: Option<&Path>) -> Result<Vec<String>, String> {
    if root.join(DEFAULT).is_dir() {
        return Ok(Vec::new());
    }
    std::fs::create_dir_all(root).map_err(|e| file_error("err.create", root, e))?;
    let mut did = Vec::new();
    for (i, (label, folder)) in builds.iter().enumerate() {
        let saves = saves_of(folder);
        if !is_real_dir(&saves) {
            continue;
        }
        let base = if i == 0 { DEFAULT.to_owned() } else { format!("{label} saves") };
        if let Some(name) = adopt(root, &saves, &base)? {
            did.push(trf("prof.line.adopted", &[("label", label), ("name", &name)]));
        }
    }
    if let Some(old) = old_kira.filter(|o| has_files(o)) {
        let name = unique(root, "Old Kira saves"); // i18n: a folder name (data)
        copy_tree(old, &root.join(&name).join("saves"))?;
        did.push(trf("prof.line.old.kira", &[("name", &name)]));
    }
    let default = root.join(DEFAULT).join("saves");
    std::fs::create_dir_all(&default).map_err(|e| file_error("err.create", &default, e))?;
    Ok(did)
}

fn same_folder(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Points a link Kira made earlier at profile `name` again, after another profile was chosen, renamed or
/// deleted, or Kira's data folder moved: a build that also starts without Kira must not be left with a
/// save folder that leads nowhere. A save folder of the build's own, or a link elsewhere, stays.
pub fn follow(root: &Path, name: &str, build: &Path) -> Result<(), String> {
    let Ok(target) = std::fs::read_link(saves_of(build)) else { return Ok(()) };
    // Kira's links end in `profiles\cnf\<name>\saves`, wherever its data folder was at the time.
    let mut up = target.components().rev().map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase());
    let ours = up.next().is_some_and(|c| c == "saves")
        && up.next().is_some()
        && up.next().is_some_and(|c| c == "cnf")
        && up.next().is_some_and(|c| c == "profiles");
    if ours {
        link(root, name, build, "")?; // a link is only replaced, so the label is never used
    }
    Ok(())
}

/// Links profile `name` in as `build`'s save folder. A save folder of the build's own (not a link)
/// with files first becomes a profile of its own, so nothing is lost; the line says so.
pub fn link(root: &Path, name: &str, build: &Path, label: &str) -> Result<Option<String>, String> {
    if !root.join(name).is_dir() {
        return Err(trf("prof.err.none", &[("name", &name)]));
    }
    let target = root.join(name).join("saves");
    std::fs::create_dir_all(&target).map_err(|e| file_error("err.create", &target, e))?;
    let saves = saves_of(build);
    let mut note = None;
    match std::fs::symlink_metadata(&saves) {
        Ok(meta) if meta.file_type().is_symlink() => {
            if same_folder(&saves, &target) {
                return Ok(None);
            }
            // Removes the link only, never what it points at.
            std::fs::remove_dir(&saves)
                .map_err(|e| file_error("prof.err.old.link", &saves, e))?;
        }
        Ok(meta) if meta.is_dir() => {
            if let Some(own) = adopt(root, &saves, &format!("{label} saves {}", stamp()))? {
                note = Some(trf("prof.line.own.saves", &[("label", &label), ("name", &own)]));
            }
        }
        Ok(_) => return Err(trf("err.file.not.folder", &[("path", &saves.display())])),
        Err(_) => {}
    }
    let parent = saves.parent().ok_or_else(|| tr("prof.err.no.parent"))?;
    std::fs::create_dir_all(parent).map_err(|e| file_error("err.create", parent, e))?;
    junction(&saves, &target)?;
    Ok(note)
}

/// The reparse data of a junction to `target` (REPARSE_DATA_BUFFER, MountPointReparseBuffer).
fn mount_point_data(target: &Path) -> Result<Vec<u8>, String> {
    const IO_REPARSE_TAG_MOUNT_POINT: u32 = 0xA000_0003;
    let print: Vec<u16> = target.as_os_str().encode_wide().collect();
    let subst: Vec<u16> = r"\??\".encode_utf16().chain(print.iter().copied()).collect();
    let (sub_bytes, print_bytes) = (subst.len() * 2, print.len() * 2);
    let data_len = 8 + sub_bytes + 2 + print_bytes + 2;
    let short = |n: usize| u16::try_from(n).map_err(|_| trf("err.path.long", &[("path", &target.display())]));
    let mut buf = Vec::with_capacity(8 + data_len);
    buf.extend(IO_REPARSE_TAG_MOUNT_POINT.to_le_bytes());
    buf.extend(short(data_len)?.to_le_bytes());
    buf.extend(0u16.to_le_bytes()); // reserved
    buf.extend(0u16.to_le_bytes()); // substitute name offset
    buf.extend(short(sub_bytes)?.to_le_bytes());
    buf.extend(short(sub_bytes + 2)?.to_le_bytes()); // print name offset
    buf.extend(short(print_bytes)?.to_le_bytes());
    for unit in subst.iter().chain(&[0]).chain(&print).chain(&[0]) {
        buf.extend(unit.to_le_bytes());
    }
    Ok(buf)
}

/// Makes `link` a junction to the folder `target`, as `mklink /J` does.
fn junction(link: &Path, target: &Path) -> Result<(), String> {
    use windows_sys::Win32::Foundation::{CloseHandle, GENERIC_WRITE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, OPEN_EXISTING,
    };
    use windows_sys::Win32::System::IO::DeviceIoControl;
    const FSCTL_SET_REPARSE_POINT: u32 = 0x0009_00A4;
    let target = std::path::absolute(target).map_err(|e| file_error("err.path.read", target, e))?;
    let data = mount_point_data(&target)?;
    std::fs::create_dir(link).map_err(|e| file_error("err.create", link, e))?;
    let wide: Vec<u16> = link.as_os_str().encode_wide().chain([0]).collect();
    let flags = FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT;
    // SAFETY: `wide` is a null-terminated path that lives for the call; the other pointers are null.
    let handle = unsafe {
        CreateFileW(wide.as_ptr(), GENERIC_WRITE, 0, std::ptr::null(), OPEN_EXISTING, flags, std::ptr::null_mut())
    };
    if handle == INVALID_HANDLE_VALUE {
        let error = std::io::Error::last_os_error();
        let _ = std::fs::remove_dir(link); // the empty folder just made
        return Err(file_error("err.open", link, error));
    }
    let mut returned = 0u32;
    // SAFETY: `data` is a complete reparse buffer of `data.len()` bytes; `handle` is open.
    let ok = unsafe {
        DeviceIoControl(
            handle,
            FSCTL_SET_REPARSE_POINT,
            data.as_ptr().cast(),
            data.len() as u32,
            std::ptr::null_mut(),
            0,
            &mut returned,
            std::ptr::null_mut(),
        )
    };
    let error = std::io::Error::last_os_error();
    // SAFETY: `handle` came from CreateFileW above and is closed once.
    unsafe { CloseHandle(handle) };
    if ok == 0 {
        let _ = std::fs::remove_dir(link); // the empty folder just made
        return Err(trf("err.link", &[("path", &link.display()), ("target", &target.display()), ("error", &error)]));
    }
    Ok(())
}

// ---- settings copies ----
//
// A profile also keeps a copy of each build's settings files in `<profile>\settings\<build>\`, laid out
// as in the build (`options.ini`, `data\7952987A\settings.ini`), so the settings page reads that folder
// as it reads a build. Copies, not links: the game rewrites settings.ini itself, which breaks a file
// link. A start copies the chosen profile's files in; when the game ends they are copied back, so F10
// changes stay in the profile.

/// The settings files a profile keeps per build, relative to the build's folder.
fn settings_files() -> [PathBuf; 2] {
    [PathBuf::from(crate::package::OPTIONS), game_settings()]
}

/// The game's own settings file (its F10 menu writes it), relative to the build's folder.
fn game_settings() -> PathBuf {
    Path::new("data").join(TITLE).join("settings.ini")
}

/// True when a profile other than `name` keeps a copy of build `id`'s file `rel`. The build's game
/// settings are then that profile's (copied in at its start, back at its end), not the player's
/// current ones: a profile without a copy must not take them.
fn owned_elsewhere(root: &Path, name: &str, id: &str, rel: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(root) else { return false };
    entries.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).any(|e| {
        let other = e.file_name().to_string_lossy().into_owned();
        !other.starts_with('.') && !other.eq_ignore_ascii_case(name) && settings_dir(root, &other, id).join(rel).is_file()
    })
}

/// `<profile>\settings\<build>`: the profile's copy of build `id`'s settings files.
pub fn settings_dir(root: &Path, name: &str, id: &str) -> PathBuf {
    root.join(name).join("settings").join(id)
}

/// `<profile>\settings-undo\<build>`: the settings page's Undo copy, kept per profile.
pub fn undo_dir(root: &Path, name: &str, id: &str) -> PathBuf {
    root.join(name).join("settings-undo").join(id)
}

fn copy_file(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(|e| file_error("err.create", dir, e))?;
    }
    std::fs::copy(from, to).map(|_| ()).map_err(|e| file_error("err.copy", from, e))
}

/// Copies the build's settings files the profile has no copy of yet into it (a profile made before
/// L1c-2b, or a build installed later). The game's settings file is left out when another profile
/// keeps a copy (`owned_elsewhere`). True when it copied any.
pub fn fill_settings(root: &Path, name: &str, id: &str, build: &Path) -> Result<bool, String> {
    let dir = settings_dir(root, name, id);
    let mut copied = false;
    for rel in settings_files() {
        let (mine, theirs) = (dir.join(&rel), build.join(&rel));
        if mine.is_file() || !theirs.is_file() || (rel == game_settings() && owned_elsewhere(root, name, id, &rel)) {
            continue;
        }
        copy_file(&theirs, &mine)?;
        copied = true;
    }
    Ok(copied)
}

/// Before a start: the profile's settings files go into the build. options.ini is merged into the
/// build's own (only the keys the build's file has take the profile's value), so a copy made before a
/// package update never brings a key launch.ps1 refuses. Files the profile has no copy of are taken
/// from the build first; the line says so. A profile without its own game settings while another
/// profile has some starts with the game's defaults: the build's file (that profile's, which keeps
/// its copy) is removed and the game writes a new one.
pub fn settings_in(root: &Path, name: &str, id: &str, label: &str, build: &Path) -> Result<Option<String>, String> {
    if !root.join(name).is_dir() {
        return Err(trf("prof.err.none", &[("name", &name)]));
    }
    let filled = fill_settings(root, name, id, build)?;
    let dir = settings_dir(root, name, id);
    let mut fresh = false;
    for rel in settings_files() {
        let (mine, theirs) = (dir.join(&rel), build.join(&rel));
        if !mine.is_file() {
            if rel == game_settings() && theirs.is_file() {
                std::fs::remove_file(&theirs).map_err(|e| file_error("err.remove", &theirs, e))?;
                fresh = true;
            }
            continue;
        }
        let options = rel.as_os_str() == crate::package::OPTIONS;
        match std::fs::read_to_string(&theirs) {
            Ok(given) if options => {
                let kept = std::fs::read_to_string(&mine).map_err(|e| file_error("err.read", &mine, e))?;
                write_file(&theirs, &crate::package::merge_options(&given, &kept))?;
            }
            _ => copy_file(&mine, &theirs)?,
        }
    }
    if fresh {
        return Ok(Some(trf("prof.line.fresh", &[("name", &name), ("label", &label)])));
    }
    Ok(filled.then(|| trf("prof.line.filled", &[("name", &name), ("label", &label)])))
}

fn write_file(path: &Path, text: &str) -> Result<(), String> {
    let tmp = path.with_extension("kira-new");
    std::fs::write(&tmp, text).map_err(|e| file_error("err.write", &tmp, e))?;
    std::fs::rename(&tmp, path).map_err(|e| file_error("err.replace", path, e))
}

/// After the game ended: the build's settings files go back into the profile.
pub fn settings_out(root: &Path, name: &str, id: &str, build: &Path) -> Result<(), String> {
    if !root.join(name).is_dir() {
        return Err(trf("prof.err.gone", &[("name", &name)]));
    }
    let dir = settings_dir(root, name, id);
    for rel in settings_files() {
        let theirs = build.join(&rel);
        if theirs.is_file() {
            copy_file(&theirs, &dir.join(&rel))?;
        }
    }
    Ok(())
}

/// Profile `to` gets profile `from`'s settings copies (every build); the ones it already has stay.
pub fn copy_settings(root: &Path, from: &str, to: &str) -> Result<(), String> {
    let src = existing(root, from)?.join("settings");
    let dst = existing(root, to)?.join("settings");
    if src.is_dir() && !dst.exists() {
        copy_tree(&src, &dst)?;
    }
    Ok(())
}

/// The game a start left running: `<root>\.playing` names the build and the profile, so the settings
/// go back to the right profile when it ends, even after the launcher was closed meanwhile.
const PLAYING: &str = ".playing";

pub fn mark_playing(root: &Path, id: &str, name: &str) -> Result<(), String> {
    std::fs::write(root.join(PLAYING), format!("{id}\n{name}\n")).map_err(|e| file_error("err.write", &root.join(PLAYING), e))
}

/// The build id and profile of the last start whose settings were not copied back yet.
pub fn playing(root: &Path) -> Option<(String, String)> {
    let text = std::fs::read_to_string(root.join(PLAYING)).ok()?;
    let mut lines = text.lines();
    Some((lines.next()?.trim().to_owned(), lines.next()?.trim().to_owned()))
}

pub fn done_playing(root: &Path) -> Result<(), String> {
    match std::fs::remove_file(root.join(PLAYING)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(file_error("err.remove", &root.join(PLAYING), e)),
        _ => Ok(()),
    }
}

/// Moves `path` (a file or folder) to the Recycle Bin.
fn recycle(path: &Path) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::{
        FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, SHFILEOPSTRUCTW, SHFileOperationW,
    };
    let from: Vec<u16> = path.as_os_str().encode_wide().chain([0, 0]).collect();
    let mut op = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: from.as_ptr(),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT) as u16,
        ..Default::default()
    };
    // SAFETY: `from` is double-null-terminated and lives for the call.
    let code = unsafe { SHFileOperationW(&mut op) };
    if code != 0 || op.fAnyOperationsAborted != 0 || path.exists() {
        return Err(trf("err.recycle", &[("path", &path.display()), ("code", &code)]));
    }
    Ok(())
}

fn existing(root: &Path, name: &str) -> Result<PathBuf, String> {
    let dir = root.join(name);
    if name.starts_with('.') || name.contains(['/', '\\']) || !dir.is_dir() {
        return Err(trf("prof.err.none", &[("name", &name)]));
    }
    Ok(dir)
}

fn free(root: &Path, name: &str) -> Result<String, String> {
    let name = check_name(name)?;
    if root.join(&name).exists() {
        return Err(trf("prof.err.exists", &[("name", &name)]));
    }
    Ok(name)
}

pub fn create(root: &Path, name: &str) -> Result<String, String> {
    let name = free(root, name)?;
    let saves = root.join(&name).join("saves");
    std::fs::create_dir_all(&saves).map_err(|e| file_error("err.create", &saves, e))?;
    Ok(name)
}

pub fn copy(root: &Path, from: &str, to: &str) -> Result<String, String> {
    let src = existing(root, from)?;
    let name = free(root, to)?;
    copy_tree(&src.join("saves"), &root.join(&name).join("saves"))?;
    if src.join("settings").is_dir() {
        copy_tree(&src.join("settings"), &root.join(&name).join("settings"))?;
    }
    Ok(name)
}

/// The settings analyzer's own profile (L1c-3): its Apply writes only there, so the player's own
/// profiles are never changed by it. Its folder holds this mark; a profile the player named
/// "Analyzer" has none and is left alone (the analyzer then uses "Analyzer 2", ...).
pub const ANALYZER: &str = "Analyzer"; // i18n: a folder name (data)
const ANALYZER_MARK: &str = ".analyzer";

fn is_analyzer(root: &Path, name: &str) -> bool {
    root.join(name).join(ANALYZER_MARK).is_file()
}

/// The analyzer's profile: the existing one (its saves and settings stay), else a new copy of profile
/// `from` (saves and settings). The name, and whether it was made now.
pub fn analyzer_profile(root: &Path, from: &str) -> Result<(String, bool), String> {
    for n in 1..100 {
        let name = if n == 1 { ANALYZER.to_owned() } else { format!("{ANALYZER} {n}") };
        if is_analyzer(root, &name) {
            return Ok((name, false));
        }
        if root.join(&name).exists() {
            continue;
        }
        let name = copy(root, from, &name)?;
        let mark = root.join(&name).join(ANALYZER_MARK);
        std::fs::write(&mark, "Made by Kira's settings analyzer: its Apply writes only into this profile.\n") // i18n: a mark file's content
            .map_err(|e| file_error("err.write", &mark, e))?;
        return Ok((name, true));
    }
    Err(tr("prof.err.analyzer.full"))
}

pub fn rename(root: &Path, from: &str, to: &str) -> Result<String, String> {
    let src = existing(root, from)?;
    if is_default(from) {
        return Err(tr("prof.err.default.name"));
    }
    let name = check_name(to)?;
    if is_default(&name) || (!name.eq_ignore_ascii_case(from) && root.join(&name).exists()) {
        return Err(trf("prof.err.exists", &[("name", &name)]));
    }
    std::fs::rename(&src, root.join(&name)).map_err(|e| trf("prof.err.rename", &[("name", &from), ("error", &e)]))?;
    // A renamed analyzer profile is the player's own from now on.
    let mark = root.join(&name).join(ANALYZER_MARK);
    if mark.is_file() {
        std::fs::remove_file(&mark).map_err(|e| file_error("err.remove", &mark, e))?;
    }
    Ok(name)
}

/// Moves a profile to the Recycle Bin (Default cannot be deleted).
pub fn delete(root: &Path, name: &str) -> Result<(), String> {
    let dir = existing(root, name)?;
    if is_default(name) {
        return Err(tr("prof.err.default.delete"));
    }
    recycle(&dir)
}

pub fn folder(root: &Path, name: &str) -> Result<PathBuf, String> {
    existing(root, name)
}

/// The zips in the save library folder, by name.
pub fn library(folder: &Path) -> Vec<LibraryZip> {
    let Ok(entries) = std::fs::read_dir(folder) else { return Vec::new() };
    let mut zips: Vec<LibraryZip> = entries
        .flatten()
        .filter_map(|e| {
            let file = e.file_name().to_string_lossy().into_owned();
            let name = file.strip_suffix(".zip").or_else(|| file.strip_suffix(".ZIP"))?.to_owned();
            let meta = e.metadata().ok().filter(Metadata::is_file)?;
            Some(LibraryZip { file, name, bytes: meta.len(), changed: secs(meta.modified().ok()) })
        })
        .collect();
    zips.sort_by_key(|z| z.name.to_lowercase());
    zips
}

fn zip_entries(zip: &Path) -> Result<Vec<String>, String> {
    let out = runtimes::tar()
        .arg("-tf")
        .arg(zip)
        .stderr(Stdio::null())
        .output()
        .map_err(|e| trf("err.tar", &[("error", &e)]))?;
    if !out.status.success() {
        return Err(trf("err.zip.read", &[("path", &zip.display())]));
    }
    Ok(String::from_utf8_lossy(&out.stdout).lines().map(str::to_owned).collect())
}

/// How many of a zip's entries lie under `saves/`. Any entry that would land outside the profile
/// folder refuses the whole zip.
pub fn check_entries(entries: &[String]) -> Result<usize, String> {
    let mut saves = 0;
    for entry in entries {
        let path = entry.replace('\\', "/");
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty() && *p != ".").collect();
        if path.starts_with('/') || path.contains(':') || parts.contains(&"..") {
            return Err(trf("prof.err.zip.outside", &[("entry", &entry)]));
        }
        if parts.len() > 1 && parts[0] == "saves" {
            saves += 1;
        }
    }
    if saves == 0 {
        return Err(tr("prof.err.zip.no.saves"));
    }
    Ok(saves)
}

/// Unpacks the `saves\` part of the library zip `file` into a new profile named after it. An
/// existing profile of that name is replaced only with `replace`, after a zip copy in `.backups`
/// (the old folder goes to the Recycle Bin).
pub fn load(root: &Path, library: &Path, file: &str, replace: bool) -> Result<String, String> {
    let lower = file.to_lowercase();
    if file.contains(['/', '\\', ':']) || !lower.ends_with(".zip") {
        return Err(trf("prof.err.not.zip", &[("file", &file)]));
    }
    let zip = library.join(file);
    if !zip.is_file() {
        return Err(trf("err.not.found", &[("path", &zip.display())]));
    }
    let name = check_name(&file[..file.len() - 4])?;
    check_entries(&zip_entries(&zip)?)?;
    let target = root.join(&name);
    if target.exists() && !replace {
        return Err(trf("prof.err.exists", &[("name", &name)]));
    }
    let incoming = root.join(INCOMING);
    if incoming.exists() {
        std::fs::remove_dir_all(&incoming).map_err(|e| file_error("err.clear", &incoming, e))?;
    }
    let result = unpack(root, &zip, &incoming, &target, &name);
    let _ = std::fs::remove_dir_all(&incoming); // only Kira's own unpack folder
    result.map(|()| name)
}

fn unpack(root: &Path, zip: &Path, incoming: &Path, target: &Path, name: &str) -> Result<(), String> {
    runtimes::untar(zip, &["saves"], incoming)?;
    let unpacked = incoming.join("saves");
    let (mut found, mut links) = (Vec::new(), 0);
    walk(&unpacked, &mut found, &mut links);
    if found.is_empty() || links > 0 {
        return Err(trf("prof.err.zip.empty", &[("path", &zip.display())]));
    }
    // A replaced profile keeps its settings copies: the zip brings saves only.
    let kept = incoming.join("settings");
    if target.exists() {
        backup(root, target, name)?;
        if target.join("settings").is_dir() {
            copy_tree(&target.join("settings"), &kept)?;
        }
        recycle(target)?;
    }
    std::fs::create_dir_all(target).map_err(|e| file_error("err.create", target, e))?;
    crate::config::rename_soon(&unpacked, &target.join("saves")).map_err(|e| trf("prof.err.place", &[("error", &e)]))?;
    if kept.is_dir() {
        std::fs::rename(&kept, target.join("settings")).map_err(|e| trf("prof.err.keep.settings", &[("error", &e)]))?;
    }
    Ok(())
}

/// Zips profile `name` into the library as `<name>.zip`; an existing zip of that name goes to the
/// Recycle Bin first, only with `replace`.
pub fn save_to_library(root: &Path, library: &Path, name: &str, replace: bool) -> Result<PathBuf, String> {
    let dir = existing(root, name)?;
    if !has_files(&dir.join("saves")) {
        return Err(trf("prof.err.no.saves", &[("name", &name)]));
    }
    let out = library.join(format!("{name}.zip"));
    if out.exists() {
        if !replace {
            return Err(trf("err.exists", &[("path", &out.display())]));
        }
        recycle(&out)?;
    }
    zip(&dir, &out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kira-profiles-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    const SLOT: &str = r"0009000000000001\00000000-0000-0000-0000-00007952987a";

    #[test]
    fn profile_names_must_be_folder_names() {
        for good in ["Chapter 1 - Missions 1-19", "%100 Story", "Modded Starter - Maxed Everything!!!!", " Spaced "] {
            assert!(check_name(good).is_ok(), "{good}");
        }
        assert_eq!(check_name(" Spaced ").unwrap(), "Spaced");
        for bad in ["", "   ", "a/b", r"a\b", "a:b", "CON", "com1.txt", "LPT9", ".hidden", "dot.", &"x".repeat(61)] {
            assert!(check_name(bad).is_err(), "{bad}");
        }
        assert!(check_name("COM10").is_ok() && check_name("Console").is_ok());
    }

    #[test]
    fn the_analyzer_writes_only_into_its_own_profile() {
        let root = temp("analyzer");
        write(&root.join(r"Story\saves").join(SLOT).join("save1"), "story");
        write(&root.join(r"Story\settings\cnf-amd\options.ini"), "frame_rate = 40\n");
        write(&root.join(r"Analyzer\saves\mine"), "the player's own profile named Analyzer");
        let (name, made) = analyzer_profile(&root, "Story").unwrap();
        assert_eq!((name.as_str(), made), ("Analyzer 2", true), "the player's own \"Analyzer\" is left alone");
        assert_eq!(std::fs::read_to_string(root.join(r"Analyzer 2\saves").join(SLOT).join("save1")).unwrap(), "story");
        assert_eq!(std::fs::read_to_string(settings_dir(&root, "Analyzer 2", "cnf-amd").join("options.ini")).unwrap(), "frame_rate = 40\n");
        assert_eq!(std::fs::read_to_string(root.join(r"Analyzer\saves\mine")).unwrap(), "the player's own profile named Analyzer");
        assert_eq!(analyzer_profile(&root, "Story").unwrap(), ("Analyzer 2".to_owned(), false), "found again, not made twice");
        let flags: Vec<(String, bool)> = list(&root).into_iter().map(|p| (p.name, p.analyzer)).collect();
        assert_eq!(flags, [("Analyzer".to_owned(), false), ("Analyzer 2".to_owned(), true), ("Story".to_owned(), false)]);
        let copied = copy(&root, "Analyzer 2", "Kept").unwrap();
        assert!(!list(&root).iter().any(|p| p.name == copied && p.analyzer), "a copy is the player's own");
        rename(&root, "Analyzer 2", "Tuned").unwrap();
        assert!(!list(&root).iter().any(|p| p.analyzer), "a renamed analyzer profile is the player's own");
        assert_eq!(analyzer_profile(&root, "Story").unwrap(), ("Analyzer 2".to_owned(), true), "so the next Apply makes a new one");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn larpcitys_old_data_is_copied_once_into_its_folder_and_a_profile() {
        // Layout as on a real PC (2026-12-09): settings.ini, menu_style.ini, storage, temp and saves.
        let dir = temp("old-larp");
        let (root, old, build) = (dir.join("profiles"), dir.join(r"larp\data\7952987A"), dir.join("build"));
        write(&old.join("settings.ini"), "resolution = 2560x1440\n");
        write(&old.join("menu_style.ini"), "style");
        write(&old.join(r"storage\settings\settings.xml"), "<x/>");
        write(&old.join(r"temp\telemetrycache.dat"), "t");
        write(&old.join("saves").join(SLOT).join(r"SARC0015~1\v18\0"), "story save");
        write(&build.join(r"data\7952987A\menu_style.ini"), "the build's own");
        create(&root, "LarpCity saves").unwrap(); // the player's own profile of that name stays
        let did = take_old_larp(&root, &old, &build).unwrap();
        assert_eq!(did.len(), 2, "{did:?}");
        let mine = build.join(r"data\7952987A");
        assert_eq!(std::fs::read_to_string(mine.join("settings.ini")).unwrap(), "resolution = 2560x1440\n");
        assert_eq!(std::fs::read_to_string(mine.join(r"storage\settings\settings.xml")).unwrap(), "<x/>");
        assert_eq!(std::fs::read_to_string(mine.join("menu_style.ini")).unwrap(), "the build's own", "never overwritten");
        assert!(!mine.join("temp").exists() && !mine.join("saves").exists(), "saves go to a profile, temp stays");
        let copied = root.join(r"LarpCity saves 2\saves").join(SLOT).join(r"SARC0015~1\v18\0");
        assert_eq!(std::fs::read_to_string(copied).unwrap(), "story save");
        assert!(has_files(&old.join("saves")) && old.join("settings.ini").is_file(), "the old folder is only read");
        assert!(take_old_larp(&root, &old, &build).unwrap().is_empty(), "only once");
        assert!(!root.join("LarpCity saves 3").exists());
        let fresh = dir.join("fresh");
        assert!(take_old_larp(&root, &dir.join("missing"), &fresh).unwrap().is_empty(), "no old folder: nothing to say");
        assert!(fresh.join("data").join(TOOK_OLD_LARP).is_file());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn days_become_dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(11_017), (2000, 3, 1));
        assert_eq!(civil(20_793), (2026, 12, 6));
        assert_eq!(stamp().len(), 15);
    }

    #[test]
    fn a_zip_entry_that_leaves_the_folder_refuses_the_zip() {
        let list = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let good = list(&["saves/", "saves/0009000000000001/", "saves/0009000000000001/x/v1/0", "readme.txt"]);
        assert_eq!(check_entries(&good), Ok(2));
        for evil in ["../evil.dll", "saves/../../evil", r"saves\..\..\evil", "/saves/x", "C:/Windows/x", "C:evil"] {
            assert!(check_entries(&list(&["saves/a/b", evil])).is_err(), "{evil}");
        }
        assert!(check_entries(&list(&["other/a", "Saves/b"])).is_err(), "no saves folder");
    }

    #[test]
    fn a_kira_link_follows_the_chosen_profile_and_others_stay() {
        let dir = temp("follow");
        let (root, build, own, foreign) = (dir.join("profiles").join("cnf"), dir.join("darner"), dir.join("own"), dir.join("foreign"));
        for name in [DEFAULT, "Old", "New"] {
            std::fs::create_dir_all(root.join(name).join("saves")).unwrap();
        }
        link(&root, "Old", &build, "Darner").unwrap();
        // The profile the link led to is gone, as after a rename: the link still is Kira's.
        std::fs::remove_dir_all(root.join("Old")).unwrap();
        follow(&root, "New", &build).unwrap();
        assert!(same_folder(&saves_of(&build), &root.join("New").join("saves")));
        // A save folder of the build's own stays a folder.
        write(&saves_of(&own).join(SLOT).join("save"), "mine");
        follow(&root, "New", &own).unwrap();
        assert!(is_real_dir(&saves_of(&own)));
        // Someone else's link stays where it leads.
        let there = dir.join("elsewhere");
        std::fs::create_dir_all(&there).unwrap();
        std::fs::create_dir_all(saves_of(&foreign).parent().unwrap()).unwrap();
        junction(&saves_of(&foreign), &there).unwrap();
        follow(&root, "New", &foreign).unwrap();
        assert!(same_folder(&saves_of(&foreign), &there));
    }

    #[test]
    fn first_use_turns_the_builds_saves_into_profiles_and_copies_old_kira_saves() {
        let dir = temp("first");
        let (root, amd, larp, old) = (dir.join("profiles"), dir.join("cnf-amd"), dir.join("larp"), dir.join("old"));
        write(&saves_of(&amd).join(SLOT).join(r"Player~1\v4\0"), "amd save");
        std::fs::create_dir_all(saves_of(&larp).join(SLOT)).unwrap(); // an empty slot, as seen on a real PC
        write(&old.join(SLOT).join(r"Player~1\v47\0"), "old save");
        let builds = [("CNF AMD", amd.clone()), ("Original CNF", larp.clone())];
        let did = first_use(&root, &builds, Some(&old)).unwrap();
        assert_eq!(did.len(), 2, "{did:?}");
        assert_eq!(std::fs::read_to_string(root.join(r"Default\saves").join(SLOT).join(r"Player~1\v4\0")).unwrap(), "amd save");
        assert!(!saves_of(&amd).exists() && !saves_of(&larp).exists(), "moved, and the empty one removed");
        assert_eq!(std::fs::read_to_string(root.join(r"Old Kira saves\saves").join(SLOT).join(r"Player~1\v47\0")).unwrap(), "old save");
        assert!(has_files(&old), "the old saves are copied, never moved");
        let backups: Vec<_> = std::fs::read_dir(root.join(BACKUPS)).unwrap().flatten().collect();
        assert_eq!(backups.len(), 1, "a zip copy before the move");
        let names: Vec<_> = list(&root).into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["Default", "Old Kira saves"]);
        assert!(first_use(&root, &builds, Some(&old)).unwrap().is_empty(), "only once");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_start_links_the_chosen_profile_and_keeps_a_builds_own_saves() {
        let dir = temp("link");
        let (root, build) = (dir.join("profiles"), dir.join("cnf-amd"));
        create(&root, "Default").unwrap();
        create(&root, "Story").unwrap();
        assert_eq!(link(&root, "Default", &build, "CNF AMD"), Ok(None));
        let saves = saves_of(&build);
        assert!(std::fs::symlink_metadata(&saves).unwrap().file_type().is_symlink(), "a junction");
        write(&saves.join("made-by-the-game"), "x");
        assert!(root.join(r"Default\saves\made-by-the-game").is_file(), "the game writes into the profile");
        assert_eq!(link(&root, "Default", &build, "CNF AMD"), Ok(None), "already linked");
        link(&root, "Story", &build, "CNF AMD").unwrap();
        assert!(!saves.join("made-by-the-game").exists(), "now the other profile");
        assert!(root.join(r"Default\saves\made-by-the-game").is_file(), "switching never touches a profile");
        // The build's own saves (someone started it without Kira) become a profile, never lost.
        std::fs::remove_dir(&saves).unwrap();
        write(&saves.join("own"), "own save");
        let note = link(&root, "Story", &build, "CNF AMD").unwrap().expect("a note");
        assert!(note.contains("CNF AMD saves"), "{note}");
        let adopted = list(&root).into_iter().find(|p| p.name.starts_with("CNF AMD saves")).unwrap();
        assert_eq!(adopted.files, 1);
        assert!(link(&root, "Missing", &build, "CNF AMD").is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn profiles_are_made_copied_and_renamed_and_default_is_protected() {
        let dir = temp("manage");
        let root = dir.join("profiles");
        create(&root, "Default").unwrap();
        write(&root.join(r"Default\saves\a"), "a");
        assert_eq!(copy(&root, "Default", "Test run"), Ok("Test run".into()));
        assert!(root.join(r"Test run\saves\a").is_file());
        assert!(create(&root, "test run").is_err(), "names are compared as Windows does");
        assert!(copy(&root, "Default", "Test run").is_err());
        assert_eq!(rename(&root, "Test run", "Chapter 2"), Ok("Chapter 2".into()));
        assert_eq!(rename(&root, "Chapter 2", "chapter 2"), Ok("chapter 2".into()), "a change of case");
        assert!(rename(&root, "Default", "Other").is_err());
        assert!(rename(&root, "chapter 2", "default").is_err());
        assert!(delete(&root, "Default").is_err());
        assert!(delete(&root, "Nope").is_err() && delete(&root, "..").is_err() && delete(&root, ".backups").is_err());
        let list = list(&root);
        assert_eq!(list.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Default", "chapter 2"]);
        assert!(list[0].default && list[0].files == 1 && list[0].bytes == 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    const SETTINGS: &str = r"data\7952987A\settings.ini";

    #[test]
    fn a_start_copies_the_profiles_settings_in_and_the_end_copies_them_back() {
        let dir = temp("settings");
        let (root, build) = (dir.join("profiles"), dir.join("cnf-amd"));
        write(&build.join("options.ini"), "; rate\r\nframe_rate = 60\r\nnew_key = on\r\n");
        write(&build.join(SETTINGS), "resolution = default\n");
        create(&root, "Default").unwrap();
        create(&root, "Story").unwrap();
        // A profile without a copy takes the build's current files at its first start.
        let note = settings_in(&root, "Default", "cnf-amd", "CNF AMD", &build).unwrap();
        assert!(note.unwrap().contains("took the current ones"));
        let mine = settings_dir(&root, "Default", "cnf-amd");
        assert_eq!(std::fs::read_to_string(mine.join(SETTINGS)).unwrap(), "resolution = default\n");
        assert_eq!(settings_in(&root, "Default", "cnf-amd", "CNF AMD", &build), Ok(None), "it has a copy now");
        // F10 in the game changes the build's file; the end copies it back into the profile.
        write(&build.join(SETTINGS), "resolution = 2560x1440\n");
        settings_out(&root, "Default", "cnf-amd", &build).unwrap();
        assert_eq!(std::fs::read_to_string(mine.join(SETTINGS)).unwrap(), "resolution = 2560x1440\n");
        // Another profile with its own settings: a start puts them into the build.
        write(&settings_dir(&root, "Story", "cnf-amd").join(SETTINGS), "resolution = 1920x1080\n");
        write(&settings_dir(&root, "Story", "cnf-amd").join("options.ini"), "frame_rate = 30\nold_key = 1\n");
        assert_eq!(settings_in(&root, "Story", "cnf-amd", "CNF AMD", &build), Ok(None));
        assert_eq!(std::fs::read_to_string(build.join(SETTINGS)).unwrap(), "resolution = 1920x1080\n");
        let options = std::fs::read_to_string(build.join("options.ini")).unwrap();
        assert_eq!(options, "; rate\r\nframe_rate = 30\r\nnew_key = on\r\n", "merged: a key the build lacks stays out");
        assert_eq!(std::fs::read_to_string(mine.join(SETTINGS)).unwrap(), "resolution = 2560x1440\n", "Default untouched");
        assert!(settings_in(&root, "Missing", "cnf-amd", "CNF AMD", &build).is_err());
        assert!(settings_out(&root, "Missing", "cnf-amd", &build).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_profile_without_game_settings_never_takes_another_profiles() {
        // As found on 2026-12-09: B was made before CNF AMD's first start, A's start made the game's
        // settings.ini and its end kept A's F10 change; B's start then took A's file.
        let dir = temp("settings-owned");
        let (root, build) = (dir.join("profiles"), dir.join("cnf-amd"));
        write(&build.join("options.ini"), "fg_hudless = on\n");
        create(&root, "A").unwrap();
        create(&root, "B").unwrap();
        fill_settings(&root, "A", "cnf-amd", &build).unwrap();
        fill_settings(&root, "B", "cnf-amd", &build).unwrap();
        assert_eq!(settings_in(&root, "A", "cnf-amd", "CNF AMD", &build), Ok(None));
        write(&build.join(SETTINGS), "motion_blur = off\n"); // the game's first file, then F10
        settings_out(&root, "A", "cnf-amd", &build).unwrap();
        assert!(!fill_settings(&root, "B", "cnf-amd", &build).unwrap(), "the settings page takes nothing of A's");
        let note = settings_in(&root, "B", "cnf-amd", "CNF AMD", &build).unwrap().unwrap();
        assert!(note.contains("starts with its defaults"), "{note}");
        assert!(!build.join(SETTINGS).exists(), "the game writes its defaults");
        assert!(!settings_dir(&root, "B", "cnf-amd").join(SETTINGS).exists());
        assert_eq!(std::fs::read_to_string(settings_dir(&root, "A", "cnf-amd").join(SETTINGS)).unwrap(), "motion_blur = off\n");
        write(&build.join(SETTINGS), "motion_blur = default\n");
        settings_out(&root, "B", "cnf-amd", &build).unwrap();
        assert_eq!(settings_in(&root, "A", "cnf-amd", "CNF AMD", &build), Ok(None));
        assert_eq!(std::fs::read_to_string(build.join(SETTINGS)).unwrap(), "motion_blur = off\n", "A's again");
        assert_eq!(settings_in(&root, "B", "cnf-amd", "CNF AMD", &build), Ok(None), "B has its own now");
        assert_eq!(std::fs::read_to_string(build.join(SETTINGS)).unwrap(), "motion_blur = default\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn new_and_copied_profiles_take_settings_and_a_zip_keeps_them() {
        let dir = temp("settings-copy");
        let (root, lib) = (dir.join("profiles"), dir.join("library"));
        create(&root, "Default").unwrap();
        write(&root.join(r"Default\saves\a"), "a");
        write(&settings_dir(&root, "Default", "larp").join(SETTINGS), "gamma = 10\n");
        copy(&root, "Default", "Copy").unwrap();
        assert_eq!(std::fs::read_to_string(settings_dir(&root, "Copy", "larp").join(SETTINGS)).unwrap(), "gamma = 10\n");
        create(&root, "New").unwrap();
        copy_settings(&root, "Default", "New").unwrap();
        assert!(settings_dir(&root, "New", "larp").join(SETTINGS).is_file(), "new takes the current profile's settings");
        write(&settings_dir(&root, "New", "larp").join(SETTINGS), "gamma = 20\n");
        copy_settings(&root, "Default", "New").unwrap();
        assert_eq!(std::fs::read_to_string(settings_dir(&root, "New", "larp").join(SETTINGS)).unwrap(), "gamma = 20\n", "kept");
        // Loading a zip over a profile replaces its saves, not its settings.
        save_to_library(&root, &lib, "Default", false).unwrap();
        std::fs::copy(lib.join("Default.zip"), lib.join("Copy.zip")).unwrap();
        load(&root, &lib, "Copy.zip", true).unwrap();
        assert!(root.join(r"Copy\saves\a").is_file());
        assert_eq!(std::fs::read_to_string(settings_dir(&root, "Copy", "larp").join(SETTINGS)).unwrap(), "gamma = 10\n");
        // The running-game mark names the build and the profile.
        assert_eq!(playing(&root), None);
        mark_playing(&root, "larp", "Copy").unwrap();
        assert_eq!(playing(&root), Some(("larp".into(), "Copy".into())));
        done_playing(&root).unwrap();
        assert_eq!(playing(&root), None);
        done_playing(&root).unwrap();
        assert_eq!(list(&root).len(), 3, "the mark is no profile");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_profile_goes_to_the_library_and_a_library_zip_into_a_profile() {
        let dir = temp("library");
        let (root, lib) = (dir.join("profiles"), dir.join("library"));
        create(&root, "Default").unwrap();
        write(&root.join(r"Default\saves").join(SLOT).join(r"SARC0015~f3\v8\0"), "progress");
        assert!(save_to_library(&root, &lib, "Nope", false).is_err());
        create(&root, "Empty").unwrap();
        assert!(save_to_library(&root, &lib, "Empty", false).is_err(), "nothing to save");
        let zip = save_to_library(&root, &lib, "Default", false).unwrap();
        assert!(save_to_library(&root, &lib, "Default", false).is_err(), "asks before replacing");
        let entries = zip_entries(&zip).unwrap();
        assert!(entries.iter().any(|e| e.starts_with("saves/0009000000000001/")), "{entries:?}");
        std::fs::copy(&zip, lib.join("%100 Story.zip")).unwrap();
        write(&lib.join("notes.txt"), "not a zip");
        let zips = library(&lib);
        assert_eq!(zips.iter().map(|z| z.name.as_str()).collect::<Vec<_>>(), ["%100 Story", "Default"]);
        assert!(load(&root, &lib, "Default.zip", false).is_err(), "the profile exists");
        assert!(load(&root, &lib, r"..\Default.zip", false).is_err() && load(&root, &lib, "notes.txt", false).is_err());
        assert_eq!(load(&root, &lib, "%100 Story.zip", false), Ok("%100 Story".into()));
        let loaded = root.join(r"%100 Story\saves").join(SLOT).join(r"SARC0015~f3\v8\0");
        assert_eq!(std::fs::read_to_string(loaded).unwrap(), "progress");
        assert!(!root.join(INCOMING).exists(), "the unpack folder is gone");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn profile_errors_come_in_kiras_language() {
        use crate::lang::{english, file_error, within};
        assert_eq!(english(|| check_name(" ").unwrap_err()), "Give the profile a name.");
        assert_eq!(
            within("de", || check_name("a.").unwrap_err()),
            "Ein Profilname darf nicht mit einem Punkt beginnen oder enden."
        );
        assert_eq!(within("de", || check_name("CON").unwrap_err()), "Windows erlaubt „CON“ nicht als Ordnernamen.");
        let write = |code| within(code, || file_error("err.write", Path::new(r"C:\x.ini"), "denied"));
        assert_eq!(write("en"), r"Could not write C:\x.ini: denied");
        assert_eq!(write("de"), r"C:\x.ini konnte nicht geschrieben werden: denied");
        let missing = within("de", || existing(Path::new(r"C:\no-such-kira-root"), "Nope").unwrap_err());
        assert_eq!(missing, "Es gibt kein Speicherprofil „Nope“.");
    }
}
