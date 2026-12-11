//! Finding and checking the game for the first-start setup window (`setup.rs`).
//! Only reads: nothing is written into a game folder. What counts as the game was read from
//! two real copies on 2026-12-10: `game_scarlett_master.exe`, `MicrosoftGame.Config` listing
//! that exe under `ExecutableList`, the `data` folder and `levels.rpf`.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::lang::{tr, trf};
use crate::package::GAME_FILE;

/// Where the game usually sits on a drive (the Xbox app one is UNVERIFIED: no such copy was read).
const PLACES: [&str; 3] = [r"Games\Grand Theft Auto VI\game", r"Grand Theft Auto VI\game", r"XboxGames\Grand Theft Auto VI\Content"];
const CONFIG: &str = "MicrosoftGame.Config";
const BIG_FILE: &str = "levels.rpf";

/// A checked game file, as the setup window shows it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Game {
    /// The game's program.
    pub exe: String,
    /// `Identity Version` from MicrosoftGame.Config, when it has one.
    pub version: Option<String>,
    /// Shown under the path when the program is not `game_scarlett_master.exe`.
    pub note: Option<String>,
}

/// Checks `exe` and its folder; the error says in plain words what is missing.
pub fn check(exe: &Path) -> Result<Game, String> {
    if !exe.is_file() {
        return Err(trf("err.not.file", &[("path", &exe.display())]));
    }
    let dir = exe.parent().ok_or_else(|| tr("game.err.no.folder"))?;
    let version = check_folder(dir)?;
    let usual = exe.file_name().is_some_and(|n| n.eq_ignore_ascii_case(GAME_FILE));
    let note = (!usual).then(|| trf("game.note.name", &[("file", &GAME_FILE)]));
    Ok(Game { exe: exe.display().to_string(), version, note })
}

/// Whether `dir` holds the game; gives the game's version.
fn check_folder(dir: &Path) -> Result<Option<String>, String> {
    let missing = |what: &str| Err(trf("game.err.missing", &[("what", &what), ("path", &dir.display())]));
    if !dir.join(GAME_FILE).is_file() {
        return missing(GAME_FILE);
    }
    let Ok(config) = std::fs::read_to_string(dir.join(CONFIG)) else {
        return missing(CONFIG);
    };
    if !lists_exe(&config, GAME_FILE) {
        return Err(trf("game.err.not.listed", &[("config", &CONFIG), ("path", &dir.display()), ("file", &GAME_FILE)]));
    }
    if !dir.join("data").is_dir() {
        return missing(&tr("game.data.folder"));
    }
    if !dir.join(BIG_FILE).is_file() {
        return missing(BIG_FILE);
    }
    Ok(attribute(&config, "<Identity", "Version")) // i18n: an XML attribute name
}

/// The value of `name` in the first `tag` (`<Identity ... Version="1.0.2.1" />`).
fn attribute(xml: &str, tag: &str, name: &str) -> Option<String> {
    let start = xml.find(tag)? + tag.len();
    let end = start + xml[start..].find('>')?;
    value_of(&xml[start..end], name)
}

/// `name="value"` inside one tag's text; the name must follow white space (not `IdName=`).
fn value_of(tag: &str, name: &str) -> Option<String> {
    let key = format!("{name}=\"");
    let at = tag.match_indices(&key).find(|(i, _)| tag[..*i].ends_with(char::is_whitespace))?.0 + key.len();
    let end = at + tag[at..].find('"')?;
    Some(tag[at..end].to_owned()).filter(|v| !v.is_empty())
}

/// Whether an `<Executable Name="...">` inside `<ExecutableList>` is `exe` (any case).
fn lists_exe(xml: &str, exe: &str) -> bool {
    let Some(start) = xml.find("<ExecutableList>") else { return false };
    let end = xml[start..].find("</ExecutableList>").map_or(xml.len(), |e| start + e);
    let list = &xml[start..end];
    list.match_indices("<Executable").filter_map(|(i, _)| {
        let tag = &list[i + "<Executable".len()..];
        value_of(&tag[..tag.find('>')?], "Name") // i18n: an XML attribute name
    })
    .any(|name| name.eq_ignore_ascii_case(exe))
}

/// Every game found in the usual places of `drives` (roots such as `C:\`), in drive order.
pub fn search(drives: &[PathBuf]) -> Vec<Game> {
    let places = drives.iter().flat_map(|d| PLACES.iter().map(move |p| d.join(p)));
    places.filter(|dir| dir.is_dir()).filter_map(|dir| check(&dir.join(GAME_FILE)).ok()).collect()
}

