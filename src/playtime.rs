//! Playtime (T1): how long the player had the game running, per runtime and per save profile.
//!
//! `%LOCALAPPDATA%\kira\playtime.json` holds one JSON line per finished session. While a game runs,
//! `playtime-open.json` holds the session that has not ended yet (start, the game's process id, the
//! runtime, the profile). Kira finishes it when it sees the game end, or at its next start when it was
//! closed meanwhile: then the end is the later of the mark's last change (touched every 30 seconds
//! while Kira runs) and the log's last write. Starts shorter than a minute are not counted.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// Shorter starts (a crash at load) add nothing.
pub const MIN_SECS: u64 = 60;
/// The open mark is touched at most this often while the game runs.
const BEAT_SECS: u64 = 30;
/// Sessions the page lists.
const RECENT: usize = 10;
const SESSIONS: &str = "playtime.json";
const OPEN: &str = "playtime-open.json";

/// One finished session.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub start: u64,
    pub end: u64,
    /// The runtime's id ("cnf-amd") and the name it had then ("CNF AMD").
    pub runtime: String,
    pub label: String,
    /// The save profile the start used; none for builds without profiles.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// What "Measure fps" saw (SS); none for a session that was not measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<Measured>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Measured {
    pub avg: f32,
    pub low: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_gen: Option<FrameGen>,
}

/// Frame generation during a measured session.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FrameGen {
    Off,
    /// On the whole time, this many pictures per picture of the game (2, 4).
    On(u8),
    /// Switched during the session.
    Part,
}

impl Session {
    fn secs(&self) -> u64 {
        self.end.saturating_sub(self.start)
    }
}

/// The session that is running now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Open {
    pub pid: u32,
    pub start: u64,
    pub runtime: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// The game's log, once Kira has seen it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log: Option<String>,
    /// The watched program is a launcher (ReVIctory's), so the game starts when its log appears.
    #[serde(default)]
    pub from_log: bool,
    /// The watched program is a build's own launcher: the game is this program (its file name, as
    /// `game_scarlett_master.exe`), and the session counts only while that program runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<String>,
    /// The game program has been seen running (the session's start is then that moment).
    #[serde(default)]
    pub seen: bool,
}

pub fn now() -> u64 {
    secs_of(SystemTime::now())
}

fn secs_of(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// A session starts: the mark is written (a start while Kira's counting is off writes nothing).
pub fn begin(dir: &Path, open: &Open) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| crate::lang::file_error("err.create", dir, &e))?;
    write_open(dir, open)
}

fn write_open(dir: &Path, open: &Open) -> Result<(), String> {
    let path = dir.join(OPEN);
    let text = serde_json::to_string(open).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| crate::lang::file_error("err.write", &path, &e))
}

pub fn read_open(dir: &Path) -> Option<Open> {
    serde_json::from_str(&std::fs::read_to_string(dir.join(OPEN)).ok()?).ok()
}

/// Forgets the running session without counting it (the switch was turned off).
pub fn discard_open(dir: &Path) {
    let _ = std::fs::remove_file(dir.join(OPEN));
}

fn modified(path: &Path) -> Option<u64> {
    Some(secs_of(std::fs::metadata(path).ok()?.modified().ok()?))
}

/// While the game runs: notes its log in the mark (a launcher's session starts at the log's creation)
/// and touches the mark now and then, so a closed Kira can still tell how long the game ran.
pub fn upkeep(dir: &Path, log: Option<&Path>, now: u64) {
    let Some(mut open) = read_open(dir) else { return };
    if let Some(log) = log
        && open.log.is_none()
    {
        open.log = Some(log.display().to_string());
        if open.from_log
            && let Some(made) = std::fs::metadata(log).ok().and_then(|m| m.created().ok())
        {
            open.start = secs_of(made).max(open.start);
        }
        let _ = write_open(dir, &open); // a mark that cannot be updated only costs accuracy
        return;
    }
    let mark = dir.join(OPEN);
    if modified(&mark).is_none_or(|m| now.saturating_sub(m) >= BEAT_SECS)
        && let Ok(file) = std::fs::OpenOptions::new().write(true).open(&mark)
    {
        let _ = file.set_modified(SystemTime::now());
    }
}

