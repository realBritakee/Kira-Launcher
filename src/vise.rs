//! VISE (letilav0/VISE, MIT), the mod loader most mods for these runtimes need: an `xinput1_4.dll`
//! beside the runtime's program that loads `vise_core.dll`, `plugins\` (.asi), `scripts\` (.luau)
//! and `mods\`. Kira installs, updates, switches off and removes it from VISE's own GitHub release,
//! by the rules of VISE's `docs/launcher-integration.md` (read 2026-12-09, release v0.3.2):
//!
//! - the Windows bundle `VISE-Runner-Bundle-<version>-windows-x64.zip` is checked against its release
//!   digest and its own `SHA256SUMS.txt`; entries with `..`, rooted paths, drive letters or links are refused;
//! - an upgrade overwrites VISE's own files (proxy, core, manifest, `profiles\`, `tools\`, bundled plugins)
//!   and never touches `vise.ini`, the menu and mouse settings, third-party plugins or the player's scripts
//!   and mods (a starter script is replaced only while the player has not changed it);
//! - off is `xinput1_4.dll` -> `xinput1_4.dll.off`; a foreign `xinput1_4.dll` is never overwritten, it
//!   goes to `xinput1_4.dll.pre-vise.bak`;
//! - Kira writes `vise-kira.txt` (what it wrote, with checksums), so Remove deletes exactly that and
//!   keeps every file the player changed.
//!
//! The folder is the runtime program's folder (`runtimes::exe(id)` parent: `bin\` for CNF).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::lang::{file_error, tr, trf};
use crate::runtimes::Release;

/// VISE's release list and the Windows bundle's name (one `*` for the version).
pub const API: &str = "https://api.github.com/repos/letilav0/VISE/releases?per_page=10";
pub const PAGE: &str = "github.com/letilav0/VISE/releases";
pub const ASSET: &str = "VISE-Runner-Bundle-*-windows-x64.zip";

const SUMS: &str = "SHA256SUMS.txt";
const PROXY: &str = "xinput1_4.dll";
const PROXY_OFF: &str = "xinput1_4.dll.off";
const PROXY_BAK: &str = "xinput1_4.dll.pre-vise.bak";
const CORE: &str = "vise_core.dll";
const MANIFEST: &str = "vise-bundle.json";
/// What Kira wrote: one `<sha256>  <path>` line per file.
const RECORD: &str = "vise-kira.txt";
const LOG: &str = "vise.log";
/// The player's settings: never overwritten on an upgrade.
const KEPT_ALWAYS: [&str; 3] = ["vise.ini", "plugins/vise-menu-settings.json", "plugins/vise-mnk.ini"];
/// What the bundle brings that goes into the runtime's folder (its installer and readme do not).
const TOP_FILES: [&str; 4] = [PROXY, CORE, MANIFEST, "vise.ini"];
const TOP_DIRS: [&str; 4] = ["profiles", "plugins", "scripts", "tools"];
/// Everything of VISE that sits in the runtime's folder, for [`carry_over`].
const OWN: [&str; 13] =
    [PROXY, PROXY_OFF, PROXY_BAK, CORE, MANIFEST, RECORD, "vise.ini", LOG, "profiles", "plugins", "scripts", "mods", "tools"];

/// One line of `SHA256SUMS.txt`.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub hash: String,
    pub path: String,
}

/// `vise-bundle.json`, the part Kira reads.
#[derive(Debug, Default, Deserialize)]
pub struct Manifest {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub bundled_plugins: Vec<String>,
    #[serde(default)]
    pub preserved_user_files: Vec<String>,
}

/// VISE in a runtime's folder.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Installed {
    /// From `vise-bundle.json`; none when the file is missing.
    pub version: Option<String>,
    /// VISE's `xinput1_4.dll` is in place (off: `xinput1_4.dll.off`).
    pub enabled: bool,
    /// Another plugin loader's DLL beside the program (ViceASI's `dinput8.dll`, `winmm.dll` or
    /// `version.dll`): plugins would load twice. Empty when none is found.
    pub others: Vec<String>,
}

/// The DLL names ViceASI installs under (its README, release v1.1.0).
const OTHER_LOADERS: [&str; 3] = ["dinput8.dll", "winmm.dll", "version.dll"];
/// Written in the loader's own file, or in the `ViceASI.ini` that names it.
const OTHER_LOADER_MARK: &str = "ViceASI";
/// How much of a DLL is read when looking for the mark.
const MARK_READ: u64 = 8 * 1024 * 1024;

fn carries_mark(file: &Path) -> bool {
    use std::io::Read;
    let Ok(open) = std::fs::File::open(file) else { return false };
    let mut bytes = Vec::new();
    if open.take(MARK_READ).read_to_end(&mut bytes).is_err() {
        return false;
    }
    let ascii = OTHER_LOADER_MARK.as_bytes();
    let wide: Vec<u8> = OTHER_LOADER_MARK.encode_utf16().flat_map(u16::to_le_bytes).collect();
    [ascii, &wide[..]].iter().any(|mark| bytes.windows(mark.len()).any(|w| w == *mark))
}

/// ViceASI's DLLs beside the program in `target`: a `ViceASI.ini` there names them all, else a DLL
/// counts when its bytes carry the loader's name. A `winmm.dll` of any other mod is left alone.
pub fn other_loaders(target: &Path) -> Vec<String> {
    let ini = target.join("ViceASI.ini").is_file();
    let found = |name: &str| {
        let file = target.join(name);
        file.is_file() && (ini || carries_mark(&file))
    };
    OTHER_LOADERS.into_iter().filter(|name| found(name)).map(str::to_owned).collect()
}

fn hash(file: &Path) -> Result<String, String> {
    crate::update::sha256(file).map(|h| h.to_ascii_lowercase())
}

/// `path` is a safe relative path inside a bundle: slashes only, no `..`, no root or drive letter.
pub fn safe_rel(path: &str) -> Result<(), String> {
    let bad = path.is_empty()
        || path.contains('\\')
        || path.contains(':')
        || path.starts_with('/')
        || path.split('/').any(|part| part.is_empty() || part == "." || part == "..");
    if bad {
        return Err(trf("vise.err.path", &[("path", &path)]));
    }
    Ok(())
}

