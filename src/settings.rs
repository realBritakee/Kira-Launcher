//! CNF's settings on the launcher's settings page.
//!
//! Two files, both the build's own, edited in place so every comment stays:
//! - `data\<title>\settings.ini`: larp's F10 menu (both CNF builds; the game writes it too). Its rows
//!   are built from the file itself: each key's comment names it ("Resolution. Output size ...") and
//!   lists its values ("Values: default, off, on. ... LARP_BORDERLESS wins over it."), so a larp version
//!   with new keys shows them without a launcher update.
//! - `options.ini` (CNF AMD optimized and CNF Original): read at each start, which refuses to start on
//!   an unknown key or a wrong value. [`OPTIONS`] holds CNF AMD's launch.ps1 checks (package
//!   v2026.12.06-amd-4.5.1), [`CNF_OPTIONS`] those of CNF's own options.ps1, so the launcher never
//!   writes a value that stops the start.
//!
//! An environment variable wins over settings.ini. launch.ps1 always sets the frame rate and sets some
//! others from options.ini; for the original CNF, Kira's own start sets a few (`runtimes::larp_env`).
//! Such rows say what sets them instead.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::lang::{file_error, tr, trf};
use crate::package::OPTIONS as OPTIONS_FILE;
const GAME_FILE: &str = "settings.ini";
const UNDO: &str = "settings-undo";

/// One row of the settings page.
#[derive(Clone, Debug, Serialize)]
pub struct Row {
    /// "options" (options.ini) or "game" (settings.ini).
    pub file: &'static str,
    pub key: String,
    pub label: String,
    pub help: String,
    /// The page's section: display, upscaling, performance, controls or advanced.
    pub group: &'static str,
    /// In settings.ini's [untested] part: the effect on PC is not known.
    pub untested: bool,
    /// The values offered in the list.
    pub choices: Vec<String>,
    /// What else may be typed ("a number from 1 to 32"); `None` when only the list is allowed.
    pub free: Option<String>,
    pub value: String,
    pub default: String,
    /// A change translates every shader again at the next start (20 to 30 minutes).
    pub rebuild: bool,
    /// What wins over this row at the start, when something does.
    pub set_by: Option<String>,
    /// `set_by` is Kira's own start (a value in this row wins over it), not options.ini.
    pub set_by_kira: bool,
    /// `set_by` is Darner's F1 menu (it wins over a value in this row).
    pub set_by_menu: bool,
    #[serde(skip)]
    check: Check,
    #[serde(skip)]
    env: Option<String>,
    /// options.ini: values also accepted but not offered.
    #[serde(skip)]
    also: &'static [&'static str],
    /// options.ini: the variable the start sets from this row, and when.
    #[serde(skip)]
    sets: Sets,
}

#[derive(Clone, Debug, Default)]
enum Check {
    /// One of `choices`.
    #[default]
    Choices,
    /// One of `choices` or a number in the range (whole numbers only when `whole`).
    Range { min: f64, max: f64, whole: bool },
    /// One of `choices`, or shader hashes (16 hex digits, comma-separated), after one of `prefixes`.
    Hashes { prefixes: &'static [&'static str] },
    /// Anything without a comment sign: a key Kira has no check for.
    Any,
}

#[derive(Debug, Serialize)]
pub struct Page {
    pub build: String,
    pub installed: bool,
    pub game_file: Option<String>,
    pub options_file: Option<String>,
    pub rows: Vec<Row>,
    /// An earlier save can be undone.
    pub undo: bool,
    /// The save profile whose copy of the files the page edits (L1c-2b); none before the profiles exist.
    pub profile: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Change {
    pub file: String,
    pub key: String,
    pub value: String,
}

/// One `key = value` line (launch.ps1's reading: `;` or `#` starts a comment, keys in any case), as the
/// lowercase key and the value.
pub fn pair(line: &str) -> Option<(String, String)> {
    let text = line.split([';', '#']).next().unwrap_or("").trim();
    let (key, value) = text.split_once('=')?;
    let key = key.trim().to_ascii_lowercase();
    if key.is_empty() || key.starts_with('[') {
        return None;
    }
    Some((key, value.trim().to_owned()))
}

/// `text` with the value of every key in `values` replaced on its first line; all else stays as it was.
pub fn set_values(text: &str, values: &HashMap<String, String>) -> String {
    let mut done: Vec<String> = Vec::new();
    let mut out = String::with_capacity(text.len() + 64);
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);
        let end = &line[body.len()..];
        if let Some((key, old)) = pair(body).filter(|(k, _)| !done.contains(k))
            && let Some(value) = values.get(&key)
        {
            done.push(key.clone());
            if *value != old {
                out.push_str(&format!("{key} = {value}{end}"));
                continue;
            }
        }
        out.push_str(line);
    }
    out
}

// ---- options.ini (CNF AMD optimized) ----

/// What sets the environment variable a settings.ini row names: the variable and when it is set.
type Sets = Option<(&'static str, fn(&str) -> bool)>;

struct Opt {
    key: &'static str,
    label: &'static str,
    group: &'static str,
    default: &'static str,
    choices: &'static [&'static str],
    /// Also accepted, but not offered (launch.ps1 knows them, its comments do not explain them).
    also: &'static [&'static str],
    check: OptCheck,
    rebuild: bool,
    sets: Sets,
}

