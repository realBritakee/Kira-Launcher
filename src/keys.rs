//! The runtimes' key files (`keys.json` names them): lines of `Name = key, key`, `#` starts a comment
//! (`;` too for LarpCity). Only the lines that change are rewritten; every other line stays as it is.
//!
//! Four readers exist, read from the runtimes' own sources:
//! - strict (Darner, CNF AMD up to 4.6): one name or key it does not know turns the whole file off, so
//!   nothing it could refuse is ever written;
//! - rich (CNF, CNF AMD from 4.7; told apart by its `NativeAim` or `AimSensitivity` line): knows more
//!   keys and actions, skips unknown names and takes `none`;
//! - LarpCity: skips unknown names, takes `none`, and applies its Classic PC preset over a file whose
//!   `profile` is not `custom`, so a changed key also writes `profile = custom` (as its F10 menu does);
//! - ReVIctory: an empty value unbinds, a line with a key it does not know is ignored.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MAPVK_VK_TO_CHAR, MAPVK_VK_TO_VSC, MAPVK_VSC_TO_VK, MapVirtualKeyW};

use crate::lang::{file_error, tr, trf};

const EMBEDDED: &str = include_str!("../keys.json");

/// Where a key file's text before the last save is kept: `%LOCALAPPDATA%\kira\keys-undo\<id>`.
const UNDO: &str = "keys-undo";

/// The wheel's two notches.
const WHEEL: [u8; 2] = [0x0E, 0x0F];

/// The letters a strict reader takes by their place on the keyboard: the letter on a US keyboard and
/// that key's scan code.
const BY_PLACE: &[(u8, u8)] = &[
    (b'Q', 0x10), (b'W', 0x11), (b'E', 0x12), (b'R', 0x13), (b'Y', 0x15), (b'I', 0x17), (b'A', 0x1E), // i18n: data
    (b'S', 0x1F), (b'D', 0x20), (b'F', 0x21), (b'H', 0x23), (b'J', 0x24), (b'K', 0x25), (b'L', 0x26), // i18n: data
    (b'Z', 0x2C), (b'X', 0x2D), (b'C', 0x2E),
];

/// Virtual-key codes both readers know by name.
const NAMES: &[(&str, u8)] = &[
    ("Mouse1", 1), ("Mouse2", 2), ("Mouse3", 4), ("Mouse4", 5), ("Mouse5", 6), ("WheelUp", 0x0E), ("WheelDown", 0x0F), // i18n: data
    ("Backspace", 8), ("Tab", 9), ("Enter", 13), ("Shift", 16), ("Ctrl", 17), ("Alt", 18), ("Esc", 27), ("Space", 32), // i18n: data
    ("Left", 37), ("Up", 38), ("Right", 39), ("Down", 40), // i18n: data
];

/// Names only the rich reader knows. The first name of a code is the one written.
const RICH_NAMES: &[(&str, u8)] = &[
    ("LShift", 0xA0), ("RShift", 0xA1), ("LCtrl", 0xA2), ("RCtrl", 0xA3), ("LAlt", 0xA4), ("RAlt", 0xA5), // i18n: data
    ("CapsLock", 0x14), ("PageUp", 0x21), ("PageDown", 0x22), ("End", 0x23), ("Home", 0x24), ("Insert", 0x2D), // i18n: data
    ("Delete", 0x2E), ("Num0", 0x60), ("Num1", 0x61), ("Num2", 0x62), ("Num3", 0x63), ("Num4", 0x64), ("Num5", 0x65), // i18n: data
    ("Num6", 0x66), ("Num7", 0x67), ("Num8", 0x68), ("Num9", 0x69), ("F1", 0x70), ("F2", 0x71), ("F3", 0x72), // i18n: data
    ("F4", 0x73), ("F5", 0x74), ("F6", 0x75), ("F7", 0x76), ("F8", 0x77), ("F9", 0x78), ("F10", 0x79), ("F11", 0x7A), // i18n: data
    ("F12", 0x7B), ("Semicolon", 0xBA), ("Equals", 0xBB), ("Comma", 0xBC), ("Minus", 0xBD), ("Period", 0xBE), // i18n: data
    ("Slash", 0xBF), ("Grave", 0xC0), ("LBracket", 0xDB), ("Backslash", 0xDC), ("RBracket", 0xDD), ("Quote", 0xDE), // i18n: data
    // Other spellings, read only.
    ("LMB", 1), ("LeftMouse", 1), ("RMB", 2), ("RightMouse", 2), ("MMB", 4), ("XButton1", 5), ("XButton2", 6), // i18n: data
    ("Back", 8), ("Return", 13), ("Left_Shift", 0xA0), ("LeftShift", 0xA0), ("Right_Shift", 0xA1), // i18n: data
    ("RightShift", 0xA1), ("Control", 17), ("LControl", 0xA2), ("Left_Ctrl", 0xA2), ("LeftCtrl", 0xA2), // i18n: data
    ("RControl", 0xA3), ("Right_Ctrl", 0xA3), ("RightCtrl", 0xA3), ("Menu", 18), ("LMenu", 0xA4), ("Left_Alt", 0xA4), // i18n: data
    ("LeftAlt", 0xA4), ("RMenu", 0xA5), ("Right_Alt", 0xA5), ("RightAlt", 0xA5), ("Caps", 0x14), ("Escape", 27), // i18n: data
    ("Spacebar", 32), ("PgUp", 0x21), ("PgDn", 0x22), ("Arrow_Left", 37), ("Arrow_Up", 38), ("Arrow_Right", 39), // i18n: data
    ("Arrow_Down", 40), ("Ins", 0x2D), ("Del", 0x2E), ("Numpad0", 0x60), ("Numpad1", 0x61), ("Numpad2", 0x62), // i18n: data
    ("Numpad3", 0x63), ("Numpad4", 0x64), ("Numpad5", 0x65), ("Numpad6", 0x66), ("Numpad7", 0x67), ("Numpad8", 0x68), // i18n: data
    ("Numpad9", 0x69), ("Plus", 0xBB), ("Dot", 0xBE), ("Tilde", 0xC0), ("Apostrophe", 0xDE), // i18n: data
];

/// Names only LarpCity and ReVIctory know beside [`NAMES`].
const REVICTORY_NAMES: &[(&str, u8)] = &[
    ("CapsLock", 0x14), ("LShift", 0xA0), ("RShift", 0xA1), ("LCtrl", 0xA2), ("RCtrl", 0xA3), // i18n: data
    ("LAlt", 0xA4), ("RAlt", 0xA5), ("Caps", 0x14), // i18n: data
];

/// LarpCity's further names, beside the rich reader's.
const LARP_NAMES: &[(&str, u8)] = &[
    ("NumMultiply", 0x6A), ("NumAdd", 0x6B), ("NumSubtract", 0x6D), ("NumDecimal", 0x6E), ("NumDivide", 0x6F), // i18n: data
    ("NumpadMultiply", 0x6A), ("NumpadAdd", 0x6B), ("NumPlus", 0x6B), ("NumpadSubtract", 0x6D), // i18n: data
    ("NumMinus", 0x6D), ("NumpadDecimal", 0x6E), ("NumpadDivide", 0x6F), ("-", 0xBD), ("=", 0xBB), // i18n: data
    (".", 0xBE), ("/", 0xBF), ("[", 0xDB), ("]", 0xDD), ("\\", 0xDC), ("`", 0xC0), ("'", 0xDE), // i18n: data
];

