//! Runtimes that come as one whole package: CNF AMD optimized (iceboerg00/larp-amd), whose
//! `larp-amd-fix-<n>.zip` holds `bin\larp.exe`, its `bin\shader-replace`, Microsoft's D3D12 runtime,
//! SDL3 and its own start scripts. They must stay together (its README: "bin\larp.exe goes with the
//! bin\shader-replace of the same package"), so the whole zip is unpacked and swapped in at once.
//!
//! Updates follow its README ("unpack the new package into a new folder and move data\ (and
//! cache\, game-dir.txt) over; options.ini comes with the package, so set your values again"):
//! the new package is unpacked beside the old one, swapped in only when complete, the player's
//! folders are moved over, and options.ini is the new file with the player's values for every
//! key it still has. A failed download or unpack leaves the working version untouched.
//!
//! Starting: the same as its own `series-x.cmd` / `series-s.cmd` (read 2026-12-06 from package
//! v2026.12.06-amd-4.5): `powershell -NoProfile -ExecutionPolicy Bypass -File bin\launch.ps1
//! [-SeriesS]`. launch.ps1 reads `game-dir.txt` and `options.ini`, sets larp's switches and logs
//! to `logs\play.log`; Kira only writes `game-dir.txt` first, as its `configure.ps1` does.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::lang::{file_error, tr, trf};

/// What a package update carries over from the old folder (its README's list, plus the logs).
pub const KEPT: [&str; 4] = ["data", "cache", "logs", "game-dir.txt"];
/// The package's settings file, merged on update.
pub const OPTIONS: &str = "options.ini";
/// The game file the package's launch.ps1 starts from the folder in game-dir.txt.
pub const GAME_FILE: &str = "game_scarlett_master.exe";

/// The folder of the unpacked package that holds `exe`: the unpack folder itself, or its one
/// subfolder when the zip wraps everything in a folder.
pub fn package_root(unpacked: &Path, exe: &str) -> Option<PathBuf> {
    if unpacked.join(exe).is_file() {
        return Some(unpacked.to_path_buf());
    }
    let dirs: Vec<PathBuf> =
        std::fs::read_dir(unpacked).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    match dirs.as_slice() {
        [one] if one.join(exe).is_file() => Some(one.clone()),
        _ => None,
    }
}

/// Swaps the complete package `staged` in as `target`: the old folder moves aside, the new one
/// takes its place, then the player's folders and values move over and the old folder goes.
pub fn put_in_place(staged: &Path, target: &Path) -> Result<(), String> {
    keep_options(staged, target)?;
    let old = aside(target)?;
    let _ = std::fs::remove_dir_all(&old); // a leftover of an earlier, interrupted update
    let had = target.exists();
    if had {
        std::fs::rename(target, &old).map_err(|e| trf("pkg.err.move.old", &[("error", &e)]))?;
    }
    if let Err(e) = std::fs::rename(staged, target) {
        if had {
            let _ = std::fs::rename(&old, target);
        }
        return Err(trf("pkg.err.place", &[("error", &e)]));
    }
    if !had {
        return Ok(());
    }
    let mut left: Vec<String> = move_kept(&old, target).into_iter().map(str::to_owned).collect();
    // VISE and the player's plugins, scripts and mods sit in `bin\` and would go with the old folder.
    left.extend(crate::vise::carry_over(&old.join("bin"), &target.join("bin")));
    if !left.is_empty() {
        return Err(trf("pkg.err.left", &[("names", &left.join(", ")), ("path", &old.display())]));
    }
    std::fs::remove_dir_all(&old).map_err(|e| file_error("pkg.err.remove.old", &old, e))
}

/// `<target>.old` beside `target`.
fn aside(target: &Path) -> Result<PathBuf, String> {
    let name = target.file_name().ok_or_else(|| tr("pkg.err.no.name"))?;
    Ok(target.with_file_name(format!("{}.old", name.to_string_lossy())))
}

/// The new package's options.ini with the values the player chose in the old one. A value equal to
/// the old launch.ps1's own default was never chosen, so the new package's value wins there (4.5.1
/// changed several defaults, and Kira's 4.5 -> 4.5.1 update kept the old ones).
fn keep_options(staged: &Path, target: &Path) -> Result<(), String> {
    let Ok(mine) = std::fs::read_to_string(target.join(OPTIONS)) else { return Ok(()) };
    let Ok(given) = std::fs::read_to_string(staged.join(OPTIONS)) else { return Ok(()) };
    let old_script = std::fs::read_to_string(target.join("bin").join("launch.ps1")).unwrap_or_default();
    let chosen = chosen_options(&mine, &script_defaults(&old_script));
    let file = staged.join(OPTIONS);
    std::fs::write(&file, merge_options(&given, &chosen)).map_err(|e| file_error("err.write", &file, e))
}