/// The PC's fixed and removable drives (no CD drives, no network drives: they can be slow).
pub fn drives() -> Vec<PathBuf> {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    use windows_sys::Win32::System::WindowsProgramming::{DRIVE_FIXED, DRIVE_REMOVABLE};
    // SAFETY: GetLogicalDrives takes nothing and returns a bit mask.
    let mask = unsafe { GetLogicalDrives() };
    let roots = (0..26u8).filter(|i| mask & (1 << i) != 0).map(|i| format!("{}:\\", char::from(b'A' + i)));
    roots
        .filter(|root| {
            let wide: Vec<u16> = root.encode_utf16().chain([0]).collect();
            // SAFETY: `wide` is a zero-terminated UTF-16 string that lives through the call.
            let kind = unsafe { GetDriveTypeW(wide.as_ptr()) };
            kind == DRIVE_FIXED || kind == DRIVE_REMOVABLE
        })
        .map(PathBuf::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// MicrosoftGame.Config as the real copies have it (shortened, same tags and attributes).
    const REAL: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<Game configVersion="1">
  <Identity Name="RockstarGamesInc.28872443D20A7" Publisher="CN=3164F9C2" Version="1.0.2.1" />
  <ExecutableList>
    <Executable Name="game_scarlett_master.exe" Id="GTAO" TargetDeviceFamily="Scarlett" IsDevOnly="false" />
  </ExecutableList>
</Game>"#;

    /// A fresh folder in the target folder for one test.
    fn temp(name: &str) -> PathBuf {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("test-game").join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A fake game folder at `dir` with every file the check reads.
    fn fake_game(dir: &Path) {
        std::fs::create_dir_all(dir.join("data")).unwrap();
        std::fs::write(dir.join(GAME_FILE), b"exe").unwrap();
        std::fs::write(dir.join(CONFIG), REAL).unwrap();
        std::fs::write(dir.join(BIG_FILE), b"rpf").unwrap();
    }

    #[test]
    fn the_config_gives_the_version_and_the_listed_program() {
        assert_eq!(attribute(REAL, "<Identity", "Version").as_deref(), Some("1.0.2.1"));
        assert!(lists_exe(REAL, "GAME_SCARLETT_MASTER.EXE"));
        assert!(!lists_exe(REAL, "victory.exe"));
        assert!(!lists_exe("<Game><Executable Name=\"game_scarlett_master.exe\" /></Game>", GAME_FILE), "outside the list");
        assert_eq!(value_of(r#" IdName="x" Name="y""#, "Name").as_deref(), Some("y"));
        assert_eq!(attribute("<Identity Name=\"a\" />", "<Identity", "Version"), None);
    }

    #[test]
    fn a_full_game_folder_passes_and_each_missing_part_is_named() {
        let dir = temp("parts");
        fake_game(&dir);
        let exe = dir.join(GAME_FILE);
        let game = check(&exe).unwrap();
        assert_eq!((game.version.as_deref(), game.note), (Some("1.0.2.1"), None));
        std::fs::remove_file(dir.join(BIG_FILE)).unwrap();
        assert!(check(&exe).unwrap_err().contains(BIG_FILE));
        std::fs::remove_dir(dir.join("data")).unwrap();
        assert!(check(&exe).unwrap_err().contains("data folder"));
        std::fs::write(dir.join(CONFIG), REAL.replace("game_scarlett_master", "other")).unwrap();
        assert!(check(&exe).unwrap_err().contains("does not list"));
        std::fs::remove_file(dir.join(CONFIG)).unwrap();
        assert!(check(&exe).unwrap_err().contains(CONFIG));
        assert!(check(&dir.join("missing.exe")).unwrap_err().contains("is not a file"));
    }

    #[test]
    fn another_program_in_a_game_folder_is_taken_with_a_note() {
        let dir = temp("other-exe");
        fake_game(&dir);
        std::fs::write(dir.join("victory.exe"), b"exe").unwrap();
        let game = check(&dir.join("victory.exe")).unwrap();
        assert!(game.note.unwrap().contains(GAME_FILE));
        std::fs::remove_file(dir.join(GAME_FILE)).unwrap();
        assert!(check(&dir.join("victory.exe")).unwrap_err().contains(GAME_FILE), "the folder still needs the game");
    }

    #[test]
    fn the_search_finds_every_copy_in_the_usual_places_only() {
        let (c, e) = (temp("drive-c"), temp("drive-e"));
        fake_game(&c.join(PLACES[0]));
        fake_game(&e.join(PLACES[2]));
        fake_game(&e.join(r"Elsewhere\game"));
        std::fs::create_dir_all(e.join(PLACES[1])).unwrap();
        let found: Vec<String> = search(&[c.clone(), e.clone()]).into_iter().map(|g| g.exe).collect();
        let want = [c.join(PLACES[0]).join(GAME_FILE), e.join(PLACES[2]).join(GAME_FILE)];
        assert_eq!(found, want.map(|p| p.display().to_string()));
    }

    #[test]
    fn the_drive_list_has_the_system_drive() {
        let drives = drives();
        assert!(drives.iter().any(|d| d.as_os_str().eq_ignore_ascii_case(r"C:\")), "{drives:?}");
    }

    /// Reads this PC's real drives (run with `cargo test -- --ignored this_pc_games`).
    #[test]
    #[ignore = "reads this PC"]
    fn this_pc_games() {
        for game in search(&drives()) {
            println!("{game:?}");
        }
    }
}
