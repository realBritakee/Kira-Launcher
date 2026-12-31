//! SERVERS: the public servers of AmericasM (https://americasm.tech), a multiplayer program of its own.
//! Kira lists them and hands AmericasM an `americasm://connect/<server id>` link; it bundles and
//! downloads nothing of it. The list is asked for only when the page is open, at most once a minute,
//! and kept as `%LOCALAPPDATA%\kira\americasm.json` in the same way as PortWatch's board (portwatch.rs `kept`).
//!
//! Untrusted like PortWatch's data: server owners write the texts, so they are cut to one short line of
//! plain text, and only an id of the known form gets into a link. Odd entries are skipped.

use std::collections::HashSet;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;

use crate::lang::{tr, trf};

pub const SOURCE: &str = "https://americasm.tech/v1/directory";
/// Where the page's "Get AmericasM" button leads; `open_link` opens it.
pub const DOWNLOAD: &str = "https://americasm.tech/download";
const KEPT: &str = "americasm.json";
const MAX_AGE: Duration = Duration::from_secs(60);
const MOST: usize = 300;

#[derive(Clone, Debug, Default, Serialize)]
pub struct List {
    /// When this copy was fetched, seconds since 1970.
    pub fetched: u64,
    /// Why the copy is older than a minute (the last fetch failed).
    pub note: Option<String>,
    /// Windows has a program for AmericasM's links.
    pub installed: bool,
    pub servers: Vec<Server>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Server {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub tags: Vec<String>,
    pub players: u64,
    /// 0 when the server does not say.
    pub max: u64,
    pub whitelist: bool,
}

/// `cta:` and 32 lower-case hex digits. Nothing else may get into the join link.
fn valid_id(id: &str) -> bool {
    id.strip_prefix("cta:").is_some_and(|hex| hex.len() == 32 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

/// The link that makes AmericasM join `id`.
fn join_link(id: &str) -> Option<String> {
    valid_id(id).then(|| format!("americasm://connect/{id}"))
}

/// One line without control or text-direction characters, at most `longest` characters.
fn line(v: &Value, longest: usize) -> String {
    let odd = |c: char| c.is_control() || matches!(c, '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let plain = v.as_str().unwrap_or_default().replace(odd, " ");
    let plain = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    if plain.chars().count() <= longest {
        return plain;
    }
    let cut: String = plain.chars().take(longest - 1).collect();
    format!("{}…", cut.trim_end())
}

fn server(v: &Value) -> Option<Server> {
    let id = v["server_id"].as_str().filter(|id| valid_id(id))?.to_owned();
    let name = Some(line(&v["name"], 80)).filter(|n| !n.is_empty())?;
    let count = |key: &str| v[key].as_u64().unwrap_or(0).min(100_000);
    let tags = v["tags"].as_array().map(Vec::as_slice).unwrap_or_default();
    Some(Server {
        id,
        name,
        desc: line(&v["description"], 300),
        tags: tags.iter().map(|t| line(t, 24)).filter(|t| !t.is_empty()).take(6).collect(),
        players: count("players"),
        max: count("max_players"),
        whitelist: v["whitelisted"] == Value::Bool(true),
    })
}

/// The servers of the directory's text: most players first, then those open to everyone, then by name.
pub fn parse(json: &str) -> Result<Vec<Server>, String> {
    let all: Vec<Value> = serde_json::from_str(json).map_err(|e| trf("sv.err.parse", &[("error", &e)]))?;
    let mut seen = HashSet::new();
    let mut servers: Vec<Server> = all.iter().filter_map(server).filter(|s| seen.insert(s.id.clone())).collect();
    servers.sort_by_cached_key(|s| (std::cmp::Reverse(s.players), s.whitelist, s.name.to_lowercase()));
    servers.truncate(MOST);
    Ok(servers)
}

/// One fetch at a time.
static FETCHING: Mutex<()> = Mutex::new(());
/// When the player last refreshed the list.
static LAST_REFRESH: Mutex<Option<Instant>> = Mutex::new(None);

/// The list, fetched again only when the kept copy is a minute old; a failed fetch keeps the old
/// copy and says why. `refresh` (the player's button) fetches now, at most once per
/// [`crate::portwatch::REFRESH_GAP`].
pub fn list(refresh: bool) -> Result<List, String> {
    let _one = FETCHING.lock().unwrap_or_else(|e| e.into_inner());
    let now = refresh && crate::portwatch::refresh_allowed(&LAST_REFRESH, Instant::now());
    let max_age = if now { Duration::ZERO } else { MAX_AGE };
    let (json, note, fetched) = crate::portwatch::kept(KEPT, SOURCE, max_age, |t| parse(t).map(drop));
    let json = json.ok_or_else(|| note.clone().unwrap_or_else(|| tr("sv.not.fetched")))?;
    Ok(List { fetched, note, installed: installed(), servers: parse(&json)? })
}

/// The program in a link command such as `"C:\...\AmericasM.exe" --connect-uri "%1"`.
fn command_exe(command: &str) -> Option<&str> {
    command.trim_start().strip_prefix('"')?.split('"').next().filter(|p| !p.is_empty())
}

/// The command Windows starts for `americasm://` links, when there is one.
fn link_command() -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_CLASSES_ROOT, RRF_RT_REG_SZ, RegGetValueW};
    let key = windows_sys::core::w!("americasm\\shell\\open\\command");
    let mut out = [0u16; 2048];
    let mut bytes = std::mem::size_of_val(&out) as u32;
    // SAFETY: a NUL-terminated key name, the key's default value, and `bytes` is the size of `out`.
    let status = unsafe {
        RegGetValueW(
            HKEY_CLASSES_ROOT,
            key,
            std::ptr::null(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            out.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    let len = out.iter().position(|&c| c == 0).unwrap_or(out.len());
    (status == 0).then(|| String::from_utf16_lossy(&out[..len]))
}

fn installed() -> bool {
    link_command().as_deref().and_then(command_exe).is_some_and(|exe| Path::new(exe).is_file())
}

/// Opens the installed AmericasM on server `id`; it starts the game itself, with its own settings.
pub fn join(id: &str) -> Result<(), String> {
    let link = join_link(id).ok_or_else(|| tr("sv.err.id"))?;
    if !installed() {
        return Err(tr("sv.missing"));
    }
    crate::portwatch::shell_open(&link)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn id(digit: char) -> String {
        format!("cta:{}", digit.to_string().repeat(32))
    }

    #[test]
    fn only_a_real_id_becomes_a_link() {
        assert_eq!(join_link(&id('a')), Some(format!("americasm://connect/{}", id('a'))));
        for bad in ["", "cta:", "cta:abc", "x\" --other", &id('A'), &id('g'), &format!("{}\n", id('a')), &format!("{}a", id('a'))] {
            assert_eq!(join_link(bad), None, "{bad:?}");
            assert!(join(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn owners_texts_become_one_short_plain_line() {
        assert_eq!(line(&json!("a\u{202e}b\n\t c\u{7}"), 80), "a b c");
        assert_eq!(line(&json!("Grüße aus Köln"), 6), "Grüße…");
        assert_eq!(line(&json!(5), 80), "");
    }

    #[test]
    fn full_servers_come_first_and_odd_entries_are_skipped() {
        let text = json!([
            {"server_id": id('1'), "name": "Private", "players": 0, "max_players": 32, "whitelisted": true},
            {"server_id": id('2'), "name": "Zed", "players": 0, "max_players": 64},
            {"server_id": id('3'), "name": "Busy", "players": 9, "max_players": 64, "tags": ["rp", 5, ""], "description": "Hi"},
            {"server_id": id('3'), "name": "Same id again"},
            {"server_id": id('4'), "name": " "},
            {"server_id": "cta:nope", "name": "Bad id"},
            {"server_id": id('5'), "name": "alpha", "players": -4, "max_players": "x", "tags": "rp"},
            null, 7
        ]);
        let servers = parse(&text.to_string()).unwrap();
        assert_eq!(servers.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Busy", "alpha", "Zed", "Private"]);
        let busy = Server { id: id('3'), name: "Busy".into(), desc: "Hi".into(), tags: vec!["rp".into()], players: 9, max: 64, whitelist: false };
        assert_eq!(servers[0], busy);
        assert_eq!((servers[1].players, servers[1].max, servers[1].tags.len()), (0, 0, 0));
        assert!(servers[3].whitelist);
    }

    #[test]
    fn another_answer_is_an_error_and_an_empty_list_is_not() {
        assert!(parse("<html>").is_err());
        assert!(parse(r#"{"error": 1}"#).is_err());
        assert_eq!(parse("[]"), Ok(vec![]));
    }

    #[test]
    fn the_program_is_read_from_the_link_command() {
        assert_eq!(command_exe(r#""C:\My games\AmericasM.exe" --connect-uri "%1""#), Some(r"C:\My games\AmericasM.exe"));
        assert_eq!(command_exe("AmericasM.exe %1"), None);
        assert_eq!(command_exe("\"\""), None);
    }

    #[test]
    fn the_page_opens_the_download_link() {
        assert!(crate::portwatch::web_link(DOWNLOAD).is_some());
        let page = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/ui/servers.js")).unwrap();
        assert!(page.contains(&format!("'{DOWNLOAD}'")), "servers.js must open {DOWNLOAD}");
    }
}
