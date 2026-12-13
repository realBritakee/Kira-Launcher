//! CNF Original built inside Kira from its author's src.zip (C3). The author ("cnf" on
//! Fluxer) posts only the source; "Install from file" takes it, and Kira builds larp.exe with cargo, adds
//! SDL3.dll and Microsoft's D3D12Core.dll (both pinned by checksum), writes version.txt and BUILD.txt, has
//! Windows Defender scan the result and hands the folder to the normal package install (`runtimes.rs`).
//! Nothing of the author's prebuilt larp.zip is used.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};

use crate::build_tools::Rust;
use crate::lang::{file_error, tr, trf};
use crate::launch::Lines;
use crate::runtimes::{Shared, set};
use crate::update::Phase;

/// Build scripts read and found harmless (path in src.zip -> sha256): code that runs while building.
const REVIEWED: [(&str, &str); 3] = [
    ("apps/larp/build.rs", "d38e2002390dc89ee65ec6092ce23a4e297f890b9d932d63f03e8557685a7f93"), // 2026-12-06 00:18
    ("crates/larp-gpu/build.rs", "a4515273537285a89f800aa4c6b65181c13b8e4f5ea32eb286777cdc140a5aa9"), // 2026-12-06 00:18
    (".cargo/config.toml", "43a5878e8ca992af9e069b76f5e314fecbe2d55ecce610338cd6605d45609d5a"), // 2026-12-06 00:18
];

/// SDL 3.4.20: the SDL3.dll CNF AMD optimized ships; sha256 as GitHub publishes it.
const SDL_VERSION: &str = "3.4.20";
const SDL_URL: &str = "https://github.com/libsdl-org/SDL/releases/download/release-3.4.20/SDL3-3.4.20-win32-x64.zip";
const SDL_SHA256: &str = "368bed8b24e44ad9ea372990814f2343fcfb9e468abb7f8f4a3bc146c7304752";

/// One file in a zip: its name and the DOS date and time it carries (local time, as the zip stores it).
#[derive(Debug, PartialEq)]
pub struct Entry {
    pub name: String,
    date: u16,
    time: u16,
}

impl Entry {
    /// The day the zip carries for this file, as `2026-12-13`.
    pub fn day(&self) -> String {
        format!("{:04}-{:02}-{:02}", 1980 + (self.date >> 9), (self.date >> 5) & 15, self.date & 31)
    }
}

#[cfg(test)]
impl Entry {
    /// An entry with only a name, for tests that look at names.
    pub fn named(name: &str) -> Entry {
        Entry { name: name.to_owned(), date: 0, time: 0 }
    }
}