/// launch.ps1's defaults: its line `$opt = @{ frame_rate = 'default'; gpu_debug = 'on'; ... }`.
pub fn script_defaults(script: &str) -> HashMap<String, String> {
    let Some(line) = script.lines().map(str::trim).find(|l| l.starts_with("$opt = @{")) else { return HashMap::new() };
    let body = line.trim_start_matches("$opt = @{").trim_end().trim_end_matches('}');
    body.split(';')
        .filter_map(|part| {
            let (key, value) = part.split_once('=')?;
            Some((key.trim().to_ascii_lowercase(), value.trim().trim_matches('\'').to_ascii_lowercase()))
        })
        .filter(|(k, _)| !k.is_empty())
        .collect()
}

/// The `key = value` lines of `mine` whose value differs from `defaults` (all of them when the
/// defaults are not known).
pub fn chosen_options(mine: &str, defaults: &HashMap<String, String>) -> String {
    mine.lines()
        .filter_map(crate::settings::pair)
        .filter(|(k, v)| defaults.get(k).is_none_or(|d| !d.eq_ignore_ascii_case(v)))
        .map(|(k, v)| format!("{k} = {v}\n"))
        .collect()
}

/// Moves each of [`KEPT`] from `old` into `new`; the names that could not be moved.
fn move_kept(old: &Path, new: &Path) -> Vec<&'static str> {
    let mut left = Vec::new();
    for name in KEPT {
        let (from, to) = (old.join(name), new.join(name));
        if !from.exists() {
            continue;
        }
        if to.is_dir() {
            let _ = std::fs::remove_dir(&to); // an empty folder the package brought; a full one stays
        } else if to.is_file() {
            let _ = std::fs::remove_file(&to);
        }
        if std::fs::rename(&from, &to).is_err() {
            left.push(name);
        }
    }
    left
}

/// The package's options.ini `given`, with the value from `mine` for every key both have.
/// Keys only `mine` has are dropped: launch.ps1 refuses to start on a key it does not know.
pub fn merge_options(given: &str, mine: &str) -> String {
    let values: HashMap<String, String> = mine.lines().filter_map(crate::settings::pair).collect();
    crate::settings::set_values(given, &values)
}

/// Removes the package's program files (`bin\`, its scripts and notes, version.txt); the
/// player's data, cache, logs, options.ini, bindings.ini and game-dir.txt stay.
pub fn remove(target: &Path) -> Result<(), String> {
    let bin = target.join("bin");
    if bin.exists() {
        std::fs::remove_dir_all(&bin).map_err(|e| file_error("err.remove", &bin, e))?;
    }
    let Ok(entries) = std::fs::read_dir(target) else { return Ok(()) };
    for path in entries.flatten().map(|e| e.path()).filter(|p| p.is_file()) {
        let name = path.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        let program = name.ends_with(".cmd") || ["build.txt", "readme.txt", "version.txt", "license"].contains(&name.as_str());
        if program {
            std::fs::remove_file(&path).map_err(|e| file_error("err.remove", &path, e))?;
        }
    }
    Ok(())
}

/// Names the game's folder in `game-dir.txt`, as the package's configure.ps1 does (PowerShell 5's
/// `Set-Content -Encoding utf8`: UTF-8 with a byte-order mark).
pub fn write_game_dir(folder: &Path, game: &Path) -> Result<(), String> {
    let name = game.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if !name.eq_ignore_ascii_case(GAME_FILE) {
        return Err(trf("pkg.err.game.file", &[("file", &GAME_FILE), ("name", &name)]));
    }
    let dir = game.parent().ok_or_else(|| tr("pkg.err.game.no.folder"))?;
    let file = folder.join("game-dir.txt");
    std::fs::write(&file, format!("\u{feff}{}\r\n", dir.display())).map_err(|e| file_error("err.write", &file, e))
}

/// Windows PowerShell 5.1, which the package's scripts are written for.
pub fn powershell() -> PathBuf {
    let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe")
}

/// powershell's arguments for the package's `bin\launch.ps1`, as its series-x.cmd / series-s.cmd.
pub fn launch_args(folder: &Path, series_s: bool) -> Vec<String> {
    let script = folder.join("bin").join("launch.ps1");
    let mut args: Vec<String> = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"].map(str::to_owned).into(); // i18n: command
    args.push(script.display().to_string());
    if series_s {
        args.push("-SeriesS".to_owned());
    }
    args
}

