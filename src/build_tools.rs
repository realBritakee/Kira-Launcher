//! The build tools CNF Original's source needs (C3b): Microsoft's C++ build tools with a
//! Windows SDK (larp-gpu compiles C++), Rust through rustup (the source pins its toolchain) and Microsoft's
//! shader compiler dxc. Present ones are used; missing ones are installed after the player's one click, each
//! from its maker only: Visual Studio Build Tools (Microsoft's installer, signature checked, the player accepts
//! Microsoft's licence there), rustup-init from rust-lang.org (checked against its published sha256, Rust goes
//! into Kira's own folder) and dxc from Microsoft's GitHub release (pinned by checksum).

use std::io::{BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

use crate::launch::{CREATE_NO_WINDOW, Lines};
use crate::runtimes::{Shared, set};
use crate::update::Phase;

const RUSTUP_URL: &str = "https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe";
/// Visual Studio Build Tools, current stable channel (Microsoft's "use command line parameters" page).
const VS_URL: &str = "https://aka.ms/vs/stable/vs_buildtools.exe";
/// The C++ workload's compiler and a Windows SDK, nothing else; no `--passive`, so Microsoft's installer
/// shows its own window with the licence and the player starts the install there.
const VS_ARGS: &str = "--add Microsoft.VisualStudio.Workload.VCTools --add Microsoft.VisualStudio.Component.VC.Tools.x86.x64 \
                       --add Microsoft.VisualStudio.Component.Windows11SDK.26100 --wait";
/// DirectXShaderCompiler v1.10.2611 (2026-12-02), sha256 as GitHub publishes it.
const DXC_URL: &str = "https://github.com/microsoft/DirectXShaderCompiler/releases/download/v1.10.2611/dxc_2026_11_26.zip";
const DXC_SHA256: &str = "c3a3a2ae487b80907671eb2b141749a875fe316f50de228d1bf20eb96374f113";
const DXC_FILES: [&str; 3] = ["bin/x64/dxc.exe", "bin/x64/dxcompiler.dll", "bin/x64/dxil.dll"];

/// One build tool the source needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Cpp,
    Rust,
    Dxc,
}

impl Tool {
    /// The line the player reads before agreeing: what, how big, from where.
    pub fn line(self) -> &'static str {
        match self {
            Tool::Cpp => "Microsoft C++ build tools with the Windows SDK (about 3-4 GB). Microsoft's installer opens, \
                          Windows asks for admin rights, and you accept Microsoft's licence and press Install there.",
            Tool::Rust => "Rust 1.98.1 from rust-lang.org (about 650 MB on disk), into Kira's own folder.",
            Tool::Dxc => "Microsoft's shader compiler dxc from its GitHub release (about 33 MB), into Kira's own folder.",
        }
    }
}

/// Which Rust builds: Kira's own copy (`kira\build\rust`) or the rustup the PC already has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rust {
    Own(PathBuf),
    System,
}

/// What this PC has.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub cpp: bool,
    pub rust: Option<Rust>,
    pub dxc: Option<PathBuf>,
}

/// The tools still missing, in the order they are installed (C++ first: rustup expects it).
pub fn missing(found: &Found) -> Vec<Tool> {
    let mut list = Vec::new();
    if !found.cpp {
        list.push(Tool::Cpp);
    }
    if found.rust.is_none() {
        list.push(Tool::Rust);
    }
    if found.dxc.is_none() {
        list.push(Tool::Dxc);
    }
    list
}

/// Kira's build folder, `%LOCALAPPDATA%\kira\build`.
fn root() -> Result<PathBuf, String> {
    Ok(crate::config::kira_home().ok_or("LOCALAPPDATA is not set.")?.join("build"))
}

/// Reads what this PC has (a fraction of a second).
pub fn found() -> Found {
    let own = root().ok().map(|r| r.join("rust")).filter(|r| own_cargo(r).is_file());
    let rust = own.map(Rust::Own).or_else(|| system_rustup().then_some(Rust::System));
    Found { cpp: cpp_found(), rust, dxc: dxc() }
}