#[derive(Clone, Copy)]
enum OptCheck {
    List,
    Whole(u32, u32),
    Decimal(f64, f64),
    Hashes(&'static [&'static str]),
}

const fn opt(key: &'static str, label: &'static str, group: &'static str, default: &'static str, choices: &'static [&'static str]) -> Opt {
    Opt { key, label, group, default, choices, also: &[], check: OptCheck::List, rebuild: false, sets: None }
}

const ON_OFF: &[&str] = &["off", "on"];

/// launch.ps1's options and checks (package amd-4.6: new `bindings_only` and `prompts`; defaults of
/// `compile_threads` (max), `fg_hudless` (on), `fg_proxy` (on) and `game_taa` (keep) changed. 4.5.1:
/// `frame_rate` and `darner_mouse` gained "default", which leaves them to F10; new `game_taa`).
/// Each label is a key of the language files.
const OPTIONS: &[Opt] = &[
    Opt { sets: Some(("LARP_FRAME_RATE", |v| v != "default")), ..opt("frame_rate", "set.o.frame_rate", "display", "default", &["default", "30", "40", "60"]) },
    Opt { check: OptCheck::Whole(1, 9_999_999), ..opt("stream_budget", "set.o.stream_budget", "performance", "default", &["default"]) },
    Opt { rebuild: true, ..opt("wave_lanes", "set.o.wave_lanes", "performance", "default", &["default", "32", "64"]) },
    Opt { sets: Some(("LARP_MNK", |v| v == "on")), ..opt("darner_mouse", "set.o.darner_mouse", "controls", "default", &["default", "off", "on"]) },
    opt("fsr_fg_version", "set.o.fsr_fg_version", "upscaling", "default", &["default", "3.1", "4.0"]),
    opt("gpu_debug", "set.o.gpu_debug", "advanced", "on", ON_OFF),
    opt("mesh_counts", "set.o.mesh_counts", "advanced", "default", &["default", "exact"]),
    Opt { rebuild: true, ..opt("heap_first_lane", "set.o.heap_first_lane", "advanced", "default", &["default", "on", "off"]) },
    Opt { check: OptCheck::Decimal(0.0, 4.0), ..opt("audio_gain", "set.o.audio_gain", "advanced", "default", &["default"]) },
    opt("audio_reverb", "set.o.audio_reverb", "advanced", "on", &["on", "off"]),
    opt("byte_views", "set.o.byte_views", "advanced", "default", &["default", "off"]),
    opt("shader_replace", "set.o.shader_replace", "advanced", "on", &["on", "off"]),
    Opt { check: OptCheck::Whole(1, 99), ..opt("pipeline_wait", "set.o.pipeline_wait", "performance", "full", &["full"]) },
    opt("cpu_cores", "set.o.cpu_cores", "performance", "fast", &["fast", "free", "title"]),
    Opt {
        also: &["low", "medium", "high"],
        check: OptCheck::Whole(1, 32),
        ..opt("compile_threads", "set.o.compile_threads", "performance", "max", &["default", "max"])
    },
    Opt { check: OptCheck::Hashes(&[]), ..opt("leave_out", "set.o.leave_out", "advanced", "none", &["none"]) },
    opt("fg_hudless", "set.o.fg_hudless", "upscaling", "on", ON_OFF),
    Opt {
        check: OptCheck::Hashes(&["default"]),
        rebuild: true,
        ..opt("heap_nonuniform", "set.o.heap_nonuniform", "advanced", "default", &["default", "off", "on"])
    },
    Opt {
        check: OptCheck::Hashes(&[]),
        rebuild: true,
        ..opt("no_live_quads", "set.o.no_live_quads", "advanced", "default", &["default", "off", "all"])
    },
    Opt {
        check: OptCheck::Hashes(&["default", "on"]),
        ..opt("amd_leave_out", "set.o.amd_leave_out", "advanced", "default", &["default", "off", "on"])
    },
    Opt { rebuild: true, ..opt("defer_discards", "set.o.defer_discards", "advanced", "off", ON_OFF) },
    opt("pipeline_hold", "set.o.pipeline_hold", "performance", "all", &["all", "drawn"]),
    opt("fg_proxy", "set.o.fg_proxy", "upscaling", "on", ON_OFF),
    Opt { sets: Some(("LARP_ANTILAG2", |v| v != "menu")), ..opt("antilag2", "set.o.antilag2", "upscaling", "menu", &["menu", "on", "off"]) },
    opt("xess_fg", "set.o.xess_fg", "upscaling", "2", &["off", "2", "3", "4"]),
    opt("game_taa", "set.o.game_taa", "upscaling", "keep", &["keep", "auto"]),
    opt("bindings_only", "set.o.bindings_only", "controls", "off", ON_OFF),
    opt("prompts", "set.o.prompts", "controls", "auto", &["auto", "keys", "playstation", "xbox"]),
];

