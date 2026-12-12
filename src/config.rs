//! What the launcher remembers and offers: the presets (`presets.json` beside
//! kira-launcher.exe, written from the built-in copy the first time, so a new
//! preset needs no code) and the player's choices (`%LOCALAPPDATA%\kira\launcher.json`:
//! the game file and the last preset).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The presets the launcher was built with (`launcher/presets.json`).
const BUILT_IN: &str = include_str!("../presets.json");
/// The game file Kira suggests before the player picks one.
const DEFAULT_GAME: &str = r"C:\Games\Grand Theft Auto VI\game\game_scarlett_master.exe";

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub hint: String,
    pub args: Vec<String>,
}

#[derive(Deserialize)]
struct PresetFile {
    presets: Vec<Preset>,
}

/// The presets, their file, and why the file was not taken (then the built-in ones are used).
pub struct Presets {
    pub list: Vec<Preset>,
    pub file: Option<PathBuf>,
    pub problem: Option<String>,
}

fn parse(text: &str) -> Result<Vec<Preset>, String> {
    let file: PresetFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if file.presets.is_empty() {
        return Err(crate::lang::tr("cfg.err.no.presets"));
    }
    if let Some(p) = file.presets.iter().find(|p| p.id.trim().is_empty() || p.name.trim().is_empty()) {
        return Err(crate::lang::trf("cfg.err.preset.id", &[("name", &format!("{:?}", p.name))]));
    }
    Ok(file.presets)
}

fn built_in() -> Vec<Preset> {
    parse(BUILT_IN).expect("launcher/presets.json is valid (tested)") // i18n: a panic for whoever fixes the bug
}

/// The presets from `file`, writing the built-in ones there when it is missing.
pub fn load_presets(file: Option<PathBuf>) -> Presets {
    let Some(path) = file else {
        return Presets { list: built_in(), file: None, problem: None };
    };
    if !path.is_file()
        && let Err(e) = std::fs::write(&path, BUILT_IN)
    {
        let problem = crate::lang::file_error("err.write", &path, e);
        return Presets { list: built_in(), file: None, problem: Some(problem) };
    }
    match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| parse(&t)) {
        Ok(list) => Presets { list, file: Some(path), problem: None },
        Err(e) => {
            let problem = crate::lang::file_error("cfg.err.presets.not.taken", &path, e);
            Presets { list: built_in(), file: Some(path), problem: Some(problem) }
        }
    }
}

/// `presets.json` beside the launcher.
pub fn presets_file() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join("presets.json"))
}

#[derive(Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Choices {
    #[serde(default)]
    pub game: Option<String>,
    #[serde(default)]
    pub preset: Option<String>,
    /// A runtime id from `runtimes::SOURCES`; none (or the removed "kira" / "kira2") means CNF.
    #[serde(default)]
    pub runtime: Option<String>,
    /// The console CNF starts the game as: "series-x" (the default) or "series-s".
    #[serde(default)]
    pub console: Option<String>,
    /// The save profile both CNF builds start with (`profiles.rs`); none or a missing one means Default.
    #[serde(default)]
    pub profile: Option<String>,
    /// The save library folder; none means `profiles::DEFAULT_LIBRARY`.
    #[serde(default)]
    pub library: Option<String>,
    /// Per runtime id: its "Build" choice ("nvidia" or "amd"; missing means Auto, U1).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub builds: BTreeMap<String, String>,
    /// Per runtime id: its "Test releases" switch; missing means off until the first check (U1).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub test_releases: BTreeMap<String, bool>,
    /// The "Count playtime" switch (T1); missing means on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playtime: Option<bool>,
    /// The "Measure fps" switch (SS); missing means off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measure_fps: Option<bool>,
    /// The "Hide Kira while the game runs" switch (Z1); missing means off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hide_while_playing: Option<bool>,
    /// The "Show a small console while playing" switch (Z1b); missing means off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub console_window: Option<bool>,
    /// The first-start setup window was closed once (SG); missing means it opens at the next start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setup_seen: Option<bool>,
    /// The language of Kira's texts (`lang::CODES`, LN); missing means the Windows display language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The version whose "What's new" notes were shown or passed over (WN); missing means none yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub whats_new_seen: Option<String>,
    /// The "Show What's new after an update" switch (WN); missing means on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub whats_new_after_update: Option<bool>,
    /// Kira's data folder when the player moved it off `kira_home()` (FD1); missing means `kira_home()`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_folder: Option<String>,
}

