//! A larp fork built from source (GL2): a GitHub repository without a release whose package `larp`
//! sits in `apps/larp`. After one warning, Kira downloads the newest commit of the default branch,
//! builds it with the tools it uses for CNF Original (`cnf_build.rs`), puts the program, the shaders,
//! Microsoft's D3D12 runtime, SDL and AMD's FSR files together, has Windows Defender scan source and
//! result, and keeps it as an added build (`added.rs`). The fork's code is not reviewed: its build
//! scripts run on this PC, which the warning says.
//!
//! An update (GL3) is the newest commit built over the installed one. It asks again only when a build
//! script is new or changed since the last build.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::Serialize;

use crate::added::{self, Added, Built};
use crate::cnf_build::{Entry, entries};
use crate::lang::{file_error, tr, trf};
use crate::launch::Lines;
use crate::runtimes::{self, Release, Shared, Status};
use crate::update::Phase;

/// Free space a first build asks for, in GB (the toolchain, the crates and the compiled parts).
pub const NEED_GB: u64 = 8;

/// Faults the player is told about, `(owner/name, language key)`.
const KNOWN_FAULTS: [(&str, &str); 1] = [("PKMNPlatin/vodka-amd", "build.fault.framegen")];

/// The told fault of `repo`, in Kira's language.
pub fn fault(repo: &str) -> Option<String> {
    KNOWN_FAULTS.iter().find(|(r, _)| r.eq_ignore_ascii_case(repo)).map(|(_, key)| tr(key))
}

/// What a build of a repository would take.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Source {
    /// The newest commit of the default branch, its full id.
    pub commit: String,
    /// When that commit was made (GitHub's ISO time).
    pub date: String,
    pub need_gb: u64,
    pub fault: Option<String>,
}

/// The version a build of `commit` is named by.
pub fn version_of(commit: &str) -> String {
    commit.chars().take(7).collect()
}