// ---- CNF Original (C2b) ----
//
// The package Kira builds from the author's src.zip (`cnf_build.rs`, C3) holds the program only:
// `bin\larp.exe`, `bin\shader-replace\`, `bin\SDL3.dll`, `bin\D3D12\`, LICENSE, version.txt, BUILD.txt.
// The author's own larp.zip adds start scripts, options.ini and bindings.ini (read as text
// 2026-12-07, its `bin\launch.ps1`, `bin\options.ps1` and `bindings.ini`). Kira runs none of
// its scripts: it writes options.ini and bindings.ini itself and starts larp.exe the way
// launch.ps1 does ([`cnf_start`]).

/// options.ini as Kira writes it for CNF Original: the author's keys, defaults and explanations,
/// but `licenses = none` (the author's is `all`).
pub const CNF_OPTIONS: &str = /* i18n: data, the file larp reads */ "\
; What Kira starts CNF Original with: read at each start, as the author's launch.ps1 reads it.
; Kira writes game_dir from the game chosen in its settings; every other line can be changed on
; Kira's Settings page or by hand.

; The game's folder, the one with game_scarlett_master.exe (Kira writes it at each start).
game_dir =

; Frames a second the game aims for: 30, 40, 60. The game's own is 30. It wins over the
; frame-rate cap of the menu in the game (F10).
frame_rate = 60

; The output size the game renders at: default, or one of 3840x2160, 2560x1440, 1920x1080,
; 1664x936, 1280x720. default leaves the size the game's own settings hold. A smaller size costs
; the graphics card less.
resolution = default

; The game's budget for streamed textures and geometry in MB: default, or a number lower than
; the game's own (6236 as a Series X, 3977 as a Series S), as 2000. For a card whose memory
; fills (the VRAM row of the panel, F9). A number at or above the game's own changes nothing.
stream_budget = default

; The add-ons you own on your own Xbox account, whose licences the game then sees as valid:
; none, all, ultimate (the Ultimate Edition Upgrade) or vcp (the Vice City Pack). Name only
; what you own.
licenses = none
";

/// bindings.ini as the author's package ships it (mouse and keyboard; read by larp's `mnk.rs`).
pub const CNF_BINDINGS: &str = /* i18n: data, the file larp reads */ "\
# Edit while the game is closed, or save for your next launch.
# Multiple keys for one button are separated by commas. Mouse1 = left, Mouse2 = right.
# A-Z, 0-9, named keys below, or Windows virtual key codes such as 0xA2.
# WheelUp and WheelDown are the mouse wheel: each notch is one short press, e.g. \"DpadUp = Up, WheelUp\".
# Sensitivity is stick deflection per cursor pixel over an 8 ms polling interval.
# LookUp, LookDown, LookLeft and LookRight push the right stick from keys (the mouse still looks).
# Delete or rename this file for pads only.
Sensitivity = 0.135
# NativeAim = 1 aims 1:1 through the game's own camera (raw mouse, no stick acceleration);
# 0 uses the right stick as above. AimSensitivity is radians per mouse count (0.00005 to 0.05).
# InvertY = 1 swaps up and down for the 1:1 aim.
NativeAim = 1
AimSensitivity = 0.0015
InvertY = 0
# MenuMouse = 1 shows the cursor on the game's menus and map: hover selects, left click = A,
# right click = B, wheel = up/down; on the map drag to pan, wheel zooms, click sets a waypoint.
MenuMouse = 1
MoveUp = W
MoveDown = S
MoveLeft = A
MoveRight = D
# Sprint: held while moving, sprints as SprintMode says: click, hold, tap or holda.
Sprint = Shift
SprintMode = click
RT = Mouse1
LT = Mouse2
A = Enter
B = R, Backspace
X = Space
Y = F
LB = Tab
RB = Q
LS = Ctrl
RS = Mouse3
Menu = Esc
View = V
DpadUp = Up
DpadDown = Down
DpadLeft = Left
DpadRight = Right
";

/// The add-ons the `licenses` option names, with the store id the game asks about (options.ps1).
const ADDONS: [(&str, &str); 2] = [("ultimate", "9PN4LLBR8RCH"), ("vcp", "9PLVSSH8849X")];
/// The output sizes `resolution` takes (options.ps1 `$Resolutions`).
pub const CNF_RESOLUTIONS: [&str; 5] = ["3840x2160", "2560x1440", "1920x1080", "1664x936", "1280x720"];