/// What Kira's start does with the "What's new" window (WN).
#[derive(Debug, PartialEq)]
pub enum WhatsNew {
    /// Nothing: the notes of this version were already seen, or the setup window comes first.
    Nothing,
    /// Note this version as seen without showing it (a fresh install, or the switch is off).
    Remember,
    /// Open the window once.
    Open,
}

/// The recommended CNF: AMD optimized on an AMD card, the original otherwise.
pub fn default_runtime(maker: Option<crate::gpu::Maker>) -> &'static str {
    if maker == Some(crate::gpu::Maker::Amd) { "cnf-amd" } else { "larp" }
}

/// The consoles CNF can start the game as (larp's `--console`).
pub const CONSOLES: [&str; 2] = ["series-x", "series-s"];

impl Choices {
    /// The chosen runtime's id (also an added build's); an unknown one counts as the recommended CNF.
    pub fn runtime(&self) -> &str {
        match self.runtime.as_deref() {
            Some(id) if crate::runtimes::source(id).is_some() || crate::added::known(id) => id,
            _ => default_runtime(crate::gpu::maker()),
        }
    }

    /// Whether Kira records and shows playtime (T1).
    pub fn count_playtime(&self) -> bool {
        self.playtime != Some(false)
    }

    /// Whether Kira measures fps while a session is counted (SS).
    pub fn measure_fps(&self) -> bool {
        self.measure_fps == Some(true)
    }

    /// Whether Kira goes to the tray while the game runs (Z1).
    pub fn hide_while_playing(&self) -> bool {
        self.hide_while_playing == Some(true)
    }

    /// Whether a small console window shows the log while the game runs (Z1b).
    pub fn console_window(&self) -> bool {
        self.console_window == Some(true)
    }

    /// The saved language when Kira has it, else the first Windows display language Kira has, else English.
    pub fn language(&self) -> String {
        match &self.language {
            Some(code) if crate::lang::known(code) => code.clone(),
            _ => crate::lang::pick(&crate::lang::windows_tags()).to_owned(),
        }
    }

    /// Whether the "What's new" window opens after an update (WN).
    pub fn whats_new_after_update(&self) -> bool {
        self.whats_new_after_update != Some(false)
    }

    /// What the start of `version` does with the "What's new" window: it opens once for a player who
    /// had Kira before (setup done, game found), never on a fresh install, and not when switched off.
    pub fn whats_new_at_start(&self, version: &str) -> WhatsNew {
        if self.whats_new_seen.as_deref() == Some(version) {
            return WhatsNew::Nothing;
        }
        if self.setup_seen != Some(true) || !self.whats_new_after_update() {
            return WhatsNew::Remember;
        }
        if self.needs_setup() { WhatsNew::Nothing } else { WhatsNew::Open }
    }

    /// Whether the setup window opens at Kira's start (SG): the first start, and every start while the
    /// saved game file does not exist.
    pub fn needs_setup(&self) -> bool {
        self.setup_seen != Some(true) || !self.game().is_file()
    }

    /// The chosen console; an unknown one counts as Series X.
    pub fn console(&self) -> &'static str {
        CONSOLES.into_iter().find(|c| self.console.as_deref() == Some(*c)).unwrap_or(CONSOLES[0])
    }

    /// The chosen save profile when it exists in `root`, else Default.
    pub fn profile(&self, root: &Path) -> String {
        let chosen = self.profile.as_deref().filter(|p| !p.is_empty() && !p.starts_with('.'));
        match chosen {
            Some(name) if root.join(name).is_dir() => name.to_owned(),
            _ => crate::profiles::DEFAULT.to_owned(),
        }
    }

    pub fn library(&self) -> PathBuf {
        PathBuf::from(self.library.as_deref().unwrap_or(crate::profiles::DEFAULT_LIBRARY))
    }

    pub fn game(&self) -> PathBuf {
        PathBuf::from(self.game.as_deref().unwrap_or(DEFAULT_GAME))
    }

    /// The chosen preset, else the first one.
    pub fn preset<'a>(&self, presets: &'a [Preset]) -> Option<&'a Preset> {
        let chosen = self.preset.as_deref();
        presets.iter().find(|p| Some(p.id.as_str()) == chosen).or_else(|| presets.first())
    }
}

/// `%LOCALAPPDATA%\kira`, Kira's own folder (darner-core `HOME_DIR`).
pub fn kira_home() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()).map(|d| PathBuf::from(d).join("kira"))
}

/// The folder Kira keeps its data in (FD1): the one chosen in `launcher.json`, else `kira_home()`.
/// A chosen folder that is not there (an unplugged drive) is still returned, so Kira reports errors and
/// never starts a second set of data on C: by itself.
pub fn data_home() -> Option<PathBuf> {
    let home = kira_home()?;
    Some(chosen_data_folder(&home).unwrap_or(home))
}