/// The entries of a `SHA256SUMS.txt` (`<64 hex>  <path>`).
pub fn parse_sums(text: &str) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (hash, rest) = line.split_once(char::is_whitespace).ok_or_else(|| trf("vise.err.sums.line", &[("file", &SUMS), ("line", &line)]))?;
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(trf("vise.err.sums.hash", &[("file", &SUMS), ("line", &line)]));
        }
        let path = rest.trim_start().trim_start_matches('*');
        safe_rel(path)?;
        out.push(Entry { hash: hash.to_ascii_lowercase(), path: path.to_owned() });
    }
    if out.is_empty() {
        return Err(trf("vise.err.sums.empty", &[("file", &SUMS)]));
    }
    Ok(out)
}

pub(crate) fn is_link(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const REPARSE_POINT: u32 = 0x400; // symbolic links and junctions
    meta.file_type().is_symlink() || meta.file_attributes() & REPARSE_POINT != 0
}

pub fn check_no_links(dir: &Path) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| file_error("err.read", dir, e))?;
    for path in entries.flatten().map(|e| e.path()) {
        let meta = std::fs::symlink_metadata(&path).map_err(|e| file_error("err.read", &path, e))?;
        if is_link(&meta) {
            return Err(trf("vise.err.link", &[("path", &path.display())]));
        }
        if meta.is_dir() {
            check_no_links(&path)?;
        }
    }
    Ok(())
}

fn read_manifest(file: &Path) -> Option<Manifest> {
    let text = std::fs::read_to_string(file).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

/// An unpacked bundle checked: no links, every listed file there and equal to its checksum, and the
/// proxy, core and manifest among them.
pub fn verify_bundle(root: &Path) -> Result<(Vec<Entry>, Manifest), String> {
    check_no_links(root)?;
    let text = std::fs::read_to_string(root.join(SUMS)).map_err(|e| trf("vise.err.no.sums", &[("file", &SUMS), ("error", &e)]))?;
    let entries = parse_sums(&text)?;
    for needed in [PROXY, CORE, MANIFEST] {
        if !entries.iter().any(|e| e.path == needed) {
            return Err(trf("vise.err.incomplete", &[("file", &SUMS), ("needed", &needed)]));
        }
    }
    for e in &entries {
        let file = root.join(&e.path);
        let meta = std::fs::symlink_metadata(&file).map_err(|_| trf("vise.err.lacks", &[("path", &e.path)]))?;
        if !meta.is_file() || is_link(&meta) {
            return Err(trf("vise.err.not.plain", &[("path", &e.path)]));
        }
        if hash(&file)? != e.hash {
            return Err(trf("vise.err.checksum", &[("path", &e.path)]));
        }
    }
    let manifest = read_manifest(&root.join(MANIFEST)).ok_or_else(|| trf("vise.err.manifest", &[("file", &MANIFEST)]))?;
    Ok((entries, manifest))
}

fn load_record(target: &Path) -> BTreeMap<String, String> {
    let text = std::fs::read_to_string(target.join(RECORD)).unwrap_or_default();
    text.lines().filter_map(|l| l.split_once("  ")).map(|(h, p)| (p.to_owned(), h.to_owned())).collect()
}

fn save_record(target: &Path, record: &BTreeMap<String, String>) -> Result<(), String> {
    let text: String = record.iter().map(|(p, h)| format!("{h}  {p}\n")).collect();
    let file = target.join(RECORD);
    std::fs::write(&file, text).map_err(|e| file_error("err.write", &file, e))
}

/// `xinput1_4.dll` in `target` is VISE's: its checksum is the one Kira wrote, or (VISE installed by
/// hand or by another launcher) `vise_core.dll` is there.
fn proxy_is_ours(target: &Path, record: &BTreeMap<String, String>) -> bool {
    let proxy = target.join(PROXY);
    match record.get(PROXY) {
        Some(want) => hash(&proxy).is_ok_and(|got| got == *want),
        None => target.join(CORE).is_file(),
    }
}

/// VISE in `target`, when its core is there.
pub fn installed(target: &Path) -> Option<Installed> {
    if !target.join(CORE).is_file() {
        return None;
    }
    let version = read_manifest(&target.join(MANIFEST)).map(|m| m.version).filter(|v| !v.is_empty());
    let enabled = target.join(PROXY).is_file() && proxy_is_ours(target, &load_record(target));
    Some(Installed { version, enabled, others: other_loaders(target) })
}

/// Every file of VISE's own in `target` (what Kira wrote, the manifest's bundled plugins and the
/// settings VISE keeps), as slash paths: the Mods page does not list these as "found in the folders".
pub fn own_files(target: &Path) -> std::collections::BTreeSet<String> {
    let mut own: std::collections::BTreeSet<String> = load_record(target).into_keys().collect();
    own.extend(read_manifest(&target.join(MANIFEST)).map(|m| m.bundled_plugins).unwrap_or_default());
    own.extend(KEPT_ALWAYS.iter().map(|p| (*p).to_owned()));
    own
}

/// Puts a foreign `xinput1_4.dll` aside as `xinput1_4.dll.pre-vise.bak`.
fn back_up_foreign(target: &Path) -> Result<(), String> {
    let bak = target.join(PROXY_BAK);
    if bak.exists() {
        return Err(trf("vise.err.two.proxies", &[("proxy", &PROXY), ("bak", &PROXY_BAK)]));
    }
    std::fs::rename(target.join(PROXY), &bak).map_err(|e| trf("vise.err.keep.proxy", &[("proxy", &PROXY), ("bak", &PROXY_BAK), ("error", &e)]))
}

/// The file name VISE's proxy gets: `xinput1_4.dll`, or `xinput1_4.dll.off` while VISE is switched off.
/// A foreign `xinput1_4.dll` is put aside first (never overwritten).
fn prepare_proxy(target: &Path, record: &BTreeMap<String, String>) -> Result<&'static str, String> {
    let (on, off) = (target.join(PROXY), target.join(PROXY_OFF));
    let foreign = on.is_file() && !proxy_is_ours(target, record);
    if off.is_file() && (!on.is_file() || foreign) {
        return Ok(PROXY_OFF); // upgraded while off: it stays off
    }
    if foreign {
        back_up_foreign(target)?;
    }
    Ok(PROXY)
}

