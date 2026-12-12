//! Fps per session (SS): the two things measuring needs. Intel's PresentMon (MIT) is downloaded on
//! the player's click into Kira's data folder, and reading Windows' frame events needs membership in
//! the group "Performance Log Users", which the player gives and takes back with one Windows prompt.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::lang::{file_error, tr, trf};
use crate::playtime::FrameGen;

const URL: &str = "https://github.com/GameTechDev/PresentMon/releases/download/v2.6.1/PresentMon-2.6.1-x64.exe";
/// As GitHub publishes them for that release.
const SHA256: &str = "809c339627136cb618b1c702a330045614d90bed42a9a4c74f0d817d8142845a";
const SIZE: u64 = 980_320;
const FILE: &str = "PresentMon-2.6.1-x64.exe";
/// "Performance Log Users", by its fixed id: its name differs with Windows' language.
const GROUP: &str = "S-1-5-32-559";

/// What Windows says about the permission.
#[derive(Debug, Default, PartialEq)]
pub struct Permission {
    /// The player's account is listed in the group.
    pub member: bool,
    /// The running session already has it (Windows reads groups at sign-in).
    pub active: bool,
}

/// Where PresentMon is kept inside Kira's data folder.
pub fn program(home: &Path) -> PathBuf {
    home.join("tools").join("presentmon").join(FILE)
}

/// Whether the download is there. Its checksum was checked when it was placed.
pub fn downloaded(home: &Path) -> bool {
    std::fs::metadata(program(home)).is_ok_and(|m| m.len() == SIZE)
}

/// Downloads PresentMon; a file with another checksum is removed.
pub fn download(home: &Path) -> Result<(), String> {
    let to = program(home);
    let folder = to.parent().ok_or_else(|| tr("rt.err.no.folder"))?;
    std::fs::create_dir_all(folder).map_err(|e| file_error("err.create", folder, e))?;
    let part = to.with_extension("part");
    let out = crate::runtimes::curl()
        .arg("--output")
        .arg(&part)
        .arg(URL)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| trf("err.curl", &[("error", &e)]))?;
    if !out.status.success() {
        let _ = std::fs::remove_file(&part);
        let said = String::from_utf8_lossy(&out.stderr);
        return Err(crate::runtimes::curl_failed(&said, |said| trf("dl.failed", &[("error", &said)])));
    }
    keep_if_matching(&part, &to, SHA256)
}

/// Moves `part` to `to` when its SHA-256 is `want`, else removes it.
fn keep_if_matching(part: &Path, to: &Path, want: &str) -> Result<(), String> {
    let got = crate::update::sha256(part)?;
    if !got.eq_ignore_ascii_case(want) {
        let _ = std::fs::remove_file(part);
        return Err(tr("err.fps.sum"));
    }
    std::fs::rename(part, to).map_err(|e| file_error("err.place", to, e))
}

fn powershell() -> PathBuf {
    let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe")
}

fn run(script: &str) -> std::io::Result<Output> {
    Command::new(powershell())
        .args(["-NoProfile", "-NonInteractive", "-Command", script]) // i18n: command
        .stdin(Stdio::null())
        .creation_flags(crate::launch::CREATE_NO_WINDOW)
        .output()
}

/// The script's lines: the account's id, "active" when the session has the group, one "member <id>"
/// per account in the group.
fn query() -> String {
    format!(
        "$i = [System.Security.Principal.WindowsIdentity]::GetCurrent(); $i.User.Value; \
         if (@($i.Groups | ForEach-Object Value) -contains '{GROUP}') {{ 'active' }}; \
         Get-LocalGroupMember -SID '{GROUP}' -ErrorAction SilentlyContinue | ForEach-Object {{ 'member ' + $_.SID.Value }}"
    )
}

/// The account's id and the permission, from the lines `query` prints.
fn parse(text: &str) -> Option<(String, Permission)> {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let me = lines.next().filter(|l| is_sid(l))?.to_owned();
    let mut permission = Permission::default();
    for line in lines {
        if line == "active" {
            permission.active = true;
        } else if line.strip_prefix("member ").is_some_and(|id| id == me) {
            permission.member = true;
        }
    }
    Some((me, permission))
}

/// A plain account id (`S-1-5-21-...`): it goes into a command line that runs with admin rights.
fn is_sid(text: &str) -> bool {
    text.strip_prefix("S-1-").is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit() || b == b'-'))
}