/// CNF Original's options.ini (C2b): the keys and checks of its author's `bin\options.ps1`, read by
/// Kira's start as its launch.ps1 does (`package::cnf_start`). `game_dir` is Kira's to write: no row.
const CNF_OPTIONS: &[Opt] = &[
    Opt { sets: Some(("LARP_FRAME_RATE", |_| true)), ..opt("frame_rate", "set.o.frame_rate", "display", "60", &["30", "40", "60"]) },
    Opt {
        sets: Some(("LARP_RESOLUTION", |v| v != "default")),
        ..opt("resolution", "set.o.resolution", "display", "default", &["default", "3840x2160", "2560x1440", "1920x1080", "1664x936", "1280x720"])
    },
    Opt { check: OptCheck::Whole(1, 9_999_999), ..opt("stream_budget", "set.o.stream_budget", "performance", "default", &["default"]) },
    Opt { also: &["ultimate,vcp", "vcp,ultimate"], ..opt("licenses", "set.o.licenses", "advanced", "none", &["none", "ultimate", "vcp", "all"]) },
];

/// Keys of a build's options.ini that get no row (Kira writes them itself).
const NO_ROW: &[(&str, &str)] = &[("cnf", "game_dir")];

/// The options table of build `build`.
fn table(build: &str) -> &'static [Opt] {
    if build == "cnf" { CNF_OPTIONS } else { OPTIONS }
}

/// The comment lines right above each key (none across a blank line), joined.
fn comments_above(text: &str) -> HashMap<String, String> {
    let mut found = HashMap::new();
    let mut block: Vec<&str> = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if let Some(c) = t.strip_prefix(';') {
            block.push(c.trim());
        } else if let Some((key, _)) = pair(t) {
            found.entry(key).or_insert_with(|| block.join(" "));
            block.clear();
        } else {
            block.clear();
        }
    }
    found
}

fn opt_row(table: &'static [Opt], key: String, value: String, help: String) -> Row {
    let Some(o) = table.iter().find(|o| o.key == key) else {
        let free = Some(tr("set.free.unknown"));
        return Row { file: "options", label: key.clone(), key, help, group: "advanced", untested: false, choices: Vec::new(), free, default: value.clone(), value, rebuild: false, set_by: None, set_by_kira: false, set_by_menu: false, check: Check::Any, env: None, also: &[], sets: None };
    };
    let (check, free) = match o.check {
        OptCheck::List => (Check::Choices, None),
        OptCheck::Whole(a, b) => (Check::Range { min: a.into(), max: b.into(), whole: true }, Some(trf("set.free.whole", &[("min", &a), ("max", &b)]))),
        OptCheck::Decimal(a, b) => (Check::Range { min: a, max: b, whole: false }, Some(trf("set.free.decimal", &[("min", &a), ("max", &b)]))),
        OptCheck::Hashes(p) => (Check::Hashes { prefixes: p }, Some(hash_hint(p))),
    };
    let mut choices: Vec<String> = o.choices.iter().map(|c| (*c).to_owned()).collect();
    if o.also.contains(&value.as_str()) {
        choices.push(value.clone());
    }
    Row { file: "options", key, label: tr(o.label), help, group: o.group, untested: false, choices, free, value, default: o.default.to_owned(), rebuild: o.rebuild, set_by: None, set_by_kira: false, set_by_menu: false, check, env: None, also: o.also, sets: o.sets }
}

fn hash_hint(prefixes: &[&str]) -> String {
    if prefixes.is_empty() {
        return tr("set.free.hashes");
    }
    let lead = prefixes.iter().map(|p| format!("{p},")).collect::<Vec<_>>().join(&tr("set.free.or"));
    trf("set.free.hashes.after", &[("prefixes", &lead)])
}

/// options.ini's rows of build `build`: the keys the file has (launch.ps1 knows more, the package shows these).
pub fn option_rows(build: &str, text: &str) -> Vec<Row> {
    let mut help = comments_above(text);
    let mut seen = Vec::new();
    let mut rows = Vec::new();
    for (key, value) in text.lines().filter_map(pair) {
        if seen.contains(&key) || NO_ROW.contains(&(build, key.as_str())) {
            continue;
        }
        seen.push(key.clone());
        let h = help.remove(&key).unwrap_or_default();
        rows.push(opt_row(table(build), key, value.to_ascii_lowercase(), h));
    }
    rows
}

// ---- settings.ini (larp's F10 menu) ----

/// settings.ini keys by section of the page; [picture] keys not listed go to Advanced.
const GAME_GROUPS: &[(&str, &[&str])] = &[
    ("display", &["language", "resolution", "frame_rate", "borderless", "exposure", "gamma", "sync_interval", "motion_blur", "motion_blur_limit", "motion_blur_scale"]),
    ("upscaling", &["upscaler", "upscaler_mode", "upscaler_sharpening", "frame_generation", "frame_generator", "reflex", "antilag2", "scaling_mode", "taa"]),
    ("performance", &["texture_detail"]),
    ("controls", &["darner_mouse", "first_person"]),
];

fn game_group(key: &str) -> &'static str {
    GAME_GROUPS.iter().find(|(_, keys)| keys.contains(&key)).map_or("advanced", |(g, _)| g)
}