/// The absolute data folder `launcher.json` in `home` names, if any.
fn chosen_data_folder(home: &Path) -> Option<PathBuf> {
    let chosen = read_choices(&home.join("launcher.json"))?.data_folder?;
    Some(PathBuf::from(chosen.trim())).filter(|p| p.is_absolute())
}

/// A rename that tries again for about two seconds while another program holds `from` or `to`:
/// a virus scanner reading a file just written or unpacked refuses it for a moment ("access
/// denied", or "used by another process" while it reads a fresh `.js` copy).
pub fn rename_soon(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut tries = 0;
    loop {
        match std::fs::rename(from, to) {
            Err(e) if held(&e) && tries < 10 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            result => return result,
        }
    }
}

/// Access denied, or Windows' sharing (32) and lock (33) violations.
fn held(e: &std::io::Error) -> bool {
    e.kind() == std::io::ErrorKind::PermissionDenied || matches!(e.raw_os_error(), Some(32 | 33))
}

fn choices_file() -> Option<PathBuf> {
    Some(kira_home()?.join("launcher.json"))
}

pub fn load_choices() -> Choices {
    choices_file().and_then(|f| read_choices(&f)).unwrap_or_default()
}

fn read_choices(file: &Path) -> Option<Choices> {
    serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()
}

pub fn save_choices(choices: &Choices) -> Result<(), String> {
    let file = choices_file().ok_or_else(|| crate::lang::tr("err.localappdata"))?;
    write_choices(&file, choices)
}

fn write_choices(file: &Path, choices: &Choices) -> Result<(), String> {
    let text = serde_json::to_string_pretty(choices).map_err(|e| e.to_string())?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| crate::lang::file_error("err.create", dir, e))?;
    }
    std::fs::write(file, text).map_err(|e| crate::lang::file_error("err.save", file, e))
}