/// The game program a build's own launcher is waited for (its file name), when the open session has one.
pub fn watched_game(dir: &Path) -> Option<String> {
    read_open(dir)?.game
}

/// A build with its own launcher: `up` says whether its game program runs now. The session starts when the
/// game appears and ends when it is gone (the launcher stays open between games: its menu time is not
/// played time); the mark then waits for the next game. The finished session when it lasted a minute.
pub fn track_game(dir: &Path, up: bool, now: u64) -> Result<Option<Session>, String> {
    let Some(mut open) = read_open(dir) else { return Ok(None) };
    if open.game.is_none() || up == open.seen {
        return Ok(None);
    }
    let was = open.clone();
    open.seen = up;
    open.start = now;
    write_open(dir, &open)?;
    if up {
        return Ok(None);
    }
    let session = Session { start: was.start, end: now, runtime: was.runtime, label: was.label, profile: was.profile, fps: None };
    if session.secs() < MIN_SECS {
        return Ok(None);
    }
    append(dir, &session)?;
    Ok(Some(session))
}

/// Whether a program with this file name runs (asked of `tasklist`, at most every few seconds).
pub fn program_running(name: &str) -> bool {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::sync::Mutex;
    use std::time::Instant;
    static LAST: Mutex<Option<(Instant, String, bool)>> = Mutex::new(None);
    const EVERY: std::time::Duration = std::time::Duration::from_secs(4);
    let mut last = LAST.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((at, asked, answer)) = last.as_ref()
        && asked == name
        && at.elapsed() < EVERY
    {
        return *answer;
    }
    let out = Command::new("tasklist")
        .args(["/FI", &format!("IMAGENAME eq {name}"), "/NH", "/FO", "CSV"]) // i18n: command
        .stdin(Stdio::null())
        .creation_flags(crate::launch::CREATE_NO_WINDOW)
        .output();
    let answer = out.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).to_lowercase().contains(&format!("\"{}\"", name.to_lowercase())));
    *last = Some((Instant::now(), name.to_owned(), answer));
    answer
}

/// Finishes the open session when its game is gone. `own` is the process id of the run this launcher
/// started and saw end: its end is now. Any other mark is from an earlier launcher: it is left while that
/// process still lives, else it ends when the mark or the log was last written. A session of a launcher
/// that never reached its game (no log) and one under a minute are dropped. The finished session.
pub fn settle(dir: &Path, own: Option<u32>, now: u64) -> Result<Option<Session>, String> {
    settle_with(dir, own, now, |open| process_running(open.pid, open.start))
}

fn settle_with(dir: &Path, own: Option<u32>, now: u64, running: impl Fn(&Open) -> bool) -> Result<Option<Session>, String> {
    let Some(open) = read_open(dir) else { return Ok(None) };
    let end = if own == Some(open.pid) {
        now
    } else if running(&open) {
        return Ok(None);
    } else {
        let log = open.log.as_deref().and_then(|l| modified(Path::new(l))).unwrap_or(0);
        modified(&dir.join(OPEN)).unwrap_or(0).max(log).min(now)
    };
    let path = dir.join(OPEN);
    std::fs::remove_file(&path).map_err(|e| crate::lang::file_error("err.remove", &path, &e))?;
    if (open.from_log && open.log.is_none()) || (open.game.is_some() && !open.seen) {
        return Ok(None); // only the launcher's menu was open
    }
    let session = Session { start: open.start, end, runtime: open.runtime, label: open.label, profile: open.profile, fps: None };
    if session.secs() < MIN_SECS {
        return Ok(None);
    }
    append(dir, &session)?;
    Ok(Some(session))
}

/// The sessions file is written from the window and from the thread that reads a recording.
static FILE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn file_lock() -> std::sync::MutexGuard<'static, ()> {
    FILE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn append(dir: &Path, session: &Session) -> Result<(), String> {
    let _held = file_lock();
    let path = dir.join(SESSIONS);
    let line = serde_json::to_string(session).map_err(|e| e.to_string())?;
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&path).map_err(|e| crate::lang::file_error("err.open", &path, &e))?;
    writeln!(file, "{line}").map_err(|e| crate::lang::file_error("err.write", &path, &e))
}