/// "A to B" as two numbers.
fn range_of(item: &str) -> Option<(f64, f64)> {
    let (a, b) = item.split_once(" to ")?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

/// The values of a "Values: a, b, c. Takes effect ..." line, and the text after them.
fn values_of(line: &str) -> (Vec<String>, String) {
    let body = line.trim_start_matches("Values:").trim();
    let (list, rest) = match body.find(". ") {
        Some(i) => (&body[..i], body[i + 2..].trim()),
        None => (body.trim_end_matches('.'), ""),
    };
    (list.split(", ").map(|v| v.trim().to_owned()).filter(|v| !v.is_empty()).collect(), rest.to_owned())
}

/// The variable in "... LARP_X wins over it."
fn env_of(text: &str) -> Option<String> {
    ["LARP_", "DARNER_"].iter().find_map(|prefix| {
        let at = text.find(prefix)?;
        let name: String = text[at..].chars().take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_').collect();
        text[at + name.len()..].trim_start().starts_with("wins over it").then_some(name) // i18n: reads the build's comment
    })
}

/// The variables Darner's F1 menu saved (`darner-settings.txt`), which Darner applies at every start: the
/// `DARNER_` lines with a value. The `DARNER_MENU_` lines are the menu's own picks, not variables a row names.
pub fn menu_vars(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| l.trim().split_once('='))
        .filter(|(k, v)| k.starts_with("DARNER_") && !k.starts_with("DARNER_MENU_") && !v.trim().is_empty())
        .map(|(k, v)| (k.to_owned(), v.trim().to_owned()))
        .collect()
}

/// Marks the settings.ini rows Darner's F1 menu overrides.
pub fn mark_menu(page: &mut Page, vars: &[(String, String)]) {
    for r in page.rows.iter_mut().filter(|r| r.file == "game") {
        // The last line of a variable counts, as in Darner.
        let by = r.env.as_ref().and_then(|env| vars.iter().rev().find(|(k, _)| k == env));
        if let Some((var, value)) = by {
            r.set_by = Some(trf("set.by.menu", &[("var", var), ("value", value)]));
            r.set_by_menu = true;
        }
    }
}

/// A row from a key's comment block: "Label. What it does." and "Values: ...".
fn game_row(key: String, value: String, block: &[&str], untested: bool) -> Row {
    let values_line = block.iter().find(|l| l.starts_with("Values:"));
    let text = block.iter().filter(|l| !l.starts_with("Values:")).copied().collect::<Vec<_>>().join(" ");
    let (label, about) = match text.find(". ") {
        Some(i) => (text[..i].to_owned(), text[i + 2..].trim().to_owned()),
        None => (text.trim_end_matches('.').to_owned(), String::new()),
    };
    let label = if label.is_empty() { key.clone() } else { label };
    let (items, effect) = values_line.map(|l| values_of(l)).unwrap_or_default();
    let range = items.iter().find_map(|i| range_of(i));
    let choices: Vec<String> = items.iter().filter(|i| range_of(i).is_none()).cloned().collect();
    let (check, free) = match (range, choices.is_empty()) {
        (Some((min, max)), _) => (Check::Range { min, max, whole: min.fract() == 0.0 && max.fract() == 0.0 }, Some(trf("set.free.number", &[("min", &min), ("max", &max)]))),
        (None, true) => (Check::Any, Some(tr("set.free.any"))),
        (None, false) => (Check::Choices, None),
    };
    let help = [about, effect.clone()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
    let group = if untested { "advanced" } else { game_group(&key) };
    Row { file: "game", key, label, help, group, untested, choices, free, value, default: "default".to_owned(), rebuild: false, set_by: None, set_by_kira: false, set_by_menu: false, check, env: env_of(&effect), also: &[], sets: None }
}

/// settings.ini's rows, in the file's order.
pub fn game_rows(text: &str) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    let mut block: Vec<&str> = Vec::new();
    let mut untested = false;
    for line in text.lines() {
        let t = line.trim();
        if let Some(c) = t.strip_prefix(';') {
            block.push(c.trim());
            continue;
        }
        if let Some(section) = t.strip_prefix('[') {
            untested = section.trim_end_matches(']').eq_ignore_ascii_case("untested");
        } else if let Some((key, value)) = pair(t)
            && !rows.iter().any(|r| r.key == key)
        {
            rows.push(game_row(key, value, &block, untested));
        }
        block.clear();
    }
    rows
}

// ---- checks ----

