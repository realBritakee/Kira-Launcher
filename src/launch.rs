//! One run of kira.exe: start, stop, and the lines it writes. Its console
//! output and its play log (`%LOCALAPPDATA%\kira\logs\darner-play-<stamp>-<pid>.log`,
//! named by kira.exe's process id, play.rs `log_file`) go into one list of
//! lines that the page asks for by index.

use crate::lang::{file_error, trf};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

/// No console window for kira.exe or taskkill (the launcher shows the output).
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
/// Lines kept for the page; older ones are dropped.
const KEEP: usize = 5_000;

#[derive(Default)]
pub struct Lines {
    /// Index of `list[0]` since the launcher started.
    first: usize,
    list: Vec<String>,
}

impl Lines {
    pub fn push(&mut self, line: String) {
        self.list.push(line);
        if self.list.len() > KEEP {
            let drop = self.list.len() - KEEP;
            self.list.drain(..drop);
            self.first += drop;
        }
    }

    /// Lines from index `since` on, and the index after the last one.
    pub fn since(&self, since: usize) -> (Vec<String>, usize) {
        let from = since.saturating_sub(self.first).min(self.list.len());
        (self.list[from..].to_vec(), self.next())
    }

    /// The index the next line will get.
    pub fn next(&self) -> usize {
        self.first + self.list.len()
    }
}

pub struct Run {
    child: Child,
    pub pid: u32,
    pub log: Arc<Mutex<Option<PathBuf>>>,
    /// The player pressed Stop: the exit code taskkill leaves is no error.
    pub stopped: bool,
    /// The crash page has been told how this run ended (once per run).
    pub noted: bool,
    /// Index of the first line this program wrote (what it printed, not what Kira said before).
    pub output_from: usize,
    /// When the run began and when it was first seen ended.
    started: Instant,
    ended_at: Option<Instant>,
    /// The "start command does not fit" check has been made (once per run).
    pub misfit_checked: bool,
}

/// A run that ends sooner than this and printed a usage text was started with a command that does not fit.
const QUICK: Duration = Duration::from_secs(10);
/// Words of a program's usage text or its complaint about the arguments it got.
const USAGE_WORDS: [&str; 5] = ["usage", "unrecognized", "unknown option", "unknown argument", "unexpected argument"]; // i18n: match
/// Output lines the message shows.
const MISFIT_LINES: usize = 5;
/// How long after its end a run's last output lines are given time to arrive.
const OUTPUT_WAIT: Duration = Duration::from_millis(250);

/// The first lines of `output` when a run that lasted `ran` and was not stopped printed a usage text
/// (its start command does not fit); `None` otherwise.
pub fn misfit_output(ran: Duration, stopped: bool, output: &[String]) -> Option<Vec<String>> {
    let text: Vec<&String> = output.iter().filter(|l| !l.trim().is_empty()).collect();
    let says_usage = text.iter().any(|l| {
        let l = l.to_lowercase();
        USAGE_WORDS.iter().any(|w| l.contains(w))
    });
    (!stopped && ran < QUICK && says_usage).then(|| text.into_iter().take(MISFIT_LINES).cloned().collect())
}