/// The unpacked package is one Kira built from CNF's source: its version.txt starts with "cnf-",
/// and the files larp.exe loads beside itself are there.
pub fn check_cnf_package(root: &Path) -> Result<(), String> {
    let version = std::fs::read_to_string(root.join("version.txt")).unwrap_or_default();
    if !version.trim_start().starts_with("cnf-") || !root.join("BUILD.txt").is_file() {
        return Err(tr("pkg.err.not.cnf"));
    }
    let needed = [r"bin\shader-replace", r"bin\SDL3.dll", r"bin\D3D12\D3D12Core.dll"];
    match needed.iter().find(|p| !root.join(p).exists()) {
        Some(missing) => Err(trf("pkg.err.incomplete", &[("missing", missing)])),
        None => Ok(()),
    }
}

/// options.ini and bindings.ini for a new package: the player's bindings.ini from the old folder (its
/// options.ini is merged by [`put_in_place`]), else Kira's defaults.
pub fn cnf_own_files(staged: &Path, target: &Path) -> Result<(), String> {
    let options = staged.join(OPTIONS);
    if !options.is_file() {
        std::fs::write(&options, CNF_OPTIONS).map_err(|e| file_error("err.write", &options, e))?;
    }
    let bindings = staged.join("bindings.ini");
    if bindings.is_file() {
        return Ok(());
    }
    let old = target.join("bindings.ini");
    let text = std::fs::read_to_string(&old).unwrap_or_else(|_| CNF_BINDINGS.to_owned());
    std::fs::write(&bindings, text).map_err(|e| file_error("err.write", &bindings, e))
}

/// CNF Original's options, read and checked as the author's options.ps1 `Read-Options` does: a key
/// left out has its default, an unknown key or a wrong value stops the start.
#[derive(Debug, PartialEq)]
pub struct CnfOptions {
    pub frame_rate: String,
    pub resolution: String,
    pub stream_budget: String,
    /// The store ids of the add-ons named as owned.
    pub owned: Vec<&'static str>,
}

pub fn cnf_options(text: &str) -> Result<CnfOptions, String> {
    let mut o = CnfOptions { frame_rate: "60".into(), resolution: "default".into(), stream_budget: "default".into(), owned: Vec::new() };
    let mut licenses = "none".to_owned();
    for line in text.lines() {
        let Some((key, value)) = crate::settings::pair(line.trim_start_matches('\u{feff}')) else { continue };
        let value = value.to_ascii_lowercase();
        match key.as_str() {
            "game_dir" => {}
            "frame_rate" => o.frame_rate = value,
            "resolution" => o.resolution = value,
            "stream_budget" => o.stream_budget = value,
            "licenses" => licenses = value,
            _ => return Err(trf("pkg.opt.unknown", &[("line", &line.trim())])),
        }
    }
    if !["30", "40", "60"].contains(&o.frame_rate.as_str()) {
        return Err(trf("pkg.opt.frame_rate", &[("value", &o.frame_rate)]));
    }
    if o.resolution != "default" && !CNF_RESOLUTIONS.contains(&o.resolution.as_str()) {
        return Err(trf("pkg.opt.resolution", &[("list", &CNF_RESOLUTIONS.join(", ")), ("value", &o.resolution)]));
    }
    let budget = o.stream_budget.as_str();
    let number = !budget.starts_with('0') && (1..=7).contains(&budget.len()) && budget.bytes().all(|b| b.is_ascii_digit());
    if budget != "default" && !number {
        return Err(trf("pkg.opt.budget", &[("value", &budget)]));
    }
    o.owned = owned_addons(&licenses)?;
    Ok(o)
}

/// options.ps1 `Get-OwnedAddons`: none, all, or add-on names separated by commas.
fn owned_addons(value: &str) -> Result<Vec<&'static str>, String> {
    let names: Vec<&str> = match value {
        "none" => Vec::new(),
        "all" => ADDONS.iter().map(|(n, _)| *n).collect(),
        list => list.split(',').map(str::trim).collect(),
    };
    let mut ids = Vec::new();
    for name in names {
        let (_, id) = ADDONS
            .iter()
            .find(|(n, _)| *n == name)
            .ok_or_else(|| trf("pkg.opt.licenses", &[("value", &value)]))?;
        if !ids.contains(id) {
            ids.push(*id);
        }
    }
    Ok(ids)
}