fn is_hashes(text: &str) -> bool {
    !text.is_empty() && text.split(',').all(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

impl Row {
    /// Whether `value` may be written: what launch.ps1 (options.ini) or the comment (settings.ini) allows.
    pub fn allows(&self, value: &str) -> bool {
        if value.is_empty() || value.contains([';', '#', '\n', '\r']) {
            return false;
        }
        if self.also.contains(&value) || self.choices.iter().any(|c| c == value) {
            return true;
        }
        match self.check {
            Check::Choices => false,
            Check::Range { min, max, whole } => value.parse::<f64>().is_ok_and(|n| n >= min && n <= max && (!whole || n.fract() == 0.0)),
            Check::Hashes { prefixes } => {
                let rest = prefixes.iter().find_map(|p| value.strip_prefix(&format!("{p},"))).unwrap_or(value);
                is_hashes(rest)
            }
            Check::Any => true,
        }
    }
}

// ---- files of one build ----

/// `data\<title>\settings.ini` in the build's folder (the one title there), when the game made it.
fn game_file(dir: &Path) -> Option<PathBuf> {
    let titles = std::fs::read_dir(dir.join("data")).ok()?.flatten();
    titles.map(|e| e.path().join(GAME_FILE)).find(|p| p.is_file())
}

/// Where the files' contents before the last save are kept: `%LOCALAPPDATA%\kira\settings-undo\<build>`.
pub fn undo_dir(build: &str) -> Option<PathBuf> {
    Some(crate::config::data_home()?.join(UNDO).join(build))
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| file_error("err.read", path, e))
}

/// Marks the settings.ini rows that an environment variable overrides: one launch.ps1 sets from
/// options.ini, or one of Kira's own start (`fixed`, the original CNF).
fn mark_set_by(rows: &mut [Row], fixed: &[(String, String)]) {
    // (variable, who sets it, whether that is Kira's start)
    let mut set: Vec<(String, String, bool)> = Vec::new();
    for r in rows.iter().filter(|r| r.file == "options") {
        if let Some((env, when)) = r.sets
            && when(&r.value)
        {
            set.push((env.to_owned(), trf("set.by.options.ini", &[("name", &r.label), ("value", &r.value)]), false));
        }
    }
    for (env, value) in fixed {
        set.push((env.clone(), trf("set.by.start", &[("var", env), ("value", value)]), true));
    }
    for r in rows.iter_mut().filter(|r| r.file == "game") {
        let by = r.env.as_ref().and_then(|e| set.iter().find(|(env, _, _)| env == e));
        r.set_by = by.map(|(_, text, _)| text.clone());
        r.set_by_kira = by.is_some_and(|(_, _, kira)| *kira);
    }
}

/// The page for build `build` in folder `dir` (its Undo copies in `undo`); `fixed` = the variables
/// Kira's start sets itself.
pub fn page(build: &str, dir: &Path, undo: &Path, installed: bool, fixed: &[(String, String)]) -> Result<Page, String> {
    let options = dir.join(OPTIONS_FILE);
    let game = game_file(dir);
    let mut rows = Vec::new();
    if options.is_file() {
        rows.extend(option_rows(build, &read(&options)?));
    }
    if let Some(g) = &game {
        rows.extend(game_rows(&read(g)?));
    }
    mark_set_by(&mut rows, fixed);
    let undo = std::fs::read_dir(undo).is_ok_and(|mut e| e.next().is_some());
    Ok(Page {
        build: build.to_owned(),
        installed,
        game_file: game.map(|p| p.display().to_string()),
        options_file: options.is_file().then(|| options.display().to_string()),
        rows,
        undo,
        profile: None,
    })
}

/// The values of settings.ini rows that leave their default: Kira's own start drops its fixed variable
/// for those, so the row wins.
pub fn game_overrides(dir: &Path) -> Vec<String> {
    let Some(text) = game_file(dir).and_then(|g| std::fs::read_to_string(g).ok()) else { return Vec::new() };
    game_rows(&text).into_iter().filter(|r| r.value != r.default).filter_map(|r| r.env).collect()
}

pub(crate) fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let tmp = path.with_extension("ini.kira-new");
    std::fs::write(&tmp, text).map_err(|e| file_error("err.write", &tmp, e))?;
    std::fs::rename(&tmp, path).map_err(|e| file_error("err.replace", path, e))
}

/// Checks every change against its row, then writes the changed lines into the two files. The files'
/// earlier contents are kept in `undo` for [`undo`].
pub fn save(build: &str, dir: &Path, undo: &Path, changes: &[Change]) -> Result<(), String> {
    let current = page(build, dir, undo, true, &[])?;
    let mut by_file: HashMap<&str, HashMap<String, String>> = HashMap::new();
    let mut bad = Vec::new();
    for c in changes {
        let value = c.value.trim();
        match current.rows.iter().find(|r| r.file == c.file && r.key == c.key) {
            Some(r) if r.allows(value) => {
                by_file.entry(r.file).or_default().insert(r.key.clone(), value.to_owned());
            }
            Some(r) => bad.push(trf("set.err.not.allowed", &[("label", &r.label), ("value", &value)])),
            None => bad.push(trf("set.err.unknown", &[("key", &c.key)])),
        }
    }
    if !bad.is_empty() {
        return Err(trf("set.err.nothing.saved", &[("list", &bad.join("; "))]));
    }
    if undo.is_dir() {
        std::fs::remove_dir_all(undo).map_err(|e| file_error("err.clear", undo, e))?;
    }
    std::fs::create_dir_all(undo).map_err(|e| file_error("err.create", undo, e))?;
    for (file, values) in by_file {
        let path = match file {
            "options" => dir.join(OPTIONS_FILE),
            _ => game_file(dir).ok_or_else(|| tr("set.err.gone"))?,
        };
        let text = read(&path)?;
        let name = if file == "options" { OPTIONS_FILE } else { GAME_FILE };
        std::fs::write(undo.join(name), &text).map_err(|e| trf("set.err.undo.copy", &[("error", &e)]))?;
        write_atomic(&path, &set_values(&text, &values))?;
    }
    Ok(())
}