/// Bytes Kira's own build folder (`kira\build`: its Rust, dxc, the download cache, a left-over work folder)
/// uses; 0 when there is none.
pub fn own_bytes() -> u64 {
    root().map(|r| folder_bytes(&r)).unwrap_or(0)
}

/// Removes Kira's own build folder and returns the bytes it freed. Microsoft's C++ tools, a Windows SDK
/// and a Rust the PC had before are not in it and stay (C3c).
pub fn remove_own() -> Result<u64, String> {
    let dir = root()?;
    let bytes = folder_bytes(&dir);
    if !dir.exists() {
        return Ok(0);
    }
    std::fs::remove_dir_all(&dir).map_err(|e| format!("Could not remove {}: {e}", dir.display()))?;
    Ok(bytes)
}

/// The size of every file under `dir`. A symlink or junction counts as itself and is not followed.
fn folder_bytes(dir: &Path) -> u64 {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some((e.path(), e.file_type().ok()?)))
        .map(|(path, kind)| if kind.is_dir() { folder_bytes(&path) } else { std::fs::symlink_metadata(&path).map_or(0, |m| m.len()) })
        .sum()
}

fn own_cargo(rust: &Path) -> PathBuf {
    rust.join(r"cargo\bin\cargo.exe")
}

/// A rustup on PATH or in the user's `.cargo\bin` (where rustup puts itself).
fn system_rustup() -> bool {
    let mut folders: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if let Some(home) = std::env::var_os("USERPROFILE") {
        folders.push(PathBuf::from(home).join(r".cargo\bin"));
    }
    folders.iter().any(|f| f.join("rustup.exe").is_file())
}

/// The MSVC x64 compiler (asked through Microsoft's vswhere) and a Windows SDK's kernel32.lib for linking.
fn cpp_found() -> bool {
    let files = std::env::var_os("ProgramFiles(x86)").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Program Files (x86)"));
    let vswhere = files.join(r"Microsoft Visual Studio\Installer\vswhere.exe");
    let compiler = Command::new(&vswhere)
        .args(["-products", "*", "-latest", "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "-property", "installationPath"])
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .is_ok_and(|o| o.status.success() && !String::from_utf8_lossy(&o.stdout).trim().is_empty());
    compiler && sdk_found(&files.join(r"Windows Kits\10\Lib"))
}

/// Some SDK version under `lib` (`Windows Kits\10\Lib`) has the x64 kernel32.lib.
fn sdk_found(lib: &Path) -> bool {
    std::fs::read_dir(lib).into_iter().flatten().flatten().any(|v| v.path().join(r"um\x64\kernel32.lib").is_file())
}

/// The Windows SDK's dxc.exe, else Kira's own copy.
pub fn dxc() -> Option<PathBuf> {
    let own = || root().ok().map(|r| r.join(r"dxc\bin\x64\dxc.exe")).filter(|p| p.is_file());
    crate::runtimes::dxc().or_else(own)
}

/// `program` (cargo, rustup or rustc) of the Rust that builds, cleaned of the variables a shell may have set
/// (a cargo run of Kira sets some), with Kira's own Rust folder when that is the one.
pub fn rust_command(rust: &Rust, program: &str) -> Command {
    let mut cmd = match rust {
        Rust::Own(dir) => Command::new(dir.join(r"cargo\bin").join(format!("{program}.exe"))),
        Rust::System => Command::new(program),
    };
    rust_env(&mut cmd, rust);
    cmd
}

/// The environment of a Rust command: no build variables of the shell; a user's own rustup keeps its homes,
/// Kira's own Rust gets its folders and its `cargo\bin` first on PATH.
fn rust_env(cmd: &mut Command, rust: &Rust) {
    for (name, _) in std::env::vars_os() {
        let upper = name.to_string_lossy().to_ascii_uppercase();
        let home = upper == "CARGO_HOME" || upper == "RUSTUP_HOME";
        let build = upper.starts_with("CARGO") || upper.starts_with("RUSTUP") || upper.starts_with("RUSTC") || upper == "RUSTFLAGS";
        if build && !(home && *rust == Rust::System) {
            cmd.env_remove(&name);
        }
    }
    if let Rust::Own(dir) = rust {
        let bin = dir.join(r"cargo\bin");
        let path = std::env::var_os("PATH").unwrap_or_default();
        let joined = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&path))).unwrap_or(path);
        cmd.env("CARGO_HOME", dir.join("cargo")).env("RUSTUP_HOME", dir.join("rustup")).env("PATH", joined);
    }
    cmd.stdin(Stdio::null()).creation_flags(CREATE_NO_WINDOW);
}