/// LarpCity's Classic PC preset: what it plays with while its file names no keys.
const LARP_CLASSIC: &str = include_str!("keys-larp-classic.ini");

/// The mouse settings a key file may hold.
const SENSITIVITY: &str = "Sensitivity"; // i18n: data
const AIM_SENSITIVITY: &str = "AimSensitivity";
const INVERT_Y: &str = "InvertY";

/// How a runtime's file is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// Controller button = keys (Darner, CNF).
    #[default]
    Pad,
    Larp,
    ReVictory,
}

/// Key names and their virtual-key codes.
type Table = &'static [(&'static str, u8)];

/// The reader of one file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reader {
    Strict,
    Rich,
    Larp,
    ReVictory,
}

impl Reader {
    fn of(text: &str, format: Format) -> Self {
        match format {
            Format::Larp => Self::Larp,
            Format::ReVictory => Self::ReVictory,
            Format::Pad if is_rich(text) => Self::Rich,
            Format::Pad => Self::Strict,
        }
    }

    fn names(self) -> impl Iterator<Item = &'static (&'static str, u8)> {
        let (more, last): (Table, Table) = match self {
            Self::Strict => (&[], &[]),
            Self::Rich => (RICH_NAMES, &[]),
            Self::Larp => (RICH_NAMES, LARP_NAMES),
            Self::ReVictory => (REVICTORY_NAMES, &[]),
        };
        // LarpCity has no name for the wheel's notches.
        let wheel = self != Self::Larp;
        NAMES.iter().filter(move |(_, c)| wheel || !WHEEL.contains(c)).chain(more).chain(last)
    }

    fn comment(self) -> &'static [char] {
        if self == Self::Larp { &['#', ';'] } else { &['#'] }
    }

    /// The name of mouse setting `name` in this reader's file.
    fn setting(self, name: &str) -> &str {
        match (self, name) {
            (Self::Larp, SENSITIVITY) => "sensitivity",
            (Self::Larp, INVERT_Y) => "invert_y",
            _ => name,
        }
    }
}

/// One runtime's key file.
#[derive(Clone, Debug, Deserialize)]
pub struct Runtime {
    pub id: String,
    #[serde(default)]
    pub format: Format,
    pub file: String,
    /// Where the runtime looks next while `file` is not there.
    pub fallback: Option<String>,
    /// `build` (the runtime's own folder), `darner` or `revictory` (their data folders).
    pub place: String,
    /// The mouse settings a strict or LarpCity reader of this runtime really reads.
    #[serde(default)]
    pub settings: Vec<String>,
    /// Its reader does not read the mouse wheel.
    #[serde(default)]
    pub no_wheel: bool,
    /// Actions (by name or group) this runtime reads but does not apply: no rows for them.
    #[serde(default)]
    pub skip: Vec<String>,
}

#[derive(Deserialize)]
struct Action {
    name: String,
    #[serde(default)]
    aliases: Vec<String>,
    /// Listed only while the file has a line for it.
    #[serde(default)]
    extra: bool,
    /// Only the rich reader knows it.
    #[serde(default)]
    rich: bool,
    /// Takes one key, not a list.
    #[serde(default)]
    single: bool,
    /// The keys in use while the file has no line for it.
    default: Option<String>,
    /// Keys are shared freely between groups (on foot, at the wheel, flying).
    #[serde(default)]
    group: String,
}

impl Action {
    fn is(&self, name: &str) -> bool {
        self.name.eq_ignore_ascii_case(name) || self.aliases.iter().any(|a| a.eq_ignore_ascii_case(name))
    }
}

#[derive(Default, Deserialize)]
struct List {
    runtimes: Vec<Runtime>,
    lists: BTreeMap<String, Vec<Action>>,
}

fn list() -> List {
    // The text is built in and checked by a test.
    serde_json::from_str(EMBEDDED).unwrap_or_default()
}

fn actions(format: Format) -> Vec<Action> {
    let name = match format {
        Format::Pad => "pad",
        Format::Larp => "larp",
        Format::ReVictory => "revictory",
    };
    list().lists.remove(name).unwrap_or_default()
}

/// The key file of runtime `id`, or `None` while Kira does not edit its keys.
pub fn runtime(id: &str) -> Option<Runtime> {
    list().runtimes.into_iter().find(|r| r.id == id)
}

/// The key file of a build the player added, and the folder it is in: known by the repository's name
/// (VODKA, ReVictory-RDNA3), else by the files in `folders` (the program's, and the package's for one in
/// `bin`). `shared` is ReVIctory's data folder, given while ReVictory-RDNA3 starts its own launcher.
pub fn added(repo: &str, folders: &[PathBuf], shared: Option<&Path>) -> Option<(Runtime, PathBuf)> {
    let name = repo.rsplit('/').next().unwrap_or(repo).to_ascii_lowercase();
    // Without a file yet, both readers look in the package's folder before `bin`.
    let root = folders.last()?;
    let has = |dir: &Path, file: &str, format: Format| {
        std::fs::read_to_string(dir.join(file)).is_ok_and(|text| {
            let reader = Reader::of(&text, format);
            let known = actions(format);
            entries(&text, reader).any(|(n, _)| known.iter().any(|a| a.is(n)))
        })
    };
    let holding = |file: &str, format: Format| folders.iter().find(|d| has(d, file, format));
    let (format, dir) = if name.contains("revictory-rdna3") {
        (Format::Larp, shared.map_or_else(|| holding("controls.ini", Format::Larp).unwrap_or(root).clone(), Path::to_path_buf))
    } else if let Some(dir) = holding("bindings.ini", Format::Pad) {
        (Format::Pad, dir.clone())
    } else if let Some(dir) = holding("controls.ini", Format::Larp).or_else(|| holding("controls.example.ini", Format::Larp)) {
        (Format::Larp, dir.clone())
    } else if name.contains("vodka") {
        (Format::Pad, root.clone())
    } else {
        return None;
    };
    let larp = format == Format::Larp;
    let runtime = Runtime {
        id: String::new(),
        format,
        file: if larp { "controls.ini" } else { "bindings.ini" }.to_owned(),
        fallback: None,
        place: "build".to_owned(),
        settings: if larp { vec![SENSITIVITY.to_owned(), INVERT_Y.to_owned()] } else { Vec::new() },
        no_wheel: true,
        skip: Vec::new(),
    };
    Some((runtime, dir))
}

/// One action and its keys as virtual-key codes.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Row {
    pub action: String,
    pub keys: Vec<u8>,
    pub single: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub group: String,
}

/// A mouse setting with the text the file holds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Setting {
    pub name: String,
    pub value: String,
}