/// Every finished session, oldest first; a line that does not read is skipped.
pub fn load(dir: &Path) -> Vec<Session> {
    let text = std::fs::read_to_string(dir.join(SESSIONS)).unwrap_or_default();
    text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

/// A renamed profile keeps its time: its sessions (and a running one) carry the new name. Other lines,
/// also unreadable ones, stay as they are.
pub fn rename_profile(dir: &Path, from: &str, to: &str) -> Result<(), String> {
    let same = |name: &str| name.eq_ignore_ascii_case(from);
    if let Some(mut open) = read_open(dir)
        && open.profile.as_deref().is_some_and(same)
    {
        open.profile = Some(to.to_owned());
        write_open(dir, &open)?;
    }
    rewrite(dir, |s| {
        s.profile.as_deref().is_some_and(same).then(|| Session { profile: Some(to.to_owned()), ..s.clone() })
    })
}

/// Writes a measurement into the finished session.
pub fn measured(dir: &Path, session: &Session, fps: Measured) -> Result<(), String> {
    rewrite(dir, |s| (s == session).then(|| Session { fps: Some(fps), ..s.clone() }))
}

/// Replaces the session lines `change` answers for; every other line, also an unreadable one, stays.
fn rewrite(dir: &Path, change: impl Fn(&Session) -> Option<Session>) -> Result<(), String> {
    let _held = file_lock();
    let path = dir.join(SESSIONS);
    let Ok(text) = std::fs::read_to_string(&path) else { return Ok(()) };
    let mut out = String::new();
    let mut changed = false;
    for line in text.lines() {
        match serde_json::from_str::<Session>(line).ok().and_then(|s| change(&s)) {
            Some(s) => {
                out.push_str(&serde_json::to_string(&s).map_err(|e| e.to_string())?);
                changed = true;
            }
            None => out.push_str(line),
        }
        out.push('\n');
    }
    if !changed {
        return Ok(());
    }
    let temp = dir.join(format!("{SESSIONS}.tmp"));
    std::fs::write(&temp, out).map_err(|e| crate::lang::file_error("err.write", &temp, &e))?;
    std::fs::rename(&temp, &path).map_err(|e| crate::lang::file_error("err.replace", &path, &e))
}

/// What the pages show.
#[derive(Debug, Serialize)]
pub struct Summary {
    pub total: u64,
    /// Most played first.
    pub runtimes: Vec<RuntimeTime>,
    /// One per existing profile, in the order given.
    pub profiles: Vec<ProfileTime>,
    /// Time of profiles that no longer exist (still in the total).
    pub gone: u64,
    /// The newest sessions first.
    pub recent: Vec<Recent>,
}

#[derive(Debug, Serialize)]
pub struct RuntimeTime {
    pub id: String,
    pub label: String,
    pub secs: u64,
    pub sessions: usize,
    pub last_secs: u64,
    pub last_end: u64,
    /// The measured sessions' numbers, one per kind of frame generation.
    pub fps: Vec<Measured>,
}

#[derive(Debug, Serialize)]
pub struct ProfileTime {
    pub name: String,
    pub secs: u64,
}

#[derive(Debug, Serialize)]
pub struct Recent {
    pub start: u64,
    pub end: u64,
    pub secs: u64,
    pub label: String,
    pub profile: Option<String>,
    /// The session's profile was deleted since.
    pub gone: bool,
    pub fps: Option<Measured>,
}

/// The mean of the measured sessions, weighted by their length, kept apart by frame generation: numbers
/// with and without it do not compare.
fn averages(sessions: &[&Session]) -> Vec<Measured> {
    let mut kinds: Vec<(Option<FrameGen>, f64, f64, f64)> = Vec::new();
    for s in sessions {
        let Some(m) = s.fps else { continue };
        let at = kinds.iter().position(|k| k.0 == m.frame_gen).unwrap_or_else(|| {
            kinds.push((m.frame_gen, 0.0, 0.0, 0.0));
            kinds.len() - 1
        });
        let weight = s.secs().max(1) as f64;
        let kind = &mut kinds[at];
        kind.1 += f64::from(m.avg) * weight;
        kind.2 += f64::from(m.low) * weight;
        kind.3 += weight;
    }
    kinds.into_iter().map(|(frame_gen, avg, low, weight)| Measured { avg: (avg / weight) as f32, low: (low / weight) as f32, frame_gen }).collect()
}

impl Summary {
    /// Every run name through `shown` (the stored English name in Kira's language).
    pub fn relabel(&mut self, shown: impl Fn(&str) -> String) {
        for r in &mut self.runtimes {
            r.label = shown(&r.label);
        }
        for r in &mut self.recent {
            r.label = shown(&r.label);
        }
    }
}

pub fn summary(sessions: &[Session], profiles: &[String]) -> Summary {
    let mut sorted: Vec<&Session> = sessions.iter().collect();
    sorted.sort_by_key(|s| s.start);
    let mut runtimes: Vec<RuntimeTime> = Vec::new();
    for s in &sorted {
        let at = runtimes.iter().position(|r| r.id == s.runtime).unwrap_or_else(|| {
            runtimes.push(RuntimeTime { id: s.runtime.clone(), label: String::new(), secs: 0, sessions: 0, last_secs: 0, last_end: 0, fps: Vec::new() });
            runtimes.len() - 1
        });
        let r = &mut runtimes[at];
        r.label.clone_from(&s.label);
        r.secs += s.secs();
        r.sessions += 1;
        (r.last_secs, r.last_end) = (s.secs(), s.end);
    }
    for r in &mut runtimes {
        r.fps = averages(&sorted.iter().copied().filter(|s| s.runtime == r.id).collect::<Vec<_>>());
    }
    runtimes.sort_by_key(|r| std::cmp::Reverse(r.secs));
    let exists = |name: &str| profiles.iter().any(|p| p.eq_ignore_ascii_case(name));
    let by_profile = profiles
        .iter()
        .map(|name| {
            let secs = sorted.iter().filter(|s| s.profile.as_deref().is_some_and(|p| p.eq_ignore_ascii_case(name))).map(|s| s.secs()).sum();
            ProfileTime { name: name.clone(), secs }
        })
        .collect();
    let gone = sorted.iter().filter(|s| s.profile.as_deref().is_some_and(|p| !exists(p))).map(|s| s.secs()).sum();
    let recent = sorted
        .iter()
        .rev()
        .take(RECENT)
        .map(|s| Recent {
            start: s.start,
            end: s.end,
            secs: s.secs(),
            label: s.label.clone(),
            profile: s.profile.clone(),
            gone: s.profile.as_deref().is_some_and(|p| !exists(p)),
            fps: s.fps,
        })
        .collect();
    Summary { total: sorted.iter().map(|s| s.secs()).sum(), runtimes, profiles: by_profile, gone, recent }
}

/// The open session's process still lives and is the one Kira started (a reused process id is not).
fn process_running(pid: u32, started: u64) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME};
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    const STILL_ACTIVE: u32 = 259;
    const FILETIME_TO_UNIX: u64 = 11_644_473_600;
    // SAFETY: the handle is closed before returning; every out pointer names a local that lives for the call.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let mut code = 0u32;
        let (mut made, mut a, mut b, mut c) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
        let alive = GetExitCodeProcess(handle, &mut code) != 0 && code == STILL_ACTIVE;
        let times = GetProcessTimes(handle, &mut made, &mut a, &mut b, &mut c) != 0;
        CloseHandle(handle);
        let ticks = (u64::from(made.dwHighDateTime) << 32) | u64::from(made.dwLowDateTime);
        let created = (ticks / 10_000_000).saturating_sub(FILETIME_TO_UNIX);
        alive && (!times || created <= started + 10)
    }
}

