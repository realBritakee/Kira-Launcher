//! A runtime from a zip (RU1): the player chooses a finished zip and Kira installs it as a runtime card.
//! An optional `kira-runtime.json` (format 1) names the runtime, its version, its program and its start
//! command; without it Kira takes the name and version from the zip's file name and finds the program and
//! start script as for an added build. It is stored as an added build (`added.rs`) with `zip` set, so its card,
//! start command, own-launcher tick, removal and PLAY entry are the ones of an added build. Nothing is
//! built from source here, nothing is downloaded, and there is no checksum (the file is local): Windows
//! Defender scans the unpacked zip, and Kira says before the install that the program is unchecked.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::added::{self, Added};
use crate::cnf_build::{Entry, entries};
use crate::lang::{file_error, tr, trf};
use crate::runtimes::{self, Shared, Status};
use crate::update::Phase;

/// The manifest's file name: at the zip's top or in its one top folder.
pub const MANIFEST: &str = "kira-runtime.json";
const MAX_MANIFEST: u64 = 64 * 1024;

/// `kira-runtime.json`, format 1.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Manifest {
    pub format: u32,
    /// `a-z`, `0-9` and `-`, 3 to 40 characters: the runtime's id is `zip-<id>`.
    pub id: String,
    pub name: String,
    pub version: String,
    /// The program, relative to the manifest's folder, an `.exe`.
    pub program: String,
    /// The start command as an added build's, with `{game}`, `{console}` and `{game_dir}`.
    #[serde(default)]
    pub start: Option<String>,
    #[serde(default)]
    pub own_launcher: Option<bool>,
}

/// What a chosen zip holds: its manifest and the folder inside the zip the runtime sits in.
#[derive(Clone, Debug, PartialEq)]
pub struct Peek {
    pub manifest: Manifest,
    /// "" at the top, else `<folder>/`.
    pub prefix: String,
    /// The zip has no `kira-runtime.json`: Kira made the manifest from the zip's names.
    pub plain: bool,
}

/// The runtime id a manifest id gets.
pub fn runtime_id(id: &str) -> String {
    added::id_of(&format!("zip/{id}"))
}

pub fn valid_id(id: &str) -> bool {
    let ok = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    (3..=40).contains(&id.len()) && id.chars().all(ok) && !id.starts_with('-') && !id.ends_with('-')
}

fn plain_text(text: &str, longest: usize) -> bool {
    let text = text.trim();
    !text.is_empty() && text.chars().count() <= longest && !text.chars().any(char::is_control)
}

/// The manifest in `text`, checked: format 1, a valid id, a name and version, and a program path that
/// stays inside the folder and ends in `.exe`.
pub fn parse(text: &str) -> Result<Manifest, String> {
    let mut m: Manifest = serde_json::from_str(text).map_err(|e| trf("zip.err.parse", &[("error", &e)]))?;
    if m.format != 1 {
        return Err(trf("zip.err.format", &[("format", &m.format)]));
    }
    if !valid_id(&m.id) {
        return Err(trf("zip.err.id", &[("id", &m.id)]));
    }
    if !plain_text(&m.name, 60) {
        return Err(tr("zip.err.name"));
    }
    if !plain_text(&m.version, 40) {
        return Err(tr("zip.err.version"));
    }
    m.name = m.name.trim().to_owned();
    m.version = m.version.trim().to_owned();
    let program_ok = added::inside(&m.program).is_some() && m.program.to_lowercase().ends_with(".exe");
    if !program_ok {
        return Err(trf("zip.err.program", &[("program", &m.program)]));
    }
    m.program = m.program.trim().replace('/', "\\");
    m.start = m.start.take().map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
    Ok(m)
}

/// A zip entry that stays inside the folder it is unpacked into.
fn safe_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('/') && !name.contains(':') && !name.split('/').any(|part| part == "..")
}

/// The folder of the manifest in `list` ("" or `<folder>/`), after every name was checked; `None`
/// without a manifest.
fn locate(list: &[Entry]) -> Result<Option<String>, String> {
    if let Some(bad) = list.iter().find(|e| !safe_name(&e.name)) {
        return Err(trf("zip.err.unsafe", &[("name", &bad.name)]));
    }
    fn one_folder(name: &str) -> Option<&str> {
        name.strip_suffix(MANIFEST).filter(|p| p.is_empty() || (p.ends_with('/') && p.matches('/').count() == 1))
    }
    Ok(list.iter().filter_map(|e| one_folder(&e.name)).min_by_key(|p| p.len()).map(str::to_owned))
}