/// What a key file says.
#[derive(Debug, Serialize)]
pub struct Keys {
    pub rich: bool,
    /// The mouse wheel can be bound.
    pub wheel: bool,
    pub rows: Vec<Row>,
    pub settings: Vec<Setting>,
    /// The lowest mouse sensitivity the runtime takes.
    pub lowest: f64,
    /// Line numbers the runtime refuses; it then plays without this file's keys.
    pub refused: Vec<usize>,
}

/// A row's new keys.
#[derive(Clone, Debug, Deserialize)]
pub struct Change {
    pub action: String,
    pub keys: Vec<u8>,
}

/// Why nothing was written.
#[derive(Debug, PartialEq)]
pub enum Refused {
    Action(String),
    Key(String),
    OneKey(String),
    Setting(String),
}

/// The code of key `name` for this reader.
fn code(name: &str, reader: Reader) -> Option<u8> {
    let name = name.trim();
    if let [c] = name.as_bytes()
        && c.is_ascii_alphanumeric()
    {
        return Some(c.to_ascii_uppercase());
    }
    if let Some(hex) = name.strip_prefix("0x").or_else(|| name.strip_prefix("0X")) {
        return u8::from_str_radix(hex, 16).ok().filter(|v| *v > 0 && *v < 255);
    }
    reader.names().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, c)| *c)
}

/// The text written for key `code`; a code without a name the reader knows is written as `0x..`.
fn key_name(code: u8, reader: Reader) -> String {
    if code.is_ascii_uppercase() || code.is_ascii_digit() {
        return char::from(code).to_string();
    }
    match reader.names().find(|(_, c)| *c == code) {
        Some((name, _)) => (*name).to_owned(),
        None => format!("0x{code:02X}"),
    }
}

/// A line without its comment.
fn code_part(line: &str, reader: Reader) -> &str {
    line.split(reader.comment()).next().unwrap_or("").trim_start_matches('\u{feff}').trim()
}

fn entry(line: &str, reader: Reader) -> Option<(&str, &str)> {
    code_part(line, reader).split_once('=').map(|(name, value)| (name.trim(), value.trim()))
}

fn entries(text: &str, reader: Reader) -> impl Iterator<Item = (&str, &str)> {
    text.lines().filter_map(move |l| entry(l, reader))
}

fn is_rich(text: &str) -> bool {
    entries(text, Reader::Strict)
        .any(|(name, _)| name.eq_ignore_ascii_case("NativeAim") || name.eq_ignore_ascii_case(AIM_SENSITIVITY))
}

/// A value's keys; `None` when the reader refuses one of them.
fn value_keys(value: &str, reader: Reader) -> Option<Vec<u8>> {
    let off = |names: &[&str]| names.iter().any(|n| value.eq_ignore_ascii_case(n));
    match reader {
        Reader::Rich if off(&["", "none", "unbound", "off"]) => Some(Vec::new()),
        Reader::Larp if off(&["none", "unbound"]) => Some(Vec::new()),
        Reader::ReVictory => value.split(',').filter(|k| !k.trim().is_empty()).map(|k| code(k, reader)).collect(),
        _ => value.split(',').map(|k| code(k, reader)).collect(),
    }
}

/// The keys a line's value gives in play; `None` when the line counts for nothing.
fn played(value: &str, reader: Reader) -> Option<Vec<u8>> {
    if reader != Reader::Larp {
        return value_keys(value, reader);
    }
    // LarpCity takes the keys it knows and leaves the rest.
    value_keys(value, reader).or_else(|| Some(value.split(',').filter_map(|k| code(k, reader)).collect()).filter(|k: &Vec<u8>| !k.is_empty()))
}

/// Whether the reader takes this line.
fn accepted(line: &str, reader: Reader, actions: &[Action]) -> bool {
    let code = code_part(line, reader);
    let sections = matches!(reader, Reader::Rich | Reader::Larp);
    if code.is_empty() || (sections && code.starts_with('[') && code.ends_with(']')) {
        return true;
    }
    let Some((name, value)) = entry(line, reader) else { return reader == Reader::Larp };
    let pad = matches!(reader, Reader::Strict | Reader::Rich);
    if pad && name.eq_ignore_ascii_case(SENSITIVITY) {
        return value.parse::<f32>().is_ok_and(|v| v.is_finite() && v > 0.0);
    }
    match actions.iter().find(|a| a.is(name) && (reader != Reader::Strict || !a.rich)) {
        Some(a) => value_keys(value, reader).is_some_and(|keys| !(pad && a.single) || keys.len() <= 1),
        // These two skip names they do not know; ReVIctory's are still checked for their keys.
        None => match reader {
            Reader::Rich | Reader::Larp => true,
            Reader::ReVictory => value_keys(value, reader).is_some(),
            Reader::Strict => false,
        },
    }
}

/// An action Kira does not know: a line of keys that is not a number or a switch.
fn unknown_rows(text: &str, reader: Reader, actions: &[Action]) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for (name, value) in entries(text, reader) {
        let digits = value.split(',').all(|v| v.trim().parse::<f64>().is_ok());
        let known = actions.iter().any(|a| a.is(name));
        if digits || known || value.is_empty() || rows.iter().any(|r| r.action.eq_ignore_ascii_case(name)) {
            continue;
        }
        if let Some(keys) = value_keys(value, reader).filter(|k| !k.is_empty()) {
            rows.push(Row { action: name.to_owned(), keys, single: false, group: String::new() });
        }
    }
    rows
}

/// The mouse settings this runtime reads. LarpCity's are listed with its defaults while the file has
/// no line; the others only with one.
fn settings_of(text: &str, reader: Reader, runtime: &Runtime) -> Vec<Setting> {
    [SENSITIVITY, AIM_SENSITIVITY, INVERT_Y]
        .into_iter()
        .filter(|name| reader == Reader::Rich || runtime.settings.iter().any(|s| s == name))
        .filter_map(|name| {
            let own = reader.setting(name);
            let line = entries(text, reader).filter(|(n, _)| n.eq_ignore_ascii_case(own)).last().map(|(_, v)| v);
            let value = match (reader, name) {
                (Reader::Larp, INVERT_Y) => {
                    let on = line.is_some_and(|v| ["1", "true", "on"].iter().any(|y| v.eq_ignore_ascii_case(y)));
                    if on { "1" } else { "0" }
                }
                (Reader::Larp, _) => line.unwrap_or("1.00"),
                _ => line?,
            };
            Some(Setting { name: name.to_owned(), value: value.to_owned() })
        })
        .collect()
}