/// Installs every tool still missing (the player agreed in the dialog that named them) and returns what
/// builds then.
pub fn ensure(shared: &Shared, i: usize, lines: &Arc<Mutex<Lines>>) -> Result<Found, String> {
    for tool in missing(&found()) {
        match tool {
            Tool::Cpp => install_cpp(shared, i, lines)?,
            Tool::Rust => install_rust(shared, i, lines)?,
            // The C++ tools' Windows SDK may have brought dxc along.
            Tool::Dxc if dxc().is_none() => install_dxc(shared, i)?,
            Tool::Dxc => {}
        }
    }
    let now = found();
    match missing(&now).first() {
        Some(Tool::Cpp) => Err("Microsoft's C++ build tools are still missing: CNF was not built.".into()),
        Some(Tool::Rust) => Err("Rust is still missing: CNF was not built.".into()),
        Some(Tool::Dxc) => Err("The shader compiler dxc is still missing: CNF was not built.".into()),
        None => Ok(now),
    }
}

fn note(shared: &Shared, i: usize, text: &str) {
    set(shared, i, |s| {
        s.phase = Phase::Installing;
        s.note = Some(text.to_owned());
    });
}

fn push(lines: &Arc<Mutex<Lines>>, line: String) {
    lines.lock().unwrap_or_else(|e| e.into_inner()).push(line);
}

/// Microsoft's Build Tools installer, its signature checked, started with admin rights (Windows asks) and
/// waited for; the player presses Install in Microsoft's window.
fn install_cpp(shared: &Shared, i: usize, lines: &Arc<Mutex<Lines>>) -> Result<(), String> {
    let exe = root()?.join(r"downloads\vs_buildtools.exe");
    let _ = std::fs::remove_file(&exe); // the link always gives the current installer
    crate::runtimes::fetch(shared, i, "Microsoft's C++ build tools installer", VS_URL, &exe, 0, None)?;
    if let Err(e) = microsoft_signed(&exe) {
        let _ = std::fs::remove_file(&exe);
        return Err(e);
    }
    note(shared, i, "Microsoft's installer is open: press Install there (Windows asks for admin rights first)");
    push(lines, format!("> {} {VS_ARGS}", exe.display()));
    let script = "try { $p = Start-Process -FilePath $env:KIRA_EXE -ArgumentList $env:KIRA_ARGS -Verb RunAs -Wait -PassThru; \
                  exit $p.ExitCode } catch { exit 1602 }";
    let code = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("KIRA_EXE", &exe)
        .env("KIRA_ARGS", VS_ARGS)
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("Could not start Microsoft's installer: {e}"))?
        .code();
    push(lines, format!("Microsoft's installer ended with code {}", code.map_or_else(|| "none".into(), |c| c.to_string())));
    vs_result(code)
}

/// The Build Tools installer's exit code (Microsoft's list) as Kira's answer.
fn vs_result(code: Option<i32>) -> Result<(), String> {
    match code {
        Some(0 | 3010 | 1641) => Ok(()),
        Some(1602 | 5004) => Err("The C++ build tools were not installed (cancelled): CNF was not built.".into()),
        Some(1001 | 1618) => Err("Another installation is running: try again when it is done.".into()),
        Some(5007 | 8001..=8010) => Err("This PC does not meet Microsoft's requirements for the C++ build tools.".into()),
        other => Err(format!(
            "Microsoft's installer failed (code {}); its logs are the dd_*.log files in %TEMP%.",
            other.map_or_else(|| "none".to_owned(), |c| c.to_string())
        )),
    }
}