/// Which file in `dir` is this run's log.
pub enum LogWatch {
    /// `<prefix>...-<pid>.log`: kira.exe and darner.exe name it by their process id.
    ByPid { dir: PathBuf, prefix: &'static str },
    /// The newest `<prefix>....log` made after the start (ReVIctory's launcher starts the game itself).
    Newest { dir: PathBuf, prefix: &'static str, since: SystemTime },
    /// One fixed file, once it was written after the start (CNF AMD's `logs\play.log`, written
    /// anew at each launch: its creation time stays the first one's, so the change time counts).
    File { path: PathBuf, since: SystemTime },
}

/// Starts `exe` (in `cwd` when given) and follows its output and its log.
/// `env` is added to the program's environment; with `save`, its console output is also
/// written to that file (larp logs to its console only), which is then this run's log.
pub fn start(
    exe: &Path,
    args: &[String],
    cwd: Option<&Path>,
    env: &[(String, String)],
    watch: Option<LogWatch>,
    save: Option<PathBuf>,
    lines: &Arc<Mutex<Lines>>,
) -> Result<Run, String> {
    let mut cmd = command(exe, args, cwd, env);
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).creation_flags(CREATE_NO_WINDOW);
    let file = match &save {
        Some(path) => Some(Arc::new(Mutex::new(open_log(path)?))),
        None => None,
    };
    let output_from = lines.lock().unwrap_or_else(|e| e.into_inner()).next();
    let mut child = cmd.spawn().map_err(|e| file_error("err.start", exe, e))?;
    let pid = child.id();
    if let Some(out) = child.stdout.take() {
        follow_pipe(out, lines.clone(), file.clone());
    }
    if let Some(err) = child.stderr.take() {
        follow_pipe(err, lines.clone(), file);
    }
    let log = Arc::new(Mutex::new(save));
    if let Some(watch) = watch {
        follow_log(pid, watch, lines.clone(), log.clone());
    }
    Ok(Run { child, pid, log, stopped: false, noted: false, output_from, started: Instant::now(), ended_at: None, misfit_checked: false })
}

/// Starts `exe` in a console window of its own, for a script that asks the player questions. Kira
/// does not read its output.
pub fn start_in_window(
    exe: &Path,
    args: &[String],
    cwd: Option<&Path>,
    env: &[(String, String)],
    lines: &Arc<Mutex<Lines>>,
) -> Result<Run, String> {
    let mut cmd = command(exe, args, cwd, env);
    cmd.creation_flags(CREATE_NEW_CONSOLE);
    let output_from = lines.lock().unwrap_or_else(|e| e.into_inner()).next();
    let child = cmd.spawn().map_err(|e| file_error("err.start", exe, e))?;
    let (pid, log) = (child.id(), Arc::new(Mutex::new(None)));
    Ok(Run { child, pid, log, stopped: false, noted: false, output_from, started: Instant::now(), ended_at: None, misfit_checked: false })
}

fn command(exe: &Path, args: &[String], cwd: Option<&Path>, env: &[(String, String)]) -> Command {
    let mut cmd = Command::new(exe);
    // No larp switch taken over from the shell Kira was started in (CNF's launch.ps1 clears them too):
    // only the ones `env` names.
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().to_ascii_uppercase().starts_with("LARP_") {
            cmd.env_remove(&name);
        }
    }
    cmd.args(args).envs(env.iter().map(|(k, v)| (k, v)));
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    cmd
}

impl Run {
    /// `Some(code)` once kira.exe has ended (`-1` without a code).
    pub fn ended(&mut self) -> Option<i32> {
        let code = match self.child.try_wait() {
            Ok(Some(status)) => Some(status.code().unwrap_or(-1)),
            Ok(None) => None,
            Err(_) => Some(-1),
        };
        if code.is_some() {
            self.ended_at.get_or_insert_with(Instant::now);
        }
        code
    }

    /// How long the run lasted, once it has been seen ended and its last output lines had time to arrive.
    pub fn lasted_settled(&self) -> Option<Duration> {
        let ended = self.ended_at.filter(|t| t.elapsed() >= OUTPUT_WAIT)?;
        Some(ended - self.started)
    }

    /// Ends kira.exe and every process it started, by its process id.
    pub fn stop(&mut self) -> Result<(), String> {
        self.stopped = true;
        let status = Command::new("taskkill")
            .args(["/PID", &self.pid.to_string(), "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| trf("err.taskkill", &[("error", &e)]))?;
        if status.success() || self.ended().is_some() {
            return Ok(());
        }
        Err(trf("err.taskkill.end", &[("pid", &self.pid)]))
    }
}

fn follow_pipe(pipe: impl Read + Send + 'static, lines: Arc<Mutex<Lines>>, save: Option<Arc<Mutex<File>>>) {
    std::thread::spawn(move || {
        for line in BufReader::new(pipe).lines().map_while(Result::ok) {
            if let Some(file) = &save {
                let _ = writeln!(file.lock().unwrap_or_else(|e| e.into_inner()), "{line}"); // the log box still has it
            }
            lines.lock().unwrap_or_else(|e| e.into_inner()).push(line);
        }
    });
}

fn open_log(path: &Path) -> Result<File, String> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|e| file_error("err.create", folder, e))?;
    }
    File::create(path).map_err(|e| file_error("err.create", path, e))
}