/// The text with the keys the runtime plays with although the file does not name them: LarpCity
/// applies its Classic PC preset at each start unless the file's profile says otherwise.
fn filled(text: &str, runtime: &Runtime) -> String {
    if runtime.format != Format::Larp {
        return text.to_owned();
    }
    let reader = Reader::Larp;
    let known = actions(runtime.format);
    let profile = entries(text, reader).filter(|(n, _)| n.eq_ignore_ascii_case("profile")).last().map(|(_, v)| v.to_ascii_lowercase());
    let has = |action: &Action| entries(text, reader).any(|(n, _)| action.is(n));
    let none = !known.iter().any(has);
    let classic = match profile.as_deref() {
        Some("modern" | "default" | "custom") => return text.to_owned(),
        other => other == Some("classic"),
    };
    let added = |name: &str| name.starts_with("flight_") || name.ends_with("_stick_drag");
    let mut out = text.to_owned();
    for line in LARP_CLASSIC.lines() {
        let Some((name, _)) = entry(line, reader) else { continue };
        let action = known.iter().find(|a| a.is(name));
        if action.is_some_and(|a| none || (classic && added(name) && !has(a))) {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

pub fn read(text: &str, runtime: &Runtime) -> Keys {
    let text = &filled(text, runtime);
    let reader = Reader::of(text, runtime.format);
    let rich = reader == Reader::Rich;
    let actions = actions(runtime.format);
    let pad = matches!(reader, Reader::Strict | Reader::Rich);
    let mut rows = Vec::new();
    let skipped = |a: &Action| runtime.skip.iter().any(|s| *s == a.name || (!a.group.is_empty() && *s == a.group));
    for action in actions.iter().filter(|a| (rich || !a.rich) && !skipped(a)) {
        let lines: Vec<&str> = entries(text, reader).filter(|(n, _)| action.is(n)).map(|(_, v)| v).collect();
        if action.extra && lines.is_empty() {
            continue;
        }
        let mut keys = Vec::new();
        if pad {
            keys.extend(lines.iter().filter_map(|v| value_keys(v, reader)).flatten());
        } else {
            // The last line that counts wins; without one the built-in keys stay.
            let last = lines.iter().rev().find_map(|v| played(v, reader));
            keys.extend(last.or_else(|| value_keys(action.default.as_deref()?, reader)).unwrap_or_default());
        }
        let mut unique = Vec::new();
        keys.retain(|k| !unique.contains(k) && {
            unique.push(*k);
            true
        });
        rows.push(Row { action: action.name.clone(), keys, single: action.single, group: action.group.clone() });
    }
    if reader != Reader::Strict {
        rows.extend(unknown_rows(text, reader, &actions));
    }
    let refused = text.lines().enumerate().filter(|(_, l)| !accepted(l, reader, &actions)).map(|(i, _)| i + 1).collect();
    let lowest = if reader == Reader::Larp { 0.05 } else { 0.001 };
    Keys { rich, wheel: rich || !runtime.no_wheel, rows, settings: settings_of(text, reader, runtime), lowest, refused }
}

/// A line and its ending.
struct Line {
    body: String,
    end: &'static str,
}

fn split(text: &str) -> Vec<Line> {
    text.split_inclusive('\n')
        .map(|raw| {
            let end = if raw.ends_with("\r\n") { "\r\n" } else if raw.ends_with('\n') { "\n" } else { "" };
            Line { body: raw[..raw.len() - end.len()].to_owned(), end }
        })
        .collect()
}

/// Writes `value` into the lines named by `matches`: the first keeps its place and comment, further
/// ones leave. Without such a line it takes the place of an emptied one, else goes to the end.
fn set_line(lines: &mut Vec<Line>, reader: Reader, name: &str, matches: impl Fn(&str) -> bool, value: Option<&str>) {
    let live: Vec<usize> = (0..lines.len()).filter(|&i| entry(&lines[i].body, reader).is_some_and(|(n, _)| matches(n))).collect();
    let emptied = |body: &str| {
        let rest = body.trim().strip_prefix('#').map(str::trim);
        rest.and_then(|r| r.strip_suffix('=')).is_some_and(|n| matches(n.trim()))
    };
    let written_as = |name: &str, value: &str| format!("{name} = {value}").trim_end().to_owned();
    let Some(&first) = live.first() else {
        let Some(value) = value else { return };
        let text = written_as(name, value);
        match lines.iter().position(|l| emptied(&l.body)) {
            Some(i) => lines[i].body = text,
            None => {
                let end = if lines.iter().any(|l| l.end == "\r\n") { "\r\n" } else { "\n" };
                if let Some(last) = lines.last_mut().filter(|l| l.end.is_empty()) {
                    last.end = end;
                }
                lines.push(Line { body: text, end });
            }
        }
        return;
    };
    for &i in live.iter().skip(1).rev() {
        lines.remove(i);
    }
    let old = &lines[first].body;
    let written = entry(old, reader).map_or(name, |(n, _)| n).to_owned();
    let comment = old.find(reader.comment()).map_or(String::new(), |at| format!("  {}", &old[at..]));
    lines[first].body = match value {
        Some(value) => format!("{}{comment}", written_as(&written, value)),
        None => format!("# {written} ="),
    };
}
/// The new keys of one row, checked; `None` = nothing to do.
fn change_value(change: &Change, keys: &Keys) -> Result<Option<(String, Vec<u8>)>, Refused> {
    let row = keys.rows.iter().find(|r| r.action.eq_ignore_ascii_case(&change.action));
    let row = row.ok_or_else(|| Refused::Action(change.action.clone()))?;
    let mut new = Vec::new();
    for &key in &change.keys {
        if key == 0 || key == 255 || (!keys.wheel && WHEEL.contains(&key)) {
            return Err(Refused::Key(row.action.clone()));
        }
        if !new.contains(&key) {
            new.push(key);
        }
    }
    if row.single && new.len() > 1 {
        return Err(Refused::OneKey(row.action.clone()));
    }
    Ok((new != row.keys).then(|| (row.action.clone(), new)))
}

fn check_setting(setting: &Setting, keys: &Keys) -> Result<(), Refused> {
    let refused = || Refused::Setting(setting.name.clone());
    if !keys.settings.iter().any(|s| s.name == setting.name) {
        return Err(refused());
    }
    let value = setting.value.as_str();
    let number = |low: f64, high: f64| value.parse::<f64>().is_ok_and(|v| v >= low && v <= high);
    let fits = match setting.name.as_str() {
        SENSITIVITY => number(keys.lowest, 10.0),
        // The range the runtimes' own files name.
        AIM_SENSITIVITY => number(0.00005, 0.05),
        _ => value == "0" || value == "1",
    };
    fits.then_some(()).ok_or_else(refused)
}

/// The file's text with `changes` and `settings` in it. All are checked first: one bad value changes
/// nothing.
pub fn apply(text: &str, runtime: &Runtime, changes: &[Change], settings: &[Setting]) -> Result<String, Refused> {
    let keys = read(text, runtime);
    let rows = changes.iter().map(|c| change_value(c, &keys)).collect::<Result<Vec<_>, _>>()?;
    for setting in settings {
        check_setting(setting, &keys)?;
    }
    let settings: Vec<&Setting> = settings.iter().filter(|s| !keys.settings.contains(s)).collect();
    if rows.iter().all(Option::is_none) && settings.is_empty() {
        return Ok(text.to_owned());
    }
    let base = filled(text, runtime);
    let reader = Reader::of(&base, runtime.format);
    let actions = actions(runtime.format);
    let mut lines = split(&base);
    if reader == Reader::Larp && rows.iter().any(Option::is_some) {
        set_line(&mut lines, reader, "profile", |n| n.eq_ignore_ascii_case("profile"), Some("custom"));
    }
    for (name, new) in rows.into_iter().flatten() {
        let action = actions.iter().find(|a| a.is(&name));
        let matches = |n: &str| action.map_or_else(|| n.eq_ignore_ascii_case(&name), |a| a.is(n));
        let value = new.iter().map(|&k| key_name(k, reader)).collect::<Vec<_>>().join(", ");
        let value = match (new.is_empty(), reader) {
            (false, _) => Some(value.as_str()),
            (true, Reader::Rich | Reader::Larp) => Some("none"),
            (true, Reader::ReVictory) => Some(""),
            (true, Reader::Strict) => None,
        };
        set_line(&mut lines, reader, &name, matches, value);
    }
    for setting in settings {
        let name = reader.setting(&setting.name);
        set_line(&mut lines, reader, name, |n| n.eq_ignore_ascii_case(name), Some(&setting.value));
    }
    Ok(lines.iter().map(|l| format!("{}{}", l.body, l.end)).collect())
}

// ---- the player's keyboard ----

/// The player's keyboard layout: the key code at a scan code and back.
#[derive(Clone, Copy)]
pub struct Layout {
    pub code_at: fn(u8) -> u8,
    pub scan_of: fn(u8) -> u8,
}

fn map_key(value: u8, how: u32) -> u32 {
    // SAFETY: MapVirtualKeyW takes two numbers and only reads the current layout.
    unsafe { MapVirtualKeyW(u32::from(value), how) }
}

pub const WINDOWS: Layout = Layout {
    code_at: |scan| u8::try_from(map_key(scan, MAPVK_VSC_TO_VK)).unwrap_or(0),
    scan_of: |code| u8::try_from(map_key(code, MAPVK_VK_TO_VSC)).unwrap_or(0),
};

/// A strict file's code as the key of the player's keyboard the runtime takes for it.
fn printed(code: u8, layout: Layout) -> u8 {
    let place = BY_PLACE.iter().find(|(letter, _)| *letter == code);
    place.map(|(_, scan)| (layout.code_at)(*scan)).filter(|c| *c != 0).unwrap_or(code)
}

/// The way back; `None` when a strict file cannot name the player's key.
fn in_file(code: u8, layout: Layout) -> Option<u8> {
    let scan = (layout.scan_of)(code);
    match BY_PLACE.iter().find(|(_, s)| scan != 0 && *s == scan) {
        Some((letter, _)) => Some(*letter),
        // The runtime would read this letter as another key's place.
        None => (!BY_PLACE.iter().any(|(letter, _)| *letter == code)).then_some(code),
    }
}

/// The characters the player's keys carry, for the codes without a name of their own.
fn characters() -> BTreeMap<u8, String> {
    (1..=254u8)
        .filter_map(|code| {
            // The top bit marks a dead key; its character is still the one printed on it.
            let c = char::from_u32(map_key(code, MAPVK_VK_TO_CHAR) & 0x7FFF_FFFF)?;
            c.is_alphanumeric().then_some(c).or_else(|| (!c.is_control() && !c.is_whitespace()).then_some(c)).map(|c| (code, c.to_uppercase().collect()))
        })
        .collect()
}

// ---- the files ----

/// The key file's page: what it says, in the player's keys.
#[derive(Debug, Serialize)]
pub struct Page {
    pub installed: bool,
    pub format: Format,
    pub lowest: f64,
    pub file: String,
    /// The runtime wrote the file already.
    pub exists: bool,
    pub wheel: bool,
    pub rows: Vec<Row>,
    pub settings: Vec<Setting>,
    pub refused: Vec<usize>,
    /// An earlier save can be undone.
    pub undo: bool,
    pub chars: BTreeMap<u8, String>,
}

pub fn undo_dir(id: &str) -> Option<PathBuf> {
    Some(crate::config::data_home()?.join(UNDO).join(id))
}

fn text_of(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| file_error("err.read", path, e))
}

pub fn page(runtime: &Runtime, path: &Path, undo: &Path, installed: bool, layout: Layout) -> Result<Page, String> {
    // LarpCity writes its file only after a change in its menu, and plays its preset until then.
    let exists = path.is_file() || (installed && runtime.format == Format::Larp);
    let text = if path.is_file() { text_of(path)? } else { String::new() };
    let mut keys = read(&text, runtime);
    if !exists {
        keys.rows.clear();
        keys.settings.clear();
    }
    if runtime.format == Format::Pad && !keys.rich {
        for key in keys.rows.iter_mut().flat_map(|r| r.keys.iter_mut()) {
            *key = printed(*key, layout);
        }
    }
    Ok(Page {
        installed,
        format: runtime.format,
        lowest: keys.lowest,
        file: path.display().to_string(),
        exists,
        wheel: keys.wheel,
        rows: keys.rows,
        settings: keys.settings,
        refused: keys.refused,
        undo: undo.join(&runtime.file).is_file(),
        chars: characters(),
    })
}

fn refusal(why: Refused) -> String {
    match why {
        Refused::Action(name) => trf("keys.err.action", &[("name", &name)]),
        Refused::Key(name) => trf("keys.err.key", &[("name", &name)]),
        Refused::OneKey(name) => trf("keys.err.one", &[("name", &name)]),
        Refused::Setting(name) => trf("keys.err.setting", &[("name", &name)]),
    }
}

/// Writes the player's new keys and mouse settings (all checked first: one bad value saves nothing)
/// and keeps the file's earlier text for [`undo`].
pub fn save(runtime: &Runtime, path: &Path, undo: &Path, changes: &[Change], settings: &[Setting], layout: Layout) -> Result<(), String> {
    let new_file = runtime.format == Format::Larp && !path.exists();
    let text = if new_file { String::new() } else { text_of(path)? };
    let strict = runtime.format == Format::Pad && !read(&text, runtime).rich;
    let mut own = changes.to_vec();
    if strict {
        for change in &mut own {
            let keys = change.keys.iter().map(|&k| in_file(k, layout)).collect::<Option<Vec<_>>>();
            change.keys = keys.ok_or_else(|| refusal(Refused::Key(change.action.clone())))?;
        }
    }
    let new = apply(&text, runtime, &own, settings).map_err(refusal)?;
    if new == text {
        return Ok(());
    }
    std::fs::create_dir_all(undo).map_err(|e| file_error("err.create", undo, e))?;
    std::fs::write(undo.join(&runtime.file), &text).map_err(|e| trf("set.err.undo.copy", &[("error", &e)]))?;
    crate::settings::write_atomic(path, &new)
}

/// Puts the file back as it was before the last save.
pub fn undo(runtime: &Runtime, path: &Path, undo: &Path) -> Result<(), String> {
    let kept = std::fs::read_to_string(undo.join(&runtime.file)).map_err(|_| tr("set.err.no.undo"))?;
    crate::settings::write_atomic(path, &kept)?;
    std::fs::remove_dir_all(undo).map_err(|e| file_error("err.clear", undo, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Copies of the files as the runtimes wrote them.
    const DARNER: &str = include_str!("testdata/keys-darner.ini");
    const CNF_AMD: &str = include_str!("testdata/keys-cnf-amd.ini");
    const CNF: &str = include_str!("testdata/keys-cnf.ini");

    fn rt(id: &str) -> Runtime {
        runtime(id).unwrap()
    }

    fn keys_of(keys: &Keys, action: &str) -> Vec<u8> {
        keys.rows.iter().find(|r| r.action == action).unwrap().keys.clone()
    }

    fn change(action: &str, keys: &[u8]) -> Change {
        Change { action: action.to_owned(), keys: keys.to_vec() }
    }

    fn setting(name: &str, value: &str) -> Setting {
        Setting { name: name.to_owned(), value: value.to_owned() }
    }

    /// The lines of `new` that differ from `old`, as (old, new).
    fn changed<'a>(old: &'a str, new: &'a str) -> Vec<(&'a str, &'a str)> {
        assert_eq!(old.lines().count(), new.lines().count());
        old.lines().zip(new.lines()).filter(|(a, b)| a != b).collect()
    }

    #[test]
    fn the_built_in_list_reads() {
        let list: List = serde_json::from_str(EMBEDDED).unwrap();
        assert_eq!(list.runtimes.len(), 6);
        for name in list.runtimes.iter().flat_map(|r| &r.skip) {
            assert!(list.lists["larp"].iter().any(|a| a.name == *name || a.group == *name), "{name} skips nothing");
        }
        assert!(list.runtimes.iter().all(|r| ["build", "darner", "revictory"].contains(&r.place.as_str())));
        assert_eq!(list.lists["pad"].iter().filter(|a| !a.extra).count(), 20);
        assert_eq!(list.lists["revictory"].len(), 24, "ReVIctory's own actions");
        for (name, reader) in [("larp", Reader::Larp), ("revictory", Reader::ReVictory)] {
            for action in &list.lists[name] {
                let keys = action.default.as_deref().map(|d| value_keys(d, reader));
                assert_ne!(keys, Some(None), "{name}: a default of {} does not read", action.name);
            }
        }
        for (name, _) in LARP_CLASSIC.lines().filter_map(|l| entry(l, Reader::Larp)) {
            assert!(list.lists["larp"].iter().any(|a| a.is(name)), "{name} of the preset has no row");
        }
    }

    #[test]
    fn the_real_files_read_without_a_refused_line() {
        for (text, id, rich, settings) in [
            (DARNER, "darner", false, vec!["Sensitivity"]),
            (CNF_AMD, "cnf-amd", false, vec![]),
            (CNF, "cnf", true, vec!["Sensitivity", "AimSensitivity", "InvertY"]),
        ] {
            let keys = read(text, &rt(id));
            assert_eq!(keys.refused, Vec::<usize>::new(), "{id}");
            assert_eq!(keys.rich, rich, "{id}");
            assert_eq!(keys.settings.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), settings, "{id}");
            assert_eq!(keys_of(&keys, "MoveUp"), [b'W'], "{id}");
            assert_eq!(keys_of(&keys, "RT"), [1], "{id}");
            assert_eq!(keys_of(&keys, "B"), [b'R', 8], "{id}");
        }
        let cnf = read(CNF, &rt("cnf"));
        assert_eq!(keys_of(&cnf, "Sprint"), [16]);
        assert_eq!(cnf.rows.len(), 21, "20 pad actions and Sprint; its numbers and switches are no rows");
    }

    #[test]
    fn unchanged_rows_leave_the_file_as_it_is() {
        for (text, id) in [(DARNER, "darner"), (CNF_AMD, "cnf-amd"), (CNF, "cnf")] {
            let keys = read(text, &rt(id));
            let same: Vec<Change> = keys.rows.iter().map(|r| change(&r.action, &r.keys)).collect();
            assert_eq!(apply(text, &rt(id), &same, &keys.settings).unwrap(), text, "{id}");
        }
    }

    #[test]
    fn a_change_rewrites_one_line() {
        for (text, id) in [(DARNER, "darner"), (CNF_AMD, "cnf-amd"), (CNF, "cnf")] {
            let new = apply(text, &rt(id), &[change("Y", &[b'G', 4])], &[]).unwrap();
            assert_eq!(changed(text, &new), [("Y = F", "Y = G, Mouse3")], "{id}");
        }
        let new = apply(CNF, &rt("cnf"), &[], &[setting("AimSensitivity", "0.002"), setting("InvertY", "1")]).unwrap();
        assert_eq!(changed(CNF, &new), [("AimSensitivity = 0.0015", "AimSensitivity = 0.002"), ("InvertY = 0", "InvertY = 1")]);
    }

    #[test]
    fn a_key_without_a_name_goes_to_a_strict_file_as_a_number() {
        let new = apply(DARNER, &rt("darner"), &[change("Y", &[0x14])], &[]).unwrap();
        assert!(new.lines().any(|l| l == "Y = 0x14"));
        assert_eq!(keys_of(&read(&new, &rt("darner")), "Y"), [0x14]);
        let new = apply(CNF, &rt("cnf"), &[change("Y", &[0x14])], &[]).unwrap();
        assert!(new.lines().any(|l| l == "Y = CapsLock"));
    }

    #[test]
    fn an_emptied_row_is_one_the_runtime_takes_and_fills_again_in_place() {
        let off = apply(DARNER, &rt("darner"), &[change("Y", &[])], &[]).unwrap();
        assert_eq!(changed(DARNER, &off), [("Y = F", "# Y =")]);
        assert_eq!(read(&off, &rt("darner")).refused, Vec::<usize>::new());
        assert_eq!(apply(&off, &rt("darner"), &[change("Y", b"F")], &[]).unwrap(), DARNER);
        let off = apply(CNF, &rt("cnf"), &[change("Y", &[])], &[]).unwrap();
        assert_eq!(changed(CNF, &off), [("Y = F", "Y = none")]);
        assert!(keys_of(&read(&off, &rt("cnf")), "Y").is_empty());
    }

    #[test]
    fn line_ends_comments_and_double_lines() {
        let text = "Y = F # get in\r\nDpadUp = Up\r\ny = G";
        let new = apply(text, &rt("darner"), &[change("Y", b"H"), change("X", b"J")], &[]).unwrap();
        assert_eq!(new, "Y = H  # get in\r\nDpadUp = Up\r\nX = J\r\n");
    }

    #[test]
    fn an_action_of_a_newer_runtime_is_listed_under_its_own_name() {
        let text = format!("{CNF}Whistle = P\nNewSwitch = 1\nNewMode = tap\n");
        let keys = read(&text, &rt("cnf"));
        assert_eq!(keys_of(&keys, "Whistle"), [b'P']);
        assert!(!keys.rows.iter().any(|r| r.action.starts_with("New")));
    }

    #[test]
    fn a_line_the_runtime_refuses_is_named() {
        let strict = "Y = F\nFoo = A\nX =\nB = none\nA = CapsLock\nnonsense\n";
        assert_eq!(read(strict, &rt("darner")).refused, [2, 3, 4, 5, 6]);
        let rich = "NativeAim = 1\nFoo = A\nX =\nB = none\nA = CapsLock\nDive = Q, E\n";
        assert_eq!(read(rich, &rt("cnf")).refused, [6]);
    }

    const LARP: &str = include_str!("testdata/keys-larp.ini");
    const REVICTORY: &str = include_str!("testdata/keys-revictory.txt");

    #[test]
    fn larpcity_and_revictory_files_read_whole_and_stay_unchanged() {
        for (text, id) in [(LARP, "larp"), (REVICTORY, "revictory")] {
            let keys = read(text, &rt(id));
            assert_eq!(keys.refused, Vec::<usize>::new(), "{id}");
            let same: Vec<Change> = keys.rows.iter().map(|r| change(&r.action, &r.keys)).collect();
            assert_eq!(apply(text, &rt(id), &same, &keys.settings).unwrap(), text, "{id}");
        }
        let larp = read(LARP, &rt("larp"));
        assert_eq!(larp.rows.len(), 49, "no row for its profile and switches");
        assert_eq!(keys_of(&larp, "cover"), [b'Q', 4]);
        assert!(keys_of(&larp, "interact").is_empty(), "none");
        assert_eq!(keys_of(&larp, "right_stick_up"), [b'I'], "no line: the built-in key");
        assert_eq!(keys_of(&larp, "flight_throttle_up"), [b'W', 0x6B]);
        assert_eq!(larp.settings, [setting("Sensitivity", "1.00"), setting("InvertY", "0")]);
        assert!(!larp.wheel);
        let revictory = read(REVICTORY, &rt("revictory"));
        assert_eq!(revictory.rows.len(), 24);
        assert_eq!(keys_of(&revictory, "look_behind"), [b'C', b'H', 0x14, 4]);
        assert!(revictory.wheel && revictory.settings.is_empty());
    }

    #[test]
    fn a_changed_larpcity_key_makes_its_profile_custom() {
        let new = apply(LARP, &rt("larp"), &[change("jump", &[b'N', 0x6D])], &[]).unwrap();
        assert_eq!(changed(LARP, &new), [("jump = B", "jump = N, NumSubtract"), ("profile = classic", "profile = custom")]);
        let new = apply(LARP, &rt("larp"), &[], &[setting("Sensitivity", "1.5")]).unwrap();
        assert_eq!(changed(LARP, &new), [("sensitivity = 1.00", "sensitivity = 1.5")], "a setting keeps the profile");
        let new = apply(LARP, &rt("larp"), &[change("walk", &[])], &[setting("InvertY", "1")]).unwrap();
        assert!(new.lines().any(|l| l == "walk = none") && new.lines().any(|l| l == "invert_y = 1"));
        assert_eq!(apply(LARP, &rt("larp"), &[change("walk", &[0x0E])], &[]).unwrap_err(), Refused::Key("walk".into()));
        assert_eq!(apply(LARP, &rt("larp"), &[], &[setting("Sensitivity", "0.01")]).unwrap_err(), Refused::Setting("Sensitivity".into()));
    }

    #[test]
    fn larpcity_without_keys_in_its_file_plays_and_keeps_its_preset() {
        let keys = read("sensitivity = 2 ; mine\n", &rt("larp"));
        assert_eq!((keys_of(&keys, "jump"), keys_of(&keys, "walk")), (vec![b'B'], vec![b'G']));
        assert_eq!(keys.settings[0].value, "2");
        let new = apply("", &rt("larp"), &[change("jump", b"N")], &[]).unwrap();
        for line in ["jump = N", "walk = G", "flight_gear = G", "profile = custom"] {
            assert!(new.lines().any(|l| l == line), "{line} in {new}");
        }
        assert!(keys_of(&read("profile = modern\n", &rt("larp")), "walk").is_empty());
        assert_eq!(keys_of(&read("jump = J\n", &rt("larp")), "sprint"), [16], "an own file keeps the built-in keys");
        let classic = read("profile = classic\njump = B\n", &rt("larp"));
        assert_eq!(keys_of(&classic, "flight_gear"), [b'G'], "the preset's later keys");
        assert_eq!(keys_of(&classic, "sprint"), [16]);
    }

    #[test]
    fn larpcity_skips_what_it_does_not_know_and_the_line_is_named() {
        let keys = read("[keys]\njump = Foo, J ; note\nreload = Foo\nplain text\n", &rt("larp"));
        assert_eq!((keys_of(&keys, "jump"), keys_of(&keys, "reload")), (vec![b'J'], vec![b'R']));
        assert_eq!(keys.refused, [2, 3]);
    }

    #[test]
    fn a_revictory_key_is_unbound_by_an_empty_value() {
        let off = apply(REVICTORY, &rt("revictory"), &[change("phone", &[])], &[]).unwrap();
        assert_eq!(changed(REVICTORY, &off), [("phone = Up, M", "phone =")]);
        assert!(keys_of(&read(&off, &rt("revictory")), "phone").is_empty());
        let new = apply(REVICTORY, &rt("revictory"), &[change("jump", &[0x14, 0x70, 0x0E])], &[]).unwrap();
        assert_eq!(changed(REVICTORY, &new), [("jump = Space, X", "jump = CapsLock, 0x70, WheelUp")]);
        let keys = read("jump = Foo\nWeapon-Wheel = none\n", &rt("revictory"));
        assert_eq!(keys.refused, [1, 2]);
        assert_eq!(keys_of(&keys, "jump"), [32, b'X'], "a refused line leaves the built-in keys");
    }

    // vodka-amd's file as its build wrote it, and ReVictory-RDNA3's as its launcher did.
    const VODKA: &str = include_str!("testdata/keys-vodka.ini");
    const RDNA3: &str = include_str!("testdata/keys-rdna3.ini");

    #[test]
    fn the_added_builds_files_read_whole_and_change_one_line() {
        let dir = std::env::temp_dir().join(format!("kira-keys-added-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let folders = [dir.join("bin"), dir.clone()];
        assert!(added("a/other", &folders, None).is_none(), "no key file, no known name");
        let (vodka, at) = added("m0rsec/vodka-amd", &folders, None).unwrap();
        assert_eq!((vodka.format, at), (Format::Pad, dir.clone()), "known by name before its first start");

        std::fs::write(dir.join("bindings.ini"), "speed = fast\n").unwrap();
        assert!(added("a/other", &folders, None).is_none(), "another program's bindings.ini");
        std::fs::write(dir.join("bindings.ini"), VODKA).unwrap();
        let (found, at) = added("a/other", &folders, None).unwrap();
        assert_eq!((found.format, found.file.as_str(), at), (Format::Pad, "bindings.ini", dir.clone()));
        let keys = read(VODKA, &found);
        assert!(keys.rich && keys.wheel && keys.refused.is_empty());
        assert!(keys_of(&keys, "Sprint").is_empty(), "none");
        assert!(!keys.rows.iter().any(|r| r.action.starts_with("Sprint") && r.action != "Sprint"), "SprintMode is no row");
        assert!(!keys.rows.iter().any(|r| ["Prompts", "VehicleAutoCenter"].contains(&r.action.as_str())));
        assert_eq!(keys.settings.len(), 3);
        let new = apply(VODKA, &found, &[change("QuickThrow", b"J")], &[]).unwrap();
        assert_eq!(changed(VODKA, &new), [("QuickThrow = G", "QuickThrow = J")]);

        std::fs::remove_file(dir.join("bindings.ini")).unwrap();
        std::fs::write(dir.join("controls.example.ini"), "jump = B\n").unwrap();
        let (fork, at) = added("a/larp-fork", &folders, None).unwrap();
        assert_eq!((fork.format, fork.file.as_str(), at), (Format::Larp, "controls.ini", dir.clone()));

        let shared = dir.join("revictory");
        let (rdna, at) = added("VGLALALA/ReVictory-RDNA3", &folders, Some(&shared)).unwrap();
        assert_eq!((rdna.format, at), (Format::Larp, shared));
        assert_eq!(added("VGLALALA/ReVictory-RDNA3", &folders, None).unwrap().1, dir, "its folder's file when started straight");
        let keys = read(RDNA3, &rdna);
        assert!(keys.refused.is_empty());
        assert_eq!((keys_of(&keys, "sprint"), keys_of(&keys, "jump")), (vec![16], vec![32]));
        let new = apply(RDNA3, &rdna, &[change("jump", b"J")], &[]).unwrap();
        assert!(new.contains("jump = J") && new.contains("profile = custom") && new.contains("keyboard_driving = 1"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn neo_has_no_rows_for_what_it_does_not_apply() {
        let keys = read("", &rt("larp-neo"));
        assert!(!keys.rows.iter().any(|r| r.group == "vehicle" || r.group == "flight" || r.action.starts_with("right_stick_u")));
        assert!(keys.rows.iter().any(|r| r.action == "right_stick_mouse"), "that one it reads");
        assert_eq!(apply("", &rt("larp-neo"), &[change("handbrake", b"H")], &[]).unwrap_err(), Refused::Action("handbrake".into()));
    }

    #[test]
    fn a_missing_larpcity_file_is_created_by_a_save() {
        let (file, keep) = folder("larp-new", "");
        std::fs::remove_file(&file).unwrap();
        let larp = rt("larp");
        let shown = page(&larp, &file, &keep, true, GERMAN).unwrap();
        assert!(shown.exists && !shown.rows.is_empty());
        assert!(!page(&larp, &file, &keep, false, GERMAN).unwrap().exists);
        save(&larp, &file, &keep, &[change("jump", b"Z")], &[], GERMAN).unwrap();
        assert!(std::fs::read_to_string(&file).unwrap().contains("jump = Z\n"), "printed letters, not places");
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    /// A German keyboard: Y and Z change places.
    const GERMAN: Layout = Layout {
        code_at: |scan| match scan {
            0x15 => b'Z',
            0x2C => b'Y',
            s => BY_PLACE.iter().find(|(_, x)| *x == s).map_or(0, |(letter, _)| *letter),
        },
        scan_of: |code| match code {
            b'Z' => 0x15,
            b'Y' => 0x2C,
            c => BY_PLACE.iter().find(|(letter, _)| *letter == c).map_or(0, |(_, s)| *s),
        },
    };

    /// A folder for one test with `text` as the key file.
    fn folder(name: &str, text: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("kira-keys-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("bindings.ini");
        std::fs::write(&file, text).unwrap();
        (file, dir.join("undo"))
    }

    #[test]
    fn a_strict_file_is_shown_and_written_in_the_players_keys() {
        let (file, keep) = folder("strict", "Y = Y\nRB = Q\n");
        let darner = rt("darner");
        let shown = page(&darner, &file, &keep, true, GERMAN).unwrap();
        assert_eq!(shown.rows.iter().find(|r| r.action == "Y").unwrap().keys, [b'Z'], "the US Y key carries a Z");
        save(&darner, &file, &keep, &[change("Y", &shown.rows.iter().find(|r| r.action == "Y").unwrap().keys)], &[], GERMAN).unwrap();
        assert!(!keep.exists(), "nothing changed, nothing kept");
        save(&darner, &file, &keep, &[change("RB", b"Y")], &[], GERMAN).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "Y = Y\nRB = Z\n");
        assert!(page(&darner, &file, &keep, true, GERMAN).unwrap().undo);
        undo(&darner, &file, &keep).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "Y = Y\nRB = Q\n");
        assert!(undo(&darner, &file, &keep).is_err(), "nothing left to undo");
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_rich_file_keeps_the_printed_letters() {
        let (file, keep) = folder("rich", "NativeAim = 1\nY = Y\n");
        let cnf = rt("cnf");
        assert_eq!(page(&cnf, &file, &keep, true, GERMAN).unwrap().rows.iter().find(|r| r.action == "Y").unwrap().keys, [b'Y']);
        save(&cnf, &file, &keep, &[change("Y", b"Z")], &[], GERMAN).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "NativeAim = 1\nY = Z\n");
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_missing_file_has_no_rows_and_the_wheel_is_refused_where_unread() {
        let (file, keep) = folder("none", "Y = F\n");
        assert_eq!(apply("Y = F\n", &rt("cnf-amd"), &[change("Y", &[0x0E])], &[]).unwrap_err(), Refused::Key("Y".into()));
        assert!(apply("Y = F\n", &rt("darner"), &[change("Y", &[0x0E])], &[]).is_ok());
        std::fs::remove_file(&file).unwrap();
        let page = page(&rt("darner"), &file, &keep, true, GERMAN).unwrap();
        assert!(!page.exists && page.rows.is_empty() && page.refused.is_empty());
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn nothing_is_written_for_a_bad_value() {
        let darner = rt("darner");
        let no = |changes: &[Change], settings: &[Setting]| apply(DARNER, &darner, changes, settings).unwrap_err();
        assert_eq!(no(&[change("Dive", b"Q")], &[]), Refused::Action("Dive".into()));
        assert_eq!(no(&[change("Y", &[0])], &[]), Refused::Key("Y".into()));
        assert_eq!(no(&[], &[setting("InvertY", "1")]), Refused::Setting("InvertY".into()));
        assert_eq!(no(&[], &[setting("Sensitivity", "0")]), Refused::Setting("Sensitivity".into()));
        let two = format!("{CNF}Dive = Ctrl\n");
        assert_eq!(apply(&two, &rt("cnf"), &[change("Dive", b"QE")], &[]).unwrap_err(), Refused::OneKey("Dive".into()));
        assert_eq!(apply(CNF_AMD, &rt("cnf-amd"), &[], &[setting("Sensitivity", "0.2")]).unwrap_err(), Refused::Setting("Sensitivity".into()));
    }
}