/// Puts back the files as they were before the last save.
pub fn undo(dir: &Path, undo: &Path) -> Result<(), String> {
    let mut restored = 0;
    for name in [OPTIONS_FILE, GAME_FILE] {
        let kept = undo.join(name);
        let Ok(text) = std::fs::read_to_string(&kept) else { continue };
        let target = if name == OPTIONS_FILE { Some(dir.join(OPTIONS_FILE)) } else { game_file(dir) };
        let target = target.ok_or_else(|| tr("set.err.gone"))?;
        write_atomic(&target, &text)?;
        restored += 1;
    }
    if restored == 0 {
        return Err(tr("set.err.no.undo"));
    }
    std::fs::remove_dir_all(undo).map_err(|e| file_error("err.clear", undo, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Shaped like the build's files (CNF AMD v2026.12.06-amd-4.5, shortened).
    const OPTIONS_INI: &str = "; What series-x.cmd starts the game with.\r\n\r\n; Frames a second the game aims for: 30, 40, 60.\r\n; It wins over the menu.\r\nframe_rate = 60\r\n\r\n; The wave width.\r\nwave_lanes = default\r\n\r\n; Leave out shaders.\r\nleave_out = none\r\n\r\ncompile_threads = high\r\nantilag2 = on\r\n";
    const SETTINGS_INI: &str = "; The layer's settings.\n;\n; `default` leaves the title's own value.\n\n; Settings whose effect was read.\n[picture]\n\n; Resolution. Output size the title renders at.\n; Values: default, 3840x2160, 2560x1440. Takes effect at the next start. LARP_RESOLUTION wins over it.\nresolution = 2560x1440\n\n; Frame-rate cap. Frames a second.\n; Values: default, 30, 40, 60. Takes effect at once. LARP_FRAME_RATE wins over it.\nframe_rate = default\n\n; Upscaler mode. Render size.\n; Values: default, quality, ultra performance. Takes effect at once.\nupscaler_mode = default\n\n; AMD Anti-Lag 2. Lower lag.\n; Values: default, off, on. Takes effect at once. LARP_ANTILAG2 wins over it.\nantilag2 = default\n\n; Exposure (EV). Live brightness.\n; Values: default, -2.0, +2.0. Takes effect at once.\nexposure = default\n\n; Untested.\n[untested]\n\n; Gamma. The picture's gamma.\n; Values: default, 0 to 30. Takes effect at once.\ngamma = default\n";

    fn find<'a>(rows: &'a [Row], file: &str, key: &str) -> &'a Row {
        rows.iter().find(|r| r.file == file && r.key == key).unwrap()
    }

    #[test]
    fn darners_f1_menu_marks_the_rows_it_overrides() {
        let vars = menu_vars("# saved\r\nDARNER_UPSCALER=off\r\nDARNER_REFLEX=\r\nDARNER_MENU_DLSS=quality\r\nDARNER_UPSCALER=fsr\r\n");
        assert_eq!(vars.len(), 2, "empty values and the menu's own picks are left out");
        let ini = "[picture]\n; Upscaler. What upscales.\n; Values: default, off, fsr. Takes effect at once. DARNER_UPSCALER wins over it.\nupscaler = off\n\n; Reflex. Less lag.\n; Values: default, on. Takes effect at once. DARNER_REFLEX wins over it.\nreflex = default\n";
        let mut page = Page { build: "darner".into(), installed: true, game_file: None, options_file: None, rows: game_rows(ini), undo: false, profile: None };
        mark_menu(&mut page, &vars);
        let upscaler = find(&page.rows, "game", "upscaler");
        assert!(upscaler.set_by_menu && !upscaler.set_by_kira);
        assert!(upscaler.set_by.as_ref().unwrap().contains("DARNER_UPSCALER=fsr"), "the last line counts");
        assert_eq!(find(&page.rows, "game", "reflex").set_by, None);
    }

    #[test]
    fn settings_ini_rows_come_from_the_comments() {
        let rows = game_rows(SETTINGS_INI);
        assert_eq!(rows.len(), 6);
        let res = find(&rows, "game", "resolution");
        assert_eq!(res.label, "Resolution");
        assert_eq!(res.choices, ["default", "3840x2160", "2560x1440"]);
        assert_eq!(res.value, "2560x1440");
        assert_eq!(res.env.as_deref(), Some("LARP_RESOLUTION"));
        assert!(res.help.contains("next start"), "{}", res.help);
        assert_eq!(res.group, "display");
        assert_eq!(find(&rows, "game", "upscaler_mode").choices, ["default", "quality", "ultra performance"]);
        assert!(find(&rows, "game", "exposure").allows("-2.0"));
        let gamma = find(&rows, "game", "gamma");
        assert!(gamma.untested && gamma.group == "advanced");
        assert!(gamma.allows("15") && gamma.allows("default") && !gamma.allows("31") && !gamma.allows("1.5"));
    }

    #[test]
    fn options_ini_rows_check_as_launch_ps1() {
        let rows = option_rows("cnf-amd", OPTIONS_INI);
        assert_eq!(rows.iter().map(|r| r.key.as_str()).collect::<Vec<_>>(), ["frame_rate", "wave_lanes", "leave_out", "compile_threads", "antilag2"]);
        let fr = find(&rows, "options", "frame_rate");
        assert_eq!(fr.help, "Frames a second the game aims for: 30, 40, 60. It wins over the menu.");
        assert!(fr.allows("40") && fr.allows("default") && !fr.allows("50") && !fr.allows("60 ; x"));
        assert_eq!(fr.default, "default", "4.5.1 leaves the frame rate to F10 by default");
        let opt_row = |k: String, v: String, h: String| opt_row(OPTIONS, k, v, h);
        let taa = opt_row("game_taa".into(), "auto".into(), String::new());
        assert!(taa.allows("keep") && !taa.allows("off"), "4.5.1's game_taa is checked, not free");
        assert!(find(&rows, "options", "wave_lanes").rebuild);
        let leave = find(&rows, "options", "leave_out");
        assert!(leave.allows("none") && leave.allows("3e28ebd6128bd351,59b1ba494f18c894"));
        assert!(!leave.allows("3e28ebd6") && !leave.allows("default,3e28ebd6128bd351"));
        let threads = find(&rows, "options", "compile_threads");
        assert!(threads.choices.contains(&"high".to_owned()), "a saved value launch.ps1 accepts stays offered");
        assert!(threads.allows("32") && threads.allows("low") && !threads.allows("33") && !threads.allows("0"));
        let nonuniform = opt_row("heap_nonuniform".into(), "default".into(), String::new());
        assert!(nonuniform.allows("default,3e7c51f5a390d0f0") && !nonuniform.allows("on,3e7c51f5a390d0f0"));
        let amd = opt_row("amd_leave_out".into(), "default".into(), String::new());
        assert!(amd.allows("on,4cc64e0e379e2541") && amd.allows("default,4cc64e0e379e2541") && !amd.allows("all"));
        let prompts = opt_row("prompts".into(), "auto".into(), String::new());
        assert!(prompts.allows("playstation") && !prompts.allows("nintendo"), "amd-4.6's prompts check");
        assert_eq!(opt_row("fg_proxy".into(), "on".into(), String::new()).default, "on", "amd-4.6's default");
        let unknown = opt_row("new_key".into(), "x".into(), String::new());
        assert!(unknown.allows("anything") && !unknown.allows("a ; b"));
    }

    #[test]
    fn cnf_originals_options_check_as_its_authors_script() {
        let mut rows = option_rows("cnf", &crate::package::CNF_OPTIONS.replace("game_dir =", "game_dir = D:\\G"));
        assert_eq!(rows.iter().map(|r| r.key.as_str()).collect::<Vec<_>>(), ["frame_rate", "resolution", "stream_budget", "licenses"], "no game_dir row");
        let fr = find(&rows, "options", "frame_rate");
        assert!(fr.allows("40") && !fr.allows("default"), "its script takes 30, 40 or 60 only");
        assert!(find(&rows, "options", "resolution").allows("1664x936") && !find(&rows, "options", "resolution").allows("800x600"));
        assert!(find(&rows, "options", "stream_budget").allows("2000") && !find(&rows, "options", "stream_budget").allows("0"));
        let lic = find(&rows, "options", "licenses");
        assert!(lic.allows("vcp") && lic.allows("ultimate,vcp") && !lic.allows("gold"));
        assert_eq!(lic.value, "none");
        assert!(lic.help.contains("Name only"), "{}", lic.help);
        rows.extend(game_rows(SETTINGS_INI));
        mark_set_by(&mut rows, &[]);
        assert!(find(&rows, "game", "frame_rate").set_by.as_deref().unwrap().starts_with("options.ini (Frame rate: 60)"), "always set");
        assert!(find(&rows, "game", "resolution").set_by.is_none(), "resolution = default sets nothing");
    }

    #[test]
    fn rows_set_by_a_variable_say_so() {
        let mut rows = option_rows("cnf-amd", OPTIONS_INI);
        rows.extend(game_rows(SETTINGS_INI));
        mark_set_by(&mut rows, &[("LARP_RESOLUTION".into(), "1920x1080".into())]);
        assert!(find(&rows, "game", "frame_rate").set_by.as_deref().unwrap().starts_with("options.ini (Frame rate: 60)"));
        assert!(find(&rows, "game", "antilag2").set_by.is_some(), "antilag2 = on in options.ini sets LARP_ANTILAG2");
        assert!(find(&rows, "game", "resolution").set_by.as_deref().unwrap().starts_with("Kira's start"));
        assert!(find(&rows, "game", "resolution").set_by_kira && !find(&rows, "game", "frame_rate").set_by_kira);
        assert!(find(&rows, "game", "upscaler_mode").set_by.is_none());
        let mut rows = option_rows("cnf-amd", &OPTIONS_INI.replace("frame_rate = 60", "frame_rate = default"));
        rows.extend(game_rows(SETTINGS_INI));
        mark_set_by(&mut rows, &[]);
        assert!(find(&rows, "game", "frame_rate").set_by.is_none(), "frame_rate = default leaves the F10 cap alone");
    }

    #[test]
    fn kiras_own_texts_follow_the_language_and_the_builds_stay() {
        for o in OPTIONS.iter().chain(CNF_OPTIONS) {
            assert!(crate::lang::english(|| tr(o.label)) != o.label, "{} has no English label", o.label);
        }
        let rows = crate::lang::within("de", || {
            let mut rows = option_rows("cnf-amd", OPTIONS_INI);
            rows.extend(game_rows(SETTINGS_INI));
            mark_set_by(&mut rows, &[("LARP_RESOLUTION".into(), "1920x1080".into())]);
            rows
        });
        assert_eq!(find(&rows, "options", "frame_rate").label, "Bildrate");
        assert_eq!(find(&rows, "game", "frame_rate").set_by.as_deref(), Some("options.ini (Bildrate: 60)"));
        assert_eq!(find(&rows, "game", "resolution").set_by.as_deref(), Some("Kiras Start (LARP_RESOLUTION=1920x1080)"));
        assert!(find(&rows, "options", "compile_threads").free.as_deref().unwrap().starts_with("eine ganze Zahl von 1 bis 32"));
        assert!(find(&rows, "options", "leave_out").free.as_deref().unwrap().starts_with("Shader-Hashes"));
        assert_eq!(find(&rows, "game", "resolution").label, "Resolution", "the build's own comment stays as it is");
        let amd = crate::lang::within("de", || opt_row(OPTIONS, "amd_leave_out".into(), "default".into(), String::new()));
        assert!(amd.free.unwrap().ends_with("wahlweise nach default, oder on,"));
    }

    #[test]
    fn writing_keeps_every_comment_and_line_ending() {
        let values = HashMap::from([("frame_rate".to_owned(), "40".to_owned()), ("antilag2".to_owned(), "menu".to_owned())]);
        let out = set_values(OPTIONS_INI, &values);
        assert_eq!(out, OPTIONS_INI.replace("frame_rate = 60", "frame_rate = 40").replace("antilag2 = on", "antilag2 = menu"));
        let values = HashMap::from([("frame_rate".to_owned(), "30".to_owned())]);
        let out = set_values(SETTINGS_INI, &values);
        assert_eq!(out, SETTINGS_INI.replace("frame_rate = default", "frame_rate = 30"));
        assert_eq!(set_values(SETTINGS_INI, &HashMap::new()), SETTINGS_INI);
    }

    #[test]
    fn save_checks_first_and_undo_restores() {
        let home = std::env::temp_dir().join(format!("kira-settings-test-{}", std::process::id()));
        let (dir, keep) = (home.join("cnf-amd"), home.join("undo"));
        std::fs::create_dir_all(dir.join(r"data\7952987A")).unwrap();
        std::fs::write(dir.join(OPTIONS_FILE), OPTIONS_INI).unwrap();
        std::fs::write(dir.join(r"data\7952987A\settings.ini"), SETTINGS_INI).unwrap();
        let bad = [
            Change { file: "options".into(), key: "wave_lanes".into(), value: "32".into() },
            Change { file: "options".into(), key: "frame_rate".into(), value: "50".into() },
        ];
        assert!(save("cnf-amd", &dir, &keep, &bad).unwrap_err().starts_with("Nothing was saved"));
        assert_eq!(std::fs::read_to_string(dir.join(OPTIONS_FILE)).unwrap(), OPTIONS_INI, "one bad value saves nothing");
        assert!(undo(&dir, &keep).is_err(), "nothing to undo yet");
        let good = [
            Change { file: "options".into(), key: "frame_rate".into(), value: "30".into() },
            Change { file: "game".into(), key: "upscaler_mode".into(), value: "ultra performance".into() },
        ];
        save("cnf-amd", &dir, &keep, &good).unwrap();
        let p = page("cnf-amd", &dir, &keep, true, &[]).unwrap();
        assert_eq!(find(&p.rows, "options", "frame_rate").value, "30");
        assert_eq!(find(&p.rows, "game", "upscaler_mode").value, "ultra performance");
        assert!(p.undo);
        undo(&dir, &keep).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join(OPTIONS_FILE)).unwrap(), OPTIONS_INI);
        assert_eq!(std::fs::read_to_string(dir.join(r"data\7952987A\settings.ini")).unwrap(), SETTINGS_INI);
        assert!(!page("cnf-amd", &dir, &keep, true, &[]).unwrap().undo);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn overrides_name_the_variables_of_changed_rows() {
        let home = std::env::temp_dir().join(format!("kira-overrides-test-{}", std::process::id()));
        std::fs::create_dir_all(home.join(r"data\7952987A")).unwrap();
        std::fs::write(home.join(r"data\7952987A\settings.ini"), SETTINGS_INI).unwrap();
        assert_eq!(game_overrides(&home), ["LARP_RESOLUTION"]);
        let _ = std::fs::remove_dir_all(&home);
    }
}