/// `exe` carries a valid Authenticode signature by Microsoft Corporation.
fn microsoft_signed(exe: &Path) -> Result<(), String> {
    let script = "$s = Get-AuthenticodeSignature -LiteralPath $env:KIRA_EXE; \"$($s.Status)|$($s.SignerCertificate.Subject)\"";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("KIRA_EXE", exe)
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Could not check the installer's signature: {e}"))?;
    if signed_by_microsoft(&String::from_utf8_lossy(&out.stdout)) {
        return Ok(());
    }
    Err("The downloaded installer is not signed by Microsoft: it was not started.".into())
}

/// PowerShell's `Status|Subject` line: valid, and the subject's CN is Microsoft Corporation.
fn signed_by_microsoft(line: &str) -> bool {
    let (status, subject) = line.trim().split_once('|').unwrap_or(("", ""));
    status == "Valid" && subject.split(", ").any(|part| part == "CN=Microsoft Corporation")
}

/// rustup into `kira\build\rust` (PATH and registry untouched) with no toolchain yet: the build installs the
/// one the source pins.
fn install_rust(shared: &Shared, i: usize, lines: &Arc<Mutex<Lines>>) -> Result<(), String> {
    let downloads = root()?.join("downloads");
    let sums = downloads.join("rustup-init.exe.sha256");
    let exe = downloads.join("rustup-init.exe");
    let _ = std::fs::remove_file(&exe); // always the current rustup
    crate::runtimes::fetch(shared, i, "Rust's checksum", &format!("{RUSTUP_URL}.sha256"), &sums, 0, None)?;
    let text = std::fs::read_to_string(&sums).map_err(|e| format!("Could not read Rust's checksum: {e}"))?;
    let want = published_sha256(&text).ok_or("Rust's checksum file is not readable.")?;
    crate::runtimes::fetch(shared, i, "Rust's installer rustup", RUSTUP_URL, &exe, 0, Some((&want, crate::update::sha256)))?;
    let dir = root()?.join("rust");
    note(shared, i, "Installing Rust into Kira's folder");
    let mut init = Command::new(&exe);
    rust_env(&mut init, &Rust::Own(dir.clone()));
    init.args(["-y", "--no-modify-path", "--default-toolchain", "none", "--profile", "minimal"]);
    run_logged(init, lines, "rustup-init -y --no-modify-path --default-toolchain none --profile minimal")?;
    if !own_cargo(&dir).is_file() {
        return Err("Rust's installer ended, but cargo is not in Kira's folder.".into());
    }
    Ok(())
}

/// The first word of a `.sha256` file when it is 64 hex digits.
fn published_sha256(text: &str) -> Option<String> {
    let word = text.split_whitespace().next()?;
    (word.len() == 64 && word.bytes().all(|b| b.is_ascii_hexdigit())).then(|| word.to_ascii_lowercase())
}

/// dxc's x64 files into `kira\build\dxc` from the pinned release zip (kept as a cache).
fn install_dxc(shared: &Shared, i: usize) -> Result<(), String> {
    let root = root()?;
    let zip = root.join(r"downloads\dxc_2026_11_26.zip");
    if !crate::runtimes::has_hash(&zip, DXC_SHA256, crate::update::sha256) {
        crate::runtimes::fetch(shared, i, "Microsoft's shader compiler dxc", DXC_URL, &zip, 0, Some((DXC_SHA256, crate::update::sha256)))?;
    }
    let dir = root.join("dxc");
    let _ = std::fs::remove_dir_all(&dir);
    crate::runtimes::untar(&zip, &DXC_FILES, &dir)
}