/// VISE's own files, replaced on every upgrade.
fn overwrites(path: &str, manifest: &Manifest) -> bool {
    [PROXY, CORE, MANIFEST].contains(&path)
        || path.starts_with("profiles/")
        || path.starts_with("tools/")
        || manifest.bundled_plugins.iter().any(|p| p == path)
}

/// The bundle's file goes into the runtime's folder at all (not its installer or readme).
fn installs(path: &str) -> bool {
    let top = path.split('/').next().unwrap_or("");
    if path.contains('/') { TOP_DIRS.contains(&top) || top == "mods" } else { TOP_FILES.contains(&top) }
}

/// `dest` is written for bundle entry `e`: new, or one of VISE's own files, or a starter file the player never changed.
fn should_write(e: &Entry, dest: &Path, manifest: &Manifest, old: &BTreeMap<String, String>) -> Result<bool, String> {
    if !dest.exists() {
        return Ok(true);
    }
    if KEPT_ALWAYS.contains(&e.path.as_str()) || manifest.preserved_user_files.contains(&e.path) {
        return Ok(false);
    }
    if overwrites(&e.path, manifest) {
        return Ok(true);
    }
    let Some(was) = old.get(&e.path) else { return Ok(false) };
    Ok(hash(dest)? == *was)
}

/// Copies `from` to `to` through a `.kira-new` file, so a failure never leaves half a file.
pub fn put(from: &Path, to: &Path) -> Result<(), String> {
    let name = to.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let fail = |e: std::io::Error| file_error("err.write.game", Path::new(&name), e);
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(fail)?;
    }
    let tmp = to.with_file_name(format!("{name}.kira-new"));
    if let Err(e) = std::fs::copy(from, &tmp).and_then(|_| std::fs::rename(&tmp, to)) {
        let _ = std::fs::remove_file(&tmp);
        return Err(fail(e));
    }
    Ok(())
}

/// Installs or upgrades a checked bundle ([`verify_bundle`]) in `target`. The proxy comes last, so a
/// failure in between never leaves a proxy without its core.
pub fn install_into(root: &Path, entries: &[Entry], manifest: &Manifest, target: &Path) -> Result<Installed, String> {
    let old = load_record(target);
    let proxy = prepare_proxy(target, &old)?;
    let mut record = old.clone();
    let mut order: Vec<&Entry> = entries.iter().filter(|e| installs(&e.path)).collect();
    order.sort_by_key(|e| e.path == PROXY);
    for e in order {
        let dest = target.join(if e.path == PROXY { proxy } else { e.path.as_str() });
        if !should_write(e, &dest, manifest, &old)? {
            continue;
        }
        put(&root.join(&e.path), &dest)?;
        record.insert(e.path.clone(), e.hash.clone());
    }
    let stream = target.join("mods").join("stream");
    std::fs::create_dir_all(&stream).map_err(|e| file_error("err.create", &stream, e))?;
    save_record(target, &record)?;
    installed(target).ok_or_else(|| tr("vise.err.no.core"))
}

/// Switches VISE on or off by the proxy's name. A foreign `xinput1_4.dll` that appeared while VISE was
/// off goes to `xinput1_4.dll.pre-vise.bak` before VISE comes back.
pub fn set_enabled(target: &Path, on: bool) -> Result<(), String> {
    if installed(target).is_none() {
        return Err(tr("vise.err.not.installed"));
    }
    let (proxy, off) = (target.join(PROXY), target.join(PROXY_OFF));
    let record = load_record(target);
    let rename = |from: &Path, to: &Path| std::fs::rename(from, to).map_err(|e| file_error("err.rename.game", from, e));
    if on {
        if proxy.is_file() {
            if proxy_is_ours(target, &record) {
                return Ok(());
            }
            back_up_foreign(target)?;
        }
        if !off.is_file() {
            return Err(trf("vise.err.proxy.missing", &[("proxy", &PROXY)]));
        }
        return rename(&off, &proxy);
    }
    if !proxy.is_file() {
        return Ok(()); // already off
    }
    if !proxy_is_ours(target, &record) {
        return Err(trf("vise.err.proxy.foreign", &[("proxy", &PROXY)]));
    }
    rename(&proxy, &off)
}

fn remove_one(path: &Path) -> Result<(), String> {
    std::fs::remove_file(path).map_err(|e| file_error("err.remove.game", path, e))
}

/// Removes empty folders below `dir` and `dir` itself when it ends up empty.
fn prune(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for path in entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
        prune(&path);
    }
    let _ = std::fs::remove_dir(dir); // fails while something is in it: that stays
}