/// A new folder name in the temp folder for one look into a zip.
fn scratch() -> PathBuf {
    static CALLS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let temp = std::env::temp_dir().join(format!("kira-zip-peek-{}-{call}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp);
    temp
}

/// What `zip` holds, without unpacking it all: its manifest, or what Kira reads from its names.
pub fn peek(zip: &Path) -> Result<Peek, String> {
    let bytes = std::fs::read(zip).map_err(|e| file_error("err.read", zip, e))?;
    let list = entries(&bytes)?;
    match locate(&list)? {
        Some(prefix) => with_manifest(zip, &list, prefix),
        None => without_manifest(zip, &list),
    }
}

/// Reads the manifest of `zip` and checks that its program is in the zip.
fn with_manifest(zip: &Path, list: &[Entry], prefix: String) -> Result<Peek, String> {
    let member = format!("{prefix}{MANIFEST}");
    let temp = scratch();
    let text = runtimes::untar(zip, &[member.as_str()], &temp).and_then(|()| {
        let file = temp.join(&member);
        let size = std::fs::metadata(&file).map_err(|e| file_error("err.read", &file, e))?.len();
        if size > MAX_MANIFEST {
            return Err(tr("zip.err.big"));
        }
        std::fs::read_to_string(&file).map_err(|e| file_error("err.read", &file, e))
    });
    let _ = std::fs::remove_dir_all(&temp);
    let manifest = parse(text?.trim_start_matches('\u{feff}'))?;
    let wanted = format!("{prefix}{}", manifest.program.replace('\\', "/")).to_lowercase();
    if !list.iter().any(|e| e.name.to_lowercase() == wanted) {
        return Err(trf("zip.err.no.program", &[("program", &manifest.program)]));
    }
    Ok(Peek { manifest, prefix, plain: false })
}

/// The one folder all of the zip's files sit in (`<folder>/`), else "".
fn top_folder(list: &[Entry]) -> String {
    let first = list.first().and_then(|e| e.name.split_once('/')).map(|(folder, _)| format!("{folder}/"));
    first.filter(|folder| list.iter().all(|e| e.name.starts_with(folder.as_str()))).unwrap_or_default()
}

/// A version's text at the start of `text`: digits, with `.` or `-` only between two digits.
fn version_length(text: &str) -> usize {
    let bytes = text.as_bytes();
    let digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);
    let mut end = 0;
    while digit(end) || (end > 0 && matches!(bytes.get(end), Some(b'.' | b'-')) && digit(end + 1)) {
        end += 1;
    }
    end
}

/// `GimzzyLarpV4.7` is ("GimzzyLarp", "4.7"): the file name's last `v1.2` or `-1.2`, and the name
/// without it. A browser's ` (2)` of a second download is dropped.
fn name_and_version(stem: &str) -> (String, Option<String>) {
    let separator = |c: char| matches!(c, '-' | '_' | ' ' | '.' | '(' | ')');
    let stem = match stem.rsplit_once(" (") {
        Some((name, n)) if n.strip_suffix(')').is_some_and(|n| n.parse::<u32>().is_ok()) => name,
        _ => stem,
    };
    let mut found: Option<(usize, usize, usize)> = None; // name's end, version's start and end
    let mut at = 0;
    while at < stem.len() {
        let length = version_length(&stem[at..]);
        if length == 0 {
            at += stem[at..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        let (start, end) = (at, at + length);
        at = end;
        let dotted = stem[start..end].contains('.') || stem[start..end].contains('-');
        if stem[end..].chars().next().is_some_and(|c| !separator(c)) {
            continue;
        }
        let before = &stem[..start];
        let cut = match before.strip_suffix(['v', 'V']) {
            Some(rest) if rest.is_empty() || rest.ends_with(separator) || before.ends_with('V') || dotted => Some(rest.len()),
            _ if before.ends_with(separator) && (dotted || end == stem.len()) => Some(start),
            _ => None,
        };
        if let Some(cut) = cut {
            found = Some((cut, start, end));
        }
    }
    let Some((cut, start, end)) = found else { return (stem.trim_matches(separator).to_owned(), None) };
    let parts = [stem[..cut].trim_matches(separator), stem[end..].trim_matches(separator)];
    let name = parts.iter().filter(|p| !p.is_empty()).copied().collect::<Vec<_>>().join("-");
    (name, Some(stem[start..end].to_owned()))
}

/// The runtime id of a zip without a manifest: the name's letters and digits, so `GIMZZY-larp` and
/// `GimzzyLarp` are the same runtime.
fn id_from(name: &str) -> String {
    let id: String = name.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).take(40).collect();
    if id.len() >= 3 { id } else { format!("runtime{id}") }
}

/// Reads a zip without a manifest: name and version from its file name (else the date of its newest
/// file), the program and the start command as for an added build.
fn without_manifest(zip: &Path, list: &[Entry]) -> Result<Peek, String> {
    let prefix = top_folder(list);
    let stem = zip.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let (mut name, version) = name_and_version(&stem);
    if name.is_empty() {
        name = if prefix.is_empty() { stem.clone() } else { prefix.trim_end_matches('/').to_owned() };
    }
    let name: String = name.chars().take(60).collect();
    let version = version.unwrap_or_else(|| list.iter().map(Entry::day).max().unwrap_or_default());
    let id = id_from(&name);
    let installed = added::find(&runtime_id(&id)).filter(|a| a.zip).map(|a| a.program).unwrap_or_default();
    let entry = Added { repo: format!("zip/{id}"), program: installed, ..Added::default() };
    let temp = scratch();
    let found = look_into(zip, list, &prefix, &entry, &temp);
    let _ = std::fs::remove_dir_all(&temp);
    let (program, start) = found?;
    let manifest = Manifest { format: 1, id, name, version, program, start: Some(start), own_launcher: None };
    Ok(Peek { manifest, prefix, plain: true })
}

/// The program and start command of a zip without a manifest. `temp` gets empty files with the zip's
/// program and script names, which is all the two guesses look at; only a `.ps1` start script is
/// unpacked, for the parameters it asks for.
fn look_into(zip: &Path, list: &[Entry], prefix: &str, entry: &Added, temp: &Path) -> Result<(String, String), String> {
    let tree = temp.join("tree");
    for found in list {
        let Some(name) = found.name.strip_prefix(prefix) else { continue };
        let lower = name.to_lowercase();
        if ![".exe", ".ps1", ".cmd", ".bat"].iter().any(|e| lower.ends_with(e)) {
            continue;
        }
        let path = tree.join(name);
        let folder = path.parent().unwrap_or(&tree);
        std::fs::create_dir_all(folder).map_err(|e| file_error("err.create", folder, e))?;
        std::fs::write(&path, b"").map_err(|e| file_error("err.write", &path, e))?;
    }
    let program = added::program_in(&tree, entry).map_err(|_| tr("zip.err.no.exe"))?;
    let maker = crate::gpu::maker();
    let script = added::play_script(&tree, maker).filter(|s| s.extension().is_some_and(|e| e.eq_ignore_ascii_case("ps1")));
    if let Some(script) = script {
        let member = format!("{prefix}{}", script.display().to_string().replace('\\', "/"));
        let unpacked = temp.join("script");
        runtimes::untar(zip, &[member.as_str()], &unpacked)?;
        let from = unpacked.join(&member);
        std::fs::copy(&from, tree.join(&script)).map_err(|e| file_error("err.copy", &from, e))?;
    }
    let program = program.display().to_string();
    let start = added::guess_for(&tree, &program, maker);
    Ok((program, start))
}

/// The version's numbers (`1.2.10` is 1, 2, 10), for comparing two versions.
fn numbers(version: &str) -> Vec<u64> {
    version.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).filter_map(|p| p.parse().ok()).collect()
}

/// `new` is a lower version than `old`; versions without numbers are never called older.
pub fn older(new: &str, old: &str) -> bool {
    let (mut a, mut b) = (numbers(new), numbers(old));
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let len = a.len().max(b.len());
    a.resize(len, 0);
    b.resize(len, 0);
    a < b
}

/// The runtime already installed under `peek`'s id, when the zip would update it.
pub fn installed_before(peek: &Peek) -> Option<Added> {
    added::find(&runtime_id(&peek.manifest.id)).filter(|a| a.zip)
}

/// Unpacks `zip` and puts it in `target`: checks the program, runs `scan` on the unpacked files and
/// writes `version.txt`. A first install moves in whole; an update copies over the old folder
/// (`added::place`). Whatever fails leaves `target` as it was.
fn unpack_into(zip: &Path, peek: &Peek, target: &Path, scan: &dyn Fn(&Path) -> Result<(), String>, note: &dyn Fn(&str)) -> Result<(), String> {
    let m = &peek.manifest;
    let work = target.with_file_name(format!(".download-{}", runtime_id(&m.id)));
    let _ = std::fs::remove_dir_all(&work);
    let result = (|| {
        let staged = work.join("build");
        note(&tr("rt.p.unpack"));
        runtimes::untar(zip, &[], &staged)?;
        let root = if peek.prefix.is_empty() { staged } else { staged.join(peek.prefix.trim_end_matches('/')) };
        let program = added::inside(&m.program).ok_or_else(|| trf("zip.err.program", &[("program", &m.program)]))?;
        if !root.join(&program).is_file() {
            return Err(trf("zip.err.no.program", &[("program", &m.program)]));
        }
        runtimes::is_program(&root.join(&program))?;
        note(&tr("rt.p.defender"));
        scan(&root)?;
        if let Some(start) = &m.start {
            added::command(&root, start, Path::new(r"C:\game\game.exe"), "series-x")?;
        }
        let version = root.join("version.txt");
        std::fs::write(&version, &m.version).map_err(|e| file_error("err.write", &version, e))?;
        note(&tr("rt.p.place"));
        added::place(&root, target)
    })();
    let _ = std::fs::remove_dir_all(&work);
    result
}

/// The entry `peek` makes: the player's own start command and tick of an earlier install stay.
fn entry_for(zip: &Path, peek: &Peek, before: Option<&Added>) -> Added {
    let m = &peek.manifest;
    Added {
        repo: format!("zip/{}", m.id),
        name: m.name.clone(),
        asset: zip.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        program: m.program.clone(),
        start: before.and_then(|b| b.start.clone()).or_else(|| m.start.clone()),
        test_releases: false,
        own_launcher: before.and_then(|b| b.own_launcher).or(m.own_launcher),
        zip: true,
        built: None,
        window: peek.plain,
    }
}

/// The runtime's status while it installs, so the Runtimes page shows its card and progress.
fn show(shared: &Shared, id: &str, entry: &Added, phase: Phase, note: Option<String>) {
    let mut list = shared.lock().unwrap_or_else(|e| e.into_inner());
    let mut status: Status = added::status(entry);
    status.phase = phase;
    status.note = note;
    match list.iter_mut().find(|s| s.added && s.id == id) {
        Some(slot) => {
            status.installed = slot.installed.clone().or(status.installed);
            *slot = status;
        }
        None => list.push(status),
    }
}

/// Installs the zip `peek` was read from (the player accepted the prompt) and returns the runtime's id.
pub fn install(shared: &Shared, zip: &Path, peek: &Peek) -> Result<String, String> {
    install_with(shared, zip, peek, &added::defender_scan)
}

fn install_with(shared: &Shared, zip: &Path, peek: &Peek, scan: &dyn Fn(&Path) -> Result<(), String>) -> Result<String, String> {
    let id = runtime_id(&peek.manifest.id);
    if added::find(&id).is_some_and(|a| !a.zip) {
        return Err(trf("zip.err.clash", &[("id", &peek.manifest.id)]));
    }
    let before = added::find(&id);
    let target = added::dir(&id).ok_or_else(|| tr("err.localappdata"))?;
    let entry = entry_for(zip, peek, before.as_ref());
    show(shared, &id, &entry, Phase::Installing, Some(tr("rt.p.unpack")));
    let note = |text: &str| show(shared, &id, &entry, Phase::Installing, Some(text.to_owned()));
    let done = unpack_into(zip, peek, &target, scan, &note).and_then(|()| {
        added::store(|list| match list.iter_mut().find(|a| a.repo == entry.repo) {
            Some(old) => *old = entry.clone(),
            None => list.push(entry.clone()),
        })
    });
    if let Err(e) = done {
        if before.is_some() {
            show(shared, &id, &entry, Phase::Failed, Some(e.clone()));
        } else {
            shared.lock().unwrap_or_else(|l| l.into_inner()).retain(|s| !(s.added && s.id == id));
        }
        return Err(e);
    }
    show(shared, &id, &entry, Phase::Checked, None);
    let adopted = added::adopt_guess(shared, &id);
    if let Some(i) = added::slot(shared, &id) {
        runtimes::set(shared, i, |s| s.note = adopted);
    }
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"{"format":1,"id":"my-runtime","name":"My runtime","version":"1.2.0","program":"bin/my.exe","start":"\"bin\\my.exe\" run \"{game}\""}"#;

    fn entry(name: &str) -> Entry {
        Entry::named(name)
    }

    #[test]
    fn a_good_manifest_is_read_and_cleaned() {
        let m = parse(GOOD).unwrap();
        assert_eq!((m.id.as_str(), m.name.as_str(), m.version.as_str()), ("my-runtime", "My runtime", "1.2.0"));
        assert_eq!(m.program, "bin\\my.exe", "forward slashes become backslashes");
        assert!(m.start.is_some());
        let plain = parse(r#"{"format":1,"id":"abc","name":" N ","version":" 1 ","program":"a.exe","start":"  "}"#).unwrap();
        assert_eq!((plain.name.as_str(), plain.version.as_str(), plain.start), ("N", "1", None));
    }

    #[test]
    fn a_bad_manifest_is_refused() {
        let with = |field: &str, value: &str| GOOD.replace(field, value);
        let cases: Vec<(String, &str)> = vec![
            ("{".to_owned(), "not json"),
            (r#"{"format":1}"#.to_owned(), "fields missing"),
            (with(r#""format":1"#, r#""format":2"#), "other format"),
            (with("my-runtime", "My_Runtime"), "id letters"),
            (with("my-runtime", "ab"), "id too short"),
            (with("my-runtime", "-abc"), "id starts with a dash"),
            (with(r#""name":"My runtime""#, r#""name":"""#), "no name"),
            (with(r#""version":"1.2.0""#, r#""version":"1\n2""#), "version with a line break"),
            (with("bin/my.exe", "../my.exe"), "program outside"),
            (with("bin/my.exe", "C:/my.exe"), "program with a drive"),
            (with("bin/my.exe", "bin/my.cmd"), "program is no exe"),
        ];
        for (bad, why) in cases {
            assert!(parse(&bad).is_err(), "{why}");
        }
    }

    #[test]
    fn the_manifest_is_found_at_the_top_or_one_folder_down_only() {
        let at = |names: &[&str]| locate(&names.iter().map(|n| entry(n)).collect::<Vec<_>>());
        assert_eq!(at(&["kira-runtime.json", "my.exe"]), Ok(Some(String::new())));
        assert_eq!(at(&["pack/kira-runtime.json", "pack/my.exe"]), Ok(Some("pack/".to_owned())));
        assert_eq!(at(&["pack/kira-runtime.json", "kira-runtime.json"]), Ok(Some(String::new())), "the top one wins");
        assert_eq!(at(&["a/b/kira-runtime.json"]), Ok(None), "two folders down is not looked at");
        assert_eq!(at(&["my.exe", "readme.txt"]), Ok(None));
        assert_eq!(at(&["xkira-runtime.json"]), Ok(None), "only the exact file name");
    }

    #[test]
    fn a_zip_with_a_path_out_of_its_folder_is_refused() {
        for name in ["../evil.exe", "a/../../evil.exe", "/abs.exe", "C:/abs.exe", "kira-runtime.json/../../x"] {
            let list = vec![entry("kira-runtime.json"), entry(name)];
            assert!(locate(&list).is_err(), "{name}");
        }
    }

    #[test]
    fn ids_follow_the_rule_and_the_runtime_id_has_a_prefix() {
        assert!(valid_id("abc") && valid_id("my-runtime-2") && valid_id(&"a".repeat(40)));
        assert!(!valid_id("ab") && !valid_id(&"a".repeat(41)) && !valid_id("A-b-c") && !valid_id("a b") && !valid_id("abc-"));
        assert_eq!(runtime_id("my-runtime"), "zip-my-runtime");
        assert!(runtimes::source(&runtime_id("darner")).is_none(), "a manifest id cannot be a built-in runtime");
    }

    #[test]
    fn a_lower_version_is_older_and_unclear_ones_never_are() {
        assert!(older("1.2.0", "1.10.0") && older("1.2", "1.2.1") && older("v0.9", "v1.0"));
        assert!(!older("1.10.0", "1.2.0") && !older("1.2", "1.2.0") && !older("2", "2"));
        assert!(!older("nightly", "1.0") && !older("1.0", "nightly"));
    }

    #[test]
    fn the_players_start_command_and_tick_stay_on_an_update() {
        let peek = Peek { manifest: parse(GOOD).unwrap(), prefix: String::new(), plain: false };
        let before = Added { repo: "zip/my-runtime".into(), start: Some("\"mine.exe\"".into()), own_launcher: Some(true), zip: true, ..Added::default() };
        let updated = entry_for(Path::new(r"C:\x\my.zip"), &peek, Some(&before));
        assert_eq!((updated.start.as_deref(), updated.own_launcher), (Some("\"mine.exe\""), Some(true)));
        let first = entry_for(Path::new(r"C:\x\my.zip"), &peek, None);
        assert_eq!(first.start, peek.manifest.start, "a first install takes the manifest's command");
        assert!(first.zip && first.repo == "zip/my-runtime" && first.asset == "my.zip");
    }

    #[test]
    fn an_old_runtimes_json_without_zip_still_loads() {
        let old: Added = serde_json::from_str(r#"{"repo":"a/b","name":"B"}"#).unwrap();
        assert!(!old.zip);
    }

    // The tests below pack real zips with Windows' own tar.exe, as the install unpacks them.
    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kira-zips-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn pack(dir: &Path, files: &[(&str, &[u8])]) -> PathBuf {
        let src = dir.join("src");
        for (name, bytes) in files {
            let path = src.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, bytes).unwrap();
        }
        let zip = dir.join("pack.zip");
        let names: Vec<&str> = files.iter().map(|(n, _)| *n).collect();
        let ok = runtimes::tar().arg("-a").arg("-cf").arg(&zip).arg("-C").arg(&src).args(&names).status().unwrap();
        assert!(ok.success());
        zip
    }

    fn manifest(version: &str) -> String {
        GOOD.replace("1.2.0", version).replace(r#","start":"\"bin\\my.exe\" run \"{game}\"""#, "")
    }

    const MZ: &[u8] = b"MZ program";

    #[test]
    fn a_zip_is_peeked_unpacked_and_updated_in_place() {
        let dir = temp("install");
        let m1 = manifest("1.0.0");
        let zip = pack(&dir, &[("pack/kira-runtime.json", m1.as_bytes()), ("pack/bin/my.exe", MZ), ("pack/data.txt", b"one")]);
        let peek = peek(&zip).unwrap();
        assert_eq!((peek.prefix.as_str(), peek.manifest.version.as_str()), ("pack/", "1.0.0"));
        let target = dir.join("runtimes").join("zip-my-runtime");
        let notes = std::cell::RefCell::new(Vec::new());
        unpack_into(&zip, &peek, &target, &|_| Ok(()), &|n| notes.borrow_mut().push(n.to_owned())).unwrap();
        assert!(target.join("bin").join("my.exe").is_file() && target.join("kira-runtime.json").is_file());
        assert_eq!(std::fs::read_to_string(target.join("version.txt")).unwrap(), "1.0.0");
        assert_eq!(notes.borrow().len(), 3, "unpack, scan and place are reported");
        assert!(!dir.join("runtimes").join(".download-zip-my-runtime").exists(), "the work folder is removed");

        // A file the runtime made itself stays, a changed file is replaced, the version moves on.
        std::fs::write(target.join("settings.ini"), "mine").unwrap();
        let m2 = manifest("1.1.0");
        let zip2 = pack(&temp("update"), &[("kira-runtime.json", m2.as_bytes()), ("bin/my.exe", MZ), ("data.txt", b"two")]);
        let peek2 = super::peek(&zip2).unwrap();
        unpack_into(&zip2, &peek2, &target, &|_| Ok(()), &|_| {}).unwrap();
        assert_eq!(std::fs::read_to_string(target.join("data.txt")).unwrap(), "two");
        assert_eq!(std::fs::read_to_string(target.join("settings.ini")).unwrap(), "mine");
        assert_eq!(std::fs::read_to_string(target.join("version.txt")).unwrap(), "1.1.0");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(temp("update"));
    }

    /// Run alone with LOCALAPPDATA pointing at a folder whose name holds `zips-real`, so Kira's real data
    /// is never touched: `$env:LOCALAPPDATA = '...\target\zips-real'; cargo test --release a_zip_installs -- --ignored`.
    #[test]
    #[ignore = "needs its own LOCALAPPDATA"]
    fn a_zip_installs_updates_and_is_removed_through_the_runtimes_list() {
        let home = std::env::var("LOCALAPPDATA").unwrap_or_default();
        assert!(home.contains("zips-real"), "LOCALAPPDATA must name a folder with zips-real in it: {home}");
        let dir = temp("through");
        let shared = runtimes::shared(&crate::config::Choices::default());
        let before = shared.lock().unwrap().len();
        let m1 = manifest("1.0.0");
        let zip = pack(&dir, &[("kira-runtime.json", m1.as_bytes()), ("bin/my.exe", MZ), ("data.txt", b"one")]);
        let p = peek(&zip).unwrap();
        assert!(installed_before(&p).is_none());
        let id = install_with(&shared, &zip, &p, &|_| Ok(())).unwrap();
        assert_eq!(id, "zip-my-runtime");
        {
            let list = shared.lock().unwrap();
            assert_eq!(list.len(), before + 1);
            let s = list.iter().find(|s| s.id == id).unwrap();
            assert!(s.added && s.zip && !s.feed && s.repo.is_none());
            assert_eq!((s.installed.as_deref(), s.name.as_str()), (Some("1.0.0"), "My runtime"));
            assert!(s.start.is_some(), "no start command in the manifest: Kira's guess is saved");
        }
        assert!(added::exe(&id).is_some());
        assert!(installed_before(&p).is_some());

        // The player's own start command stays on an update; the version moves on; the list has one entry.
        added::save_start(&shared, &id, "\"bin\\my.exe\" go \"{game}\"").unwrap();
        let m2 = manifest("1.1.0");
        let zip2 = pack(&temp("through2"), &[("kira-runtime.json", m2.as_bytes()), ("bin/my.exe", MZ), ("data.txt", b"two")]);
        let p2 = peek(&zip2).unwrap();
        install_with(&shared, &zip2, &p2, &|_| Ok(())).unwrap();
        let entry = added::find(&id).unwrap();
        assert_eq!(entry.start.as_deref(), Some("\"bin\\my.exe\" go \"{game}\""));
        assert_eq!(added::list().iter().filter(|a| a.zip).count(), 1);
        assert_eq!(added::installed_tag(&id).as_deref(), Some("1.1.0"));
        assert_eq!(shared.lock().unwrap().len(), before + 1);

        // A refused scan on an update keeps the old version and marks the card failed; a refused first install leaves no card.
        let m3 = manifest("1.2.0");
        let zip3 = pack(&temp("through3"), &[("kira-runtime.json", m3.as_bytes()), ("bin/my.exe", MZ)]);
        let p3 = peek(&zip3).unwrap();
        assert!(install_with(&shared, &zip3, &p3, &|_| Err("threat".into())).is_err());
        assert_eq!(added::installed_tag(&id).as_deref(), Some("1.1.0"));
        let other = GOOD.replace("my-runtime", "other-one").replace("1.2.0", "1.0.0").replace(r#","start":"\"bin\\my.exe\" run \"{game}\"""#, "");
        let zip4 = pack(&temp("through4"), &[("kira-runtime.json", other.as_bytes()), ("bin/my.exe", MZ)]);
        let p4 = peek(&zip4).unwrap();
        assert!(install_with(&shared, &zip4, &p4, &|_| Err("threat".into())).is_err());
        assert!(added::find("zip-other-one").is_none() && !shared.lock().unwrap().iter().any(|s| s.id == "zip-other-one"));

        // Removing it takes its folder and its entry.
        added::remove(&shared, &id).unwrap();
        assert!(added::find(&id).is_none() && !added::dir(&id).unwrap().exists());
        assert_eq!(shared.lock().unwrap().len(), before);
        for n in ["through", "through2", "through3", "through4"] {
            let _ = std::fs::remove_dir_all(temp(n));
        }
    }

    #[test]
    fn a_zip_without_the_manifest_or_the_program_is_refused() {
        let dir = temp("refuse");
        let none = pack(&dir, &[("readme.txt", b"x")]);
        assert_eq!(peek(&none), Err(tr("zip.err.no.exe")));
        let m = manifest("1.0.0");
        let no_exe = pack(&temp("refuse2"), &[("kira-runtime.json", m.as_bytes()), ("readme.txt", b"x")]);
        assert_eq!(peek(&no_exe), Err(trf("zip.err.no.program", &[("program", &"bin\\my.exe")])));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(temp("refuse2"));
    }

    #[test]
    fn name_and_version_come_from_the_file_name() {
        for (stem, name, version) in [
            ("GimzzyLarpV4.7", "GimzzyLarp", Some("4.7")),
            ("GIMZZY-larp-V4.5.1", "GIMZZY-larp", Some("4.5.1")),
            ("larp-amd-4.6 (2)", "larp-amd", Some("4.6")),
            ("tool-v1.3.0-amd", "tool-amd", Some("1.3.0")),
            ("my runtime 2", "my runtime", Some("2")),
            ("nightly-2026-12-13", "nightly", Some("2026-12-13")),
            ("GTA6-tool-v2", "GTA6-tool", Some("2")),
            ("tool-x64", "tool-x64", None),
            ("rev2", "rev2", None),
            ("my-runtime", "my-runtime", None),
        ] {
            assert_eq!(name_and_version(stem), (name.to_owned(), version.map(str::to_owned)), "{stem}");
        }
    }

    #[test]
    fn an_id_is_made_from_the_name_and_always_allowed() {
        assert_eq!(id_from("GIMZZY-larp"), id_from("GimzzyLarp"));
        for name in ["GimzzyLarp", "a", "", "日本", &"long name ".repeat(9)] {
            assert!(valid_id(&id_from(name)), "{name}: {}", id_from(name));
        }
    }

    #[test]
    fn a_zip_without_a_manifest_is_read_from_its_names() {
        let dir = temp("plain");
        let packed = pack(&dir, &[("Kira Test V1.2/bin/larp.exe", MZ), ("Kira Test V1.2/play.cmd", b"@echo off"), ("Kira Test V1.2/play-quick.cmd", b"@echo off")]);
        let zip = dir.join("KiraTestOnlyV1.2.zip");
        std::fs::rename(packed, &zip).unwrap();
        let p = peek(&zip).unwrap();
        assert!(p.plain);
        assert_eq!(p.prefix, "Kira Test V1.2/");
        let m = &p.manifest;
        assert_eq!((m.id.as_str(), m.name.as_str(), m.version.as_str()), ("kiratestonly", "KiraTestOnly", "1.2"));
        assert_eq!((m.program.as_str(), m.start.as_deref()), ("bin\\larp.exe", Some("\"play.cmd\"")));
        assert!(entry_for(&zip, &p, None).window, "its script opens in its own window");
        let target = dir.join("runtimes").join("zip-kiratestonly");
        unpack_into(&zip, &p, &target, &|_| Ok(()), &|_| {}).unwrap();
        assert!(target.join("play.cmd").is_file() && target.join("bin").join("larp.exe").is_file());
        assert_eq!(std::fs::read_to_string(target.join("version.txt")).unwrap(), "1.2");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_zip_without_a_version_takes_its_newest_files_day_and_a_script_its_parameters() {
        let dir = temp("plain-ps1");
        let script = b"param([string]$GameDir)";
        let zip = pack(&dir, &[("tool.exe", MZ), ("play.ps1", script)]);
        let p = peek(&zip).unwrap();
        assert_eq!(p.prefix, "");
        assert_eq!(p.manifest.start.as_deref(), Some("\"play.ps1\" -GameDir \"{game_dir}\""));
        let day = &p.manifest.version;
        assert!(day.len() == 10 && day.starts_with("20") && day.matches('-').count() == 2, "{day}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The zip the runtime template's `make-zip.ps1` makes installs: `KIRA_TEMPLATE_ZIP=<path> cargo test
    /// --release template_zip -- --ignored`.
    #[test]
    #[ignore = "needs a zip made by the template repository's scripts"]
    fn template_zip_is_read_and_unpacked() {
        let zip = PathBuf::from(std::env::var("KIRA_TEMPLATE_ZIP").expect("set KIRA_TEMPLATE_ZIP to the zip's path"));
        let dir = temp("template-zip");
        let target = dir.join("runtimes").join("zip-template");
        let p = peek(&zip).unwrap();
        assert_eq!(p.prefix, "");
        unpack_into(&zip, &p, &target, &|_| Ok(()), &|_| {}).unwrap();
        assert_eq!(std::fs::read_to_string(target.join("version.txt")).unwrap(), p.manifest.version);
        assert!(target.join(&p.manifest.program).is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_install_leaves_the_old_version_and_no_work_folder() {
        let dir = temp("fail");
        let target = dir.join("runtimes").join("zip-my-runtime");
        let m1 = manifest("1.0.0");
        let zip = pack(&dir, &[("kira-runtime.json", m1.as_bytes()), ("bin/my.exe", MZ)]);
        let good = peek(&zip).unwrap();
        unpack_into(&zip, &good, &target, &|_| Ok(()), &|_| {}).unwrap();

        // The scan finds something: nothing changes.
        let m2 = manifest("2.0.0");
        let found = pack(&temp("fail-scan"), &[("kira-runtime.json", m2.as_bytes()), ("bin/my.exe", MZ)]);
        let p = peek(&found).unwrap();
        assert_eq!(unpack_into(&found, &p, &target, &|_| Err("threat".into()), &|_| {}), Err("threat".to_owned()));
        assert_eq!(std::fs::read_to_string(target.join("version.txt")).unwrap(), "1.0.0");

        // The program is no Windows program.
        let text = pack(&temp("fail-text"), &[("kira-runtime.json", m2.as_bytes()), ("bin/my.exe", b"text")]);
        let p = peek(&text).unwrap();
        assert!(unpack_into(&text, &p, &target, &|_| Ok(()), &|_| {}).is_err());
        assert_eq!(std::fs::read_to_string(target.join("version.txt")).unwrap(), "1.0.0");

        // The manifest's start command names a file the zip does not have.
        let bad = GOOD.replace("1.2.0", "3.0.0").replace(r"bin\\my.exe", r"bin\\nothing.exe");
        let start = pack(&temp("fail-start"), &[("kira-runtime.json", bad.as_bytes()), ("bin/my.exe", MZ)]);
        let p = peek(&start).unwrap();
        assert!(unpack_into(&start, &p, &target, &|_| Ok(()), &|_| {}).is_err());
        assert_eq!(std::fs::read_to_string(target.join("version.txt")).unwrap(), "1.0.0");
        assert!(!dir.join("runtimes").join(".download-zip-my-runtime").exists());
        for n in ["fail-scan", "fail-text", "fail-start"] {
            let _ = std::fs::remove_dir_all(temp(n));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