/// The Rust toolchain the source pins (its rust-toolchain.toml) installed or kept, in `dir`.
pub fn toolchain(rust: &Rust, dir: &Path, lines: &Arc<Mutex<Lines>>) -> Result<(), String> {
    let mut cmd = rust_command(rust, "rustup");
    cmd.args(["toolchain", "install", "--no-self-update"]).current_dir(dir);
    run_logged(cmd, lines, "rustup toolchain install --no-self-update")
}

/// Runs `cmd`, its output lines into the log, and fails on a non-zero exit.
fn run_logged(mut cmd: Command, lines: &Arc<Mutex<Lines>>, shown: &str) -> Result<(), String> {
    push(lines, format!("> {shown}"));
    let out = cmd.output().map_err(|e| format!("Could not run {shown}: {e}"))?;
    for line in BufReader::new(&out.stdout[..]).lines().chain(BufReader::new(&out.stderr[..]).lines()).map_while(Result::ok) {
        push(lines, line);
    }
    if out.status.success() { Ok(()) } else { Err(format!("{shown} failed: the log shows its lines.")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kira-build-tools-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn missing_tools_are_listed_in_install_order() {
        let none = Found::default();
        assert_eq!(missing(&none), [Tool::Cpp, Tool::Rust, Tool::Dxc]);
        let all = Found { cpp: true, rust: Some(Rust::System), dxc: Some(PathBuf::from("dxc.exe")) };
        assert!(missing(&all).is_empty());
        let no_rust = Found { rust: None, ..all.clone() };
        assert_eq!(missing(&no_rust), [Tool::Rust]);
    }

    #[test]
    fn folder_bytes_adds_every_file_below() {
        let dir = temp("bytes");
        std::fs::create_dir_all(dir.join(r"rust\cargo")).unwrap();
        std::fs::write(dir.join("a.bin"), [0u8; 100]).unwrap();
        std::fs::write(dir.join(r"rust\cargo\b.bin"), [0u8; 23]).unwrap();
        assert_eq!(folder_bytes(&dir), 123);
        assert_eq!(folder_bytes(&dir.join("missing")), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_sdk_counts_only_with_its_x64_kernel32_lib() {
        let lib = temp("sdk");
        std::fs::create_dir_all(lib.join(r"10.0.26100.0\um\arm64")).unwrap();
        std::fs::write(lib.join(r"10.0.26100.0\um\arm64\kernel32.lib"), b"x").unwrap();
        assert!(!sdk_found(&lib));
        std::fs::create_dir_all(lib.join(r"10.0.22621.0\um\x64")).unwrap();
        std::fs::write(lib.join(r"10.0.22621.0\um\x64\kernel32.lib"), b"x").unwrap();
        assert!(sdk_found(&lib));
        assert!(!sdk_found(&lib.join("missing")));
        let _ = std::fs::remove_dir_all(&lib);
    }

    #[test]
    fn only_a_valid_microsoft_signature_passes() {
        assert!(signed_by_microsoft("Valid|CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US\r\n"));
        assert!(!signed_by_microsoft("NotSigned|"));
        assert!(!signed_by_microsoft("HashMismatch|CN=Microsoft Corporation, O=Microsoft Corporation"));
        assert!(!signed_by_microsoft("Valid|CN=Microsoft Corporation Fake, O=Someone"));
        assert!(!signed_by_microsoft(""));
    }

    #[test]
    fn the_signature_check_runs_through_powershell() {
        let plain = temp("unsigned").join("plain.exe");
        std::fs::write(&plain, b"MZ not a program").unwrap();
        assert!(microsoft_signed(&plain).is_err());
        let _ = std::fs::remove_dir_all(plain.parent().unwrap());
        let vswhere = Path::new(r"C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe");
        if vswhere.is_file() {
            assert_eq!(microsoft_signed(vswhere), Ok(()), "vswhere.exe is signed by Microsoft");
        }
    }

    #[test]
    fn the_published_checksum_is_read_from_its_first_word() {
        let hash = "A".repeat(64);
        assert_eq!(published_sha256(&format!("{hash} *rustup-init.exe\n")), Some("a".repeat(64)));
        assert_eq!(published_sha256(&format!("{hash}\n")), Some("a".repeat(64)));
        assert_eq!(published_sha256("<html>not found</html>"), None);
        assert_eq!(published_sha256(""), None);
    }

    #[test]
    fn installer_exit_codes_become_plain_answers() {
        assert!(vs_result(Some(0)).is_ok());
        assert!(vs_result(Some(3010)).is_ok(), "done, restart later");
        assert!(vs_result(Some(1602)).unwrap_err().contains("cancelled"));
        assert!(vs_result(Some(5004)).unwrap_err().contains("cancelled"));
        assert!(vs_result(Some(1618)).unwrap_err().contains("Another installation"));
        assert!(vs_result(Some(8010)).unwrap_err().contains("requirements"));
        assert!(vs_result(Some(1603)).unwrap_err().contains("code 1603"));
        assert!(vs_result(None).unwrap_err().contains("code none"));
    }

    #[test]
    fn kiras_own_rust_gets_its_folders_and_path() {
        let dir = PathBuf::from(r"C:\k\build\rust");
        let cmd = rust_command(&Rust::Own(dir.clone()), "cargo");
        assert_eq!(cmd.get_program(), dir.join(r"cargo\bin\cargo.exe").as_os_str());
        let env: Vec<(String, Option<String>)> = cmd
            .get_envs()
            .map(|(k, v)| (k.to_string_lossy().into_owned(), v.map(|v| v.to_string_lossy().into_owned())))
            .collect();
        let get = |name: &str| env.iter().find(|(k, _)| k == name).and_then(|(_, v)| v.clone());
        assert_eq!(get("CARGO_HOME").as_deref(), Some(r"C:\k\build\rust\cargo"));
        assert_eq!(get("RUSTUP_HOME").as_deref(), Some(r"C:\k\build\rust\rustup"));
        assert!(get("PATH").unwrap().starts_with(r"C:\k\build\rust\cargo\bin;"));
    }

    /// Downloads rustup and dxc (33 MB), installs Rust 1.98.1 into a test LOCALAPPDATA and asks each for its
    /// version (Kira's own rust-toolchain.toml pins the same 1.98.1 as CNF's):
    /// `$env:LOCALAPPDATA='...\launcher\target\c3b'; cargo test --release -- --ignored own_tools`
    #[test]
    #[ignore]
    fn own_tools_install_into_kiras_folder() {
        let home = crate::config::kira_home().unwrap();
        let real = PathBuf::from(std::env::var("USERPROFILE").unwrap()).join(r"AppData\Local\kira");
        assert!(!home.to_string_lossy().eq_ignore_ascii_case(&real.to_string_lossy()), "LOCALAPPDATA must be a test folder");
        let shared = crate::runtimes::shared(&crate::config::Choices::default());
        let lines = Arc::new(Mutex::new(Lines::default()));
        let result = install_rust(&shared, 0, &lines).and_then(|()| install_dxc(&shared, 0));
        let (log, _) = lines.lock().unwrap().since(0);
        assert!(result.is_ok(), "{result:?}\n{}", log.join("\n"));
        let rust = Rust::Own(home.join(r"build\rust"));
        let source = Path::new(env!("CARGO_MANIFEST_DIR"));
        toolchain(&rust, source, &lines).unwrap();
        let version = rust_command(&rust, "cargo").arg("--version").current_dir(source).output().unwrap();
        assert!(String::from_utf8_lossy(&version.stdout).starts_with("cargo 1.98.1"), "{version:?}");
        let out = Command::new(home.join(r"build\dxc\bin\x64\dxc.exe")).arg("--version").output().unwrap();
        assert!(out.status.success(), "{out:?}");
        println!("{}", String::from_utf8_lossy(&out.stdout));
        let found = found();
        assert_eq!(found.rust, Some(Rust::Own(home.join(r"build\rust"))), "Kira's own Rust comes first");
        println!("C++ build tools found: {}; dxc used: {:?}", found.cpp, found.dxc);
    }
}