/// Removes what Kira wrote (`vise-kira.txt`) and keeps every file the player changed; the names of the
/// kept files come back. Without that record (VISE put there by hand) only the proxy, the core, the manifest
/// and the manifest's bundled plugins go. A backed-up foreign `xinput1_4.dll` comes back.
pub fn remove(target: &Path) -> Result<Vec<String>, String> {
    if installed(target).is_none() && !target.join(PROXY_OFF).is_file() {
        return Err(tr("vise.err.not.installed"));
    }
    let record = load_record(target);
    let mut planned: Vec<(String, Option<String>)> = record.into_iter().map(|(p, h)| (p, Some(h))).collect();
    if planned.is_empty() {
        let plugins = read_manifest(&target.join(MANIFEST)).map(|m| m.bundled_plugins).unwrap_or_default();
        planned = [PROXY, CORE, MANIFEST].iter().map(|p| (*p).to_owned()).chain(plugins).map(|p| (p, None)).collect();
    }
    let mut kept = Vec::new();
    for (path, want) in planned {
        if safe_rel(&path).is_err() {
            continue; // a record Kira did not write
        }
        let names: &[&str] = if path == PROXY { &[PROXY, PROXY_OFF] } else { &[path.as_str()] };
        for name in names {
            let file = target.join(name);
            if !file.is_file() {
                continue;
            }
            if let Some(want) = &want
                && hash(&file)? != *want
            {
                kept.push(path.clone());
                continue;
            }
            remove_one(&file)?;
        }
    }
    for own in [RECORD, LOG] {
        let file = target.join(own);
        if file.is_file() {
            remove_one(&file)?;
        }
    }
    let (proxy, bak) = (target.join(PROXY), target.join(PROXY_BAK));
    if bak.is_file() && !proxy.exists() {
        std::fs::rename(&bak, &proxy).map_err(|e| trf("vise.err.put.back", &[("proxy", &PROXY), ("error", &e)]))?;
    }
    for dir in TOP_DIRS.iter().copied().chain(["mods"]) {
        prune(&target.join(dir));
    }
    Ok(kept)
}

/// A runtime update swaps the whole folder (`package::put_in_place`): VISE's files and the player's
/// plugins, scripts and mods in `old_bin` move into `new_bin`. The names that could not be moved.
pub fn carry_over(old_bin: &Path, new_bin: &Path) -> Vec<String> {
    let mut left = Vec::new();
    for name in OWN {
        let (from, to) = (old_bin.join(name), new_bin.join(name));
        if !from.exists() {
            continue;
        }
        if to.is_dir() {
            let _ = std::fs::remove_dir(&to); // an empty folder the package brought; a full one stays
        } else if to.is_file() {
            let _ = std::fs::remove_file(&to);
        }
        if std::fs::rename(&from, &to).is_err() {
            left.push(format!("bin\\{name}"));
        }
    }
    left
}

/// "Start once without mods": the folder whose VISE was switched off for one run (a file in Kira's home).
const PAUSED: &str = "vise-paused.txt";

/// Switches VISE in `target` off for one run and notes it in `home`, so [`restore_paused`] can switch it
/// on again (also after Kira was closed while the game ran). Nothing happens, and `false` comes back,
/// when VISE is not installed or already off.
pub fn pause_once(home: &Path, target: &Path) -> Result<bool, String> {
    if !installed(target).is_some_and(|i| i.enabled) {
        return Ok(false);
    }
    set_enabled(target, false)?;
    let note = home.join(PAUSED);
    let written = std::fs::create_dir_all(home).and_then(|()| std::fs::write(&note, target.to_string_lossy().as_bytes()));
    if let Err(e) = written {
        let _ = set_enabled(target, true); // no note, no way back: do not leave it off
        return Err(file_error("err.write", &note, e));
    }
    Ok(true)
}

/// A run without mods is over: VISE goes on again. `false` when nothing was paused.
pub fn restore_paused(home: &Path) -> Result<bool, String> {
    let note = home.join(PAUSED);
    let Ok(text) = std::fs::read_to_string(&note) else { return Ok(false) };
    let target = PathBuf::from(text.trim());
    if installed(&target).is_some_and(|i| !i.enabled) {
        set_enabled(&target, true)?; // the note stays when this fails, so the next try finds it
    }
    let _ = std::fs::remove_file(&note);
    Ok(true)
}

/// A run without mods is waiting for its end (a cheap check for the poll).
pub fn paused(home: &Path) -> bool {
    home.join(PAUSED).is_file()
}

/// What `vise.log` says about the last start (README of VISE: after a start it holds
/// `matched target image: build='1.0.2.1'` and `loaded plugin 'vise-menu.asi'`). The wording of a
/// problem is not documented: the last line that says error or failed is shown as it is.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct LogSummary {
    pub found: bool,
    pub matched: bool,
    pub plugins: Vec<String>,
    pub problem: Option<String>,
}

pub fn parse_log(text: &str) -> LogSummary {
    let mut log = LogSummary { found: true, ..LogSummary::default() };
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        if lower.contains("matched target image") { // i18n: reads vise.log
            log.matched = true;
        }
        if let Some(at) = line.find("loaded plugin '") { // i18n: reads vise.log
            let rest = &line[at + "loaded plugin '".len()..]; // i18n: reads vise.log
            if let Some(name) = rest.split('\'').next().filter(|n| !n.is_empty() && !log.plugins.iter().any(|p| p == n)) {
                log.plugins.push(name.to_owned());
            }
        }
        // A real start logs "plugin directory load complete: loaded=5, failed=0": that is no problem.
        let failed = lower.contains("failed") && !lower.contains("failed=0");
        if lower.contains("[error]") || lower.contains("[warn") || failed {
            log.problem = Some(line.trim().chars().take(160).collect());
        }
    }
    log
}

/// The summary of `vise.log` in `target` (the last 2 MB of it); `found: false` without a log.
pub fn log_summary(target: &Path) -> LogSummary {
    let Ok(bytes) = std::fs::read(target.join(LOG)) else { return LogSummary::default() };
    let tail = &bytes[bytes.len().saturating_sub(2 << 20)..];
    parse_log(&String::from_utf8_lossy(tail))
}

/// VISE's own sub-folder `which` (`plugins`, `scripts` or `mods`) in `target`.
pub fn folder(target: &Path, which: &str) -> Result<PathBuf, String> {
    if !["plugins", "scripts", "mods"].contains(&which) {
        return Err(trf("err.folder.unknown", &[("name", &which)]));
    }
    Ok(target.join(which))
}

/// The newest VISE release with a Windows bundle, and when GitHub's limit is used up until when.
pub fn newest(ask: bool) -> (Result<Release, String>, Option<u64>) {
    let fetched = crate::github::releases(API, PAGE, ask);
    let release = fetched.json.and_then(|json| crate::runtimes::parse_newest(&json, ASSET, false));
    (release, fetched.limited_until)
}

/// The release's version (its tag without the `v`).
pub fn version_of(release: &Release) -> &str {
    release.tag.trim_start_matches('v')
}