/// A new log file in `%LOCALAPPDATA%\kira\logs`: `<prefix><seconds since 1970>.log`.
pub fn new_log(prefix: &str) -> Option<PathBuf> {
    let secs = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    Some(logs_dir()?.join(format!("{prefix}{secs}.log")))
}

/// The play log's folder: `%LOCALAPPDATA%\kira\logs`.
pub fn logs_dir() -> Option<PathBuf> {
    crate::config::data_home().map(|h| h.join("logs"))
}

/// Shows `folder` in Explorer (which answers 1 even when it worked, so only a
/// failed start counts).
pub fn open_in_explorer(folder: &Path) -> Result<(), String> {
    Command::new("explorer.exe")
        .arg(folder)
        .spawn()
        .map(drop)
        .map_err(|e| file_error("err.open", folder, e))
}

/// The log among `files` (name, made at): by process id, or the newest made after the start.
fn pick_log(files: Vec<(String, SystemTime)>, watch: &LogWatch, pid: u32) -> Option<String> {
    match watch {
        LogWatch::ByPid { prefix, .. } => {
            let suffix = format!("-{pid}.log");
            files.into_iter().map(|(n, _)| n).find(|n| n.starts_with(prefix) && n.ends_with(&suffix))
        }
        LogWatch::Newest { prefix, since, .. } => files
            .into_iter()
            .filter(|(n, made)| n.starts_with(prefix) && n.ends_with(".log") && made >= since)
            .max_by_key(|(_, made)| *made)
            .map(|(n, _)| n),
        LogWatch::File { .. } => None,
    }
}

fn find_log(watch: &LogWatch, pid: u32) -> Option<PathBuf> {
    let dir = match watch {
        LogWatch::ByPid { dir, .. } | LogWatch::Newest { dir, .. } => dir,
        LogWatch::File { path, since } => {
            let changed = std::fs::metadata(path).and_then(|m| m.modified()).ok()?;
            return (changed >= *since).then(|| path.clone());
        }
    };
    let files = std::fs::read_dir(dir).ok()?.flatten().filter_map(|e| {
        let meta = e.metadata().ok()?;
        let made = meta.created().or_else(|_| meta.modified()).ok()?;
        Some((e.file_name().to_string_lossy().into_owned(), made))
    });
    pick_log(files.collect(), watch, pid).map(|n| dir.join(n))
}

/// Waits for the run's log file while the process lives (or 60 s), then copies
/// each new full line into `lines` until the process is gone and nothing new
/// came for a few seconds.
fn follow_log(pid: u32, watch: LogWatch, lines: Arc<Mutex<Lines>>, found: Arc<Mutex<Option<PathBuf>>>) {
    std::thread::spawn(move || {
        let mut tries = 0u32;
        let path = loop {
            if let Some(path) = find_log(&watch, pid) {
                break path;
            }
            tries += 1;
            if tries > 240 && tries.is_multiple_of(8) && !alive(pid) {
                return; // ended without a log file
            }
            std::thread::sleep(Duration::from_millis(250));
        };
        *found.lock().unwrap_or_else(|e| e.into_inner()) = Some(path.clone());
        let (mut offset, mut rest, mut quiet) = (0u64, String::new(), 0);
        while quiet < 40 {
            let got = read_from(&path, &mut offset, &mut rest);
            for line in got.iter() {
                lines.lock().unwrap_or_else(|e| e.into_inner()).push(line.clone());
            }
            quiet = if got.is_empty() && !alive(pid) { quiet + 1 } else { 0 };
            std::thread::sleep(Duration::from_millis(250));
        }
    });
}

/// Full lines added to `path` since `offset`; a cut last line waits in `rest`.
fn read_from(path: &Path, offset: &mut u64, rest: &mut String) -> Vec<String> {
    let Ok(mut file) = std::fs::File::open(path) else { return Vec::new() };
    if file.seek(SeekFrom::Start(*offset)).is_err() {
        return Vec::new();
    }
    let mut bytes = Vec::new();
    let Ok(n) = file.read_to_end(&mut bytes) else { return Vec::new() };
    *offset += n as u64;
    rest.push_str(&String::from_utf8_lossy(&bytes));
    let Some(end) = rest.rfind('\n') else { return Vec::new() };
    let done: Vec<String> = rest[..end].lines().map(|l| l.trim_end_matches('\r').to_owned()).collect();
    *rest = rest[end + 1..].to_owned();
    done
}