fn valid_commit(commit: &str) -> bool {
    commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The newest commit in GitHub's commit list `json`: its id and time.
fn newest_commit(json: &str) -> Option<(String, String)> {
    let list: serde_json::Value = serde_json::from_str(json).ok()?;
    let first = list.get(0)?;
    let commit = first.get("sha")?.as_str()?.to_owned();
    let date = first.pointer("/commit/committer/date").and_then(|d| d.as_str()).unwrap_or_default().to_owned();
    valid_commit(&commit).then_some((commit, date))
}

/// The text of `path` at `commit`, `None` when the repository has no such file.
fn file_at(repo: &str, commit: &str, path: &str) -> Result<Option<String>, String> {
    let url = format!("https://raw.githubusercontent.com/{repo}/{commit}/{path}");
    let out = runtimes::curl().args(["--max-time", "30"]).arg(url).output().map_err(|e| trf("err.curl", &[("error", &e)]))?;
    if out.status.success() {
        return Ok(Some(String::from_utf8_lossy(&out.stdout).into_owned()));
    }
    let said = String::from_utf8_lossy(&out.stderr);
    if said.contains("404") {
        return Ok(None);
    }
    Err(runtimes::curl_failed(&said, |said| trf("dl.failed", &[("error", &said)])))
}

/// The program's name in `apps/larp/Cargo.toml`: its `[[bin]]`, else the package's; `None` when the
/// package is not `larp`.
fn bin_name(cargo_toml: &str) -> Option<String> {
    let mut section = "";
    let (mut package, mut bin) = (None, None);
    for line in cargo_toml.lines().map(str::trim) {
        if line.starts_with('[') {
            section = line;
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        if key.trim() != "name" {
            continue;
        }
        let value = value.trim().trim_matches('"').to_owned();
        match section {
            "[package]" => package = Some(value),
            "[[bin]]" => bin = bin.or(Some(value)),
            _ => {}
        }
    }
    let package = package.filter(|p| p == "larp")?;
    let name = bin.unwrap_or(package);
    let plain = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    plain.then_some(name)
}

/// The D3D12 runtime the program asks for (`apps/larp/src/agility.rs`, `D3D12SDKVersion`).
fn d3d12_asked(agility: &str) -> Option<u32> {
    let line = agility.lines().find(|l| l.contains("D3D12SDKVersion: u32"))?;
    line.split('=').nth(1)?.trim().trim_end_matches(';').parse().ok()
}

/// The D3D12 runtime Kira has (`1.620.2` is 620).
fn d3d12_have() -> Option<u32> {
    runtimes::D3D12_VERSION.split('.').nth(1)?.parse().ok()
}

/// GitHub's answer with `repo`'s newest commit; `fresh` asks even when one was kept a few minutes ago.
fn commits(repo: &str, fresh: bool) -> crate::github::Fetched {
    let api = format!("https://api.github.com/repos/{repo}/commits?per_page=1");
    crate::github::releases(&api, &format!("github.com/{repo}"), fresh)
}

/// Whether Kira can build `commit` of `repo`: package `larp`, and the D3D12 runtime Kira has.
fn buildable(repo: &str, commit: &str) -> Result<(), String> {
    let cargo = file_at(repo, commit, "apps/larp/Cargo.toml")?;
    if cargo.as_deref().and_then(bin_name).is_none() {
        return Err(trf("link.no.source", &[("repo", &repo)]));
    }
    let asked = file_at(repo, commit, "apps/larp/src/agility.rs")?.as_deref().and_then(d3d12_asked);
    if asked.is_some() && asked != d3d12_have() {
        return Err(trf("link.d3d12", &[("repo", &repo)]));
    }
    Ok(())
}

/// Looks whether Kira can build `repo` (asks GitHub). The error says why it cannot.
pub fn look(repo: &str) -> Result<Source, String> {
    let (commit, date) = newest_commit(&commits(repo, true).json?).ok_or_else(|| trf("link.no.source", &[("repo", &repo)]))?;
    buildable(repo, &commit)?;
    Ok(Source { commit, date, need_gb: NEED_GB, fault: fault(repo) })
}

fn source_url(repo: &str, commit: &str) -> String {
    format!("https://codeload.github.com/{repo}/zip/{commit}")
}

/// A commit as the Runtimes page's "newest release": its short id, its time and its source zip.
fn as_release(repo: &str, commit: &str, date: &str) -> Release {
    Release {
        tag: version_of(commit),
        published: date.to_owned(),
        url: source_url(repo, commit),
        size: 0,
        digest: None,
        name: String::new(),
        sums: Vec::new(),
    }
}

/// The full commit id a release made by [`as_release`] stands for.
fn commit_in(release: &Release) -> Option<&str> {
    release.url.rsplit('/').next().filter(|c| valid_commit(c))
}

/// Asks GitHub for the newest commit of built fork `a`, on its own thread.
pub fn check(shared: &Shared, a: &Added, fresh: bool) {
    let id = added::id_of(&a.repo);
    let Some(i) = added::slot(shared, &id) else { return };
    runtimes::set(shared, i, |s| {
        s.phase = Phase::Checking;
        s.note = None;
        s.limited_until = None;
    });
    let (shared, repo, built) = (shared.clone(), a.repo.clone(), a.built.clone().unwrap_or_default());
    std::thread::spawn(move || {
        let installed = added::installed_tag(&id);
        let fetched = commits(&repo, fresh);
        let newest = fetched.json.and_then(|json| newest_commit(&json).ok_or_else(|| trf("link.no.source", &[("repo", &repo)])));
        let Some(i) = added::slot(&shared, &id) else { return };
        runtimes::set(&shared, i, |s| {
            s.installed = installed;
            s.release = None;
            s.update = false;
            s.limited_until = fetched.limited_until;
            match newest {
                Ok((commit, date)) => {
                    s.update = s.installed.is_some() && commit != built.commit;
                    s.release = Some(as_release(&repo, &commit, &date));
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

/// The one top folder GitHub's source zip has (`name-<commit>/`), when it holds a larp workspace.
fn larp_prefix(list: &[Entry]) -> Option<String> {
    let first = list.first()?.name.split('/').next()?;
    let prefix = format!("{first}/");
    if !list.iter().all(|e| e.name.starts_with(&prefix) && !e.name.split('/').any(|part| part == "..") && !e.name.contains(':')) {
        return None;
    }
    let has = |name: &str| list.iter().any(|e| e.name == format!("{prefix}{name}"));
    (has("Cargo.toml") && has("rust-toolchain.toml") && has("apps/larp/Cargo.toml")).then_some(prefix)
}

/// The shaders the source lists as retired (`const RETIRED` in `retired_shaders.rs`): their files are
/// not shipped.
fn retired(source: &str) -> Vec<String> {
    let code: String = source.lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n");
    let Some(start) = code.find("const RETIRED:") else { return Vec::new() };
    let Some(list) = code[start..].split_once("= &[").and_then(|(_, rest)| rest.split_once("];")) else { return Vec::new() };
    list.0.split('"').skip(1).step_by(2).map(str::to_ascii_lowercase).collect()
}

/// `shader-replace\` from the build's output: each source in `shaders\replace` that is not retired,
/// its compiled file, its `.views` and `.interface`, and the `nvidia-od` variant where there is one.
/// Returns the number of compiled shaders; a missing one fails.
fn shaders(dir: &Path, into: &Path) -> Result<usize, String> {
    let sources = dir.join(r"shaders\replace");
    let built = dir.join(r"target\shader-replace");
    let skip = retired(&std::fs::read_to_string(dir.join(r"crates\larp-gpu\src\retired_shaders.rs")).unwrap_or_default());
    std::fs::create_dir_all(into).map_err(|e| file_error("err.create", into, e))?;
    let mut count = 0;
    for entry in std::fs::read_dir(&sources).map_err(|e| file_error("err.read", &sources, e))?.flatten() {
        let path = entry.path();
        let (Some(stem), Some(ext)) = (path.file_stem().and_then(|s| s.to_str()), path.extension().and_then(|x| x.to_str())) else { continue };
        if skip.contains(&stem.to_ascii_lowercase()) || !["hlsl", "views", "interface"].contains(&ext) {
            continue;
        }
        let name = format!("{stem}.{}", if ext == "hlsl" { "dxil" } else { ext });
        crate::cnf_build::copy(&built.join(&name), &into.join(&name))?;
        if ext != "hlsl" {
            continue;
        }
        count += 1;
        let variant = built.join("nvidia-od").join(&name);
        if variant.is_file() {
            let folder = into.join("nvidia-od");
            std::fs::create_dir_all(&folder).map_err(|e| file_error("err.create", &folder, e))?;
            crate::cnf_build::copy(&variant, &folder.join(&name))?;
        }
    }
    if count == 0 {
        return Err(trf("cnf.err.shaders", &[("compiled", &0), ("sources", &0), ("path", &built.display())]));
    }
    Ok(count)
}

/// `%LOCALAPPDATA%\kira\build`.
fn home() -> Result<PathBuf, String> {
    Ok(crate::config::data_home().ok_or_else(|| tr("err.localappdata"))?.join("build"))
}

/// Refuses a build that would run out of disk space.
fn enough_space(folder: &Path) -> Result<(), String> {
    let Some(free) = crate::datamove::free_space(folder) else { return Ok(()) };
    let gb = free / 1_000_000_000;
    if gb < NEED_GB {
        return Err(trf("build.err.space", &[("need", &NEED_GB), ("free", &gb)]));
    }
    Ok(())
}

/// The runtime's status while it builds, so the Runtimes page shows its card and progress. What the
/// last check found stays, so a stopped update can be started again.
fn show(shared: &Shared, id: &str, entry: &Added, phase: Phase, note: Option<String>) {
    let mut list = shared.lock().unwrap_or_else(|e| e.into_inner());
    let mut status: Status = added::status(entry);
    status.phase = phase;
    status.note = note;
    match list.iter_mut().find(|s| s.added && s.id == id) {
        Some(slot) => {
            status.installed = slot.installed.clone().or(status.installed);
            status.release = slot.release.clone();
            status.update = slot.update;
            *slot = status;
        }
        None => list.push(status),
    }
}

/// Starts the build of `repo` at `commit` (the player accepted the warning) on its own thread and
/// returns the runtime's id. The build's lines go into `lines`.
pub fn start(shared: &Shared, repo: &str, name: &str, commit: &str, lines: &Arc<Mutex<Lines>>) -> Result<String, String> {
    if !added::valid_repo(repo) || !valid_commit(commit) {
        return Err(trf("add.err.not.repo", &[("repo", &repo)]));
    }
    let id = added::id_of(repo);
    if runtimes::source(&id).is_some() || added::find(&id).is_some() {
        return Err(trf("add.err.added", &[("repo", &repo)]));
    }
    enough_space(&home()?)?;
    let name: String = name.trim().chars().take(60).collect();
    let entry = Added { repo: repo.to_owned(), name, ..Added::default() };
    let entry = Added { built: Some(Built::default()), ..entry };
    // The player accepted the warning about these scripts just now: no second question.
    run(shared, id.clone(), entry, commit.to_owned(), lines, |_| true);
    Ok(id)
}

/// Builds the newest checked commit of built fork `id` over the installed one. `ask` gets the build
/// scripts that are new or changed since the last build; `false` stops before any of them runs.
pub fn update(shared: &Shared, id: &str, lines: &Arc<Mutex<Lines>>, ask: impl Fn(&[String]) -> bool + Send + 'static) -> Result<(), String> {
    let entry = added::find(id).ok_or_else(|| tr("add.err.removed"))?;
    let release = added::slot(shared, id).and_then(|i| shared.lock().unwrap_or_else(|e| e.into_inner())[i].release.clone());
    let commit = release.as_ref().and_then(commit_in).ok_or_else(|| tr("rt.err.check.first"))?.to_owned();
    enough_space(&home()?)?;
    run(shared, id.to_owned(), entry, commit, lines, ask);
    Ok(())
}

/// The build on its own thread; the runtime's status says how it went.
fn run(shared: &Shared, id: String, entry: Added, commit: String, lines: &Arc<Mutex<Lines>>, ask: impl Fn(&[String]) -> bool + Send + 'static) {
    show(shared, &id, &entry, Phase::Installing, Some(tr("rt.p.unpack.src")));
    let (shared, lines) = (shared.clone(), lines.clone());
    std::thread::spawn(move || {
        let built = buildable(&entry.repo, &commit).and_then(|()| build_and_add(&shared, &id, &entry, &commit, &lines, &ask));
        match built {
            Ok(true) => done(&shared, &id),
            Ok(false) => show(&shared, &id, &entry, Phase::Checked, None),
            Err(e) => show(&shared, &id, &entry, Phase::Failed, Some(e)),
        }
    });
}

/// The card after a build: what is installed now, its start command and nothing left to update.
fn done(shared: &Shared, id: &str) {
    let adopted = added::adopt_guess(shared, id);
    let Some(a) = added::find(id) else { return };
    let now = added::status(&a);
    let Some(i) = added::slot(shared, id) else { return };
    runtimes::set(shared, i, |s| {
        let release = s.release.take();
        *s = Status { phase: Phase::Checked, release, note: adopted, ..now };
    });
}

/// The build scripts in `new` that the last build did not run as they are.
fn changed(old: &[(String, String)], new: &[(String, String)]) -> Vec<String> {
    new.iter().filter(|script| !old.contains(script)).map(|(name, _)| name.clone()).collect()
}

/// Puts a finished build into the list: a rebuild keeps the player's start command and choices.
fn keep(list: &mut Vec<Added>, new: Added) {
    match list.iter_mut().find(|a| a.repo == new.repo) {
        Some(a) => {
            a.program = new.program;
            a.built = new.built;
        }
        None => list.push(new),
    }
}

/// Downloads the source, builds it, puts the package in place and adds the entry. `false`: the player
/// refused the changed build scripts.
fn build_and_add(shared: &Shared, id: &str, entry: &Added, commit: &str, lines: &Arc<Mutex<Lines>>, ask: &dyn Fn(&[String]) -> bool) -> Result<bool, String> {
    let i = added::slot(shared, id).ok_or_else(|| tr("add.err.removed"))?;
    let target = added::dir(id).ok_or_else(|| tr("err.localappdata"))?;
    let job = home()?.join("fork").join(version_of(commit));
    let _ = std::fs::remove_dir_all(job.join("src"));
    std::fs::create_dir_all(&job).map_err(|e| file_error("err.create", &job, e))?;
    let zip = job.join("source.zip");
    let url = source_url(&entry.repo, commit);
    note(shared, i, &tr("build.p.source"));
    runtimes::download(shared, i, &url, &zip)?;
    let bytes = std::fs::read(&zip).map_err(|e| file_error("err.read", &zip, e))?;
    let prefix = larp_prefix(&entries(&bytes)?).ok_or_else(|| trf("link.no.source", &[("repo", &entry.repo)]))?;
    note(shared, i, &tr("rt.p.unpack.src"));
    let unpacked = job.join("unpacked");
    let _ = std::fs::remove_dir_all(&unpacked);
    runtimes::untar(&zip, &[], &unpacked)?;
    // GitHub names the top folder after the repository and the whole commit: too long for the C++ parts'
    // paths, so it gets a short name.
    let dir = job.join("src");
    let top = unpacked.join(prefix.trim_end_matches('/'));
    std::fs::rename(&top, &dir).map_err(|e| file_error("err.place", &dir, e))?;
    note(shared, i, &tr("rt.p.defender"));
    added::defender_scan(&dir)?;
    let scripts = scripts_of(&bytes, &dir, &prefix)?; // names from the zip, checksums from the files
    let new = changed(entry.built.as_ref().map_or(&[], |b| &b.scripts), &scripts);
    if !new.is_empty() && !ask(&new) {
        let _ = std::fs::remove_dir_all(&job);
        return Ok(false);
    }
    let (stage, bin) = package(shared, i, &dir, &job, &target, lines)?;
    write_notes(&stage, &entry.repo, commit, &bin, &scripts)?;
    note(shared, i, &tr("rt.p.defender.build"));
    added::defender_scan(&stage)?;
    note(shared, i, &tr("rt.p.place"));
    // Old shaders must not stay behind: the program reads every file in the folder.
    let _ = std::fs::remove_dir_all(target.join("shader-replace"));
    added::place(&stage, &target)?;
    let entry = Added {
        program: format!("{bin}.exe"),
        built: Some(Built { commit: commit.to_owned(), scripts }),
        ..entry.clone()
    };
    added::store(|list| keep(list, entry))?;
    let _ = std::fs::remove_dir_all(&job);
    Ok(true)
}

fn note(shared: &Shared, i: usize, text: &str) {
    runtimes::set(shared, i, |s| {
        s.phase = Phase::Installing;
        s.note = Some(text.to_owned());
    });
}

/// The source's build scripts with their checksums: a later update asks again only when one changed.
fn scripts_of(bytes: &[u8], dir: &Path, prefix: &str) -> Result<Vec<(String, String)>, String> {
    let names = crate::cnf_build::script_names(&entries(bytes)?, prefix);
    names.into_iter().map(|n| crate::update::sha256(&dir.join(&n)).map(|hash| (n, hash))).collect()
}

/// Builds the source in `dir` and puts the package together in `job\package`. Returns the folder and
/// the program's name (without `.exe`).
fn package(shared: &Shared, i: usize, dir: &Path, job: &Path, target: &Path, lines: &Arc<Mutex<Lines>>) -> Result<(PathBuf, String), String> {
    let cargo = dir.join(r"apps\larp\Cargo.toml");
    let cargo = std::fs::read_to_string(&cargo).map_err(|e| file_error("err.read", &cargo, e))?;
    let bin = bin_name(&cargo).ok_or_else(|| tr("add.err.no.program"))?;
    let tools = crate::build_tools::ensure(shared, i, lines)?;
    let (Some(rust), Some(dxc)) = (tools.rust, tools.dxc) else { return Err(tr("cnf.err.tool")) };
    note(shared, i, &tr("rt.p.rust.version"));
    crate::build_tools::toolchain(&rust, dir, lines)?;
    let downloads = home()?.join("downloads");
    let (sdl, nupkg) = crate::cnf_build::runtime_downloads(shared, i, &downloads)?;
    crate::cnf_build::cargo_build(shared, i, dir, &dxc, &rust, lines)?;
    let stage = job.join("package");
    let _ = std::fs::remove_dir_all(&stage);
    std::fs::create_dir_all(stage.join("D3D12")).map_err(|e| file_error("err.create", &stage, e))?;
    let exe = format!("{bin}.exe");
    crate::cnf_build::copy(&dir.join(r"target\release").join(&exe), &stage.join(&exe))?;
    runtimes::is_program(&stage.join(&exe))?;
    shaders(dir, &stage.join("shader-replace"))?;
    crate::cnf_build::runtime_files(&sdl, &nupkg, &job.join("extras"), &stage)?;
    runtimes::fsr_files(shared, i, &stage.join("fsr"), &target.join("fsr"))?;
    crate::cnf_build::copy(&dir.join("LICENSE"), &stage.join("LICENSE"))?;
    Ok((stage, bin))
}

/// `version.txt` (the short commit) and `BUILD.txt` (how it was made; English in every language).
fn write_notes(stage: &Path, repo: &str, commit: &str, bin: &str, scripts: &[(String, String)]) -> Result<(), String> {
    let write = |name: &str, text: String| {
        let file = stage.join(name);
        std::fs::write(&file, text).map_err(|e| file_error("err.write", &file, e))
    };
    write("version.txt", version_of(commit))?;
    let program = crate::update::sha256(&stage.join(format!("{bin}.exe")))?;
    let mut lines = vec![
        format!("Built by Kira from the source of github.com/{repo}."), // i18n: data
        format!("Commit: {commit}"), // i18n: data
        format!("Built: {} UTC, cargo build --release --locked -p larp, static C runtime", crate::profiles::stamp()), // i18n: data
        format!("{bin}.exe sha256: {program}"),
        "Build scripts that ran (not reviewed):".to_owned(), // i18n: data
    ];
    lines.extend(scripts.iter().map(|(n, h)| format!("  {n} {h}")));
    write("BUILD.txt", lines.join("\r\n") + "\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_program_is_named_by_the_bin_of_package_larp() {
        let vodka = "[package]\nname = \"larp\"\n\n[[bin]]\nname = \"vodka\"\npath = \"src/main.rs\"\n\n[dependencies]\nanyhow = \"1\"\n";
        assert_eq!(bin_name(vodka).as_deref(), Some("vodka"));
        assert_eq!(bin_name("[package]\nname = \"larp\"\n").as_deref(), Some("larp"));
        assert_eq!(bin_name("[package]\nname = \"other\"\n[[bin]]\nname = \"larp\"\n"), None);
        assert_eq!(bin_name("[package]\nname = \"larp\"\n[[bin]]\nname = \"../x\"\n"), None);
    }

    #[test]
    fn the_asked_d3d12_runtime_is_read() {
        assert_eq!(d3d12_asked("#[unsafe(no_mangle)]\npub static D3D12SDKVersion: u32 = 620;\n"), Some(620));
        assert_eq!(d3d12_asked("nothing"), None);
        assert_eq!(d3d12_have(), Some(620));
    }

    #[test]
    fn retired_shaders_are_read_without_their_comments() {
        let text = "/// x\nconst RETIRED: &[&str] = &[\n    // Issue \"#16\"\n    \"ADC5.mesh\",\n    \"6697.compute\", // \"no\"\n];\n";
        assert_eq!(retired(text), ["adc5.mesh", "6697.compute"]);
        assert!(retired("const OTHER: &[&str] = &[\"a\"];").is_empty());
    }

    #[test]
    fn shaders_are_taken_by_source_without_the_retired_ones() {
        let dir = std::env::temp_dir().join(format!("kira-fork-shaders-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let write = |path: &str| {
            let path = dir.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "x").unwrap();
        };
        for file in ["a.compute.hlsl", "a.compute.views", "b.mesh.hlsl", "README.md"] {
            write(&format!(r"shaders\replace\{file}"));
        }
        for file in ["a.compute.dxil", "a.compute.views", "b.mesh.dxil", "stale.pixel.dxil", r"nvidia-od\a.compute.dxil"] {
            write(&format!(r"target\shader-replace\{file}"));
        }
        std::fs::create_dir_all(dir.join(r"crates\larp-gpu\src")).unwrap();
        std::fs::write(dir.join(r"crates\larp-gpu\src\retired_shaders.rs"), "const RETIRED: &[&str] = &[\"b.mesh\"];").unwrap();
        let out = dir.join("out");
        assert_eq!(shaders(&dir, &out), Ok(1));
        assert!(out.join("a.compute.dxil").is_file() && out.join("a.compute.views").is_file());
        assert!(out.join(r"nvidia-od\a.compute.dxil").is_file());
        assert!(!out.join("b.mesh.dxil").exists() && !out.join("stale.pixel.dxil").exists());
        let _ = std::fs::remove_file(dir.join(r"target\shader-replace\a.compute.dxil"));
        assert!(shaders(&dir, &out).is_err(), "a source without its compiled file");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_github_source_zip_has_one_top_folder_with_the_workspace() {
        let list = |names: &[&str]| names.iter().map(|n| Entry::named(n)).collect::<Vec<_>>();
        let good = ["x-abc/", "x-abc/Cargo.toml", "x-abc/rust-toolchain.toml", "x-abc/apps/larp/Cargo.toml"];
        assert_eq!(larp_prefix(&list(&good)).as_deref(), Some("x-abc/"));
        assert_eq!(larp_prefix(&list(&good[..3])), None);
        assert_eq!(larp_prefix(&list(&[&good[..], &["other/a"]].concat())), None);
        assert_eq!(larp_prefix(&list(&[&good[..], &["x-abc/../a"]].concat())), None);
    }

    #[test]
    fn the_newest_commit_is_the_first_of_the_list() {
        let sha = "a".repeat(40);
        let json = format!(r#"[{{"sha":"{sha}","commit":{{"committer":{{"date":"2026-12-12T22:49:14Z"}}}}}}]"#);
        assert_eq!(newest_commit(&json), Some((sha.clone(), "2026-12-12T22:49:14Z".to_owned())));
        assert_eq!(newest_commit("[]"), None);
        assert_eq!(version_of(&sha), "aaaaaaa");
    }

    #[test]
    fn only_new_or_changed_build_scripts_are_asked_about() {
        let script = |name: &str, hash: &str| (name.to_owned(), hash.to_owned());
        let old = [script("build.rs", "1"), script("crates/a/build.rs", "2")];
        assert!(changed(&old, &old).is_empty());
        assert!(changed(&old, &old[..1]).is_empty(), "a script that is gone runs nothing");
        let new = [script("build.rs", "1"), script("crates/a/build.rs", "3"), script("crates/b/build.rs", "4")];
        assert_eq!(changed(&old, &new), ["crates/a/build.rs", "crates/b/build.rs"]);
    }

    #[test]
    fn a_rebuild_keeps_the_start_command_and_the_place_in_the_list() {
        let built = |commit: &str| Some(Built { commit: commit.to_owned(), scripts: Vec::new() });
        let entry = |repo: &str| Added { repo: repo.to_owned(), program: "old.exe".into(), built: built("a"), ..Added::default() };
        let mut list = vec![Added { start: Some("vodka.exe {game}".into()), own_launcher: Some(false), ..entry("x/one") }, entry("x/two")];
        keep(&mut list, Added { program: "new.exe".into(), built: built("b"), ..entry("x/one") });
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].start.as_deref(), Some("vodka.exe {game}"));
        assert_eq!((list[0].own_launcher, list[0].program.as_str(), &list[0].built), (Some(false), "new.exe", &built("b")));
    }

    #[test]
    fn a_checked_commit_keeps_its_full_id_for_the_update() {
        let sha = "b".repeat(40);
        let release = as_release("x/one", &sha, "2026-12-13T00:00:00Z");
        assert_eq!((release.tag.as_str(), commit_in(&release)), ("bbbbbbb", Some(sha.as_str())));
    }

    /// The real build of a fork (several minutes, several GB; needs the build tools). Run with
    /// LOCALAPPDATA pointing at a test folder:
    /// `$env:LOCALAPPDATA='C:\temp\kira-gl2'; $env:KIRA_FORK='PKMNPlatin/vodka-amd'; cargo test --release -- --ignored builds_a_real_fork --nocapture`
    #[test]
    #[ignore]
    fn builds_a_real_fork_and_adds_it() {
        let repo = std::env::var("KIRA_FORK").expect("KIRA_FORK names owner/name");
        let data = crate::config::data_home().unwrap();
        let real = PathBuf::from(std::env::var("USERPROFILE").unwrap()).join(r"AppData\Local\kira");
        assert!(!data.to_string_lossy().eq_ignore_ascii_case(&real.to_string_lossy()), "LOCALAPPDATA must be a test folder, not {}", data.display());
        let source = look(&repo).unwrap();
        println!("{source:?}");
        // An older commit leaves an update to try by hand in a test copy.
        let commit = std::env::var("KIRA_FORK_COMMIT").unwrap_or_else(|_| source.commit.clone());
        let shared = runtimes::shared(&crate::config::Choices::default());
        let lines = Arc::new(Mutex::new(Lines::default()));
        let id = start(&shared, &repo, "test", &commit, &lines).unwrap();
        let status = loop {
            std::thread::sleep(std::time::Duration::from_secs(5));
            let s = shared.lock().unwrap().iter().find(|s| s.id == id).unwrap().clone();
            if !matches!(s.phase, Phase::Installing | Phase::Downloading) {
                break s;
            }
        };
        let (log, _) = lines.lock().unwrap().since(0);
        assert!(matches!(status.phase, Phase::Checked), "{:?}: {:?}\n{}", status.phase, status.note, log.join("\n"));
        std::thread::sleep(std::time::Duration::from_secs(1)); // the start command is saved after the phase
        let target = added::dir(&id).unwrap();
        for file in ["version.txt", "BUILD.txt", "LICENSE", r"D3D12\D3D12Core.dll", "SDL3.dll", r"fsr\amd_fidelityfx_loader_dx12.dll"] {
            assert!(target.join(file).is_file(), "{file} is missing");
        }
        let a = added::find(&id).unwrap();
        println!("program {}, start {:?}", a.program, a.start);
        assert!(added::exe(&id).is_some());
        assert_eq!(added::installed_tag(&id), Some(version_of(&commit)));
        println!("{}", std::fs::read_to_string(target.join("BUILD.txt")).unwrap());
    }
}