/// Writes the game's folder into options.ini's `game_dir` line (added at the end when missing), as
/// the author's configure.ps1 does; checks the game file's name as launch.ps1 does.
pub fn cnf_game_dir(folder: &Path, game: &Path) -> Result<(), String> {
    let name = game.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if !name.eq_ignore_ascii_case(GAME_FILE) {
        return Err(trf("pkg.err.cnf.game.file", &[("file", &GAME_FILE), ("name", &name)]));
    }
    let dir = game.parent().ok_or_else(|| tr("pkg.err.game.no.folder"))?.display().to_string();
    let file = folder.join(OPTIONS);
    let text = std::fs::read_to_string(&file).unwrap_or_else(|_| CNF_OPTIONS.to_owned());
    let has = text.lines().filter_map(crate::settings::pair).any(|(k, _)| k == "game_dir");
    let text = if has {
        // The folder is the rest of its line as written (it may hold a ; or a #): the line is replaced whole.
        text.split_inclusive('\n')
            .map(|line| {
                let body = line.trim_end_matches(['\r', '\n']);
                let is_dir = crate::settings::pair(body).is_some_and(|(k, _)| k == "game_dir");
                if is_dir { format!("game_dir = {dir}{}", &line[body.len()..]) } else { line.to_owned() }
            })
            .collect()
    } else {
        format!("{}{}game_dir = {dir}\n", text, if text.ends_with('\n') || text.is_empty() { "" } else { "\n" })
    };
    std::fs::write(&file, text).map_err(|e| file_error("err.write", &file, e))
}

/// A start's program arguments and the variables it sets.
pub type ArgsAndEnv = (Vec<String>, Vec<(String, String)>);