fn ask() -> Result<(String, Permission), String> {
    let out = run(&query()).map_err(|e| trf("err.fps.check", &[("error", &e)]))?;
    let text = String::from_utf8_lossy(&out.stdout);
    parse(&text).ok_or_else(|| trf("err.fps.check", &[("error", &String::from_utf8_lossy(&out.stderr).trim())]))
}

pub fn permission() -> Result<Permission, String> {
    ask().map(|(_, permission)| permission)
}

/// The command that starts an elevated PowerShell (Windows asks the player) and waits for it.
fn elevated(sid: &str, allow: bool) -> String {
    let verb = if allow { "Add" } else { "Remove" }; // i18n: command
    format!(
        "Start-Process -FilePath '{shell}' -Verb RunAs -Wait -WindowStyle Hidden -ArgumentList \
         '-NoProfile','-NonInteractive','-Command','{verb}-LocalGroupMember -SID {GROUP} -Member {sid}'",
        shell = powershell().display()
    )
}

/// Adds the account to the group or takes it out; an error when Windows' list did not change.
pub fn set_permission(allow: bool) -> Result<(), String> {
    let (me, before) = ask()?;
    if before.member == allow {
        return Ok(());
    }
    run(&elevated(&me, allow)).map_err(|e| trf("err.fps.check", &[("error", &e)]))?;
    if permission()?.member == allow { Ok(()) } else { Err(tr("err.fps.permission")) }
}

const RECORDING: &str = "recording.csv";
const FINISHED: &str = "finished.csv";
/// What PresentMon wrote to its error output: the reason when a recording holds nothing.
const SAID: &str = "recording.log";
/// The name of Kira's own event session, so another PresentMon on this PC is left alone.
const SESSION: &str = "kira-fps";
/// Longer gaps between two shown frames are loading, not frame time.
const GAP_MS: f64 = 1000.0;
/// Fewer shown frames than this say nothing.
const MIN_FRAMES: usize = 60;

static RECORDER: Mutex<Option<Child>> = Mutex::new(None);

fn recorder() -> std::sync::MutexGuard<'static, Option<Child>> {
    RECORDER.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Starts recording the frames of the programs `names`; with `ends_with_them` PresentMon stops by itself
/// when they all exit (not for a build's launcher, whose game starts later).
pub fn record(home: &Path, names: &[String], ends_with_them: bool) -> Result<(), String> {
    if !downloaded(home) {
        return Err(tr("err.fps.nodownload"));
    }
    let program = program(home);
    let folder = program.parent().ok_or_else(|| tr("rt.err.no.folder"))?;
    let _ = std::fs::remove_file(folder.join(RECORDING));
    let said = folder.join(SAID);
    let said = File::create(&said).map_err(|e| file_error("err.create", &said, e))?;
    let mut command = Command::new(&program);
    command.args(["--session_name", SESSION, "--stop_existing_session", "--no_console_stats", "--output_file"]).arg(folder.join(RECORDING));
    for name in names {
        command.args(["--process_name", name]);
    }
    if ends_with_them {
        command.arg("--terminate_on_proc_exit");
    }
    let child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(said)
        .creation_flags(crate::launch::CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| file_error("err.start", &program, e))?;
    *recorder() = Some(child);
    Ok(())
}

/// The programs whose frames can be the game's. `own_game` is what a build's own launcher starts: only it
/// counts there, as in ReVIctory (`from_log`), whose started program is its menu. Else the started program,
/// and the game's own file in case that one only hands on to it.
pub fn programs(own_game: Option<&str>, from_log: bool, exe: &Path, game: &Path) -> Vec<String> {
    if let Some(name) = own_game {
        return vec![name.to_owned()];
    }
    let name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned()).filter(|n| n.to_ascii_lowercase().ends_with(".exe"));
    let mut names: Vec<String> = (!from_log).then(|| name(exe)).flatten().into_iter().collect();
    names.extend(name(game).filter(|n| names.iter().all(|have| !have.eq_ignore_ascii_case(n))));
    names
}

/// A stopped recording, waiting to be read.
pub struct Recording {
    csv: PathBuf,
    /// PresentMon's error output, read before the next recording writes its own.
    said: Vec<u8>,
}