/// Downloads `release`, checks it and installs or upgrades VISE in `target`.
pub fn install_release(target: &Path, release: &Release) -> Result<Installed, String> {
    let work: PathBuf = crate::config::data_home().ok_or_else(|| tr("err.localappdata"))?.join(".download-vise");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| file_error("err.create", &work, e))?;
    let result = install_from(&work, target, release);
    let _ = std::fs::remove_dir_all(&work);
    result
}

fn install_from(work: &Path, target: &Path, release: &Release) -> Result<Installed, String> {
    let zip = work.join("bundle.zip");
    let out = crate::runtimes::curl().arg("--output").arg(&zip).arg(&release.url).output().map_err(|e| trf("err.curl", &[("error", &e)]))?;
    if !out.status.success() {
        let said = String::from_utf8_lossy(&out.stderr);
        return Err(crate::runtimes::curl_failed(&said, |said| trf("dl.failed", &[("error", &said)])));
    }
    crate::runtimes::check_download(&zip, release)?;
    let unpacked = work.join("unpacked");
    crate::runtimes::untar(&zip, &[], &unpacked)?;
    let root = crate::package::package_root(&unpacked, SUMS).ok_or_else(|| trf("vise.err.no.sums.short", &[("file", &SUMS)]))?;
    let (entries, manifest) = verify_bundle(&root)?;
    for program in [PROXY, CORE] {
        crate::runtimes::is_program(&root.join(program))?;
    }
    install_into(&root, &entries, &manifest, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A temporary folder that goes away with the test.
    struct Tmp(PathBuf);

    impl Tmp {
        fn new(name: &str) -> Tmp {
            let dir = std::env::temp_dir().join(format!("kira-launcher-vise-{name}-{}", std::process::id()));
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

    fn manifest_json(version: &str) -> String {
        format!(
            r#"{{"schema":"vise.bundle_manifest.v1","version":"{version}","platform":"windows-x64","bundled_plugins":["plugins/vise-menu.asi"],"preserved_user_files":["vise.ini","plugins/vise-menu-settings.json","plugins/vise-mnk.ini"]}}"#
        )
    }

    /// A bundle in `root` with a checksum list; `marker` tells two versions apart.
    fn bundle(root: &Path, version: &str, marker: &str) {
        let files = [
            (PROXY, format!("proxy-{marker}")),
            (CORE, format!("core-{marker}")),
            (MANIFEST, manifest_json(version)),
            ("vise.ini", "[vise]\n".to_owned()),
            ("plugins/vise-menu.asi", format!("menu-{marker}")),
            ("plugins/vise-menu-settings.json", "{}".to_owned()),
            ("scripts/hello.luau", format!("print('{marker}')")),
            ("profiles/1.0.2.1.json", format!("profile-{marker}")),
            ("Install-VISE.cmd", "@echo off".to_owned()),
            ("README.md", "readme".to_owned()),
        ];
        let mut sums = String::new();
        for (path, text) in &files {
            write(root, path, text);
            sums += &format!("{}  {path}\n", hash(&root.join(path)).unwrap());
        }
        write(root, SUMS, &sums);
    }

    fn install(root: &Path, target: &Path) -> Result<Installed, String> {
        let (entries, manifest) = verify_bundle(root)?;
        install_into(root, &entries, &manifest, target)
    }

    #[test]
    fn checksum_lines_are_read_and_bad_ones_refused() {
        let good = format!("{}  plugins/a.asi\n{} *vise.ini\n", "a".repeat(64), "B".repeat(64));
        let entries = parse_sums(&good).unwrap();
        assert_eq!(entries[0], Entry { hash: "a".repeat(64), path: "plugins/a.asi".into() });
        assert_eq!(entries[1].hash, "b".repeat(64));
        assert_eq!(entries[1].path, "vise.ini");
        assert!(parse_sums("abc  x").is_err());
        assert!(parse_sums("").is_err());
        assert!(parse_sums("nothing").is_err());
    }

    #[test]
    fn unsafe_paths_are_refused() {
        for bad in ["../x", "a/../x", "/x", "C:/x", "a\\b", "a//b", "./a", ""] {
            assert!(safe_rel(bad).is_err(), "{bad}");
        }
        assert!(safe_rel("plugins/vise-menu.asi").is_ok());
        let line = format!("{}  ../evil.dll", "a".repeat(64));
        assert!(parse_sums(&line).is_err());
    }

    #[test]
    fn a_good_bundle_passes_and_a_changed_file_fails() {
        let tmp = Tmp::new("verify");
        let root = tmp.dir("b");
        bundle(&root, "0.3.2", "a");
        let (entries, manifest) = verify_bundle(&root).unwrap();
        assert_eq!(manifest.version, "0.3.2");
        assert!(entries.iter().any(|e| e.path == PROXY));
        write(&root, CORE, "tampered");
        assert!(verify_bundle(&root).unwrap_err().contains("vise_core.dll"));
    }

    #[test]
    fn a_bundle_without_its_core_is_incomplete() {
        let tmp = Tmp::new("incomplete");
        let root = tmp.dir("b");
        bundle(&root, "0.3.2", "a");
        let sums = read(&root, SUMS).lines().filter(|l| !l.ends_with(CORE)).collect::<Vec<_>>().join("\n");
        write(&root, SUMS, &sums);
        assert!(verify_bundle(&root).unwrap_err().contains("incomplete"));
    }

    #[test]
    fn a_link_in_the_bundle_is_refused() {
        let tmp = Tmp::new("link");
        let root = tmp.dir("b");
        bundle(&root, "0.3.2", "a");
        let outside = tmp.dir("outside");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(root.join("mods"))
            .arg(&outside)
            .output()
            .is_ok_and(|o| o.status.success());
        if made {
            assert!(verify_bundle(&root).unwrap_err().contains("link"));
            let _ = std::fs::remove_dir(root.join("mods")); // the junction only, never what it points to
        }
    }

    #[test]
    fn a_second_plugin_loader_is_named_but_another_mods_dll_is_not() {
        let tmp = Tmp::new("others");
        let (ini, mark, wide, foreign, none) = (tmp.dir("ini"), tmp.dir("mark"), tmp.dir("wide"), tmp.dir("foreign"), tmp.dir("none"));
        write(&ini, "dinput8.dll", "any bytes");
        write(&ini, "ViceASI.ini", "[General]");
        write(&mark, "winmm.dll", "MZ..ViceASI loader..");
        let utf16: Vec<u8> = "ViceASI".encode_utf16().flat_map(u16::to_le_bytes).collect();
        std::fs::write(wide.join("version.dll"), [b"MZ".as_slice(), &utf16].concat()).unwrap();
        write(&foreign, "winmm.dll", "MZ..some other mod..");
        write(&foreign, "xinput1_4.dll", "ViceASI is only a word here");
        assert_eq!(other_loaders(&ini), ["dinput8.dll"], "the ini names the DLLs that are there");
        assert_eq!(other_loaders(&mark), ["winmm.dll"]);
        assert_eq!(other_loaders(&wide), ["version.dll"]);
        assert!(other_loaders(&foreign).is_empty(), "a foreign winmm.dll is not ViceASI");
        assert!(other_loaders(&none).is_empty());
        assert!(other_loaders(&tmp.dir("missing").join("nope")).is_empty());
    }

    #[test]
    fn installed_lists_the_second_loader() {
        let tmp = Tmp::new("others-installed");
        let (root, target) = (tmp.dir("b"), tmp.dir("bin"));
        bundle(&root, "0.3.2", "a");
        install(&root, &target).unwrap();
        write(&target, "winmm.dll", "ViceASI");
        assert_eq!(installed(&target).unwrap().others, ["winmm.dll"]);
    }

    #[test]
    fn a_fresh_install_writes_vises_files_and_a_record() {
        let tmp = Tmp::new("fresh");
        let (root, target) = (tmp.dir("b"), tmp.dir("bin"));
        bundle(&root, "0.3.2", "a");
        let got = install(&root, &target).unwrap();
        assert_eq!(got, Installed { version: Some("0.3.2".into()), enabled: true, others: vec![] });
        assert_eq!(read(&target, PROXY), "proxy-a");
        assert_eq!(read(&target, "plugins/vise-menu.asi"), "menu-a");
        assert!(target.join("mods").join("stream").is_dir());
        assert!(!target.join("Install-VISE.cmd").exists() && !target.join("README.md").exists());
        assert!(read(&target, RECORD).contains("  scripts/hello.luau"));
    }

    #[test]
    fn an_upgrade_keeps_what_the_player_made() {
        let tmp = Tmp::new("upgrade");
        let (one, two, target) = (tmp.dir("b1"), tmp.dir("b2"), tmp.dir("bin"));
        bundle(&one, "0.3.1", "a");
        bundle(&two, "0.3.2", "b");
        install(&one, &target).unwrap();
        write(&target, "vise.ini", "mine");
        write(&target, "plugins/vise-menu-settings.json", "{\"theme\":5}");
        write(&target, "plugins/third-party.asi", "theirs");
        write(&target, "scripts/own.luau", "own");
        write(&target, "mods/stream/x.zft", "asset");
        let got = install(&two, &target).unwrap();
        assert_eq!(got.version.as_deref(), Some("0.3.2"));
        assert_eq!(read(&target, "vise.ini"), "mine");
        assert_eq!(read(&target, "plugins/vise-menu-settings.json"), "{\"theme\":5}");
        assert_eq!(read(&target, "plugins/third-party.asi"), "theirs");
        assert_eq!(read(&target, "scripts/own.luau"), "own");
        assert_eq!(read(&target, "mods/stream/x.zft"), "asset");
        assert_eq!(read(&target, CORE), "core-b");
        assert_eq!(read(&target, "plugins/vise-menu.asi"), "menu-b");
        assert_eq!(read(&target, "profiles/1.0.2.1.json"), "profile-b");
        assert_eq!(read(&target, "scripts/hello.luau"), "print('b')", "a starter script the player did not change is updated");
    }

    #[test]
    fn a_starter_script_the_player_changed_stays() {
        let tmp = Tmp::new("edited");
        let (one, two, target) = (tmp.dir("b1"), tmp.dir("b2"), tmp.dir("bin"));
        bundle(&one, "0.3.1", "a");
        bundle(&two, "0.3.2", "b");
        install(&one, &target).unwrap();
        write(&target, "scripts/hello.luau", "my version");
        install(&two, &target).unwrap();
        assert_eq!(read(&target, "scripts/hello.luau"), "my version");
    }

    #[test]
    fn an_upgrade_while_off_stays_off() {
        let tmp = Tmp::new("off");
        let (one, two, target) = (tmp.dir("b1"), tmp.dir("b2"), tmp.dir("bin"));
        bundle(&one, "0.3.1", "a");
        bundle(&two, "0.3.2", "b");
        install(&one, &target).unwrap();
        set_enabled(&target, false).unwrap();
        assert!(!installed(&target).unwrap().enabled);
        let got = install(&two, &target).unwrap();
        assert!(!got.enabled && !target.join(PROXY).exists());
        assert_eq!(read(&target, PROXY_OFF), "proxy-b");
        set_enabled(&target, true).unwrap();
        assert_eq!(read(&target, PROXY), "proxy-b");
        assert!(installed(&target).unwrap().enabled);
    }

    #[test]
    fn a_foreign_proxy_is_kept_aside_never_overwritten() {
        let tmp = Tmp::new("foreign");
        let (root, target) = (tmp.dir("b"), tmp.dir("bin"));
        bundle(&root, "0.3.2", "a");
        write(&target, PROXY, "someone else's xinput");
        install(&root, &target).unwrap();
        assert_eq!(read(&target, PROXY_BAK), "someone else's xinput");
        assert_eq!(read(&target, PROXY), "proxy-a");
        let kept = remove(&target).unwrap();
        assert!(kept.is_empty());
        assert_eq!(read(&target, PROXY), "someone else's xinput", "Remove puts the other file back");
        assert!(!target.join(PROXY_BAK).exists());
    }

    #[test]
    fn a_second_foreign_proxy_stops_the_install_before_anything_is_written() {
        let tmp = Tmp::new("foreign2");
        let (root, target) = (tmp.dir("b"), tmp.dir("bin"));
        bundle(&root, "0.3.2", "a");
        write(&target, PROXY, "other");
        write(&target, PROXY_BAK, "older backup");
        let err = install(&root, &target).unwrap_err();
        assert!(err.contains("Move one of them away"), "{err}");
        assert_eq!(read(&target, PROXY), "other");
        assert!(!target.join(CORE).exists());
    }

    #[test]
    fn a_foreign_proxy_that_appears_while_off_goes_aside_when_vise_comes_back() {
        let tmp = Tmp::new("foreign3");
        let (root, target) = (tmp.dir("b"), tmp.dir("bin"));
        bundle(&root, "0.3.2", "a");
        install(&root, &target).unwrap();
        set_enabled(&target, false).unwrap();
        write(&target, PROXY, "dropped in while off");
        assert!(!installed(&target).unwrap().enabled);
        set_enabled(&target, true).unwrap();
        assert_eq!(read(&target, PROXY_BAK), "dropped in while off");
        assert_eq!(read(&target, PROXY), "proxy-a");
    }

    #[test]
    fn remove_deletes_vises_files_and_keeps_the_players() {
        let tmp = Tmp::new("remove");
        let (root, target) = (tmp.dir("b"), tmp.dir("bin"));
        bundle(&root, "0.3.2", "a");
        install(&root, &target).unwrap();
        write(&target, "plugins/third-party.asi", "theirs");
        write(&target, "scripts/hello.luau", "edited by the player");
        write(&target, LOG, "vise log");
        let kept = remove(&target).unwrap();
        assert_eq!(kept, vec!["scripts/hello.luau".to_owned()]);
        for gone in [PROXY, CORE, MANIFEST, RECORD, LOG, "plugins/vise-menu.asi", "profiles"] {
            assert!(!target.join(gone).exists(), "{gone}");
        }
        assert_eq!(read(&target, "plugins/third-party.asi"), "theirs");
        assert_eq!(read(&target, "scripts/hello.luau"), "edited by the player");
        assert!(installed(&target).is_none());
    }

    #[test]
    fn remove_without_a_record_takes_only_the_manifests_files() {
        let tmp = Tmp::new("manual");
        let target = tmp.dir("bin");
        for (path, text) in [(PROXY, "p"), (CORE, "c"), (MANIFEST, &manifest_json("0.3.1") as &str), ("plugins/vise-menu.asi", "m"), ("plugins/other.asi", "o"), ("vise.ini", "i")] {
            write(&target, path, text);
        }
        remove(&target).unwrap();
        assert!(!target.join(PROXY).exists() && !target.join(CORE).exists() && !target.join("plugins/vise-menu.asi").exists());
        assert!(target.join("plugins/other.asi").is_file() && target.join("vise.ini").is_file());
        assert!(remove(&target).is_err(), "nothing left to remove");
    }

    #[test]
    fn a_runtime_update_carries_vise_over() {
        let tmp = Tmp::new("carry");
        let (root, target, staged) = (tmp.dir("b"), tmp.dir("rt"), tmp.dir("staged"));
        bundle(&root, "0.3.2", "a");
        write(&target, "bin/larp.exe", "old larp");
        write(&target, "data/save.bin", "save");
        install(&root, &target.join("bin")).unwrap();
        write(&target, "bin/plugins/third-party.asi", "theirs");
        write(&target, "bin/scripts/own.luau", "own");
        write(&staged, "bin/larp.exe", "new larp");
        crate::package::put_in_place(&staged, &target).unwrap();
        let bin = target.join("bin");
        assert_eq!(read(&bin, "larp.exe"), "new larp");
        assert_eq!(read(&target, "data/save.bin"), "save");
        assert_eq!(installed(&bin), Some(Installed { version: Some("0.3.2".into()), enabled: true, others: vec![] }));
        assert_eq!(read(&bin, "plugins/third-party.asi"), "theirs");
        assert_eq!(read(&bin, "scripts/own.luau"), "own");
        assert!(!target.with_file_name("rt.old").exists());
    }

    #[test]
    fn a_run_without_mods_switches_vise_off_and_back_on() {
        let tmp = Tmp::new("pause");
        let (root, target, home) = (tmp.dir("b"), tmp.dir("bin"), tmp.dir("home"));
        bundle(&root, "0.3.2", "a");
        assert_eq!(pause_once(&home, &target), Ok(false), "nothing installed yet");
        install(&root, &target).unwrap();
        assert_eq!(pause_once(&home, &target), Ok(true));
        assert!(!installed(&target).unwrap().enabled && paused(&home));
        assert_eq!(restore_paused(&home), Ok(true));
        assert!(installed(&target).unwrap().enabled && !paused(&home));
        assert_eq!(restore_paused(&home), Ok(false), "nothing left to restore");
    }

    #[test]
    fn a_vise_the_player_switched_off_is_not_switched_on_by_a_run_without_mods() {
        let tmp = Tmp::new("pause-off");
        let (root, target, home) = (tmp.dir("b"), tmp.dir("bin"), tmp.dir("home"));
        bundle(&root, "0.3.2", "a");
        install(&root, &target).unwrap();
        set_enabled(&target, false).unwrap();
        assert_eq!(pause_once(&home, &target), Ok(false));
        assert!(!paused(&home) && !installed(&target).unwrap().enabled);
    }

    #[test]
    fn a_note_of_a_removed_vise_is_cleared_without_an_error() {
        let tmp = Tmp::new("pause-gone");
        let (target, home) = (tmp.dir("bin"), tmp.dir("home"));
        write(&home, PAUSED, &target.to_string_lossy());
        assert_eq!(restore_paused(&home), Ok(true));
        assert!(!paused(&home));
    }

    #[test]
    fn the_log_tells_what_loaded() {
        let text = "[vise] matched target image: build='1.0.2.1'\n[vise] loaded plugin 'vise-menu.asi'\n[vise] loaded plugin 'vise-luau.asi'\n[vise] loaded plugin 'vise-menu.asi'\n";
        let log = parse_log(text);
        assert!(log.found && log.matched && log.problem.is_none());
        assert_eq!(log.plugins, vec!["vise-menu.asi".to_owned(), "vise-luau.asi".to_owned()]);
        let bad = parse_log("[vise] Failed to open profile\n");
        assert!(bad.found && !bad.matched && bad.plugins.is_empty());
        assert_eq!(bad.problem.as_deref(), Some("[vise] Failed to open profile"));
        // Lines of a real start with VISE 0.3.2 (read 2026-12-09): a clean start has no problem.
        let real = "[INFO] matched target image: build='1.0.2.1' executable='game_scarlett_master.exe' base=0x00007FFCBE970000\n[INFO] loaded plugin 'hello.asi'\n[INFO] plugin directory load complete: loaded=5, failed=0\n";
        let clean = parse_log(real);
        assert!(clean.matched && clean.problem.is_none() && clean.plugins == vec!["hello.asi".to_owned()]);
        assert!(parse_log("[WARN] something odd\n").problem.is_some());
        assert!(parse_log("plugin directory load complete: loaded=3, failed=2\n").problem.is_some());
        let tmp = Tmp::new("log");
        assert_eq!(log_summary(&tmp.dir("none")), LogSummary::default());
        write(&tmp.0, LOG, text);
        assert_eq!(log_summary(&tmp.0).plugins.len(), 2);
    }

    #[test]
    fn only_vises_three_folders_can_be_opened() {
        let target = Path::new(r"C:\x\bin");
        assert_eq!(folder(target, "mods"), Ok(target.join("mods")));
        assert!(folder(target, "..").is_err() && folder(target, "profiles").is_err());
    }

    #[test]
    fn vise_errors_come_in_kiras_language() {
        let de = |f: &dyn Fn() -> Result<(), String>| crate::lang::within("de", f).unwrap_err();
        assert_eq!(de(&|| parse_sums(" ").map(drop)), "SHA256SUMS.txt ist leer.");
        assert_eq!(de(&|| safe_rel("../x")), "Das Paket nennt einen Pfad, den Kira nicht benutzt: ../x");
        let tmp = Tmp::new("german");
        assert_eq!(de(&|| set_enabled(&tmp.0, true)), "VISE ist hier nicht installiert.");
        assert_eq!(de(&|| folder(&tmp.0, "x").map(drop)), "Unbekannter Ordner „x“.");
        assert_eq!(crate::lang::english(|| set_enabled(&tmp.0, true)).unwrap_err(), "VISE is not installed here.");
    }

    /// Downloads VISE's real release (3.8 MB) into a test folder. Run by hand:
    /// `$env:LOCALAPPDATA='...\launcher\target\v1d'; cargo test --release -- --ignored --nocapture real_release`
    #[test]
    #[ignore]
    fn real_release_installs_updates_switches_and_goes() {
        let home = crate::config::kira_home().unwrap();
        let real = PathBuf::from(std::env::var("USERPROFILE").unwrap()).join(r"AppData\Local\kira");
        assert!(!home.to_string_lossy().eq_ignore_ascii_case(&real.to_string_lossy()), "LOCALAPPDATA must be a test folder");
        let (release, limited) = newest(true);
        let release = release.unwrap_or_else(|e| panic!("{e} (limited until {limited:?})"));
        println!("release {} {} bytes {}", release.tag, release.size, release.name);
        let tmp = Tmp::new("real");
        let target = tmp.dir("bin");
        write(&target, "plugins/third-party.asi", "theirs");
        let got = install_release(&target, &release).unwrap();
        println!("installed {got:?}");
        assert_eq!(got.version.as_deref(), Some(version_of(&release)));
        assert!(got.enabled);
        for file in [PROXY, CORE, MANIFEST, "vise.ini", "plugins/vise-menu.asi", "profiles", "mods/stream"] {
            assert!(target.join(file).exists(), "{file}");
        }
        println!("{}", std::fs::read_to_string(target.join(RECORD)).unwrap());
        let again = install_release(&target, &release).unwrap();
        assert_eq!(again, got, "a second install changes nothing");
        set_enabled(&target, false).unwrap();
        assert!(!installed(&target).unwrap().enabled && target.join(PROXY_OFF).is_file());
        set_enabled(&target, true).unwrap();
        assert!(installed(&target).unwrap().enabled);
        let kept = remove(&target).unwrap();
        println!("kept after remove: {kept:?}");
        assert!(installed(&target).is_none() && !target.join(PROXY).exists() && !target.join(PROXY_OFF).exists());
        assert_eq!(read(&target, "plugins/third-party.asi"), "theirs");
        let left: Vec<String> = std::fs::read_dir(&target).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        println!("left in the folder: {left:?}");
        assert!(!home.join(".download-vise").exists(), "the work folder is gone");
    }

    #[test]
    fn the_newest_release_is_found_by_the_windows_bundle() {
        let json = r#"[{"tag_name":"v0.3.2","published_at":"2026-12-09T00:57:17Z","assets":[
            {"name":"SHA256SUMS.txt","size":328,"browser_download_url":"https://x/sums"},
            {"name":"VISE-Developer-SDK-0.3.2-windows-x64.zip","size":1,"browser_download_url":"https://x/sdk"},
            {"name":"VISE-Linux-Runner-Bundle-0.3.2-linux-x64.tar.gz","size":1,"browser_download_url":"https://x/linux"},
            {"name":"VISE-Runner-Bundle-0.3.2-windows-x64.zip","size":3768827,"browser_download_url":"https://x/win","digest":"sha256:0041"}]}]"#;
        let release = crate::runtimes::parse_newest(json, ASSET, false).unwrap();
        assert_eq!(release.url, "https://x/win");
        assert_eq!(release.size, 3_768_827);
        assert_eq!(version_of(&release), "0.3.2");
    }
}