fn alive(pid: u32) -> bool {
    let out = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"]) // i18n: command
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    out.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains(&format!("\"{pid}\"")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_since_an_index_survive_dropping_old_ones() {
        let mut lines = Lines::default();
        for i in 0..KEEP + 10 {
            lines.push(i.to_string());
        }
        let (got, next) = lines.since(KEEP + 8);
        assert_eq!(got, vec![(KEEP + 8).to_string(), (KEEP + 9).to_string()]);
        assert_eq!(next, KEEP + 10);
        assert_eq!(lines.next(), next, "a run's first line is the index before its start");
        let (from_start, _) = lines.since(0);
        assert_eq!(from_start.first().map(String::as_str), Some("10"));
    }

    #[test]
    fn a_quick_end_with_a_usage_text_means_the_start_command_does_not_fit() {
        let out = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let usage = out(&["error: unexpected argument '--play' found", "", "Usage: revive.exe run <EXE>", "a", "b", "c", "d"]);
        let secs = Duration::from_secs;
        let shown = misfit_output(secs(1), false, &usage).unwrap();
        assert_eq!(shown.len(), MISFIT_LINES, "the first lines, without the empty one");
        assert_eq!(shown[0], "error: unexpected argument '--play' found");
        assert_eq!(misfit_output(secs(1), false, &out(&["Usage: tool [options]"])).map(|l| l.len()), Some(1), "exit code does not matter");
        assert_eq!(misfit_output(secs(30), false, &usage), None, "a long run is no misfit");
        assert_eq!(misfit_output(secs(1), true, &usage), None, "Stop is no misfit");
        assert_eq!(misfit_output(secs(1), false, &out(&["Loading shaders", "crashed"])), None, "no usage text: a crash");
        assert_eq!(misfit_output(secs(1), false, &[]), None, "no output");
    }

    #[test]
    fn the_log_is_found_by_process_id_or_as_the_newest_since_the_start() {
        let t = |s| SystemTime::UNIX_EPOCH + Duration::from_secs(s);
        let files = || {
            vec![
                ("darner-play-20261205-1-77.log".to_owned(), t(10)),
                ("darner-play-20261205-2-4242.log".to_owned(), t(20)),
                ("play-20261205-090000.log".to_owned(), t(5)),
                ("play-20261205-100000.log".to_owned(), t(30)),
                ("play-20261205-110000.log".to_owned(), t(40)),
                ("stream-20261205.log".to_owned(), t(50)),
            ]
        };
        let by_pid = LogWatch::ByPid { dir: PathBuf::new(), prefix: "darner-play-" };
        assert_eq!(pick_log(files(), &by_pid, 4242).as_deref(), Some("darner-play-20261205-2-4242.log"));
        assert_eq!(pick_log(files(), &by_pid, 42), None, "-4242 is not -42");
        let newest = LogWatch::Newest { dir: PathBuf::new(), prefix: "play-", since: t(25) };
        assert_eq!(pick_log(files(), &newest, 1).as_deref(), Some("play-20261205-110000.log"));
        let later = LogWatch::Newest { dir: PathBuf::new(), prefix: "play-", since: t(45) };
        assert_eq!(pick_log(files(), &later, 1), None, "older logs are not this run's");
    }

    #[test]
    fn a_cut_last_line_waits_for_its_end() {
        let dir = std::env::temp_dir().join(format!("kira-launcher-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("log.txt");
        std::fs::write(&path, "one\r\ntw").unwrap();
        let (mut offset, mut rest) = (0, String::new());
        assert_eq!(read_from(&path, &mut offset, &mut rest), vec!["one"]);
        std::fs::write(&path, "one\r\ntwo\n").unwrap();
        assert_eq!(read_from(&path, &mut offset, &mut rest), vec!["two"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