/// Ends the recording, also one an earlier Kira started. `None` when there is none.
pub fn stop(home: &Path) -> Option<Recording> {
    let program = program(home);
    let folder = program.parent()?;
    let (csv, said) = (folder.join(RECORDING), folder.join(SAID));
    let child = recorder().take();
    if child.is_none() && !csv.exists() && !said.exists() {
        return None;
    }
    // Fails only when nothing records any more, which is what is wanted.
    let _ = Command::new(&program)
        .args(["--session_name", SESSION, "--terminate_existing_session"])
        .stdin(Stdio::null())
        .creation_flags(crate::launch::CREATE_NO_WINDOW)
        .output();
    if let Some(child) = child {
        wait_or_kill(child);
    }
    // Moved aside so the next recording can start while this one is read.
    let finished = folder.join(FINISHED);
    let _ = std::fs::remove_file(&finished);
    let _ = crate::config::rename_soon(&csv, &finished); // no file: PresentMon never wrote one
    let words = std::fs::read(&said).unwrap_or_default();
    let _ = std::fs::remove_file(&said);
    Some(Recording { csv: finished, said: words })
}

fn wait_or_kill(mut child: Child) {
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until {
        if !matches!(child.try_wait(), Ok(None)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
}

impl Recording {
    /// Average fps and 1 % low, and the files are removed. An error says why there are none.
    pub fn numbers(self) -> Result<(f32, f32), String> {
        let found = File::open(&self.csv).ok().and_then(|f| numbers(BufReader::new(f)));
        let reason = error_said(&self.said);
        self.discard();
        found.ok_or_else(|| reason.unwrap_or_else(|| tr("err.fps.noframes")))
    }

    pub fn discard(self) {
        let _ = std::fs::remove_file(self.csv);
    }
}

/// PresentMon's error from its error output (UTF-16 or UTF-8). Its warning about other accounts' programs
/// is printed on every run and is no reason.
fn error_said(bytes: &[u8]) -> Option<String> {
    let text = match bytes.strip_prefix(&[0xff, 0xfe]) {
        Some(wide) => String::from_utf16_lossy(&wide.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>()),
        None => String::from_utf8_lossy(bytes).into_owned(),
    };
    let from = text.find("error:")?;
    Some(text[from..].split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Average fps and 1 % low from PresentMon's CSV: only frames that reached the screen
/// (`MsBetweenDisplayChange` above 0), of the process that showed the most.
fn numbers(csv: impl BufRead) -> Option<(f32, f32)> {
    let mut lines = csv.split(b'\n').map_while(Result::ok).map(|l| String::from_utf8_lossy(&l).into_owned());
    let header = lines.next()?;
    let header = header.trim_start_matches('\u{feff}').trim(); // PresentMon writes a byte-order mark
    let column = |name: &str| header.split(',').position(|c| c == name);
    let (app, pid, shown) = (column("Application")?, column("ProcessID")?, column("MsBetweenDisplayChange")?); // i18n: data (PresentMon's columns)
    let mut frames: HashMap<u32, Vec<f64>> = HashMap::new();
    for line in lines {
        let fields: Vec<&str> = line.trim().split(',').collect();
        // Windows' own compositor, run by another account: never the game.
        if fields.get(app) == Some(&"<unknown>") {
            continue;
        }
        let Some(pid) = fields.get(pid).and_then(|f| f.parse().ok()) else { continue };
        // "NA" (never shown, or the recording's last frames) does not parse.
        let Some(ms) = fields.get(shown).and_then(|f| f.parse::<f64>().ok()) else { continue };
        if ms > 0.0 && ms <= GAP_MS {
            frames.entry(pid).or_default().push(ms);
        }
    }
    let mut times = frames.into_values().max_by_key(Vec::len)?;
    if times.len() < MIN_FRAMES {
        return None;
    }
    times.sort_by(|a, b| b.total_cmp(a));
    let fps = |part: &[f64]| (1000.0 * part.len() as f64 / part.iter().sum::<f64>()) as f32;
    Some((fps(&times), fps(&times[..(times.len() / 100).max(1)])))
}

/// What the run's own log says about frame generation (LarpCity's layer writes it); `None` when it says
/// nothing, never a guessed "off".
pub fn frame_gen(log: impl BufRead) -> Option<FrameGen> {
    let (mut off, mut on) = (false, Vec::new());
    for line in log.split(b'\n').map_while(Result::ok) {
        let line = String::from_utf8_lossy(&line);
        if let Some((_, change)) = line.split_once("menu: frame_generation ") {
            let to = change.split_once(" -> ").map(|(_, to)| to.split(',').next().unwrap_or(to).trim());
            match to {
                Some("off") => off = true,
                Some(to) => on.extend(to.strip_suffix('x').and_then(|n| n.parse::<u8>().ok())),
                None => {}
            }
        } else if line.contains("frame generation: on,") // i18n: data (the game layer's log)
            || (line.contains("frame generation by ") && line.contains(" at the start,")) // i18n: data
        {
            on.extend(factor(&line));
        } else if line.contains("frame generation off at the start") // i18n: data
            || line.contains("frame generation: off;") // i18n: data
        {
            off = true;
        }
    }
    on.sort_unstable();
    on.dedup();
    match (off, on.as_slice()) {
        (true, []) => Some(FrameGen::Off),
        (false, [times]) => Some(FrameGen::On(*times)),
        (false, []) => None,
        _ => Some(FrameGen::Part),
    }
}

/// The `2` of "... (2x)".
fn factor(line: &str) -> Option<u8> {
    let (_, rest) = line.rsplit_once('(')?;
    rest.split_once("x)")?.0.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "Application,ProcessID,MsBetweenDisplayChange\n";

    /// Expected values computed from the sample with awk: 83 shown frames of larp.exe, the slowest one for 1 %.
    #[test]
    fn the_real_sample_gives_its_two_numbers() {
        let (avg, low) = numbers(include_str!("testdata/presentmon-larp.csv").as_bytes()).unwrap();
        assert!((avg - 42.14).abs() < 0.01, "{avg}");
        assert!((low - 18.62).abs() < 0.01, "{low}");
    }

    #[test]
    fn only_shown_frames_of_the_busiest_process_count() {
        let mut csv = HEADER.to_owned();
        for _ in 0..198 {
            csv.push_str("game.exe,7,20.0\n");
        }
        // Two slow frames are the slowest 1 %; a loading gap, a frame never shown and another program are left out.
        csv.push_str("game.exe,7,100.0\ngame.exe,7,100.0\ngame.exe,7,4000.0\ngame.exe,7,0\ngame.exe,7,NA\nother.exe,8,1.0\nbroken\n");
        let (avg, low) = numbers(csv.as_bytes()).unwrap();
        assert!((avg - 200_000.0 / 4160.0).abs() < 0.01, "{avg}");
        assert!((low - 10.0).abs() < 0.01, "{low}");
        assert_eq!(numbers(format!("{HEADER}game.exe,7,20.0\n").as_bytes()), None, "too few frames");
        assert_eq!(numbers("".as_bytes()), None);
        assert!(numbers(format!("\u{feff}{csv}").as_bytes()).is_some(), "PresentMon's file starts with a byte-order mark");
    }

    #[test]
    fn only_presentmons_error_is_a_reason() {
        let wide = |s: &str| [0xff, 0xfe].into_iter().chain(s.encode_utf16().flat_map(u16::to_le_bytes)).collect::<Vec<u8>>();
        let warning = "warning: PresentMon requires elevated privilege in order to query processes.\r\n";
        assert_eq!(error_said(&wide(warning)), None);
        let failed = format!("{warning}error: failed to start trace session:\r\n       access denied.\r\n");
        for bytes in [wide(&failed), failed.clone().into_bytes()] {
            assert_eq!(error_said(&bytes).as_deref(), Some("error: failed to start trace session: access denied."));
        }
        assert_eq!(error_said(b""), None);
    }

    #[test]
    fn the_recorded_programs_are_the_ones_that_can_draw_the_game() {
        let (exe, game) = (Path::new(r"C:\a\larp.exe"), Path::new(r"D:\g\game_scarlett_master.exe"));
        assert_eq!(programs(None, false, exe, game), ["larp.exe", "game_scarlett_master.exe"]);
        assert_eq!(programs(None, true, exe, game), ["game_scarlett_master.exe"]);
        assert_eq!(programs(Some("g.exe"), false, exe, game), ["g.exe"]);
        assert_eq!(programs(None, false, Path::new("start.cmd"), Path::new(r"D:\g\eboot.bin")), Vec::<String>::new());
    }

    #[test]
    fn frame_generation_is_read_from_the_runs_log_or_not_at_all() {
        let start_on = "dlss           frame generation by FSR at the start, 1 generated to each frame (2x); changed in the layer's menu";
        let start_off = "dlss           frame generation off at the start; changed in the layer's menu";
        let on = "\u{1b}[2mlarp_gpu::dlssfg\u{1b}[0m FSR frame generation: on, 1 generated to each frame of the title (2x) generated_each=1";
        let off = "larp_gpu::dlssfg: frame generation: off; the title's frames are presented as they are";
        let other = "dlss           frame generation by FSR available: at most 1 generated to each frame of the title (2x)\n\
                     larp_gpu::hudless: frame generation: this pipeline draws into the texture";
        let read = |lines: &[&str]| frame_gen(lines.join("\r\n").as_bytes());
        assert_eq!(read(&[other]), None);
        assert_eq!(read(&[other, start_on, on]), Some(FrameGen::On(2)));
        assert_eq!(read(&[start_off, off]), Some(FrameGen::Off));
        assert_eq!(read(&[start_on, on, "settings       menu: frame_generation 2x -> off, at once"]), Some(FrameGen::Part));
        assert_eq!(read(&[start_off, "settings       menu: frame_generation default (off) -> 2x, at once"]), Some(FrameGen::Part));
        assert_eq!(read(&["settings       menu: frame_generator fsr -> dlss, at once"]), None);
    }

    /// Real PresentMon on this PC: records the program named in KIRA_FPS_NAME for 6 seconds (it must be
    /// drawing). KIRA_FPS_HOME holds tools\presentmon.
    #[test]
    #[ignore = "records on this PC"]
    fn a_real_recording_starts_stops_and_gives_numbers() {
        let home = PathBuf::from(std::env::var_os("KIRA_FPS_HOME").expect("KIRA_FPS_HOME"));
        let name = std::env::var("KIRA_FPS_NAME").expect("KIRA_FPS_NAME");
        assert!(stop(&home).is_none(), "nothing records yet");
        record(&home, &[name], true).unwrap();
        std::thread::sleep(Duration::from_secs(6));
        let recording = stop(&home).expect("a recording");
        let csv = recording.csv.clone();
        println!("{:?}", recording.numbers());
        assert!(!csv.exists() && stop(&home).is_none(), "the files are gone");
    }

    const ME: &str = "S-1-5-21-1111111111-222222222-333333333-1001";

    #[test]
    fn the_permission_is_read_for_this_account_only() {
        let text = format!("{ME}\r\nmember S-1-5-21-1-2-3-500\r\n");
        assert_eq!(parse(&text), Some((ME.to_owned(), Permission::default())), "another account's membership");
        let text = format!("{ME}\r\nmember {ME}\r\n");
        assert_eq!(parse(&text).unwrap().1, Permission { member: true, active: false }, "added, not signed in again");
        let text = format!("{ME}\r\nactive\r\nmember {ME}\r\n");
        assert_eq!(parse(&text).unwrap().1, Permission { member: true, active: true });
        assert_eq!(parse(""), None);
        assert_eq!(parse("Get-LocalGroupMember : Fehler"), None);
    }

    #[test]
    fn only_a_plain_account_id_reaches_the_elevated_command() {
        assert!(is_sid(ME) && is_sid("S-1-12-1-100-200"));
        for no in ["", "S-1-", "S-1-5'; calc", "Administrators", "S-1-5 -x"] {
            assert!(!is_sid(no), "{no}");
        }
        let add = elevated(ME, true);
        assert!(add.contains("-Verb RunAs") && add.contains(&format!("'Add-LocalGroupMember -SID S-1-5-32-559 -Member {ME}'")));
        assert!(elevated(ME, false).contains("'Remove-LocalGroupMember "));
    }

    #[test]
    fn a_download_with_another_checksum_is_removed() {
        let home = std::env::temp_dir().join(format!("kira-launcher-fps-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let to = program(&home);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        let part = to.with_extension("part");
        std::fs::write(&part, "abc").unwrap();
        assert!(keep_if_matching(&part, &to, SHA256).is_err());
        assert!(!part.exists() && !to.exists() && !downloaded(&home));
        std::fs::write(&part, "abc").unwrap();
        keep_if_matching(&part, &to, "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD").unwrap();
        assert!(to.is_file() && !part.exists());
        assert!(!downloaded(&home), "a file of another size is not PresentMon");
        std::fs::remove_dir_all(&home).unwrap();
    }

    /// Reads the real group on this PC; changes nothing.
    #[test]
    #[ignore = "asks the real Windows"]
    fn this_pc_answers_the_permission_question() {
        let (me, permission) = ask().unwrap();
        println!("{permission:?}");
        assert!(is_sid(&me));
    }
}