/// The entries of a zip, read from its central directory (no unpacking).
pub fn entries(bytes: &[u8]) -> Result<Vec<Entry>, String> {
    const END: &[u8] = b"PK\x05\x06";
    const FILE: &[u8] = b"PK\x01\x02";
    let bad = || tr("cnf.err.no.zip");
    let end = (0..bytes.len().saturating_sub(21)).rev().find(|&p| bytes[p..].starts_with(END)).ok_or_else(bad)?;
    let u16_at = |p: usize| bytes.get(p..p + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let u32_at = |p: usize| bytes.get(p..p + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let count = u16_at(end + 10).ok_or_else(bad)?;
    let mut at = u32_at(end + 16).ok_or_else(bad)? as usize;
    let mut list = Vec::with_capacity(count as usize);
    for _ in 0..count {
        if !bytes.get(at..).is_some_and(|b| b.starts_with(FILE)) {
            return Err(bad());
        }
        let (time, date) = (u16_at(at + 12).ok_or_else(bad)?, u16_at(at + 14).ok_or_else(bad)?);
        let name_len = u16_at(at + 28).ok_or_else(bad)? as usize;
        let extra = u16_at(at + 30).ok_or_else(bad)? as usize + u16_at(at + 32).ok_or_else(bad)? as usize;
        let name = bytes.get(at + 46..at + 46 + name_len).ok_or_else(bad)?;
        list.push(Entry { name: String::from_utf8_lossy(name).replace('\\', "/"), date, time });
        at += 46 + name_len + extra;
    }
    Ok(list)
}

/// The folder inside the zip that holds CNF's source (`.larp-root`, `Cargo.toml`, `rust-toolchain.toml`):
/// "" at the top, else `<folder>/`. `None`: no CNF source.
pub fn source_prefix(list: &[Entry]) -> Option<String> {
    let root = list.iter().find(|e| e.name == ".larp-root" || e.name.ends_with("/.larp-root"))?;
    let prefix = root.name.trim_end_matches(".larp-root").to_owned();
    let has = |name: &str| list.iter().any(|e| e.name == format!("{prefix}{name}"));
    (has("Cargo.toml") && has("rust-toolchain.toml") && has("apps/larp/Cargo.toml")).then_some(prefix)
}

/// `zip` is CNF's source (the author's src.zip), not a package Kira built before.
pub fn is_source(zip: &Path) -> bool {
    std::fs::read(zip).ok().and_then(|b| entries(&b).ok()).is_some_and(|list| source_prefix(&list).is_some())
}

/// The version name, from the newest file in the source: `cnf-YYYY.MM.DD.HHMM` (the same source always
/// gets the same name; there is no other version number).
pub fn version_name(list: &[Entry]) -> String {
    let newest = list.iter().map(|e| (e.date, e.time)).max().unwrap_or((0, 0));
    let (date, time) = newest;
    let (year, month, day) = (1980 + (date >> 9), (date >> 5) & 0xf, date & 0x1f);
    let (hour, minute) = (time >> 11, (time >> 5) & 0x3f);
    format!("cnf-{year:04}.{month:02}.{day:02}.{hour:02}{minute:02}")
}

/// The source's build scripts (relative paths inside the source): every `build.rs` and `.cargo/config.toml`.
pub(crate) fn script_names(list: &[Entry], prefix: &str) -> Vec<String> {
    let mut names: Vec<String> = list
        .iter()
        .filter_map(|e| e.name.strip_prefix(prefix))
        .filter(|n| *n == "build.rs" || n.ends_with("/build.rs") || *n == ".cargo/config.toml")
        .map(str::to_owned)
        .collect();
    names.sort();
    names
}

/// The build scripts whose checksum is not one Kira's author read (new or changed files).
pub fn unreviewed(found: &[(String, String)]) -> Vec<String> {
    found
        .iter()
        .filter(|(name, hash)| !REVIEWED.iter().any(|(n, h)| n == name && h.eq_ignore_ascii_case(hash)))
        .map(|(name, _)| name.clone())
        .collect()
}

/// The build scripts of `zip` not read before; empty: every one is a reviewed one.
pub fn changed_scripts(zip: &Path) -> Result<Vec<String>, String> {
    let bytes = std::fs::read(zip).map_err(|e| file_error("err.read", zip, e))?;
    let list = entries(&bytes)?;
    let prefix = source_prefix(&list).ok_or_else(|| tr("cnf.err.no.source"))?;
    let names = script_names(&list, &prefix);
    let temp = std::env::temp_dir().join(format!("kira-cnf-scripts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp);
    let members: Vec<String> = names.iter().map(|n| format!("{prefix}{n}")).collect();
    let refs: Vec<&str> = members.iter().map(String::as_str).collect();
    let result = crate::runtimes::untar(zip, &refs, &temp).and_then(|()| {
        let hashed: Result<Vec<_>, String> =
            names.iter().map(|n| Ok((n.clone(), crate::update::sha256(&temp.join(&prefix).join(n))?))).collect();
        Ok(unreviewed(&hashed?))
    });
    let _ = std::fs::remove_dir_all(&temp);
    result
}

/// Kira's build folder for CNF: `%LOCALAPPDATA%\kira\build\cnf` (`downloads\` is kept between builds).
fn home() -> Result<PathBuf, String> {
    Ok(crate::config::data_home().ok_or_else(|| tr("err.localappdata"))?.join("build").join("cnf"))
}

/// Builds `zip` into a package folder and returns it with the job folder to remove after the install.
pub fn build(shared: &Shared, i: usize, zip: &Path, lines: &Arc<Mutex<Lines>>) -> Result<(PathBuf, PathBuf), String> {
    let bytes = std::fs::read(zip).map_err(|e| file_error("err.read", zip, e))?;
    let list = entries(&bytes)?;
    let prefix = source_prefix(&list).ok_or_else(|| tr("cnf.err.no.source"))?;
    let version = version_name(&list);
    let hash = crate::update::sha256(zip)?;
    let job = home()?.join(&hash[..12]);
    let tools = crate::build_tools::ensure(shared, i, lines)?;
    let (Some(rust), Some(dxc)) = (tools.rust, tools.dxc) else { return Err(tr("cnf.err.tool")) };
    let src = job.join("src");
    note(shared, i, &tr("rt.p.unpack.src"));
    if !src.join(&prefix).join(".larp-root").is_file() {
        let _ = std::fs::remove_dir_all(&src);
        crate::runtimes::untar(zip, &[], &src)?;
    }
    let dir = src.join(&prefix);
    note(shared, i, &tr("rt.p.rust.version"));
    crate::build_tools::toolchain(&rust, &dir, lines)?;
    let downloads = home()?.join("downloads");
    let (sdl, nupkg) = runtime_downloads(shared, i, &downloads)?;
    cargo_build(shared, i, &dir, &dxc, &rust, lines)?;
    let stage = job.join("package");
    let shaders = new_package(&dir, &stage, &sdl, &nupkg)?;
    let scripts = script_names(&list, &prefix);
    write_notes(&dir, &stage, &rust, &version, &hash, &scripts, shaders)?;
    note(shared, i, &tr("rt.p.defender.build"));
    crate::added::defender_scan(&stage)?;
    Ok((stage, job))
}

fn note(shared: &Shared, i: usize, text: &str) {
    set(shared, i, |s| {
        s.phase = Phase::Installing;
        s.note = Some(text.to_owned());
    });
}

/// SDL's zip and Microsoft's D3D12 package in `downloads`, each fetched once and checked.
pub(crate) fn runtime_downloads(shared: &Shared, i: usize, downloads: &Path) -> Result<(PathBuf, PathBuf), String> {
    let sdl = downloads.join(format!("SDL3-{SDL_VERSION}-win32-x64.zip"));
    pinned(shared, i, &format!("SDL {SDL_VERSION}"), SDL_URL, &sdl, SDL_SHA256, crate::update::sha256)?;
    let nupkg = downloads.join(format!("microsoft.direct3d.d3d12.{}.nupkg", crate::runtimes::D3D12_VERSION));
    let what = trf("rt.p.d3d12", &[("version", &crate::runtimes::D3D12_VERSION)]);
    pinned(shared, i, &what, crate::runtimes::D3D12_PACKAGE, &nupkg, crate::runtimes::D3D12_PACKAGE_SHA512, crate::update::sha512)?;
    Ok((sdl, nupkg))
}

/// `SDL3.dll` and `D3D12\D3D12Core.dll` out of those two, into `into` (`D3D12\` is there).
pub(crate) fn runtime_files(sdl: &Path, nupkg: &Path, unpacked: &Path, into: &Path) -> Result<(), String> {
    let _ = std::fs::remove_dir_all(unpacked);
    crate::runtimes::untar(sdl, &["SDL3.dll"], unpacked)?;
    crate::runtimes::untar(nupkg, &[crate::runtimes::D3D12_CORE], unpacked)?;
    copy(&unpacked.join("SDL3.dll"), &into.join("SDL3.dll"))?;
    copy(&unpacked.join(crate::runtimes::D3D12_CORE), &into.join(r"D3D12\D3D12Core.dll"))?;
    let _ = std::fs::remove_dir_all(unpacked);
    Ok(())
}

/// `url` into `to` unless it is there with its checksum already (a cache between builds).
fn pinned(shared: &Shared, i: usize, what: &str, url: &str, to: &Path, want: &str, hash: crate::runtimes::Hasher) -> Result<(), String> {
    if crate::runtimes::has_hash(to, want, hash) {
        return Ok(());
    }
    crate::runtimes::fetch(shared, i, what, url, to, 0, Some((want, hash)))
}

/// `cargo build --release --locked -p larp` with a static C runtime (no MSVC DLLs beside larp.exe).
/// Its lines go into the log panel; the card counts the parts compiled.
pub(crate) fn cargo_build(shared: &Shared, i: usize, dir: &Path, dxc: &Path, rust: &Rust, lines: &Arc<Mutex<Lines>>) -> Result<(), String> {
    let parts = std::fs::read_to_string(dir.join("Cargo.lock")).map(|t| t.matches("[[package]]").count()).unwrap_or(0);
    note(shared, i, &tr("rt.p.cargo.start"));
    push(lines, format!("> cargo build --release --locked -p larp (in {})", dir.display())); // i18n: command
    // Nothing of the shell Kira was started from steers this build (a cargo run of Kira sets such variables).
    let mut child = crate::build_tools::rust_command(rust, "cargo")
        .args(["build", "--release", "--locked", "-p", "larp"])
        .current_dir(dir)
        .env("RUSTFLAGS", "-C target-feature=+crt-static")
        .env("DXC", dxc)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| trf("cnf.err.cargo.start", &[("error", &e)]))?;
    let out = child.stdout.take().map(|o| follow(o, lines.clone(), None));
    let progress = (shared.clone(), i, parts);
    let err = child.stderr.take().map(|e| follow(e, lines.clone(), Some(progress)));
    let status = child.wait().map_err(|e| trf("cnf.err.cargo.lost", &[("error", &e)]))?;
    for reader in [out, err].into_iter().flatten() {
        let _ = reader.join();
    }
    if !status.success() {
        return Err(tr("cnf.err.failed"));
    }
    Ok(())
}

/// Each line of `pipe` into the log; with `progress`, each "Compiling" line counts one part on the card.
fn follow(pipe: impl Read + Send + 'static, lines: Arc<Mutex<Lines>>, progress: Option<(Shared, usize, usize)>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut done = 0usize;
        for line in BufReader::new(pipe).lines().map_while(Result::ok) {
            if let Some((shared, i, parts)) = &progress
                && line.trim_start().starts_with("Compiling ") // i18n: cargo's own word
            {
                done += 1;
                let text = match *parts {
                    0 => trf("rt.p.cargo.parts", &[("count", &done)]),
                    total => trf("rt.p.cargo.of", &[("done", &done), ("total", &total)]),
                };
                note(shared, *i, &text);
            }
            push(&lines, line);
        }
    })
}

fn push(lines: &Arc<Mutex<Lines>>, line: String) {
    lines.lock().unwrap_or_else(|e| e.into_inner()).push(line);
}

/// The package folder: `bin\larp.exe`, `bin\shader-replace\`, `bin\D3D12\D3D12Core.dll`, `bin\SDL3.dll`,
/// LICENSE. Returns the number of compiled shaders (one per source, or the build is incomplete).
fn new_package(dir: &Path, stage: &Path, sdl: &Path, nupkg: &Path) -> Result<usize, String> {
    let _ = std::fs::remove_dir_all(stage);
    let bin = stage.join("bin");
    std::fs::create_dir_all(bin.join("D3D12")).map_err(|e| file_error("err.create", &bin, e))?;
    copy(&dir.join(r"target\release\larp.exe"), &bin.join("larp.exe"))?;
    let sources = count(&dir.join(r"shaders\replace"), "hlsl");
    let built = dir.join(r"target\shader-replace");
    let compiled = count(&built, "dxil");
    if compiled == 0 || compiled != sources {
        return Err(trf("cnf.err.shaders", &[("compiled", &compiled), ("sources", &sources), ("path", &built.display())]));
    }
    copy_tree(&built, &bin.join("shader-replace"))?;
    runtime_files(sdl, nupkg, &stage.with_file_name("extras"), &bin)?;
    copy(&dir.join("LICENSE"), &stage.join("LICENSE"))?;
    Ok(compiled)
}

fn count(folder: &Path, ext: &str) -> usize {
    std::fs::read_dir(folder).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == ext)).count()
}