/// The title's saves (`data\<title>\saves`, darner-hle `Title::saves`), else the data folder.
pub fn saves_dir() -> Option<PathBuf> {
    let data = data_home()?.join("data");
    let titles = std::fs::read_dir(&data).ok()?.flatten().map(|e| e.path().join("saves"));
    let saves = titles.filter(|p| p.is_dir()).collect::<Vec<_>>();
    match saves.as_slice() {
        [one] => Some(one.clone()),
        _ => Some(data),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kira-launcher-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_data_folder_is_the_pointer_in_launcher_json() {
        let home = temp("data-pointer");
        assert_eq!(chosen_data_folder(&home), None, "no launcher.json: the kira folder");
        std::fs::write(home.join("launcher.json"), r#"{ "game": "x" }"#).unwrap();
        assert_eq!(chosen_data_folder(&home), None, "no pointer: the kira folder");
        std::fs::write(home.join("launcher.json"), r#"{ "data_folder": "D:\\Kira data " }"#).unwrap();
        assert_eq!(chosen_data_folder(&home), Some(PathBuf::from(r"D:\Kira data")));
        for bad in ["", "   ", "data", r"..\data", r"\data"] {
            let text = serde_json::json!({ "data_folder": bad }).to_string();
            std::fs::write(home.join("launcher.json"), text).unwrap();
            assert_eq!(chosen_data_folder(&home), None, "{bad:?} is not an absolute folder");
        }
        std::fs::write(home.join("launcher.json"), "{ broken").unwrap();
        assert_eq!(chosen_data_folder(&home), None, "a broken file: the kira folder");
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn the_pointer_survives_a_save_and_old_files_still_load() {
        let home = temp("data-pointer-save");
        let file = home.join("launcher.json");
        let choices = Choices { data_folder: Some(r"D:\Kira".into()), ..Choices::default() };
        write_choices(&file, &choices).unwrap();
        assert_eq!(read_choices(&file).unwrap(), choices);
        write_choices(&file, &Choices::default()).unwrap();
        assert!(!std::fs::read_to_string(&file).unwrap().contains("data_folder"), "unset: not written");
        std::fs::write(&file, r#"{ "game": "g", "runtime": "cnf" }"#).unwrap();
        assert_eq!(read_choices(&file).unwrap().data_folder, None, "an older file has no pointer");
        std::fs::remove_dir_all(&home).unwrap();
    }

    /// Only the fixed places may ask for `kira_home()` (the pointer file, the installed copy and its
    /// updater); everything else asks for `data_home()`, so a new file cannot be forgotten by a move.
    #[test]
    fn only_the_fixed_places_use_kira_home() {
        fn walk(dir: &Path, found: &mut Vec<(String, String)>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, found);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    let code = text.split("#[cfg(test)]").next().unwrap().to_owned();
                    found.push((path.file_name().unwrap().to_string_lossy().into_owned(), code));
                }
            }
        }
        let mut files = Vec::new();
        walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
        assert!(files.len() > 20, "the sources were found");
        // (file, uses of `kira_home()`, uses of the LOCALAPPDATA variable)
        let allowed = [("config.rs", 3, 1), ("datamove.rs", 2, 0), ("update.rs", 2, 0), ("profiles.rs", 0, 1), ("runtimes.rs", 0, 2)];
        for (name, code) in &files {
            let code = code.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
            let (kira, env) = (code.matches("kira_home()").count(), code.matches("var_os(\"LOCALAPPDATA\")").count());
            let (want_kira, want_env) = allowed.iter().find(|a| a.0 == name).map(|a| (a.1, a.2)).unwrap_or((0, 0));
            assert_eq!(kira, want_kira, "{name}: uses of kira_home()");
            assert_eq!(env, want_env, "{name}: reads of LOCALAPPDATA");
        }
    }

    #[test]
    fn the_built_in_presets_are_valid_and_unique() {
        let list = built_in();
        let mut ids: Vec<&str> = list.iter().map(|p| p.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), list.len());
        assert_eq!(list[0].id, "amd-quality");
        for p in &list {
            let guard = p.args.windows(2).any(|w| w == ["--set", "DARNER_AMD_LOSS_GUARD=off"]);
            assert!(guard, "{} turns the loss guard off", p.id);
        }
    }

    #[test]
    fn a_broken_presets_file_falls_back_to_the_built_in_ones() {
        let dir = std::env::temp_dir().join(format!("kira-launcher-presets-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("presets.json");
        let first = load_presets(Some(file.clone()));
        assert!(first.problem.is_none() && file.is_file(), "a missing file is written");
        std::fs::write(&file, "{ \"presets\": [ ").unwrap();
        let broken = load_presets(Some(file.clone()));
        assert!(broken.problem.is_some());
        assert_eq!(broken.list.len(), built_in().len());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// As a virus scanner reading the old copy: the target is held without sharing for 0.6 s.
    #[test]
    fn a_held_file_is_replaced_once_it_is_free() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(format!("kira-launcher-held-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (new, kept) = (dir.join("copy.new"), dir.join("copy.txt"));
        std::fs::write(&new, "new").unwrap();
        std::fs::write(&kept, "old").unwrap();
        let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(&kept).unwrap();
        assert!(std::fs::rename(&new, &kept).is_err(), "a plain rename fails while the file is held");
        let reader = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(600));
            drop(held);
        });
        rename_soon(&new, &kept).unwrap();
        reader.join().unwrap();
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), "new");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn choices_survive_a_save_and_pick_a_known_preset() {
        let dir = std::env::temp_dir().join(format!("kira-launcher-choices-{}", std::process::id()));
        let file = dir.join("launcher.json");
        let choices = Choices {
            game: Some(r"D:\game.exe".into()),
            preset: Some("amd-native".into()),
            runtime: Some("cnf-amd".into()),
            console: Some("series-s".into()),
            profile: Some("Story".into()),
            library: Some(r"D:\saves".into()),
            builds: BTreeMap::from([("larp".into(), "nvidia".into())]),
            test_releases: BTreeMap::from([("larp".into(), true), ("darner".into(), false)]),
            playtime: Some(false),
            measure_fps: Some(true),
            hide_while_playing: Some(true),
            console_window: Some(true),
            setup_seen: Some(true),
            language: Some("de".into()),
            whats_new_seen: Some("1.3.2".into()),
            whats_new_after_update: Some(false),
            data_folder: Some(r"D:\Kira".into()),
        };
        write_choices(&file, &choices).unwrap();
        assert_eq!(read_choices(&file).unwrap().language(), "de");
        let unknown = Choices { language: Some("xx".into()), ..Default::default() };
        assert!(crate::lang::known(&unknown.language()), "an unknown saved language falls back to one Kira has");
        assert!(read_choices(&file).unwrap().hide_while_playing() && !Choices::default().hide_while_playing(), "hiding is off unless switched on");
        assert!(read_choices(&file).unwrap().console_window() && !Choices::default().console_window(), "the console is off unless switched on");
        let old: Choices = serde_json::from_str(r#"{"game":"D:\\game.exe","playtime":false}"#).expect("a file from before Z1 still loads");
        assert!(!old.hide_while_playing() && !old.console_window());
        assert_eq!(read_choices(&file), Some(choices));
        assert_eq!(read_choices(&file).unwrap().runtime(), "cnf-amd");
        assert_eq!(read_choices(&file).unwrap().console(), "series-s");
        assert!(!read_choices(&file).unwrap().count_playtime() && Choices::default().count_playtime(), "playtime counts unless switched off");
        let list = built_in();
        let unknown =
            Choices { game: None, preset: Some("gone".into()), runtime: Some("gone".into()), console: Some("ps5".into()), ..Default::default() };
        assert_eq!(unknown.preset(&list).map(|p| p.id.as_str()), Some("amd-quality"));
        assert_eq!(unknown.game(), PathBuf::from(DEFAULT_GAME));
        let recommended = default_runtime(crate::gpu::maker());
        assert_eq!(unknown.runtime(), recommended);
        assert_eq!(unknown.console(), "series-x");
        let old_file = r#"{"game":null,"preset":"amd-native"}"#; // written by launcher 0.4.0
        let old = serde_json::from_str::<Choices>(old_file).unwrap();
        assert_eq!((old.runtime(), old.console()), (recommended, "series-x"));
        assert!(old.builds.is_empty() && old.test_releases.is_empty(), "a file from before U1 loads with no choices");
        let empty = serde_json::to_string(&Choices::default()).unwrap();
        assert!(!empty.contains("builds") && !empty.contains("test_releases") && !empty.contains("playtime"), "nothing written until chosen");
        for removed in ["kira", "kira2"] {
            let old = Choices { runtime: Some(removed.into()), ..Choices::default() };
            assert_eq!(old.runtime(), recommended, "{removed} is gone from the launcher");
        }
        assert_eq!(default_runtime(Some(crate::gpu::Maker::Amd)), "cnf-amd");
        assert_eq!(default_runtime(Some(crate::gpu::Maker::Nvidia)), "larp");
        assert_eq!(default_runtime(None), "larp");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_setup_opens_on_the_first_start_and_while_the_game_is_missing() {
        let dir = std::env::temp_dir().join(format!("kira-launcher-setup-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("game_scarlett_master.exe");
        std::fs::write(&exe, b"").unwrap();
        let game = Some(exe.display().to_string());
        assert!(Choices::default().needs_setup(), "first start");
        assert!(Choices { game: game.clone(), ..Default::default() }.needs_setup(), "a game but never closed");
        assert!(!Choices { game: game.clone(), setup_seen: Some(true), ..Default::default() }.needs_setup());
        let gone = Some(dir.join("gone.exe").display().to_string());
        assert!(Choices { game: gone, setup_seen: Some(true), ..Default::default() }.needs_setup(), "the game file is gone");
        let old: Choices = serde_json::from_str(r#"{"game":"D:\\game.exe"}"#).expect("a file from before SG still loads");
        assert_eq!(old.setup_seen, None);
        assert!(!serde_json::to_string(&Choices::default()).unwrap().contains("setup_seen"), "nothing written until closed");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_whats_new_window_opens_once_after_an_update() {
        let dir = std::env::temp_dir().join(format!("kira-launcher-whatsnew-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("game_scarlett_master.exe");
        std::fs::write(&exe, b"").unwrap();
        let game = Some(exe.display().to_string());
        let old_player = Choices { game: game.clone(), setup_seen: Some(true), ..Default::default() };
        assert_eq!(old_player.whats_new_at_start("1.4.0"), WhatsNew::Open, "a player from before WN, first start of the update");
        let seen = Choices { whats_new_seen: Some("1.4.0".into()), ..old_player };
        assert_eq!(seen.whats_new_at_start("1.4.0"), WhatsNew::Nothing, "shown once");
        assert_eq!(seen.whats_new_at_start("1.4.1"), WhatsNew::Open, "the next update shows it again");
        let fresh = Choices { game: game.clone(), ..Default::default() };
        assert_eq!(fresh.whats_new_at_start("1.4.0"), WhatsNew::Remember, "a fresh install: setup first, no notes");
        let off = Choices { game: game.clone(), setup_seen: Some(true), whats_new_after_update: Some(false), ..Default::default() };
        assert_eq!(off.whats_new_at_start("1.4.0"), WhatsNew::Remember, "switched off: noted, not shown");
        let gone = Choices { game: Some(dir.join("gone.exe").display().to_string()), setup_seen: Some(true), ..Default::default() };
        assert_eq!(gone.whats_new_at_start("1.4.0"), WhatsNew::Nothing, "the setup window comes first");
        assert!(Choices::default().whats_new_after_update(), "on unless switched off");
        let empty = serde_json::to_string(&Choices::default()).unwrap();
        assert!(!empty.contains("whats_new"), "nothing written until chosen");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