/// larp.exe's arguments and variables for CNF Original, as the author's launch.ps1 sets them.
pub fn cnf_start(folder: &Path, game: &Path, series_s: bool) -> Result<ArgsAndEnv, String> {
    let file = folder.join(OPTIONS);
    let text = std::fs::read_to_string(&file).map_err(|e| file_error("err.read", &file, e))?;
    let o = cnf_options(&text)?;
    let bin = folder.join("bin");
    let path = |p: PathBuf| p.display().to_string();
    let mut env = vec![
        ("LARP_CACHE_DIR".to_owned(), path(folder.join("cache"))),
        ("LARP_DATA_DIR".to_owned(), path(folder.join("data"))),
        ("LARP_FRAME_RATE".to_owned(), o.frame_rate.clone()),
    ];
    if o.resolution != "default" {
        env.push(("LARP_RESOLUTION".to_owned(), o.resolution.clone()));
    }
    env.push(("LARP_DLSS_PATH".to_owned(), path(bin.join("dlss"))));
    env.push(("LARP_FSR_PATH".to_owned(), path(bin.join("fsr"))));
    if !o.owned.is_empty() {
        env.push(("LARP_OWNED".to_owned(), o.owned.join(",")));
    }
    let bindings = folder.join("bindings.ini");
    if bindings.is_file() {
        env.push(("LARP_MNK_BINDINGS".to_owned(), path(bindings)));
    }
    let mut args = vec!["run".to_owned(), game.display().to_string(), "--execute".to_owned()];
    if series_s {
        args.extend(["--console".to_owned(), "series-s".to_owned()]);
    }
    if o.stream_budget != "default" {
        args.extend(["--stream-budget".to_owned(), o.stream_budget.clone()]);
    }
    args.extend(["--".to_owned(), "-skipToIIS".to_owned()]);
    Ok((args, env))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cnf_options_are_checked_as_the_authors_script_checks_them() {
        let o = cnf_options(CNF_OPTIONS).unwrap();
        assert_eq!(o, CnfOptions { frame_rate: "60".into(), resolution: "default".into(), stream_budget: "default".into(), owned: vec![] });
        let o = cnf_options("\u{feff}; c\nFRAME_RATE = 40 ; mine\nresolution=2560x1440\nstream_budget = 2000\nlicenses = vcp, ultimate, vcp\n").unwrap();
        assert_eq!((o.frame_rate.as_str(), o.resolution.as_str(), o.stream_budget.as_str()), ("40", "2560x1440", "2000"));
        assert_eq!(o.owned, ["9PLVSSH8849X", "9PN4LLBR8RCH"], "store ids, once each");
        assert_eq!(cnf_options("licenses = all\n").unwrap().owned.len(), 2);
        assert_eq!(cnf_options("").unwrap().frame_rate, "60", "a key left out has its default");
        for bad in ["frame_rate = default", "resolution = 1000x500", "stream_budget = 0200", "stream_budget = 12345678", "licenses = gold", "wave_lanes = 32"] {
            assert!(cnf_options(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn cnf_starts_as_its_launch_script_does() {
        let root = temp("cnf-start");
        write(&root.join(OPTIONS), CNF_OPTIONS);
        let game = Path::new(r"D:\GTA VI\game_scarlett_master.exe");
        cnf_game_dir(&root, game).unwrap();
        let text = std::fs::read_to_string(root.join(OPTIONS)).unwrap();
        assert!(text.contains("game_dir = D:\\GTA VI\n") && text.starts_with("; What Kira starts"), "{text}");
        cnf_game_dir(&root, Path::new(r"E:\G;1\game_scarlett_master.exe")).unwrap();
        assert!(std::fs::read_to_string(root.join(OPTIONS)).unwrap().contains("game_dir = E:\\G;1\n"), "a folder with ; is kept whole");
        assert!(cnf_game_dir(&root, Path::new(r"D:\x\other.exe")).is_err());
        let (args, env) = cnf_start(&root, game, false).unwrap();
        assert_eq!(args, ["run", r"D:\GTA VI\game_scarlett_master.exe", "--execute", "--", "-skipToIIS"]);
        let names: Vec<&str> = env.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(names, ["LARP_CACHE_DIR", "LARP_DATA_DIR", "LARP_FRAME_RATE", "LARP_DLSS_PATH", "LARP_FSR_PATH"], "no bindings.ini, nothing owned");
        assert_eq!(env[0].1, root.join("cache").display().to_string());
        assert_eq!(env[4].1, root.join(r"bin\fsr").display().to_string());
        write(&root.join("bindings.ini"), CNF_BINDINGS);
        let options = std::fs::read_to_string(root.join(OPTIONS)).unwrap().replace("resolution = default", "resolution = 1920x1080")
            .replace("stream_budget = default", "stream_budget = 2000").replace("licenses = none", "licenses = vcp");
        write(&root.join(OPTIONS), &options);
        let (args, env) = cnf_start(&root, game, true).unwrap();
        assert_eq!(args[3..], ["--console", "series-s", "--stream-budget", "2000", "--", "-skipToIIS"]);
        assert!(env.contains(&("LARP_RESOLUTION".to_owned(), "1920x1080".to_owned())));
        assert!(env.contains(&("LARP_OWNED".to_owned(), "9PLVSSH8849X".to_owned())));
        assert!(env.iter().any(|(k, v)| k == "LARP_MNK_BINDINGS" && v.ends_with("bindings.ini")));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_cnf_package_is_checked_and_an_update_keeps_the_players_files() {
        let root = temp("cnf-package");
        let (target, staged) = (root.join("cnf"), root.join(".staged"));
        write(&staged.join(r"bin\larp.exe"), "MZ");
        assert!(check_cnf_package(&staged).unwrap_err().contains("neither CNF's src.zip"));
        write(&staged.join("version.txt"), "cnf-2026.12.06.0018\n936c\n");
        write(&staged.join("BUILD.txt"), "built");
        assert!(check_cnf_package(&staged).unwrap_err().contains("shader-replace"));
        write(&staged.join(r"bin\shader-replace\a.dxil"), "x");
        write(&staged.join(r"bin\SDL3.dll"), "x");
        write(&staged.join(r"bin\D3D12\D3D12Core.dll"), "x");
        check_cnf_package(&staged).unwrap();
        // First install: Kira's defaults.
        cnf_own_files(&staged, &target).unwrap();
        put_in_place(&staged, &target).unwrap();
        assert_eq!(std::fs::read_to_string(target.join(OPTIONS)).unwrap(), CNF_OPTIONS);
        assert_eq!(std::fs::read_to_string(target.join("bindings.ini")).unwrap(), CNF_BINDINGS);
        // The player changes both, then installs a newer package.
        write(&target.join(OPTIONS), &CNF_OPTIONS.replace("frame_rate = 60", "frame_rate = 40").replace("game_dir =", "game_dir = D:\\G"));
        write(&target.join("bindings.ini"), "Sensitivity = 0.2\n");
        write(&target.join(r"data\7952987A\settings.ini"), "gamma = 10\n");
        write(&staged.join(r"bin\larp.exe"), "MZ new");
        cnf_own_files(&staged, &target).unwrap();
        put_in_place(&staged, &target).unwrap();
        let options = std::fs::read_to_string(target.join(OPTIONS)).unwrap();
        assert!(options.contains("frame_rate = 40\n") && options.contains("game_dir = D:\\G\n"), "{options}");
        assert_eq!(std::fs::read_to_string(target.join("bindings.ini")).unwrap(), "Sensitivity = 0.2\n");
        assert_eq!(std::fs::read_to_string(target.join(r"data\7952987A\settings.ini")).unwrap(), "gamma = 10\n");
        assert_eq!(std::fs::read_to_string(target.join(r"bin\larp.exe")).unwrap(), "MZ new");
        remove(&target).unwrap();
        assert!(!target.join("bin").exists() && !target.join("version.txt").exists() && !target.join("BUILD.txt").exists());
        assert!(target.join(OPTIONS).is_file() && target.join("bindings.ini").is_file());
        std::fs::remove_dir_all(&root).unwrap();
    }

    // Shaped like the package's options.ini of v2026.12.06-amd-4.5 (shortened).
    const GIVEN: &str = "; What series-x.cmd and series-s.cmd start the game with.\r\n\
                         frame_rate = 60\r\n\r\n; budget\r\nstream_budget = default\r\nwave_lanes = default\r\n\
                         xess_fg = off\r\n";

    #[test]
    fn the_new_options_keep_the_players_values_for_keys_they_still_have() {
        let mine = "frame_rate = 40 ; my cap\nSTREAM_BUDGET=2000\nold_switch = on\n# wave_lanes = 32\n";
        let merged = merge_options(GIVEN, mine);
        assert!(merged.contains("frame_rate = 40\r\n"), "{merged}");
        assert!(merged.contains("stream_budget = 2000\r\n"), "keys in any case, values kept");
        assert!(merged.contains("wave_lanes = default\r\n"), "a commented-out line is no value");
        assert!(!merged.contains("old_switch"), "a key the package dropped would stop launch.ps1");
        assert!(merged.starts_with("; What series-x.cmd"), "comments and line endings stay");
        assert_eq!(merge_options(GIVEN, ""), GIVEN);
    }

    // The line from package 4.5.1's bin\launch.ps1 (shortened).
    const SCRIPT_451: &str = "$ini = Join-Path $root 'options.ini'\r\n$opt = @{ frame_rate = 'default'; gpu_debug = 'on'; \
                              shader_replace = 'on' ; fg_proxy = 'off'; xess_fg = '2'; game_taa = 'auto' }\r\nif (Test-Path $ini) {\r\n";

    #[test]
    fn an_update_keeps_only_values_the_player_chose() {
        let defaults = script_defaults(SCRIPT_451);
        assert_eq!(defaults.get("frame_rate").map(String::as_str), Some("default"));
        assert_eq!(defaults.get("shader_replace").map(String::as_str), Some("on"), "a space before the ; is fine");
        assert_eq!(defaults.len(), 6);
        assert!(script_defaults("no such line").is_empty());
        let mine = "; comment\nframe_rate = default\ngpu_debug = off\nxess_fg = 2\nstream_budget = 2000\n";
        assert_eq!(chosen_options(mine, &defaults), "gpu_debug = off\nstream_budget = 2000\n");
        assert_eq!(chosen_options(mine, &HashMap::new()).lines().count(), 4, "unknown defaults keep every value");
        // 4.5 -> 4.5.1: the old default frame_rate = 60 gives way to the new file's line.
        let old = "$opt = @{ frame_rate = '60'; xess_fg = 'off' }";
        let given = "frame_rate = default\r\nxess_fg = 2\r\n";
        let merged = merge_options(given, &chosen_options("frame_rate = 60\nxess_fg = 3\n", &script_defaults(old)));
        assert_eq!(merged, "frame_rate = default\r\nxess_fg = 3\r\n");
    }

    #[test]
    fn an_update_takes_the_new_defaults_for_values_the_player_left() {
        let root = temp("defaults");
        let (target, staged) = (root.join("cnf-amd"), root.join(".staged"));
        write(&target.join(r"bin\larp.exe"), "old");
        write(&target.join(r"bin\launch.ps1"), "$opt = @{ frame_rate = '60'; stream_budget = 'default'; xess_fg = 'off' }\n");
        write(&target.join(OPTIONS), "frame_rate = 60\nstream_budget = 2000\nxess_fg = off\n");
        write(&staged.join(r"bin\larp.exe"), "new");
        write(&staged.join(OPTIONS), "frame_rate = default\r\nstream_budget = default\r\nxess_fg = 2\r\n");
        put_in_place(&staged, &target).unwrap();
        let options = std::fs::read_to_string(target.join(OPTIONS)).unwrap();
        assert_eq!(options, "frame_rate = default\r\nstream_budget = 2000\r\nxess_fg = 2\r\n");
        std::fs::remove_dir_all(&root).unwrap();
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kira-package-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn an_update_swaps_the_package_and_moves_the_players_files_over() {
        let root = temp("swap");
        let (target, staged) = (root.join("cnf-amd"), root.join(".staged"));
        write(&target.join(r"bin\larp.exe"), "old");
        write(&target.join(r"data\saves\one"), "save");
        write(&target.join(r"cache\shaders"), "cache");
        write(&target.join("game-dir.txt"), "D:\\Game");
        write(&target.join(OPTIONS), "frame_rate = 30\n");
        write(&staged.join(r"bin\larp.exe"), "new");
        write(&staged.join(OPTIONS), GIVEN);
        std::fs::create_dir_all(staged.join("cache")).unwrap(); // an empty folder the package brings
        put_in_place(&staged, &target).unwrap();
        assert_eq!(std::fs::read_to_string(target.join(r"bin\larp.exe")).unwrap(), "new");
        assert_eq!(std::fs::read_to_string(target.join(r"data\saves\one")).unwrap(), "save");
        assert_eq!(std::fs::read_to_string(target.join(r"cache\shaders")).unwrap(), "cache");
        assert_eq!(std::fs::read_to_string(target.join("game-dir.txt")).unwrap(), "D:\\Game");
        assert!(std::fs::read_to_string(target.join(OPTIONS)).unwrap().contains("frame_rate = 30\r\n"));
        assert!(!staged.exists() && !root.join("cnf-amd.old").exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_first_install_needs_no_old_folder_and_the_root_is_found_inside_a_wrapper() {
        let root = temp("first");
        let unpacked = root.join(".unpacked");
        write(&unpacked.join(r"larp-amd\bin\larp.exe"), "MZ");
        let found = package_root(&unpacked, r"bin\larp.exe").unwrap();
        assert_eq!(found, unpacked.join("larp-amd"));
        assert!(package_root(&root.join("missing"), r"bin\larp.exe").is_none());
        let target = root.join("cnf-amd");
        put_in_place(&found, &target).unwrap();
        assert!(target.join(r"bin\larp.exe").is_file());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn remove_takes_the_program_and_leaves_the_players_files() {
        let root = temp("remove");
        for f in [r"bin\larp.exe", "series-x.cmd", "README.txt", "version.txt", "options.ini", "game-dir.txt", r"data\x"] {
            write(&root.join(f), "x");
        }
        remove(&root).unwrap();
        for gone in ["bin", "series-x.cmd", "README.txt", "version.txt"] {
            assert!(!root.join(gone).exists(), "{gone}");
        }
        for kept in ["options.ini", "game-dir.txt", r"data\x"] {
            assert!(root.join(kept).exists(), "{kept}");
        }
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_game_folder_is_written_as_configure_does_and_the_start_matches_its_scripts() {
        let root = temp("start");
        write_game_dir(&root, Path::new(r"D:\GTA VI\game_scarlett_master.exe")).unwrap();
        let bytes = std::fs::read(root.join("game-dir.txt")).unwrap();
        assert_eq!(bytes, "\u{feff}D:\\GTA VI\r\n".as_bytes());
        assert!(write_game_dir(&root, Path::new(r"D:\GTA VI\other.exe")).unwrap_err().contains(GAME_FILE));
        let x = launch_args(Path::new(r"C:\k\cnf-amd"), false);
        assert_eq!(x, ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", r"C:\k\cnf-amd\bin\launch.ps1"]);
        assert_eq!(launch_args(Path::new(r"C:\k\cnf-amd"), true).last().map(String::as_str), Some("-SeriesS"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn package_errors_come_in_kiras_language() {
        use crate::lang::within;
        let rate = within("de", || cnf_options("frame_rate = 90").unwrap_err());
        assert_eq!(rate, "options.ini: frame_rate ist 30, 40 oder 60, nicht 90");
        assert_eq!(within("en", || cnf_options("x = 1").unwrap_err()), "options.ini: not an option: x = 1");
        let game = within("de", || cnf_game_dir(Path::new(r"C:\k"), Path::new(r"C:\g\other.exe")).unwrap_err());
        assert!(game.starts_with("CNF Original startet ") && game.ends_with("die gewählte Spieldatei ist other.exe."), "{game}");
    }
}