/// `%LOCALAPPDATA%\kira` (the same folder as `launcher.json`).
pub fn dir() -> Option<PathBuf> {
    crate::config::data_home()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kira-launcher-playtime-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn open(pid: u32, start: u64, profile: Option<&str>) -> Open {
        Open { pid, start, runtime: "cnf-amd".into(), label: "CNF AMD".into(), profile: profile.map(str::to_owned), log: None, from_log: false, game: None, seen: false }
    }

    /// Real `tasklist` on this PC (a desktop session runs explorer.exe).
    #[test]
    #[ignore = "asks the real tasklist"]
    fn a_running_program_is_found_by_its_file_name() {
        assert!(program_running("Explorer.EXE"));
        assert!(!program_running("kira-no-such-program.exe"));
    }

    #[test]
    fn a_builds_own_launcher_counts_only_while_the_game_runs() {
        let dir = test_dir("own-launcher");
        let mut mark = open(40, T, None);
        mark.runtime = "skuza-oss-vodka".into();
        mark.game = Some("game_scarlett_master.exe".into());
        begin(&dir, &mark).unwrap();
        // An hour in the launcher's menu: no game yet, nothing happens.
        assert_eq!(track_game(&dir, false, T + 3600).unwrap(), None);
        assert_eq!(read_open(&dir).unwrap().start, T, "still waiting");
        // The game appears: the session starts there.
        assert_eq!(track_game(&dir, true, T + 3600).unwrap(), None);
        assert_eq!(track_game(&dir, true, T + 4000).unwrap(), None, "running: nothing changes");
        let seen = read_open(&dir).unwrap();
        assert!(seen.seen && seen.start == T + 3600);
        // It ends after 30 minutes; the launcher stays open and the mark waits for the next game.
        let done = track_game(&dir, false, T + 3600 + 1800).unwrap().unwrap();
        assert_eq!((done.start, done.end, done.runtime.as_str()), (T + 3600, T + 5400, "skuza-oss-vodka"));
        let waiting = read_open(&dir).unwrap();
        assert!(!waiting.seen && waiting.start == T + 5400);
        // A second game of 10 minutes, then the launcher closes while it still ran: the end is the launcher's.
        track_game(&dir, true, T + 6000).unwrap();
        let second = settle_with(&dir, Some(40), T + 6600, |_| true).unwrap().unwrap();
        assert_eq!(second.secs(), 600);
        assert_eq!(load(&dir).iter().map(Session::secs).sum::<u64>(), 1800 + 600, "menu time never counted");
        // A launcher closed without any game adds nothing.
        begin(&dir, &mark).unwrap();
        assert_eq!(settle_with(&dir, Some(40), T + 99_999, |_| true).unwrap(), None);
        // A start under a minute adds nothing.
        track_game(&dir, true, T + 100_000).unwrap();
        assert_eq!(track_game(&dir, false, T + 100_030).unwrap(), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn set_modified(path: &Path, secs: u64) {
        let file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
        file.set_modified(UNIX_EPOCH + Duration::from_secs(secs)).unwrap();
    }

    const T: u64 = 1_800_000_000;

    #[test]
    fn a_session_is_added_when_its_run_ends() {
        let dir = test_dir("add");
        begin(&dir, &open(10, T, Some("Default"))).unwrap();
        let done = settle_with(&dir, Some(10), T + 2 * 3600 + 5 * 60, |_| true).unwrap().unwrap();
        assert_eq!((done.start, done.end, done.profile.as_deref()), (T, T + 7500, Some("Default")));
        assert!(read_open(&dir).is_none(), "the mark is gone");
        assert_eq!(load(&dir), vec![done]);
        assert_eq!(settle_with(&dir, Some(10), T + 9000, |_| true).unwrap(), None, "nothing open, nothing added");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_start_under_one_minute_adds_nothing() {
        let dir = test_dir("short");
        begin(&dir, &open(11, T, None)).unwrap();
        assert_eq!(settle_with(&dir, Some(11), T + MIN_SECS - 1, |_| false).unwrap(), None);
        assert!(load(&dir).is_empty() && read_open(&dir).is_none());
        begin(&dir, &open(12, T, None)).unwrap();
        assert!(settle_with(&dir, Some(12), T + MIN_SECS, |_| false).unwrap().is_some(), "exactly a minute counts");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_session_left_open_is_finished_at_the_next_start() {
        let dir = test_dir("restart");
        let log = dir.join("play.log");
        std::fs::write(&log, "x").unwrap();
        let mut mark = open(20, T, Some("Story"));
        mark.log = Some(log.display().to_string());
        begin(&dir, &mark).unwrap();
        set_modified(&dir.join(OPEN), T + 1000);
        set_modified(&log, T + 5400);
        let now = T + 86_400;
        assert_eq!(settle_with(&dir, None, now, |_| true).unwrap(), None, "the game still runs: the mark stays");
        assert!(read_open(&dir).is_some());
        let done = settle_with(&dir, None, now, |_| false).unwrap().unwrap();
        assert_eq!(done.end, T + 5400, "the later of the mark and the log");
        // Without a log the mark's last touch counts.
        begin(&dir, &open(21, T + 100_000, None)).unwrap();
        set_modified(&dir.join(OPEN), T + 100_000 + 600);
        let done = settle_with(&dir, None, now + 200_000, |_| false).unwrap().unwrap();
        assert_eq!(done.secs(), 600);
        assert_eq!(load(&dir).len(), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_end_never_lies_in_the_future() {
        let dir = test_dir("future");
        begin(&dir, &open(22, T, None)).unwrap();
        set_modified(&dir.join(OPEN), T + 99_999);
        let done = settle_with(&dir, None, T + 3600, |_| false).unwrap().unwrap();
        assert_eq!(done.end, T + 3600);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_launcher_counts_from_its_log_and_not_at_all_without_one() {
        let dir = test_dir("launcher");
        let mut mark = open(30, T, None);
        mark.runtime = "revictory".into();
        mark.from_log = true;
        begin(&dir, &mark).unwrap();
        assert_eq!(settle_with(&dir, Some(30), T + 7200, |_| false).unwrap(), None, "only its menu was open");
        assert!(load(&dir).is_empty());

        begin(&dir, &mark).unwrap();
        let log = dir.join("play-1.log");
        std::fs::write(&log, "x").unwrap();
        // The log appears now (a real time); the session starts there, not at the launcher's start.
        let real = now();
        let mut early = mark.clone();
        early.start = real - 3600;
        begin(&dir, &early).unwrap();
        upkeep(&dir, Some(&log), real);
        let noted = read_open(&dir).unwrap();
        assert_eq!(noted.log.as_deref(), Some(log.display().to_string().as_str()));
        assert!(noted.start >= real - 5, "start moved to the log's creation: {} vs {real}", noted.start);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_mark_is_touched_every_half_minute_not_more_often() {
        let dir = test_dir("beat");
        let base = now() - 1000; // a touch writes the real time
        begin(&dir, &open(40, base, None)).unwrap();
        let mark = dir.join(OPEN);
        set_modified(&mark, base + 100);
        upkeep(&dir, None, base + 100 + BEAT_SECS - 1);
        assert_eq!(modified(&mark), Some(base + 100), "too early");
        upkeep(&dir, None, base + 100 + BEAT_SECS);
        assert!(modified(&mark).unwrap() > base + 100, "touched");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn session(runtime: &str, label: &str, start: u64, mins: u64, profile: Option<&str>) -> Session {
        Session { start, end: start + mins * 60, runtime: runtime.into(), label: label.into(), profile: profile.map(str::to_owned), fps: None }
    }

    #[test]
    fn a_measurement_is_written_into_its_session_only() {
        let dir = test_dir("measured");
        let (first, second) = (session("larp", "LarpCity", T, 10, None), session("larp", "LarpCity", T + 10_000, 10, None));
        append(&dir, &first).unwrap();
        append(&dir, &second).unwrap();
        let fps = Measured { avg: 42.0, low: 18.5, frame_gen: Some(FrameGen::On(2)) };
        measured(&dir, &second, fps).unwrap();
        let all = load(&dir);
        assert_eq!((all[0].fps, all[1].fps), (None, Some(fps)));
        let text = std::fs::read_to_string(dir.join(SESSIONS)).unwrap();
        assert!(text.contains(r#""frame_gen":{"on":2}"#) && !text.lines().next().unwrap().contains("fps"), "{text}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_builds_average_is_weighted_by_length_and_kept_apart_by_frame_generation() {
        let run = |start, mins, avg, frame_gen| Session {
            fps: Some(Measured { avg, low: avg / 2.0, frame_gen }),
            ..session("larp", "LarpCity", start, mins, None)
        };
        let all = [
            run(T, 10, 30.0, Some(FrameGen::Off)),
            run(T + 10_000, 30, 50.0, Some(FrameGen::Off)),
            run(T + 20_000, 10, 80.0, Some(FrameGen::On(2))),
            session("larp", "LarpCity", T + 30_000, 90, None),
        ];
        let sum = summary(&all, &[]);
        assert_eq!(
            sum.runtimes[0].fps,
            [Measured { avg: 45.0, low: 22.5, frame_gen: Some(FrameGen::Off) }, Measured { avg: 80.0, low: 40.0, frame_gen: Some(FrameGen::On(2)) }],
        );
        assert_eq!((sum.recent[0].fps, sum.recent[1].fps), (None, all[2].fps), "an unmeasured session shows nothing");
    }

    #[test]
    fn a_renamed_profile_keeps_its_time_and_a_deleted_one_stays_in_the_total() {
        let dir = test_dir("rename");
        for s in [
            session("cnf-amd", "CNF AMD", T, 60, Some("Story")),
            session("larp", "LarpCity", T + 10_000, 30, Some("Default")),
            session("darner", "Darner (official)", T + 20_000, 10, None),
        ] {
            append(&dir, &s).unwrap();
        }
        std::fs::write(dir.join(SESSIONS), format!("{}not json\n", std::fs::read_to_string(dir.join(SESSIONS)).unwrap())).unwrap();
        rename_profile(&dir, "story", "Main story").unwrap();
        let text = std::fs::read_to_string(dir.join(SESSIONS)).unwrap();
        assert!(text.contains("not json"), "an unreadable line is kept");
        let all = load(&dir);
        assert_eq!(all.len(), 3);
        let names = ["Main story".to_owned(), "Default".to_owned()];
        let sum = summary(&all, &names);
        assert_eq!(sum.profiles[0].secs, 3600, "the rename keeps the time");
        assert_eq!((sum.total, sum.gone), (6000, 0));
        // Deleted: only Default is left.
        let sum = summary(&all, &["Default".to_owned()]);
        assert_eq!((sum.total, sum.gone), (6000, 3600), "the deleted profile's hour stays in the total");
        assert!(sum.recent.iter().any(|r| r.gone && r.profile.as_deref() == Some("Main story")));
        assert!(sum.recent.iter().any(|r| !r.gone && r.profile.is_none()), "a build without profiles is not a deleted profile");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_summary_adds_up_per_runtime_and_lists_ten_sessions() {
        let all: Vec<Session> = (0..12).map(|i| session(if i % 2 == 0 { "cnf-amd" } else { "larp" }, "x", T + i * 10_000, 10 + i, None)).collect();
        let sum = summary(&all, &[]);
        assert_eq!(sum.recent.len(), 10);
        assert_eq!(sum.recent[0].start, T + 11 * 10_000, "newest first");
        assert_eq!(sum.runtimes.len(), 2);
        assert!(sum.runtimes[0].secs >= sum.runtimes[1].secs, "most played first");
        let amd = sum.runtimes.iter().find(|r| r.id == "cnf-amd").unwrap();
        assert_eq!((amd.sessions, amd.last_secs), (6, 20 * 60), "the last session is the newest one");
        assert_eq!(summary(&[], &["Default".to_owned()]).total, 0);
    }

    #[test]
    fn relabel_names_every_run_again_and_keeps_the_times() {
        let all = [session("cnf-amd", "CNF AMD", T, 10, None), session("darner", "Darner (official)", T + 20_000, 10, None)];
        let mut sum = summary(&all, &[]);
        sum.relabel(|stored| format!("<{stored}>"));
        let mut names: Vec<&str> = sum.runtimes.iter().map(|r| r.label.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, ["<CNF AMD>", "<Darner (official)>"]);
        assert_eq!(sum.recent[0].label, "<Darner (official)>");
        assert_eq!(sum.total, 20 * 60);
    }

    #[test]
    fn this_process_is_running_and_a_reused_id_is_not() {
        let pid = std::process::id();
        let start = now();
        assert!(process_running(pid, start));
        assert!(!process_running(pid, start - 100_000), "a process younger than the mark's start is another one");
        assert!(!process_running(u32::MAX - 3, start));
    }
}