pub(crate) fn copy(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::copy(from, to).map(drop).map_err(|e| file_error("err.copy", from, e))
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| file_error("err.create", to, e))?;
    for entry in std::fs::read_dir(from).map_err(|e| file_error("err.read", from, e))?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            copy_tree(&path, &to.join(entry.file_name()))?;
        } else {
            copy(&path, &to.join(entry.file_name()))?;
        }
    }
    Ok(())
}

/// version.txt (the name, then the source's checksum) and BUILD.txt (how it was made).
fn write_notes(dir: &Path, stage: &Path, rust: &Rust, version: &str, hash: &str, scripts: &[String], shaders: usize) -> Result<(), String> {
    let write = |name: &str, text: String| {
        let file = stage.join(name);
        std::fs::write(&file, text).map_err(|e| file_error("err.write", &file, e))
    };
    write("version.txt", format!("{version}\r\nsrc.zip sha256 {hash}\r\n"))?;
    let rust = crate::build_tools::rust_command(rust, "rustc")
        .arg("--version")
        .current_dir(dir)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default();
    let larp = crate::update::sha256(&stage.join(r"bin\larp.exe"))?;
    // BUILD.txt stays English in every language, as the package's other notes.
    let mut lines = vec![
        "CNF (larp) built by Kira from its author's src.zip.".to_owned(), // i18n: data
        format!("Version: {version} (the newest file in the source)"), // i18n: data
        format!("src.zip sha256: {hash}"),
        format!("Built: {} UTC with {rust}, cargo build --release --locked -p larp, static C runtime", crate::profiles::stamp()), // i18n: data
        format!("larp.exe sha256: {larp}"),
        format!("Replacement shaders: {shaders} (compiled by Microsoft's dxc)"), // i18n: data
        format!("SDL3.dll: SDL {SDL_VERSION}, {SDL_URL}"),
        format!("D3D12\\D3D12Core.dll: Agility SDK {}, {}", crate::runtimes::D3D12_VERSION, crate::runtimes::D3D12_PACKAGE),
        "Build scripts:".to_owned(), // i18n: data
    ];
    lines.extend(scripts.iter().map(|s| format!("  {s}")));
    lines.push("Nothing of the author's prebuilt larp.zip is in this package.".to_owned()); // i18n: data
    lines.push("License: GPL-3.0-or-later (LICENSE); the source is the src.zip named above.".to_owned()); // i18n: data
    write("BUILD.txt", lines.join("\r\n") + "\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, date: u16, time: u16) -> Entry {
        Entry { name: name.to_owned(), date, time }
    }

    /// A zip made by Windows' own tar.exe: its central directory names every file.
    #[test]
    fn the_central_directory_lists_every_file() {
        let dir = std::env::temp_dir().join(format!("kira-cnf-zip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("in").join("apps")).unwrap();
        std::fs::write(dir.join("in").join(".larp-root"), "").unwrap();
        std::fs::write(dir.join("in").join("apps").join("a.txt"), "a").unwrap();
        let zip = dir.join("t.zip");
        let ok = crate::runtimes::tar().arg("-a").arg("-cf").arg(&zip).arg("-C").arg(dir.join("in")).args([".larp-root", "apps"]).status().unwrap();
        assert!(ok.success());
        let list = entries(&std::fs::read(&zip).unwrap()).unwrap();
        let names: Vec<&str> = list.iter().map(|e| e.name.as_str()).collect();
        assert!(names.contains(&".larp-root") && names.contains(&"apps/a.txt"), "{names:?}");
        assert!(entries(b"no zip at all").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_source_is_told_apart_from_a_package() {
        let source = [entry(".larp-root", 0, 0), entry("Cargo.toml", 0, 0), entry("rust-toolchain.toml", 0, 0), entry("apps/larp/Cargo.toml", 0, 0)];
        assert_eq!(source_prefix(&source), Some(String::new()));
        let nested: Vec<Entry> = source.iter().map(|e| entry(&format!("src/{}", e.name), 0, 0)).collect();
        assert_eq!(source_prefix(&nested), Some("src/".to_owned()));
        let package = [entry("bin/larp.exe", 0, 0), entry("version.txt", 0, 0), entry("BUILD.txt", 0, 0)];
        assert_eq!(source_prefix(&package), None);
        assert_eq!(source_prefix(&source[..3]), None, "no apps/larp: no CNF source");
    }

    #[test]
    fn the_version_is_the_newest_file_date() {
        // 2026-12-05 18:12 and 2026-11-24 13:26 as DOS date and time.
        let dec5 = ((2026 - 1980) << 9) | (12 << 5) | 5;
        let nov24 = ((2026 - 1980) << 9) | (11 << 5) | 24;
        let list = [entry("a", nov24, (13 << 11) | (26 << 5)), entry("b", dec5, (18 << 11) | (12 << 5)), entry("c", dec5, 9 << 11)];
        assert_eq!(version_name(&list), "cnf-2026.12.05.1812");
    }

    /// The whole build and install of a real src.zip (several minutes, needs Rust, MSVC and dxc). Run with
    /// LOCALAPPDATA pointing at a test folder so the player's own Kira stays untouched:
    /// `$env:LOCALAPPDATA='C:\temp\kira-test'; $env:KIRA_CNF_SRC='...\src.zip'; cargo test --release -- --ignored builds_a_real`
    #[test]
    #[ignore]
    fn builds_a_real_src_zip_and_installs_it() {
        let zip = PathBuf::from(std::env::var("KIRA_CNF_SRC").expect("KIRA_CNF_SRC names a src.zip"));
        let home = crate::config::kira_home().unwrap();
        let real = PathBuf::from(std::env::var("USERPROFILE").unwrap()).join(r"AppData\Local\kira");
        assert!(!home.to_string_lossy().eq_ignore_ascii_case(&real.to_string_lossy()),"LOCALAPPDATA must be a test folder, not {}", home.display());
        assert!(is_source(&zip), "{} is no CNF source", zip.display());
        assert_eq!(changed_scripts(&zip).unwrap(), Vec::<String>::new(), "a source with new build scripts");
        let shared = crate::runtimes::shared(&crate::config::Choices::default());
        let lines = Arc::new(Mutex::new(Lines::default()));
        crate::runtimes::install_file(&shared, "cnf", zip.clone(), &lines).unwrap();
        let i = shared.lock().unwrap().iter().position(|s| s.id == "cnf").unwrap();
        let status = loop {
            std::thread::sleep(std::time::Duration::from_secs(2));
            let s = shared.lock().unwrap()[i].clone();
            if !matches!(s.phase, Phase::Installing | Phase::Downloading) {
                break s;
            }
        };
        let (log, _) = lines.lock().unwrap().since(0);
        assert!(matches!(status.phase, Phase::Checked), "{:?}: {:?}\n{}", status.phase, status.note, log.join("\n"));
        let target = crate::runtimes::dir(crate::runtimes::source("cnf").unwrap()).unwrap();
        let version = std::fs::read_to_string(target.join("version.txt")).unwrap();
        let name = version_name(&entries(&std::fs::read(&zip).unwrap()).unwrap());
        assert!(version.starts_with(&name), "{version}");
        for file in [r"bin\larp.exe", r"bin\SDL3.dll", r"bin\D3D12\D3D12Core.dll", "BUILD.txt", "options.ini", "bindings.ini"] {
            assert!(target.join(file).is_file(), "{file} is missing");
        }
        assert!(count(&target.join(r"bin\shader-replace"), "dxil") > 50, "the source of 2026-12-06 has 85 shaders");
        println!("{}", std::fs::read_to_string(target.join("BUILD.txt")).unwrap());
    }

    #[test]
    fn only_build_scripts_not_read_before_are_named() {
        let list = [
            entry("apps/larp/build.rs", 0, 0),
            entry("crates/x/build.rs", 0, 0),
            entry(".cargo/config.toml", 0, 0),
            entry("apps/larp/src/main.rs", 0, 0),
        ];
        assert_eq!(script_names(&list, ""), [".cargo/config.toml", "apps/larp/build.rs", "crates/x/build.rs"]);
        let found = vec![
            ("apps/larp/build.rs".to_owned(), REVIEWED[0].1.to_ascii_uppercase()),
            ("crates/larp-gpu/build.rs".to_owned(), "00".repeat(32)),
            ("crates/new/build.rs".to_owned(), REVIEWED[0].1.to_owned()),
        ];
        assert_eq!(unreviewed(&found), ["crates/larp-gpu/build.rs", "crates/new/build.rs"]);
    }
}
