//! Known start commands of Watcher builds (`starts.json`, built into Kira). Kira's own guess is the
//! VIctory form (`run <game> --console x --execute`), which several forks do not understand; read from
//! test runs (2026-12-10, the builds' own usage texts): ReVIve takes `--play --console x` and
//! finds the game by its own settings, DarlingLucia wants its `.cmd` with the game folder, kilo-nvidia
//! wants the environment variable `VICTORY_GAME_DIR` and no argument. An entry only fills in the start
//! command while the player has saved none of their own.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

const EMBEDDED: &str = include_str!("../starts.json");

/// One build's start command; `{program}` is the build's program, `{game}`, `{game_dir}` and `{console}`
/// as on the Runtimes page.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Known {
    /// `owner/name` on GitHub.
    pub repo: String,
    pub start: String,
    /// Environment variables for the run; values may use `{game}` and `{game_dir}`.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct List {
    starts: Vec<Known>,
}

/// The entries of a `starts.json` text; the first bad entry fails the whole list.
fn parse(text: &str) -> Result<Vec<Known>, String> {
    let list: List = serde_json::from_str(text).map_err(|e| format!("starts.json: {e}"))?; // i18n: own starts.json
    for k in &list.starts {
        let bad = |why: &str| Err(format!("starts.json, \"{}\": {why}.", k.repo)); // i18n: own starts.json
        if k.repo.split('/').count() != 2 || k.repo.split('/').any(str::is_empty) {
            return bad("repo is owner/name"); // i18n: own starts.json
        }
        if k.start.trim().is_empty() {
            return bad("start is empty"); // i18n: own starts.json
        }
        if k.env.keys().any(|n| n.is_empty() || n.contains('=')) {
            return bad("an environment name is empty or holds ="); // i18n: own starts.json
        }
    }
    Ok(list.starts)
}

/// The entry of `repo` (owner and name compared without case).
pub fn lookup(repo: &str) -> Option<Known> {
    parse(EMBEDDED).ok()?.into_iter().find(|k| k.repo.eq_ignore_ascii_case(repo))
}

/// The known start command of `repo` for a build whose program is `program`.
pub fn start_for(repo: &str, program: &str) -> Option<String> {
    Some(lookup(repo)?.start.replace("{program}", program))
}

/// The environment of a run of `repo`: its entry's variables, only while the saved start command is the
/// known one (a start command the player changed is theirs alone).
pub fn env_for(repo: &str, saved: &str, program: &str, game: &Path) -> Vec<(String, String)> {
    let Some(known) = lookup(repo) else { return Vec::new() };
    if known.start.replace("{program}", program) != saved.trim() {
        return Vec::new();
    }
    let folder = game.parent().map(|p| p.display().to_string()).unwrap_or_default();
    let game = game.display().to_string();
    known.env.into_iter().map(|(k, v)| (k, v.replace("{game}", &game).replace("{game_dir}", &folder))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_list_is_valid_and_names_the_three_builds() {
        let list = parse(EMBEDDED).unwrap();
        let repos: Vec<&str> = list.iter().map(|k| k.repo.as_str()).collect();
        assert_eq!(repos, ["VictoryX-dev/VictoryX", "Praisser/DarlingLucia", "Kiloutre/kilo-nvidia"]);
    }

    #[test]
    fn a_bad_list_is_refused() {
        assert!(parse("{").is_err());
        assert!(parse(r#"{"starts":[{"repo":"nobody","start":"a.exe"}]}"#).unwrap_err().contains("owner/name"));
        assert!(parse(r#"{"starts":[{"repo":"a/b","start":" "}]}"#).unwrap_err().contains("start is empty"));
        assert!(parse(r#"{"starts":[{"repo":"a/b","start":"a.exe","env":{"X=Y":"1"}}]}"#).is_err());
    }

    #[test]
    fn the_lookup_ignores_case_and_fills_the_program() {
        assert_eq!(start_for("victoryx-dev/victoryx", "x.exe").unwrap(), "\"revive.exe\" --play --console {console}");
        assert_eq!(start_for("Kiloutre/kilo-nvidia", r"bin\kilo.exe").unwrap(), r#""bin\kilo.exe""#);
        assert!(start_for("someone/else", "a.exe").is_none());
    }

    #[test]
    fn the_environment_applies_only_to_the_known_command() {
        let game = Path::new(r"C:\Dump\game_scarlett_master.exe");
        let known = start_for("Kiloutre/kilo-nvidia", "kilo.exe").unwrap();
        assert_eq!(
            env_for("Kiloutre/kilo-nvidia", &known, "kilo.exe", game),
            [("VICTORY_GAME_DIR".to_owned(), r"C:\Dump".to_owned())]
        );
        assert!(env_for("Kiloutre/kilo-nvidia", r#""kilo.exe" --other"#, "kilo.exe", game).is_empty(), "the player's own command");
        assert!(env_for("Praisser/DarlingLucia", "x", "x", game).is_empty(), "an entry without variables");
    }
}
