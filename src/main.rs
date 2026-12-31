//! Kira Launcher: a window that starts kira.exe with the game and a preset,
//! stops it, and shows what it writes. The page (`ui/`) asks for everything
//! through the commands below.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod added;
mod analyze;
mod build_tools;
mod buildwatch;
mod changelog;
mod cnf_build;
mod config;
mod console;
mod crash;
mod datamove;
mod feed;
mod fork_build;
mod fps;
mod game;
mod github;
mod gpu;
mod icons;
// The key file reader and writer; the Settings page uses it next.
mod keys;
mod lab;
mod lang;
mod launch;
mod mods;
mod package;
mod pc;
mod playtime;
mod vise;
mod zips;
mod portwatch;
mod profiles;
mod runtimes;
mod servers;
mod settings;
mod setup;
mod sound;
mod starts;
mod tools;
mod tray;
mod update;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use serde::Serialize;

struct State {
    lines: Arc<Mutex<launch::Lines>>,
    run: Mutex<Option<launch::Run>>,
    /// The runtime of the last run ("CNF", "CNF AMD", "Darner (official)", "ReVIctory").
    run_name: Mutex<String>,
    /// The index in `lines` of the last run's first line (where the console window starts).
    run_first: Mutex<usize>,
    /// Shared with the runtimes' release checks, which store a learned Test releases switch (U1).
    choices: Arc<Mutex<config::Choices>>,
    presets: config::Presets,
    update: update::Shared,
    runtimes: runtimes::Shared,
    /// The move of Kira's data folder (FD1b).
    datamove: datamove::Shared,
    /// Counts the sessions that got their fps numbers, so the page reads them again (SS).
    measured: Arc<AtomicUsize>,
}

#[derive(Serialize)]
struct Info {
    version: &'static str,
    game: String,
    game_found: bool,
    presets: Vec<config::Preset>,
    preset: Option<String>,
    runtime: String,
    /// The console CNF starts the game as ("series-x" or "series-s").
    console: &'static str,
    /// The graphics card's maker ("amd", "nvidia", "intel"), when Windows names it.
    gpu: Option<gpu::Maker>,
    /// The runtime Kira suggests for this card (the setup window's PC and Runtime cards).
    suggested_runtime: &'static str,
    presets_file: Option<String>,
    presets_problem: Option<String>,
    saves: Option<String>,
    logs: Option<String>,
    /// "Hide Kira while the game runs" (Z1).
    hide_while_playing: bool,
    /// "Show a small console while playing" (Z1b).
    console_window: bool,
    /// The language of Kira's texts (`lang::CODES`): the saved one, else the Windows display language.
    language: String,
    /// "Show What's new after an update" (WN).
    whats_new_after_update: bool,
}

#[derive(Serialize)]
struct Poll {
    lines: Vec<String>,
    next: usize,
    running: bool,
    pid: Option<u32>,
    exit: Option<i32>,
    /// The last run ended by the player's Stop.
    stopped: bool,
    /// Set once, in the poll that found the run's start command does not fit: the added build to fix.
    misfit: Option<String>,
    log: Option<String>,
    run_name: String,
    update: update::Status,
    runtimes: Vec<runtimes::Status>,
    measured: usize,
}

fn shown(path: Option<PathBuf>) -> Option<String> {
    path.map(|p| p.display().to_string())
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[tauri::command]
fn info(state: tauri::State<'_, State>) -> Info {
    let choices = lock(&state.choices);
    let game = choices.game();
    let presets = &state.presets;
    Info {
        version: env!("CARGO_PKG_VERSION"),
        game_found: game.is_file(),
        game: game.display().to_string(),
        preset: choices.preset(&presets.list).map(|p| p.id.clone()),
        runtime: choices.runtime().to_owned(),
        console: choices.console(),
        gpu: gpu::maker(),
        suggested_runtime: config::default_runtime(gpu::maker()),
        presets: presets.list.clone(),
        presets_file: shown(presets.file.clone()),
        presets_problem: presets.problem.clone(),
        saves: shown(config::saves_dir()),
        logs: shown(launch::logs_dir()),
        hide_while_playing: choices.hide_while_playing(),
        console_window: choices.console_window(),
        language: choices.language(),
        whats_new_after_update: choices.whats_new_after_update(),
    }
}

/// Settings > Launcher > Language and the setup window's choice: saved, then every window switches at once.
#[tauri::command]
fn set_language(app: tauri::AppHandle, state: tauri::State<'_, State>, code: String) -> Result<(), String> {
    use tauri::Emitter;
    use tauri::Manager;
    if !lang::known(&code) {
        return Err(lang::trf("lang.unknown", &[("code", &code)]));
    }
    let mut choices = lock(&state.choices);
    choices.language = Some(code.clone());
    config::save_choices(&choices)?;
    drop(choices);
    lang::set_current(&code);
    for (label, key) in TITLES {
        if let Some(window) = app.get_webview_window(label) {
            // Only the taskbar's name: a failure is logged and the switch goes on.
            if let Err(e) = window.set_title(&lang::tr(key)) {
                log_line(&format!("{label}: title not switched: {e}"));
            }
        }
    }
    if let Err(e) = tray::relabel(&app) {
        log_line(&e);
    }
    app.emit(lang::CHANGED, code).map_err(|e| lang::trf("lang.failed", &[("error", &e)]))
}

/// The small windows and the key of their title (the main window is "Kira" in every language).
const TITLES: [(&str, &str); 3] =
    [("changelog", "win.title.changelog"), (console::LABEL, "win.title.console"), (setup::LABEL, "setup.title")];

/// The "Hide Kira while the game runs" switch; it counts from the next start on.
#[tauri::command]
fn set_hide_while_playing(state: tauri::State<'_, State>, on: bool) -> Result<(), String> {
    let mut choices = lock(&state.choices);
    choices.hide_while_playing = Some(on);
    config::save_choices(&choices)
}

/// The "Show What's new after an update" switch; it counts from the next update on.
#[tauri::command]
fn set_whats_new_after_update(state: tauri::State<'_, State>, on: bool) -> Result<(), String> {
    let mut choices = lock(&state.choices);
    choices.whats_new_after_update = Some(on);
    config::save_choices(&choices)
}

/// The "Show a small console while playing" switch; it counts from the next start on.
#[tauri::command]
fn set_console_window(state: tauri::State<'_, State>, on: bool) -> Result<(), String> {
    let mut choices = lock(&state.choices);
    choices.console_window = Some(on);
    config::save_choices(&choices)
}

#[tauri::command]
fn set_preset(state: tauri::State<'_, State>, id: String) -> Result<(), String> {
    if !state.presets.list.iter().any(|p| p.id == id) {
        return Err(lang::trf("err.no.preset", &[("id", &id)]));
    }
    let mut choices = lock(&state.choices);
    choices.preset = Some(id);
    config::save_choices(&choices)
}

/// One of the runtimes on the Runtimes page (it need not be installed yet).
#[tauri::command]
fn set_runtime(state: tauri::State<'_, State>, id: String) -> Result<(), String> {
    if runtimes::source(&id).is_none() && !added::known(&id) {
        return Err(lang::trf("err.no.runtime", &[("id", &id)]));
    }
    let mut choices = lock(&state.choices);
    choices.runtime = Some(id);
    config::save_choices(&choices)
}

/// The console CNF starts the game as: "series-x" or "series-s".
#[tauri::command]
fn set_console(state: tauri::State<'_, State>, id: String) -> Result<(), String> {
    if !config::CONSOLES.contains(&id.as_str()) {
        return Err(lang::trf("err.no.console", &[("id", &id)]));
    }
    let mut choices = lock(&state.choices);
    choices.console = Some(id);
    config::save_choices(&choices)
}

/// The games found in the usual places of every drive (SG setup, step 1).
#[tauri::command]
async fn find_games() -> Result<Vec<game::Game>, String> {
    tauri::async_runtime::spawn_blocking(|| game::search(&game::drives()))
        .await
        .map_err(|e| failed("err.game.search", e))
}

/// Checks a game file the player chose (SG setup, step 1); only reads.
#[tauri::command]
fn check_game(path: String) -> Result<game::Game, String> {
    game::check(Path::new(&path))
}

/// Saves a game file after its check passed (SG setup, step 1); the check's answer for the window.
#[tauri::command]
fn set_game(state: tauri::State<'_, State>, path: String) -> Result<game::Game, String> {
    let found = game::check(Path::new(&path))?;
    let mut choices = lock(&state.choices);
    choices.game = Some(found.exe.clone());
    config::save_choices(&choices)?;
    Ok(found)
}

/// The Windows dialog for the game: its program, or (`folder`) the folder that holds it; `None` when
/// cancelled. `start` is the saved game file, whose folder the dialog opens in.
async fn ask_game(window: tauri::Window, start: PathBuf, folder: bool) -> Result<Option<PathBuf>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = rfd::FileDialog::new().set_parent(&window);
        if let Some(dir) = start.parent().filter(|d| d.is_dir()) {
            dialog = dialog.set_directory(dir);
        }
        if folder {
            return dialog.set_title(lang::tr("dlg.game.folder")).pick_folder();
        }
        dialog.set_title(lang::tr("dlg.game.exe")).add_filter(lang::tr("dlg.game.filter"), &["exe"]).pick_file()
    })
    .await
    .map_err(|e| failed("err.file.dialog", e))
}

/// The setup window's "Choose folder" and "Choose the exe": the chosen game file, not saved yet
/// (`set_game` checks and saves it); `None` when cancelled.
#[tauri::command]
async fn choose_game(window: tauri::Window, state: tauri::State<'_, State>, folder: bool) -> Result<Option<String>, String> {
    let start = lock(&state.choices).game();
    let Some(path) = ask_game(window, start, folder).await? else { return Ok(None) };
    let exe = if folder { path.join(package::GAME_FILE) } else { path };
    Ok(Some(exe.display().to_string()))
}

/// Opens the setup window (Settings > Launcher > "Run setup again").
#[tauri::command]
async fn open_setup(app: tauri::AppHandle) -> Result<(), String> {
    setup::open(&app)
}

/// The setup window's "Done".
#[tauri::command]
async fn setup_done(app: tauri::AppHandle) -> Result<(), String> {
    setup::close(&app)
}

/// The setup window closed ("Done" or its X): it opens by itself again only while the game is missing,
/// and the main window reads the game and runtime again.
fn setup_closed(app: &tauri::AppHandle) {
    use tauri::{Emitter, Manager};
    let state = app.state::<State>();
    let mut choices = lock(&state.choices);
    choices.setup_seen = Some(true);
    if let Err(e) = config::save_choices(&choices) {
        log_line(&format!("Could not note the setup as seen: {e}"));
    }
    drop(choices);
    let _ = app.emit_to("main", setup::CLOSED, ());
}

/// Notes that the notes of this version were shown or passed over (WN), so they do not open again.
fn note_whats_new_seen(choices: &mut config::Choices) {
    let version = env!("CARGO_PKG_VERSION");
    if choices.whats_new_seen.as_deref() == Some(version) {
        return;
    }
    choices.whats_new_seen = Some(version.to_owned());
    if let Err(e) = config::save_choices(choices) {
        log_line(&format!("Could not note the What's new window as seen: {e}"));
    }
}

/// The "What's new" window closed: this version's notes count as seen.
fn changelog_closed(app: &tauri::AppHandle) {
    use tauri::Manager;
    note_whats_new_seen(&mut lock(&app.state::<State>().choices));
}

/// Asks for the game's program with the Windows file dialog; `None` when cancelled.
#[tauri::command]
async fn pick_game(window: tauri::Window, state: tauri::State<'_, State>) -> Result<Option<String>, String> {
    let start = lock(&state.choices).game();
    let Some(path) = ask_game(window, start, false).await? else { return Ok(None) };
    if !path.is_file() {
        return Err(lang::trf("err.not.file", &[("path", &path.display())]));
    }
    let mut choices = lock(&state.choices);
    choices.game = Some(path.display().to_string());
    config::save_choices(&choices)?;
    Ok(Some(path.display().to_string()))
}

/// Asks for a music file for the PLAY page and copies it; `None` when cancelled.
#[tauri::command]
async fn pick_sound(window: tauri::Window) -> Result<Option<String>, String> {
    let picked = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new()
            .set_title(lang::tr("dlg.music"))
            .add_filter(lang::tr("dlg.music.filter"), &sound::KINDS)
            .set_parent(&window)
            .pick_file()
    })
    .await
    .map_err(|e| failed("err.file.dialog", e))?;
    let Some(path) = picked else { return Ok(None) };
    sound::choose(&path).map(Some)
}

/// The chosen music's name and bytes (empty when none is chosen).
#[tauri::command]
fn own_sound_name() -> Option<String> {
    sound::own().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
}

#[tauri::command]
fn own_sound() -> Result<tauri::ipc::Response, String> {
    let Some(file) = sound::own() else { return Ok(tauri::ipc::Response::new(Vec::new())) };
    let bytes = std::fs::read(&file).map_err(|e| lang::trf("err.read", &[("path", &file.display()), ("error", &e)]))?;
    Ok(tauri::ipc::Response::new(bytes))
}

#[tauri::command]
fn clear_sound() -> Result<(), String> {
    sound::clear()
}

/// The bytes Kira's own build tools use (Settings > Launcher, C3c).
#[tauri::command]
fn build_tools_size() -> u64 {
    build_tools::own_bytes()
}

/// Removes Kira's own build tools (not Microsoft's C++ tools or a Rust the PC had) and returns the bytes freed.
/// Not while CNF is being built from a src.zip.
#[tauri::command]
fn remove_build_tools(state: tauri::State<'_, State>) -> Result<u64, String> {
    if runtimes::working(&state.runtimes) {
        return Err(lang::tr("err.wait.build"));
    }
    build_tools::remove_own()
}

/// Opens one of Kira's folders (or the presets file's folder) in Explorer.
#[tauri::command]
fn open_folder(state: tauri::State<'_, State>, which: String) -> Result<(), String> {
    let folder = match which.as_str() {
        "saves" => config::saves_dir(),
        "logs" => launch::logs_dir(),
        "presets" => state.presets.file.as_ref().and_then(|f| f.parent().map(PathBuf::from)),
        _ => return Err(lang::trf("err.folder.unknown", &[("name", &which)])),
    };
    let folder = folder.ok_or_else(|| lang::tr("err.folder.none"))?;
    if !folder.is_dir() {
        return Err(lang::trf("err.folder.later", &[("path", &folder.display())]));
    }
    launch::open_in_explorer(&folder)
}

/// Opens an installed runtime's folder in Explorer (the runtime list's right-click menu, CM).
#[tauri::command]
fn open_runtime_folder(state: tauri::State<'_, State>, id: String) -> Result<(), String> {
    let status = runtimes::shown(&state.runtimes)
        .into_iter()
        .find(|s| s.id == id)
        .ok_or_else(|| lang::trf("err.no.runtime", &[("id", &id)]))?;
    let folder = status.folder.map(PathBuf::from).ok_or_else(|| lang::tr("err.folder.none"))?;
    if !folder.is_dir() {
        return Err(lang::trf("err.folder.later", &[("path", &folder.display())]));
    }
    launch::open_in_explorer(&folder)
}

/// The Stats page's PC check (Resizable BAR, driver, free space, game on an SSD) and PC details.
#[tauri::command]
async fn pc_check(state: tauri::State<'_, State>) -> Result<tools::Report, String> {
    let game = lock(&state.choices).game();
    tauri::async_runtime::spawn_blocking(move || tools::pc_check(&game))
        .await
        .map_err(|e| failed("err.pc.check", e))?
}

/// The PC details' live readings (CPU clock, the card's temperature, clocks, fan, power).
#[tauri::command]
async fn pc_live() -> Result<Vec<tools::Check>, String> {
    tauri::async_runtime::spawn_blocking(tools::pc_live)
        .await
        .map_err(|e| failed("err.pc.live", e))?
}

/// Saves the short DxDiag.txt for PortWatch Lab > My PC where the player chooses (Downloads first);
/// `None` when the dialog is cancelled, else the saved file's path.
#[tauri::command]
async fn save_dxdiag(window: tauri::Window) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = rfd::FileDialog::new()
            .set_title(lang::tr("dlg.dxdiag"))
            .set_file_name("DxDiag.txt")
            .add_filter(lang::tr("dlg.dxdiag.filter"), &["txt"])
            .set_parent(&window);
        let folder = "Downloads"; // i18n: Windows' folder name
        if let Some(downloads) = std::env::var_os("USERPROFILE").map(|p| Path::new(&p).join(folder)).filter(|p| p.is_dir()) {
            dialog = dialog.set_directory(downloads);
        }
        let Some(path) = dialog.save_file() else { return Ok(None) };
        std::fs::write(&path, pc::dxdiag_text()).map_err(|e| lang::trf("err.dxdiag.write", &[("path", &path.display()), ("error", &e)]))?;
        Ok(Some(path.display().to_string()))
    })
    .await
    .map_err(|e| failed("err.file.dialog", e))?
}

/// PortWatch VI's board for the PORTWATCH page and the PLAY page's news cards
/// (fetched again only when the kept copy is 3 hours old; `refresh` fetches now, once per 30 s).
#[tauri::command]
async fn portwatch(refresh: Option<bool>) -> Result<portwatch::Board, String> {
    let refresh = refresh.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || portwatch::board(refresh)).await.map_err(|e| failed("err.portwatch", e))?
}

/// BuildWatch's list for the WATCHER page (fetched again only when the kept copy is an hour old;
/// `refresh` fetches now, once per 30 s).
#[tauri::command]
async fn buildwatch(refresh: Option<bool>) -> Result<buildwatch::Watch, String> {
    let refresh = refresh.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || buildwatch::watch(refresh)).await.map_err(|e| failed("err.buildwatch", e))?
}

/// AmericasM's public servers for the SERVERS page (fetched again only when the kept copy is a minute old;
/// `refresh` fetches now, once per 30 s).
#[tauri::command]
async fn servers(refresh: Option<bool>) -> Result<servers::List, String> {
    let refresh = refresh.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || servers::list(refresh)).await.map_err(|e| failed("err.servers", e))?
}

/// Opens the installed AmericasM on a server; not while Kira's own run of the game is on.
#[tauri::command]
fn join_server(state: tauri::State<'_, State>, id: String) -> Result<(), String> {
    if game_running(&mut lock(&state.run)) {
        return Err(lang::tr("err.game.running"));
    }
    servers::join(&id)
}

/// Opens one of the Watcher page's links in the default browser.
#[tauri::command]
fn open_link(url: String) -> Result<(), String> {
    portwatch::open_link(&url)
}

/// The changelog window's list: the last releases of the public repository (`ask`: fetch again).
#[tauri::command]
async fn changelog(ask: Option<bool>) -> Result<changelog::View, String> {
    let ask = ask.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || changelog::view(ask)).await.map_err(|e| failed("err.changelog", e))
}

/// PLAY's update feed: PortWatch's news and Kira's releases, newest first (both from kept copies).
#[tauri::command]
async fn update_feed() -> Result<Vec<feed::Item>, String> {
    tauri::async_runtime::spawn_blocking(feed::feed).await.map_err(|e| failed("err.feed", e))
}

/// Opens the "What's new" window (a second window; an open one comes to the front).
#[tauri::command]
async fn open_changelog(app: tauri::AppHandle) -> Result<(), String> {
    show_changelog(&app)
}

/// Never call it on the main thread: building a window there blocks on Windows.
fn show_changelog(app: &tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    if let Some(window) = app.get_webview_window("changelog") {
        let _ = window.unminimize();
        return window.set_focus().map_err(|e| failed("err.window.show", e));
    }
    tauri::WebviewWindowBuilder::new(app, "changelog", tauri::WebviewUrl::App("changelog.html".into()))
        .title(lang::tr(TITLES[0].1))
        .inner_size(720.0, 800.0)
        .min_inner_size(440.0, 420.0)
        // No Windows frame: Kira's own title bar (changelog.html), as the main and setup windows.
        .decorations(false)
        .shadow(true)
        .theme(Some(tauri::Theme::Dark))
        .background_color(tauri::window::Color(0x16, 0x17, 0x1A, 0xFF))
        .build()
        .map(|_| ())
        .map_err(|e| failed("err.window.open", e))
}

/// Opens a release page of the public repository or its ROADMAP.md in the browser (the changelog window's links).
#[tauri::command]
fn open_release(url: String) -> Result<(), String> {
    if !changelog::is_release_page(&url) && url != changelog::ROADMAP_PAGE {
        return Err(lang::tr("err.not.release"));
    }
    portwatch::shell_open(&url)
}

fn updating(state: &State) -> bool {
    use update::Phase::{Downloading, Installing, Restarting};
    matches!(lock(&state.update).phase, Downloading | Installing | Restarting)
}

fn game_running(run: &mut Option<launch::Run>) -> bool {
    run.as_mut().is_some_and(|r| r.ended().is_none())
}

#[tauri::command]
fn check_update(state: tauri::State<'_, State>) -> Result<(), String> {
    if updating(&state) {
        return Err(lang::tr("err.update.busy"));
    }
    update::check(&state.update, true);
    Ok(())
}

/// Installs the offered release, then the installed launcher starts and this one closes.
#[tauri::command]
fn install_update(app: tauri::AppHandle, state: tauri::State<'_, State>) -> Result<(), String> {
    not_moving(&state)?;
    if game_running(&mut lock(&state.run)) {
        return Err(lang::tr("err.game.running"));
    }
    if updating(&state) {
        return Err(lang::tr("err.update.already"));
    }
    let status = lock(&state.update).clone();
    let offered = matches!(status.offer, Some(update::Offer::Update | update::Offer::Install));
    let release = status.release.filter(|_| offered).ok_or_else(|| lang::tr("err.update.nothing"))?;
    update::install(&state.update, release, move || app.exit(0));
    Ok(())
}

#[tauri::command]
fn check_runtimes(state: tauri::State<'_, State>, ask: Option<bool>) -> Result<(), String> {
    if runtimes::working(&state.runtimes) {
        return Err(lang::tr("err.runtime.busy"));
    }
    runtimes::check(&state.runtimes, &state.choices, ask.unwrap_or(false));
    Ok(())
}

/// Every runtime's status as the Runtimes page shows it, for the setup window's Runtime card (SGc):
/// what is installed, the newest release and an install's progress.
#[tauri::command]
fn runtime_states(state: tauri::State<'_, State>) -> Vec<runtimes::Status> {
    runtimes::shown(&state.runtimes)
}

/// A runtime card's "Build" choice ("auto", "nvidia", "amd"); its release check runs again (U1).
#[tauri::command]
fn set_runtime_build(state: tauri::State<'_, State>, id: String, build: String) -> Result<(), String> {
    let src = runtimes::source(&id).ok_or_else(|| lang::trf("err.no.runtime", &[("id", &id)]))?;
    let chosen = runtimes::Build::from_id(&build).ok_or_else(|| lang::trf("err.no.build", &[("id", &build)]))?;
    if src.nvidia_asset.is_none() {
        return Err(lang::trf("err.one.build", &[("name", &runtimes::shown_name(src))]));
    }
    if runtimes::working(&state.runtimes) {
        return Err(lang::tr("err.wait.install"));
    }
    {
        let mut choices = lock(&state.choices);
        match chosen {
            runtimes::Build::Auto => choices.builds.remove(&id),
            _ => choices.builds.insert(id.clone(), chosen.id().to_owned()),
        };
        config::save_choices(&choices)?;
    }
    runtimes::check_runtime(&state.runtimes, &id, &state.choices)
}

/// A runtime card's "Test releases" switch; its release check runs again (U1).
#[tauri::command]
fn set_test_releases(state: tauri::State<'_, State>, id: String, on: bool) -> Result<(), String> {
    if added::known(&id) {
        if runtimes::working(&state.runtimes) {
            return Err(lang::tr("err.wait.install"));
        }
        added::set_test_releases(&id, on)?;
        return runtimes::check_runtime(&state.runtimes, &id, &state.choices);
    }
    let src = runtimes::source(&id).ok_or_else(|| lang::trf("err.no.runtime", &[("id", &id)]))?;
    if runtimes::from_file(src) {
        return Err(lang::trf("err.no.release.page", &[("name", &runtimes::shown_name(src))]));
    }
    if runtimes::working(&state.runtimes) {
        return Err(lang::tr("err.wait.install"));
    }
    {
        let mut choices = lock(&state.choices);
        choices.test_releases.insert(id.clone(), on);
        config::save_choices(&choices)?;
    }
    runtimes::check_runtime(&state.runtimes, &id, &state.choices)
}

/// Kira's data folder is being moved: nothing that reads or writes the data may start meanwhile.
fn not_moving(state: &State) -> Result<(), String> {
    if datamove::working(&state.datamove) {
        return Err(lang::tr("data.err.moving"));
    }
    Ok(())
}

fn runtime_free(state: &State) -> Result<(), String> {
    not_moving(state)?;
    if game_running(&mut lock(&state.run)) {
        return Err(lang::tr("err.game.running"));
    }
    if runtimes::working(&state.runtimes) {
        return Err(lang::tr("err.wait.other"));
    }
    Ok(())
}

/// Installs or updates runtime `id`. A build from source (GL3) builds again: missing build tools are
/// named first, and new or changed build scripts before they run.
#[tauri::command]
async fn install_runtime(window: tauri::Window, state: tauri::State<'_, State>, id: String) -> Result<(), String> {
    runtime_free(&state)?;
    let Some(a) = added::find(&id).filter(|a| a.built.is_some()) else { return runtimes::install(&state.runtimes, &id) };
    let name = if a.name.trim().is_empty() { a.repo } else { a.name };
    let (parent, title) = (window.clone(), name.clone());
    let go = tauri::async_runtime::spawn_blocking(move || tools_agreed(&parent, &title))
        .await
        .map_err(|e| failed("err.file.dialog", e))?;
    if !go {
        return Ok(());
    }
    runtime_free(&state)?;
    fork_build::update(&state.runtimes, &id, &state.lines, move |changed| scripts_again(&window, &name, changed))
}

/// New or changed build scripts of a fork's update: the player chooses (OK builds).
fn scripts_again(window: &tauri::Window, name: &str, changed: &[String]) -> bool {
    let scripts = changed.iter().map(|n| format!("  {n}")).collect::<Vec<_>>().join("\n");
    let answer = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Warning)
        .set_title(lang::trf("build.scripts.title", &[("name", &name)]))
        .set_description(lang::trf("build.scripts.text", &[("scripts", &scripts)]))
        .set_buttons(rfd::MessageButtons::OkCancel)
        .set_parent(window)
        .show();
    answer == rfd::MessageDialogResult::Ok
}

/// The first install's prompt for a Watcher card's GitHub repo (R1): its newest release and files.
#[tauri::command]
async fn add_preview(repo: String) -> Result<added::Preview, String> {
    tauri::async_runtime::spawn_blocking(move || added::preview(&repo))
        .await
        .map_err(|e| failed("err.release.check", e))?
}

/// The same prompt for a GitHub link the player typed (GL1).
#[tauri::command]
async fn add_link_preview(link: String) -> Result<added::Preview, String> {
    tauri::async_runtime::spawn_blocking(move || added::preview_link(&link))
        .await
        .map_err(|e| failed("err.release.check", e))?
}

/// The player accepted the warning (GL2): names missing build tools first, then builds the repository's
/// source at `commit` and adds it. `false`: the player cancelled.
#[tauri::command]
async fn build_fork(window: tauri::Window, state: tauri::State<'_, State>, repo: String, name: String, commit: String) -> Result<bool, String> {
    runtime_free(&state)?;
    let title = name.clone();
    let go = tauri::async_runtime::spawn_blocking(move || tools_agreed(&window, &title))
        .await
        .map_err(|e| failed("err.file.dialog", e))?;
    if !go {
        return Ok(false);
    }
    runtime_free(&state)?;
    fork_build::start(&state.runtimes, &repo, &name, &commit, &state.lines)?;
    Ok(true)
}

/// The player accepted the prompt: adds the build and installs file `asset`. Returns its runtime id.
#[tauri::command]
async fn add_build(state: tauri::State<'_, State>, repo: String, name: String, asset: String) -> Result<String, String> {
    runtime_free(&state)?;
    let shared = state.runtimes.clone();
    tauri::async_runtime::spawn_blocking(move || added::add(&shared, &repo, &name, &asset))
        .await
        .map_err(|e| failed("err.install", e))?
}

/// An added build's start command, checked and saved; Play starts it from then on.
#[tauri::command]
fn save_start(state: tauri::State<'_, State>, id: String, line: String) -> Result<(), String> {
    added::save_start(&state.runtimes, &id, &line)
}

/// An added build's tick "This build has its own launcher": Play opens that launcher instead of the start command.
#[tauri::command]
fn set_own_launcher(state: tauri::State<'_, State>, id: String, on: bool) -> Result<(), String> {
    added::set_own_launcher(&state.runtimes, &id, on)
}

/// The installed runtime's own program icon as PNG bytes, for its sidebar entry.
#[tauri::command]
fn runtime_icon(id: String) -> Result<Vec<u8>, String> {
    let exe = runtimes::exe(&id).ok_or_else(|| lang::trf("err.id.not.installed", &[("id", &id)]))?;
    icons::png_of(&exe, 64)
}

#[tauri::command]
fn remove_runtime(state: tauri::State<'_, State>, id: String) -> Result<(), String> {
    runtime_free(&state)?;
    runtimes::remove(&state.runtimes, &id)
}

/// Installs a runtime without a release feed (CNF Original) from a zip the player picks: the author's
/// src.zip, which Kira builds (C3), or a package built before. A source whose build scripts Kira has
/// not read asks first, naming them.
#[tauri::command]
async fn install_runtime_file(window: tauri::Window, state: tauri::State<'_, State>, id: String) -> Result<bool, String> {
    runtime_free(&state)?;
    let picked = tauri::async_runtime::spawn_blocking(move || {
        let zip = rfd::FileDialog::new()
            .set_title(lang::tr("dlg.cnf.zip"))
            .add_filter(lang::tr("dlg.cnf.filter"), &["zip"])
            .set_parent(&window)
            .pick_file()?;
        let go = scripts_accepted(&window, &zip).map(|go| go && tools_accepted(&window, &zip));
        Some(go.map(|go| go.then_some(zip)))
    })
    .await
    .map_err(|e| failed("err.file.dialog", e))?;
    let Some(zip) = picked.transpose()?.flatten() else { return Ok(false) };
    if game_running(&mut lock(&state.run)) {
        return Err(lang::tr("err.game.in.folder"));
    }
    runtimes::install_file(&state.runtimes, &id, zip, &state.lines)?;
    Ok(true)
}

/// Installs a runtime from a zip the player picks (RU1), with or without `kira-runtime.json`. The player is
/// told what Kira read from it and that the program is unchecked; an older version than the installed one
/// says so. `id` is the card an update was started from: another zip's runtime is refused there.
#[tauri::command]
async fn install_zip_runtime(window: tauri::Window, state: tauri::State<'_, State>, id: Option<String>) -> Result<bool, String> {
    runtime_free(&state)?;
    let picked = tauri::async_runtime::spawn_blocking(move || {
        let zip = rfd::FileDialog::new()
            .set_title(lang::tr("dlg.zip.pick"))
            .add_filter(lang::tr("dlg.zip.filter"), &["zip"])
            .set_parent(&window)
            .pick_file()?;
        let answer = zips::peek(&zip).and_then(|peek| {
            let found = zips::runtime_id(&peek.manifest.id);
            if id.as_deref().is_some_and(|card| card != found) {
                return Err(lang::trf("zip.err.other.card", &[("id", &peek.manifest.id)]));
            }
            Ok(zip_accepted(&window, &peek).then_some((zip, peek)))
        });
        Some(answer)
    })
    .await
    .map_err(|e| failed("err.file.dialog", e))?;
    let Some((zip, peek)) = picked.transpose()?.flatten() else { return Ok(false) };
    if game_running(&mut lock(&state.run)) {
        return Err(lang::tr("err.game.in.folder"));
    }
    let shared = state.runtimes.clone();
    tauri::async_runtime::spawn_blocking(move || zips::install(&shared, &zip, &peek))
        .await
        .map_err(|e| failed("err.install", e))??;
    Ok(true)
}

/// What Kira read from the zip, and the one question before it installs someone else's program.
fn zip_accepted(window: &tauri::Window, peek: &zips::Peek) -> bool {
    let m = &peek.manifest;
    let before = zips::installed_before(peek);
    let start = m.start.clone().unwrap_or_else(|| lang::tr("dlg.zip.start.guess"));
    let mut text = lang::trf("dlg.zip.text", &[("name", &m.name), ("version", &m.version), ("program", &m.program), ("start", &start)]);
    if let Some(old) = before {
        let installed = added::installed_tag(&added::id_of(&old.repo)).unwrap_or_default();
        let key = if zips::older(&m.version, &installed) { "dlg.zip.older" } else { "dlg.zip.update" };
        text.push_str("\n\n");
        text.push_str(&lang::trf(key, &[("installed", &installed)]));
    }
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Warning)
        .set_title(lang::tr("dlg.zip.title"))
        .set_description(text)
        .set_buttons(rfd::MessageButtons::OkCancel)
        .set_parent(window)
        .show()
        == rfd::MessageDialogResult::Ok
}

/// A src.zip whose build scripts are all ones Kira has read goes on; otherwise the player is told which
/// ones are new and chooses (OK builds anyway). A package zip goes on without asking.
fn scripts_accepted(window: &tauri::Window, zip: &Path) -> Result<bool, String> {
    if !cnf_build::is_source(zip) {
        return Ok(true);
    }
    let changed = cnf_build::changed_scripts(zip)?;
    if changed.is_empty() {
        return Ok(true);
    }
    let scripts = changed.iter().map(|n| format!("  {n}")).collect::<Vec<_>>().join("\n");
    let text = lang::trf("dlg.scripts.text", &[("scripts", &scripts)]);
    let answer = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Warning)
        .set_title(lang::tr("dlg.scripts.title"))
        .set_description(text)
        .set_buttons(rfd::MessageButtons::OkCancel)
        .set_parent(window)
        .show();
    Ok(answer == rfd::MessageDialogResult::Ok)
}

/// A src.zip on a PC without every build tool: the missing ones are named with their size and source, and
/// OK is the one click that installs them (C3b; the dialog's custom button text does not show on Windows). A package zip or a ready PC goes on.
fn tools_accepted(window: &tauri::Window, zip: &Path) -> bool {
    !cnf_build::is_source(zip) || tools_agreed(window, "CNF Original")
}

/// The same question for any build from source: `true` when no tool is missing or the player says yes.
fn tools_agreed(window: &tauri::Window, name: &str) -> bool {
    let missing = build_tools::missing(&build_tools::found());
    if missing.is_empty() {
        return true;
    }
    let tools = missing.iter().map(|t| format!("- {}", t.line())).collect::<Vec<_>>().join("\n\n");
    let text = lang::trf("dlg.tools.text", &[("tools", &tools), ("name", &name)]);
    let answer = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Info)
        .set_title(lang::trf("dlg.tools.title", &[("name", &name)]))
        .set_description(text)
        .set_buttons(rfd::MessageButtons::OkCancel)
        .set_parent(window)
        .show();
    answer == rfd::MessageDialogResult::Ok
}

/// The builds that have a settings page (L1c-1; Darner since DS2). ReVIctory reads no settings.ini.
const SETTINGS_BUILDS: [&str; 4] = ["cnf", "larp", "cnf-amd", "darner"];

fn settings_folder(id: &str) -> Result<PathBuf, String> {
    if !SETTINGS_BUILDS.contains(&id) {
        return Err(lang::trf("err.no.settings.page", &[("id", &id)]));
    }
    data_folder(id).ok_or_else(no_localappdata)
}

/// The variables Kira's own start sets for build `id`, without those a settings.ini row covers
/// (the row wins). CNF AMD's launch.ps1 clears every LARP_ variable, so Kira sets none there.
fn kira_env(id: &str, folder: &Path) -> Vec<(String, String)> {
    let Some(exe) = runtimes::exe(id).filter(|_| id == "larp") else { return Vec::new() };
    let covered = settings::game_overrides(folder);
    runtimes::larp_env(&exe).into_iter().filter(|(k, _)| !covered.contains(k)).collect()
}

/// Where the settings page reads and writes build `id`'s files: the chosen save profile's copy once
/// the profiles exist (L1c-2b; a copy it lacks is taken from the build first), else the build itself.
struct Place {
    dir: PathBuf,
    undo: PathBuf,
    profile: Option<String>,
}

fn settings_place(state: &State, id: &str) -> Result<Place, String> {
    let build = settings_folder(id)?;
    let root = profiles_root()?;
    if id == "larp" {
        for line in take_old_larp(&root)? {
            lock(&state.lines).push(line);
        }
    }
    if !root.join(profiles::DEFAULT).is_dir() {
        let undo = settings::undo_dir(id).ok_or_else(no_localappdata)?;
        return Ok(Place { dir: build, undo, profile: None });
    }
    let name = lock(&state.choices).profile(&root);
    profiles::fill_settings(&root, &name, id, &build)?;
    let (dir, undo) = (profiles::settings_dir(&root, &name, id), profiles::undo_dir(&root, &name, id));
    Ok(Place { dir, undo, profile: Some(name) })
}

fn settings_page(state: &State, id: &str) -> Result<settings::Page, String> {
    let place = settings_place(state, id)?;
    let mut page = settings::page(id, &place.dir, &place.undo, runtimes::exe(id).is_some(), &kira_env(id, &place.dir))?;
    page.profile = place.profile;
    if id == "darner"
        && let Some(home) = runtimes::darner_home()
    {
        // No file yet: the menu has saved nothing.
        let saved = std::fs::read_to_string(home.join("darner-settings.txt")).unwrap_or_default();
        settings::mark_menu(&mut page, &settings::menu_vars(&saved));
    }
    Ok(page)
}

/// Refuses while the game runs; otherwise the last game's settings are back in their profile first.
fn settings_free(state: &State) -> Result<(), String> {
    let mut run = lock(&state.run);
    if game_running(&mut run) {
        return Err(lang::tr("err.game.writes.settings"));
    }
    settle(state, &mut run);
    Ok(())
}

/// The settings page of a CNF build: its options.ini and its F10 settings.ini as rows.
#[tauri::command]
fn cnf_settings(state: tauri::State<'_, State>, id: String) -> Result<settings::Page, String> {
    settle(&state, &mut lock(&state.run));
    settings_page(&state, &id)
}

/// Writes the changed rows into the profile's copy, or the build's files before the profiles exist
/// (all checked first: one bad value saves nothing). A start copies them into the build.
#[tauri::command]
fn save_cnf_settings(state: tauri::State<'_, State>, id: String, changes: Vec<settings::Change>) -> Result<settings::Page, String> {
    settings_free(&state)?;
    let place = settings_place(&state, &id)?;
    settings::save(&id, &place.dir, &place.undo, &changes)?;
    settings_page(&state, &id)
}

/// Puts the settings files back as they were before the last save (per profile).
#[tauri::command]
fn undo_cnf_settings(state: tauri::State<'_, State>, id: String) -> Result<settings::Page, String> {
    settings_free(&state)?;
    let place = settings_place(&state, &id)?;
    settings::undo(&place.dir, &place.undo)?;
    settings_page(&state, &id)
}

/// Runtime `id`'s key file and its Undo folder (KB).
fn keys_place(id: &str) -> Result<(keys::Runtime, PathBuf, PathBuf), String> {
    let (runtime, dir) = match keys::runtime(id) {
        Some(runtime) => {
            let dir = match runtime.place.as_str() {
                "darner" => runtimes::darner_home(),
                "revictory" => runtimes::revictory_home(),
                _ => runtimes::source(id).and_then(runtimes::dir),
            };
            (runtime, dir.ok_or_else(no_localappdata)?)
        }
        // An added build's, found in its folder.
        None => added::key_file(id).ok_or_else(|| lang::trf("err.no.settings.page", &[("id", &id)]))?,
    };
    let mut file = dir.join(&runtime.file);
    if let Some(other) = runtime.fallback.as_ref().map(|f| dir.join(f)).filter(|f| !file.is_file() && f.is_file()) {
        file = other;
    }
    let undo = keys::undo_dir(id).ok_or_else(no_localappdata)?;
    Ok((runtime, file, undo))
}

fn keys_page_of(id: &str) -> Result<keys::Page, String> {
    let (runtime, file, undo) = keys_place(id)?;
    keys::page(&runtime, &file, &undo, runtimes::exe(id).is_some(), keys::WINDOWS)
}

/// The "Keys" section of a runtime's settings.
#[tauri::command]
fn keys_page(state: tauri::State<'_, State>, id: String) -> Result<keys::Page, String> {
    settle(&state, &mut lock(&state.run));
    keys_page_of(&id)
}

#[tauri::command]
fn save_keys(state: tauri::State<'_, State>, id: String, changes: Vec<keys::Change>, settings: Vec<keys::Setting>) -> Result<keys::Page, String> {
    settings_free(&state)?;
    let (runtime, file, undo) = keys_place(&id)?;
    keys::save(&runtime, &file, &undo, &changes, &settings, keys::WINDOWS)?;
    keys_page_of(&id)
}

#[tauri::command]
fn undo_keys(state: tauri::State<'_, State>, id: String) -> Result<keys::Page, String> {
    settings_free(&state)?;
    let (runtime, file, undo) = keys_place(&id)?;
    keys::undo(&runtime, &file, &undo)?;
    keys_page_of(&id)
}

/// The settings analyzer (L1c-3): suggestions for the page's rows from this PC's details. Changes
/// nothing; the page applies the accepted rows through `save_cnf_settings`.
#[tauri::command]
async fn analyze_cnf_settings(state: tauri::State<'_, State>, id: String) -> Result<analyze::Analysis, String> {
    let page = {
        settle(&state, &mut lock(&state.run));
        settings_page(&state, &id)?
    };
    let game = lock(&state.choices).game();
    // The analyzer reads the details' English texts; the player's language is checked a second time for
    // what the advice rows show.
    let (report, shown) = tauri::async_runtime::spawn_blocking(move || {
        let read = lang::english(|| tools::pc_check(&game));
        let shown = if lang::is_english() { None } else { tools::pc_check(&game).ok() };
        (read, shown)
    })
    .await
    .map_err(|e| failed("err.pc.check", e))?;
    Ok(analyze::analyze(&page, report.as_ref().map_err(Clone::clone), shown.as_ref(), gpu::maker()))
}

/// The analyzer's Apply: the accepted rows go into the analyzer's own profile, a copy of the profile in use
/// made the first time, which then becomes the profile in use. The player's profiles stay as they are.
#[tauri::command]
fn apply_analysis(state: tauri::State<'_, State>, id: String, changes: Vec<settings::Change>) -> Result<settings::Page, String> {
    settings_free(&state)?;
    settings_folder(&id)?;
    let root = saves_free(&state)?;
    let current = lock(&state.choices).profile(&root);
    let (name, _) = profiles::analyzer_profile(&root, &current)?;
    for (build, _, folder) in save_builds() {
        profiles::fill_settings(&root, &name, build, &folder)?;
    }
    let (dir, undo) = (profiles::settings_dir(&root, &name, &id), profiles::undo_dir(&root, &name, &id));
    settings::save(&id, &dir, &undo, &changes)?;
    choose_profile(&state, Some(name))?;
    settings_page(&state, &id)
}

/// The builds that share the save profiles (L1c-2, DS1): runtime id and label, CNF AMD first (its saves
/// become Default on first use).
const SAVE_BUILDS: [(&str, &str); 6] = [
    ("cnf-amd", "CNF AMD"),
    ("larp", "LarpCity"),
    ("cnf", "CNF Original"),
    ("larp-neo", "LarpCity Neo"),
    ("darner", "Darner"),
    ("revictory", "ReVIctory"),
];

/// The builds that keep their data outside Kira's folder and can be started without Kira.
const OWN_DATA: [&str; 2] = ["darner", "revictory"];

/// The folder that holds build `id`'s `data\<title>`: the build's own data folder for Darner and
/// ReVIctory, else its folder in Kira.
fn data_folder(id: &str) -> Option<PathBuf> {
    match id {
        "darner" => runtimes::darner_home(),
        "revictory" => runtimes::revictory_home(),
        _ => runtimes::source(id).and_then(runtimes::dir),
    }
}

/// Each build's id, label and data folder. Data outside Kira is touched only for a runtime installed
/// through Kira.
fn save_builds() -> Vec<(&'static str, &'static str, PathBuf)> {
    SAVE_BUILDS
        .iter()
        .filter(|(id, _)| !OWN_DATA.contains(id) || runtimes::exe(id).is_some())
        .filter_map(|&(id, label)| Some((id, label, data_folder(id)?)))
        .collect()
}

/// Darner's and ReVIctory's save links are pointed at the chosen profile again (`profiles::follow`).
fn follow_profile(state: &State) {
    let Ok(root) = profiles_root() else { return };
    if !root.join(profiles::DEFAULT).is_dir() {
        return;
    }
    let name = lock(&state.choices).profile(&root);
    for (_, _, folder) in save_builds().into_iter().filter(|(id, ..)| OWN_DATA.contains(id)) {
        if let Err(e) = profiles::follow(&root, &name, &folder) {
            lock(&state.lines).push(e);
        }
    }
}

fn profiles_root() -> Result<PathBuf, String> {
    profiles::root().ok_or_else(no_localappdata)
}

/// Makes Default on first use (from CNF AMD's own saves, with both builds' current settings); one
/// line per thing it did.
fn ready_profiles(root: &Path) -> Result<Vec<String>, String> {
    let mut did = take_old_larp(root)?;
    let builds = save_builds();
    let fresh = !root.join(profiles::DEFAULT).is_dir();
    let labelled: Vec<(&str, PathBuf)> = builds.iter().map(|(_, label, folder)| (*label, folder.clone())).collect();
    did.extend(profiles::first_use(root, &labelled, profiles::old_kira().as_deref())?);
    if fresh {
        for (id, _, folder) in &builds {
            profiles::fill_settings(root, profiles::DEFAULT, id, folder)?;
        }
    }
    Ok(did)
}

/// An installed LarpCity takes over its old data folder once (`profiles::take_old_larp`).
fn take_old_larp(root: &Path) -> Result<Vec<String>, String> {
    let build = runtimes::exe("larp").and_then(|exe| exe.parent().map(Path::to_path_buf));
    let (Some(build), Some(old)) = (build, profiles::old_larp()) else { return Ok(Vec::new()) };
    profiles::take_old_larp(root, &old, &build)
}

/// When this launcher runs no game and a start left its mark, the build's settings files go back
/// into the profile they came from (F10 changes stay in it); the console says so.
fn settle(state: &State, run: &mut Option<launch::Run>) {
    if game_running(run) {
        return;
    }
    restore_vise(state);
    if let Some(home) = playtime::dir() {
        let mark = playtime::read_open(&home);
        match playtime::settle(&home, run.as_ref().map(|r| r.pid), playtime::now()) {
            // The session is over (counted or not), so its recording is too.
            Ok(done) => {
                if let Some(mark) = mark
                    && playtime::read_open(&home).is_none()
                {
                    end_recording(state, &home, done, mark.log.filter(|_| mark.game.is_none()));
                }
            }
            Err(e) => lock(&state.lines).push(failed("line.session.lost", e)),
        }
    }
    let Ok(root) = profiles_root() else { return };
    let Some((id, name)) = profiles::playing(&root) else { return };
    let folder = SAVE_BUILDS.iter().find(|(b, _)| *b == id).and_then(|_| data_folder(&id));
    let kept = match folder {
        Some(folder) => profiles::settings_out(&root, &name, &id, &folder),
        None => Err(lang::trf("line.not.cnf", &[("id", &id)])),
    };
    let line = match kept.and_then(|()| profiles::done_playing(&root)) {
        Ok(()) => lang::trf("line.settings.kept", &[("name", &name)]),
        Err(e) => {
            let _ = profiles::done_playing(&root); // a mark that cannot be kept would repeat this line
            e
        }
    };
    lock(&state.lines).push(line);
}

/// The profiles page: every profile, the chosen one, the save library and its zips.
#[derive(Serialize)]
struct Saves {
    profiles: Vec<profiles::Profile>,
    current: String,
    root: String,
    library: String,
    library_found: bool,
    zips: Vec<profiles::LibraryZip>,
    /// What the first use did, shown once.
    did: Vec<String>,
    running: bool,
}

fn saves_overview(state: &State, did: Vec<String>) -> Result<Saves, String> {
    let root = profiles_root()?;
    let running = game_running(&mut lock(&state.run));
    let choices = lock(&state.choices);
    let library = choices.library();
    Ok(Saves {
        profiles: profiles::list(&root),
        current: choices.profile(&root),
        root: root.display().to_string(),
        library_found: library.is_dir(),
        zips: profiles::library(&library),
        library: library.display().to_string(),
        did,
        running,
    })
}

/// The profile root, after the first use; refused while the game runs (it writes into a profile).
fn saves_free(state: &State) -> Result<PathBuf, String> {
    let mut run = lock(&state.run);
    if game_running(&mut run) {
        return Err(lang::tr("err.game.writes.saves"));
    }
    settle(state, &mut run);
    drop(run);
    let root = profiles_root()?;
    ready_profiles(&root)?;
    Ok(root)
}

/// The profiles page. `prepare` runs the first use (only the manage page asks for it, so opening
/// the launcher never moves saves by itself).
#[tauri::command]
fn save_profiles(state: tauri::State<'_, State>, prepare: bool) -> Result<Saves, String> {
    let running = game_running(&mut lock(&state.run));
    let did = if running || !prepare { Vec::new() } else { ready_profiles(&profiles_root()?)? };
    saves_overview(&state, did)
}

fn choose_profile(state: &State, name: Option<String>) -> Result<(), String> {
    let saved = {
        let mut choices = lock(&state.choices);
        choices.profile = name;
        config::save_choices(&choices)
    };
    follow_profile(state);
    saved
}

/// The profile every build with shared saves starts with.
#[tauri::command]
fn set_profile(state: tauri::State<'_, State>, name: String) -> Result<Saves, String> {
    let root = saves_free(&state)?;
    profiles::folder(&root, &name)?;
    choose_profile(&state, Some(name))?;
    saves_overview(&state, Vec::new())
}

#[tauri::command]
fn new_profile(state: tauri::State<'_, State>, name: String) -> Result<Saves, String> {
    let root = saves_free(&state)?;
    let current = lock(&state.choices).profile(&root);
    let name = profiles::create(&root, &name)?;
    // The current settings: the chosen profile's copies, else the builds' own files.
    profiles::copy_settings(&root, &current, &name)?;
    for (id, _, folder) in save_builds() {
        profiles::fill_settings(&root, &name, id, &folder)?;
    }
    saves_overview(&state, Vec::new())
}

#[tauri::command]
fn copy_profile(state: tauri::State<'_, State>, from: String, to: String) -> Result<Saves, String> {
    profiles::copy(&saves_free(&state)?, &from, &to)?;
    saves_overview(&state, Vec::new())
}

#[tauri::command]
fn rename_profile(state: tauri::State<'_, State>, from: String, to: String) -> Result<Saves, String> {
    let root = saves_free(&state)?;
    let current = lock(&state.choices).profile(&root);
    let name = profiles::rename(&root, &from, &to)?;
    if let Some(home) = playtime::dir()
        && let Err(e) = playtime::rename_profile(&home, &from, &name)
    {
        lock(&state.lines).push(failed("line.playtime.name", e));
    }
    if current == from {
        choose_profile(&state, Some(name))?;
    }
    saves_overview(&state, Vec::new())
}

/// Moves a profile to the Recycle Bin; the chosen one falls back to Default.
#[tauri::command]
fn delete_profile(state: tauri::State<'_, State>, name: String) -> Result<Saves, String> {
    let root = saves_free(&state)?;
    let current = lock(&state.choices).profile(&root);
    profiles::delete(&root, &name)?;
    if current == name {
        choose_profile(&state, None)?;
    }
    saves_overview(&state, Vec::new())
}

#[tauri::command]
fn open_profile(name: String) -> Result<(), String> {
    let saves = profiles::folder(&profiles_root()?, &name)?.join("saves");
    std::fs::create_dir_all(&saves).map_err(|e| lang::trf("err.create", &[("path", &saves.display()), ("error", &e)]))?;
    launch::open_in_explorer(&saves)
}

/// Asks for the save library folder; the page as it is when cancelled.
#[tauri::command]
async fn pick_library(window: tauri::Window, state: tauri::State<'_, State>) -> Result<Saves, String> {
    let start = lock(&state.choices).library();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = rfd::FileDialog::new().set_title(lang::tr("dlg.library")).set_parent(&window);
        if start.is_dir() {
            dialog = dialog.set_directory(&start);
        }
        dialog.pick_folder()
    })
    .await
    .map_err(|e| failed("err.folder.dialog", e))?;
    if let Some(folder) = picked {
        let mut choices = lock(&state.choices);
        choices.library = Some(folder.display().to_string());
        config::save_choices(&choices)?;
    }
    saves_overview(&state, Vec::new())
}

#[tauri::command]
fn open_library(state: tauri::State<'_, State>) -> Result<(), String> {
    let folder = lock(&state.choices).library();
    if !folder.is_dir() {
        return Err(lang::trf("err.library.missing", &[("path", &folder.display())]));
    }
    launch::open_in_explorer(&folder)
}

/// Unpacks a library zip into a profile named after it (`replace` keeps a backup of the old one).
#[tauri::command]
fn load_save_zip(state: tauri::State<'_, State>, file: String, replace: bool) -> Result<Saves, String> {
    let root = saves_free(&state)?;
    let library = lock(&state.choices).library();
    profiles::load(&root, &library, &file, replace)?;
    saves_overview(&state, Vec::new())
}

/// Zips a profile into the save library as `<name>.zip`.
#[tauri::command]
fn save_to_library(state: tauri::State<'_, State>, name: String, replace: bool) -> Result<Saves, String> {
    let root = saves_free(&state)?;
    let library = lock(&state.choices).library();
    profiles::save_to_library(&root, &library, &name, replace)?;
    saves_overview(&state, Vec::new())
}

/// Before a CNF build starts: links the chosen save profile in and copies its settings into the
/// build. Lines for the console, and the build and profile to mark as playing once it started.
type Playing = Option<(&'static str, String)>;

fn profile_in(choices: &config::Choices, runtime: &str) -> Result<(Vec<String>, Playing), String> {
    let Some(&(id, label)) = SAVE_BUILDS.iter().find(|(id, _)| *id == runtime) else { return Ok((Vec::new(), None)) };
    let folder = data_folder(id).ok_or_else(no_localappdata)?;
    let root = profiles_root()?;
    let mut lines = ready_profiles(&root)?;
    let name = choices.profile(&root);
    lines.extend(profiles::link(&root, &name, &folder, label)?);
    lines.extend(profiles::settings_in(&root, &name, id, label, &folder)?);
    match runtimes::revictory_own_profile().filter(|_| id == "revictory") {
        Some(own) => lines.push(lang::trf("line.revictory.profile", &[("name", &own)])),
        None => lines.push(lang::trf("line.profile", &[("name", &name)])),
    }
    Ok((lines, Some((id, name))))
}

/// How one game start runs: which program, with what, and where its log is.
struct Start {
    name: &'static str,
    exe: PathBuf,
    args: Vec<String>,
    cwd: Option<PathBuf>,
    env: Vec<(String, String)>,
    watch: Option<launch::LogWatch>,
    /// The program logs to its console only: save that as this file.
    save: Option<PathBuf>,
    said: String,
    note: Option<String>,
}

/// `name` is a start's English name (or an added build's repository); the player reads it in Kira's language.
fn not_installed(name: &str) -> String {
    lang::trf("err.not.installed", &[("name", &runtimes::shown_run(name))])
}

/// Kira's data folder is unknown: Windows set no LOCALAPPDATA.
fn no_localappdata() -> String {
    lang::tr("err.localappdata")
}

/// A text `key` that ends with what went wrong (`{error}`).
fn failed(key: &str, error: impl std::fmt::Display) -> String {
    lang::trf(key, &[("error", &error)])
}

/// CNF AMD and LarpCity Neo start as their own series-x.cmd / series-s.cmd do: the package's bin\launch.ps1
/// in its folder, after Kira names the game's folder in its game-dir.txt (`package.rs`). Neo's package is laid
/// out the same way (read 2026-12-10 from neo-t5); Kira runs none of its other scripts.
fn package_start(id: &str, name: &'static str, note: String, game: &Path, series_s: bool) -> Result<Start, String> {
    runtimes::exe(id).ok_or_else(|| not_installed(name))?;
    let folder = runtimes::source(id).and_then(runtimes::dir).ok_or_else(no_localappdata)?;
    package::write_game_dir(&folder, game)?;
    let args = package::launch_args(&folder, series_s);
    let console = if series_s { "Series S" } else { "Series X" };
    let said = format!("> [{name}, {console}] powershell {}", args.join(" "));
    let since = SystemTime::now();
    let watch = Some(launch::LogWatch::File { path: folder.join("logs").join("play.log"), since });
    Ok(Start { name, exe: package::powershell(), args, cwd: Some(folder), env: Vec::new(), watch, save: None, said, note: Some(note) })
}

/// CNF Original starts as its author's launch.ps1 does (`package::cnf_start`): Kira names the game's
/// folder in its options.ini, sets the same variables and writes larp's output to `logs\play.log`.
fn cnf_start(game: &Path, series_s: bool) -> Result<Start, String> {
    let exe = runtimes::exe("cnf").ok_or_else(|| not_installed("CNF Original"))?;
    let folder = runtimes::source("cnf").and_then(runtimes::dir).ok_or_else(no_localappdata)?;
    package::cnf_game_dir(&folder, game)?;
    let (args, env) = package::cnf_start(&folder, game, series_s)?;
    let console = if series_s { "Series S" } else { "Series X" };
    let said = format!("> [CNF Original, {console}] larp.exe {}", args.join(" "));
    let save = Some(folder.join("logs").join("play.log"));
    Ok(Start { name: "CNF Original", exe, args, cwd: Some(folder), env, watch: None, save, said, note: Some(lang::tr("run.note.cnf")) })
}

fn start_for(runtime: &str, game: &Path, _preset: &config::Preset, series_s: bool) -> Result<Start, String> {
    match runtime {
        "cnf-amd" => package_start("cnf-amd", "CNF AMD", lang::tr("run.note.amd"), game, series_s),
        "larp-neo" => package_start("larp-neo", "LarpCity Neo", lang::tr("run.note.neo"), game, series_s),
        "cnf" => cnf_start(game, series_s),
        "darner" => {
            let exe = runtimes::exe("darner").ok_or_else(|| not_installed("Darner (official)"))?;
            let args = runtimes::darner_args(game, series_s);
            let said = format!("> [Darner (official)] darner.exe {}", args.join(" "));
            let watch = runtimes::darner_logs().map(|dir| launch::LogWatch::ByPid { dir, prefix: "darner-play-" });
            let note = Some(lang::tr("run.note.darner"));
            Ok(Start { name: "Darner (official)", exe, args, cwd: None, env: Vec::new(), watch, save: None, said, note })
        }
        "larp" => {
            let exe = runtimes::exe("larp").ok_or_else(|| not_installed("LarpCity"))?;
            let args = runtimes::larp_args(game, series_s);
            let said = format!("> [LarpCity] larp.exe {}", args.join(" "));
            let folder = exe.parent().map(Path::to_path_buf);
            Ok(Start {
                name: "LarpCity",
                env: folder.as_deref().map(|f| kira_env("larp", f)).unwrap_or_default(),
                cwd: folder,
                exe,
                args,
                watch: None,
                save: launch::new_log("larp-"),
                said,
                note: Some(lang::tr("run.note.larp")),
            })
        }
        "revictory" => {
            let exe = runtimes::exe("revictory").ok_or_else(|| not_installed("ReVIctory"))?;
            let cwd = exe.parent().map(Path::to_path_buf);
            let since = SystemTime::now();
            let watch = runtimes::revictory_logs().map(|dir| launch::LogWatch::Newest { dir, prefix: "play-", since });
            let said = "> [ReVIctory] victory.exe".to_owned();
            Ok(Start { name: "ReVIctory", exe, args: Vec::new(), cwd, env: Vec::new(), watch, save: None, said, note: Some(lang::tr("run.note.revictory")) })
        }
        other if added::known(other) => added_start(other, game, series_s),
        other => Err(lang::trf("err.no.runtime", &[("id", &other)])),
    }
}

/// An added build starts by the start command the player saved (R1); its console output is the log.
fn added_start(id: &str, game: &Path, series_s: bool) -> Result<Start, String> {
    let entry = added::find(id).ok_or_else(|| lang::trf("err.no.runtime", &[("id", &id)]))?;
    let folder = added::dir(id).ok_or_else(no_localappdata)?;
    added::exe(id).ok_or_else(|| not_installed(if entry.zip { &entry.name } else { &entry.repo }))?;
    if let Some(exe) = added::launcher_exe(id) {
        return Ok(own_launcher_start(&entry.repo, exe, folder, id));
    }
    let line = entry.start.ok_or_else(|| lang::tr("err.start.missing"))?;
    if entry.zip {
        added::write_game_dir(&folder, game)?;
    }
    let (exe, args) = added::command(&folder, &line, game, if series_s { "series-s" } else { "series-x" })?;
    let env = starts::env_for(&entry.repo, &line, &entry.program, game);
    let said = format!("> [{}] {}", entry.repo, line);
    let note = Some(lang::tr("run.note.added"));
    let name = "Added build"; // i18n: data (run_label shows the repository's name instead)
    Ok(Start { name, exe, args, cwd: Some(folder), env, watch: None, save: launch::new_log(&format!("{id}-")), said, note })
}

/// An added build with its own launcher: Kira opens that launcher with no arguments, as for ReVIctory; the
/// game, graphics and controls are chosen there.
fn own_launcher_start(repo: &str, exe: PathBuf, folder: PathBuf, id: &str) -> Start {
    let file = exe.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let said = format!("> [{repo}] {file}");
    let cwd = exe.parent().map(Path::to_path_buf).or(Some(folder));
    let name = "Added build"; // i18n: data (run_label shows the repository's name instead)
    Start { name, exe, args: Vec::new(), cwd, env: Vec::new(), watch: None, save: launch::new_log(&format!("{id}-")), said, note: Some(lang::tr("run.note.launcher")) }
}

/// The running game is a session (T1): its mark is written now and finished when the game ends. An added
/// build counts under its repository's name; ReVIctory's launcher counts from its play log on.
/// A run's name as the player reads it (status line, playtime, crash log): an added build by its repository, so
/// two added builds are told apart; every other runtime by its start's name.
fn run_label(added: Option<added::Added>, name: &str) -> String {
    added.map_or_else(|| name.to_owned(), |entry| entry.repo)
}

fn count_session(state: &State, pid: u32, runtime: &str, name: &str, profile: Option<String>, game: &Path) {
    let Some(home) = playtime::dir() else { return };
    let label = run_label(added::find(runtime), name);
    let open = playtime::Open {
        pid,
        start: playtime::now(),
        runtime: runtime.to_owned(),
        label,
        profile,
        log: None,
        from_log: runtime == "revictory",
        // A build's own launcher counts from the game program's start, not from the launcher's.
        game: added::launcher_exe(runtime).and_then(|_| game.file_name().map(|n| n.to_string_lossy().into_owned())),
        seen: false,
    };
    if let Err(e) = playtime::begin(&home, &open) {
        lock(&state.lines).push(failed("line.session.skip", e));
    }
}

/// Starts recording the frames for the open session ("Measure fps"). The game runs either way; why it is
/// not measured goes to the log.
fn start_recording(state: &State, home: &Path, exe: &Path, game: &Path) {
    let Some(open) = playtime::read_open(home) else { return };
    let names = fps::programs(open.game.as_deref(), open.from_log, exe, game);
    if names.is_empty() {
        return;
    }
    // A build's launcher and ReVIctory start the game later: PresentMon must wait for it.
    let ends_with_them = open.game.is_none() && !open.from_log;
    if let Err(e) = fps::record(home, &names, ends_with_them) {
        lock(&state.lines).push(failed("line.fps.failed", e));
    }
}

/// Ends the recording, if one runs, and writes its numbers into the finished session (`None`: the session
/// was not counted, so they are dropped). Reading happens off the window's thread.
fn end_recording(state: &State, home: &Path, session: Option<playtime::Session>, log: Option<String>) {
    let Some(recording) = fps::stop(home) else { return };
    let Some(session) = session else { return recording.discard() };
    let (home, lines, measured) = (home.to_path_buf(), state.lines.clone(), state.measured.clone());
    std::thread::spawn(move || {
        let kept = recording.numbers().and_then(|(avg, low)| {
            let frame_gen = log.and_then(|path| std::fs::File::open(path).ok()).and_then(|f| fps::frame_gen(std::io::BufReader::new(f)));
            playtime::measured(&home, &session, playtime::Measured { avg, low, frame_gen })
        });
        match kept {
            Ok(()) => drop(measured.fetch_add(1, Ordering::Release)),
            Err(e) => lock(&lines).push(failed("line.fps.failed", e)),
        }
    });
}

/// What PLAY, the save profiles page and Stats show; nothing while "Count playtime" is off.
#[derive(Serialize)]
struct PlaytimePage {
    enabled: bool,
    summary: Option<playtime::Summary>,
}

#[tauri::command]
fn playtime_summary(state: tauri::State<'_, State>) -> PlaytimePage {
    let enabled = lock(&state.choices).count_playtime();
    if !enabled {
        return PlaytimePage { enabled, summary: None };
    }
    let names: Vec<String> = profiles_root().map(|root| profiles::list(&root).into_iter().map(|p| p.name).collect()).unwrap_or_default();
    let mut summary = playtime::dir().map(|home| playtime::summary(&playtime::load(&home), &names));
    if let Some(sum) = summary.as_mut() {
        sum.relabel(runtimes::shown_run); // playtime.json keeps the English name
    }
    PlaytimePage { enabled, summary }
}

/// The "Count playtime" switch. Off: the running session is dropped and nothing is shown; the file stays.
#[tauri::command]
fn set_playtime(state: tauri::State<'_, State>, on: bool) -> Result<(), String> {
    let mut choices = lock(&state.choices);
    choices.playtime = Some(on);
    config::save_choices(&choices)?;
    if !on && let Some(home) = playtime::dir() {
        playtime::discard_open(&home);
        if let Some(recording) = fps::stop(&home) {
            recording.discard();
        }
    }
    Ok(())
}

/// What the "Measure fps" switch and its buttons show (SS).
#[derive(Serialize)]
struct FpsPage {
    on: bool,
    /// Measuring needs "Count playtime": the numbers are kept with the session.
    playtime: bool,
    downloaded: bool,
    member: bool,
    active: bool,
}

async fn fps_work<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|e| failed("err.fps.check", e))?
}

#[tauri::command]
async fn fps_state(state: tauri::State<'_, State>) -> Result<FpsPage, String> {
    let (on, playtime) = {
        let choices = lock(&state.choices);
        (choices.measure_fps(), choices.count_playtime())
    };
    let downloaded = playtime::dir().is_some_and(|home| fps::downloaded(&home));
    let permission = fps_work(fps::permission).await?;
    Ok(FpsPage { on, playtime, downloaded, member: permission.member, active: permission.active })
}

/// The "Measure fps" switch.
#[tauri::command]
fn set_measure_fps(state: tauri::State<'_, State>, on: bool) -> Result<(), String> {
    let mut choices = lock(&state.choices);
    choices.measure_fps = Some(on);
    config::save_choices(&choices)
}

#[tauri::command]
async fn download_presentmon() -> Result<(), String> {
    let home = playtime::dir().ok_or_else(|| lang::tr("rt.err.no.folder"))?;
    fps_work(move || fps::download(&home)).await
}

/// "Allow measuring" and "Remove permission": Windows asks the player.
#[tauri::command]
async fn set_fps_permission(allow: bool) -> Result<(), String> {
    fps_work(move || fps::set_permission(allow)).await
}

#[tauri::command]
fn play(app: tauri::AppHandle, state: tauri::State<'_, State>) -> Result<u32, String> {
    let pid = play_now(&state, false)?;
    after_start(&app, &state);
    Ok(pid)
}

/// "Start once without mods": VISE is switched off for this start and on again when the game ends.
#[tauri::command]
fn play_without_mods(app: tauri::AppHandle, state: tauri::State<'_, State>) -> Result<u32, String> {
    let pid = play_now(&state, true)?;
    after_start(&app, &state);
    Ok(pid)
}

/// After a successful start (Z1): the console window and the tray, when the player chose them. A failure only
/// costs that window or the hiding, never the start. Runs on the main thread (a sync command), which the tray needs.
fn after_start(app: &tauri::AppHandle, state: &State) {
    let (console, hide) = {
        let choices = lock(&state.choices);
        (choices.console_window(), choices.hide_while_playing())
    };
    if console {
        open_console(app);
    }
    if !hide {
        return;
    }
    let label = lock(&state.run_name).clone();
    let hooks = tray::Hooks { running: tray_running, stop: tray_stop, console: open_console };
    if let Err(e) = tray::hide_for_run(app, &label, hooks) {
        lock(&state.lines).push(failed("line.stays.open", e));
    }
}

/// Opens the console window off the main thread (a window built there blocks); a failure is a log line.
fn open_console(app: &tauri::AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        use tauri::Manager;
        if let Err(e) = console::open(&app, tray_running) {
            lock(&app.state::<State>().lines).push(e);
        }
    });
}

/// What the console window shows: the run's lines from `since` (from the run's first line when missing).
#[derive(Serialize)]
struct ConsoleView {
    lines: Vec<String>,
    next: usize,
    running: bool,
    run_name: String,
    log: Option<String>,
}

#[tauri::command]
fn console_lines(state: tauri::State<'_, State>, since: Option<usize>) -> ConsoleView {
    let since = since.unwrap_or_else(|| *lock(&state.run_first));
    let (lines, next) = lock(&state.lines).since(since);
    let run_name = runtimes::shown_run(&lock(&state.run_name));
    let mut run = lock(&state.run);
    let running = game_running(&mut run);
    let log = run.as_ref().and_then(|r| shown(lock(&r.log).clone()));
    ConsoleView { lines, next, running, run_name, log }
}

/// "Show Kira" in the console window: the main window in front, as the tray's "Show Kira".
#[tauri::command]
fn show_kira(app: tauri::AppHandle) {
    tray::show_window(&app);
}

fn tray_running(app: &tauri::AppHandle) -> bool {
    use tauri::Manager;
    game_running(&mut lock(&app.state::<State>().run))
}

/// "Stop the game" in the tray menu: as the Stop button; a failure goes to the log lines.
fn tray_stop(app: &tauri::AppHandle) {
    use tauri::Manager;
    let state = app.state::<State>();
    let mut run = lock(&state.run);
    let result = match run.as_mut() {
        Some(r) => {
            if r.ended().is_some() { Ok(()) } else { r.stop() }
        }
        None => Ok(()),
    };
    drop(run);
    if let Err(e) = result {
        lock(&state.lines).push(e);
    }
}

/// VISE in a runtime's program folder: its version and whether it is on (V1b; the install comes in V1c).
#[derive(Serialize)]
struct ViseInfo {
    folder: Option<String>,
    installed: Option<vise::Installed>,
}

/// The program folder of runtime `id` (`bin\` for CNF), where VISE's files go.
fn vise_target(id: &str) -> Result<PathBuf, String> {
    runtimes::exe(id).and_then(|exe| exe.parent().map(Path::to_path_buf)).ok_or_else(|| lang::trf("err.id.not.installed", &[("id", &id)]))
}

#[tauri::command]
async fn vise_info(runtime: String) -> ViseInfo {
    let read = tauri::async_runtime::spawn_blocking(move || {
        let target = vise_target(&runtime).ok();
        ViseInfo { installed: target.as_deref().and_then(vise::installed), folder: target.map(|t| t.display().to_string()) }
    });
    read.await.unwrap_or(ViseInfo { folder: None, installed: None })
}

/// One VISE install, switch or removal at a time; the game does not start meanwhile.
static VISE_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

struct ViseBusy;

impl ViseBusy {
    fn take() -> Result<ViseBusy, String> {
        use std::sync::atomic::Ordering::SeqCst;
        VISE_BUSY.compare_exchange(false, true, SeqCst, SeqCst).map(|_| ViseBusy).map_err(|_| lang::tr("err.vise.busy"))
    }
}

impl Drop for ViseBusy {
    fn drop(&mut self) {
        VISE_BUSY.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Kira's data may move: no game, no install or build, no update, no VISE change.
fn data_free(state: &State) -> Result<(), String> {
    if game_running(&mut lock(&state.run)) {
        return Err(lang::tr("err.game.running"));
    }
    if updating(state) || runtimes::working(&state.runtimes) || VISE_BUSY.load(std::sync::atomic::Ordering::SeqCst) {
        return Err(lang::tr("err.wait.install"));
    }
    not_moving(state)
}

/// The Windows folder dialog for Kira's new data folder (FD1c); `None` when cancelled. Nothing is changed:
/// the page asks `data_move_plan` and, after the player's OK, `move_data`.
#[tauri::command]
async fn choose_data_folder(window: tauri::Window) -> Result<Option<String>, String> {
    let start = config::data_home().and_then(|d| d.parent().map(PathBuf::from));
    let picked = tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = rfd::FileDialog::new().set_title(lang::tr("dlg.data.folder")).set_parent(&window);
        if let Some(dir) = start.filter(|d| d.is_dir()) {
            dialog = dialog.set_directory(dir);
        }
        dialog.pick_folder()
    })
    .await
    .map_err(|e| failed("err.file.dialog", e))?;
    Ok(picked.map(|p| p.display().to_string()))
}

/// What moving Kira's data to the folder `target` would do (FD1b), or why it cannot be done: its entries, size
/// and the room on the new drive. Nothing is changed.
#[tauri::command]
async fn data_move_plan(state: tauri::State<'_, State>, target: String) -> Result<datamove::Plan, String> {
    data_free(&state)?;
    tauri::async_runtime::spawn_blocking(move || datamove::check(&target))
        .await
        .map_err(|e| failed("data.err.stopped", e))?
}

/// Moves Kira's data to the folder `target` (or back, when it is Kira's own folder) on its own thread; the page
/// follows it with `data_move_state`.
#[tauri::command]
async fn move_data(state: tauri::State<'_, State>, target: String) -> Result<(), String> {
    data_free(&state)?;
    let plan = tauri::async_runtime::spawn_blocking(move || datamove::check(&target))
        .await
        .map_err(|e| failed("data.err.stopped", e))??;
    data_free(&state)?;
    datamove::start(&state.datamove, &state.choices, plan)
}

/// The move's progress and where the data lives now.
#[tauri::command]
fn data_move_state(state: tauri::State<'_, State>) -> datamove::View {
    datamove::view(&state.datamove)
}

/// A change of VISE in runtime `id`'s folder may start: no game, no runtime install, no other change.
/// The folder and the guard that holds the change.
fn vise_change(state: &State, id: &str) -> Result<(PathBuf, ViseBusy), String> {
    not_moving(state)?;
    if game_running(&mut lock(&state.run)) {
        return Err(lang::tr("err.game.running"));
    }
    if runtimes::working(&state.runtimes) {
        return Err(lang::tr("err.wait.install"));
    }
    let target = vise_target(id)?;
    Ok((target, ViseBusy::take()?))
}

/// The "Mods on" switch of a runtime's VISE. Not while the game runs (Windows holds the loaded files).
#[tauri::command]
async fn set_vise(state: tauri::State<'_, State>, runtime: String, on: bool) -> Result<(), String> {
    let (target, busy) = vise_change(&state, &runtime)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _busy = busy;
        vise::set_enabled(&target, on)
    })
    .await
    .map_err(|e| failed("err.vise.switch", e))?
}

/// What the Install button offers: VISE's newest release (kept 15 minutes, `ask` asks GitHub again).
#[derive(Serialize, Default)]
struct ViseNewest {
    version: Option<String>,
    size: u64,
    error: Option<String>,
    limited_until: Option<u64>,
}

#[tauri::command]
async fn vise_newest(ask: bool) -> ViseNewest {
    let found = tauri::async_runtime::spawn_blocking(move || match vise::newest(ask) {
        (Ok(r), limited_until) => ViseNewest { version: Some(vise::version_of(&r).to_owned()), size: r.size, error: None, limited_until },
        (Err(e), limited_until) => ViseNewest { error: Some(e), limited_until, ..ViseNewest::default() },
    });
    found.await.unwrap_or_else(|e| ViseNewest { error: Some(failed("err.check", e)), ..ViseNewest::default() })
}

/// Downloads VISE's newest release, checks it and installs or updates it in the runtime's folder.
#[tauri::command]
async fn install_vise(state: tauri::State<'_, State>, runtime: String) -> Result<vise::Installed, String> {
    let (target, busy) = vise_change(&state, &runtime)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _busy = busy;
        let release = vise::newest(false).0?;
        vise::install_release(&target, &release)
    })
    .await
    .map_err(|e| failed("err.vise.install", e))?
}

/// Removes VISE from the runtime's folder; the files the player changed stay and come back by name.
#[tauri::command]
async fn remove_vise(state: tauri::State<'_, State>, runtime: String) -> Result<Vec<String>, String> {
    let (target, busy) = vise_change(&state, &runtime)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _busy = busy;
        vise::remove(&target)
    })
    .await
    .map_err(|e| failed("err.vise.remove", e))?
}

/// What `vise.log` says about the last start with VISE (PLAY shows it).
#[tauri::command]
fn vise_log(runtime: String) -> vise::LogSummary {
    vise_target(&runtime).map(|target| vise::log_summary(&target)).unwrap_or_default()
}

/// Opens VISE's `plugins`, `scripts` or `mods` folder of a runtime in Explorer.
#[tauri::command]
fn open_vise_folder(runtime: String, which: String) -> Result<(), String> {
    let dir = vise::folder(&vise_target(&runtime)?, &which)?;
    if !dir.is_dir() {
        return Err(lang::tr("err.vise.missing"));
    }
    launch::open_in_explorer(&dir)
}

/// One mod of Kira's list for a runtime, with what is installed.
#[derive(Serialize)]
struct ModView {
    #[serde(flatten)]
    entry: mods::Entry,
    can_switch: bool,
    state: mods::State,
}

/// The Mods page for one runtime: VISE, Kira's list with each mod's state, and the files nobody journaled.
#[derive(Serialize, Default)]
struct ModsView {
    folder: Option<String>,
    vise: Option<vise::Installed>,
    mods: Vec<ModView>,
    untracked: Vec<String>,
    error: Option<String>,
}

fn mods_ctx(id: &str) -> Result<(mods::Ctx, PathBuf), String> {
    let target = vise_target(id)?;
    let home = config::data_home().ok_or_else(no_localappdata)?;
    Ok((mods::Ctx::new(&home, &target, id)?, target))
}

fn mods_view(id: &str) -> Result<ModsView, String> {
    let (ctx, target) = mods_ctx(id)?;
    let mut view = ModsView { folder: Some(target.display().to_string()), vise: vise::installed(&target), ..ModsView::default() };
    for entry in mods::list().into_iter().filter(|e| e.runtimes.iter().any(|r| r == id)) {
        let state = mods::state(&ctx, &entry.id)?;
        view.mods.push(ModView { can_switch: entry.can_switch(), entry, state });
    }
    view.untracked = mods::untracked(&ctx)?;
    Ok(view)
}

/// What is installed for runtime `runtime`: nothing is downloaded.
#[tauri::command]
async fn mods_list(runtime: String) -> ModsView {
    let read = tauri::async_runtime::spawn_blocking(move || mods_view(&runtime));
    match read.await {
        Ok(Ok(view)) => view,
        Ok(Err(error)) => ModsView { error: Some(error), ..ModsView::default() },
        Err(e) => ModsView { error: Some(failed("err.mods.read", e)), ..ModsView::default() },
    }
}

/// The newest release of one mod (kept 15 minutes by `github.rs`).
#[derive(Serialize, Default)]
struct ModNewest {
    id: String,
    tag: Option<String>,
    size: u64,
    update: bool,
    error: Option<String>,
}

#[derive(Serialize, Default)]
struct ModsNewest {
    found: Vec<ModNewest>,
    limited_until: Option<u64>,
}

fn mods_newest_of(id: &str, ask: bool) -> Result<ModsNewest, String> {
    let (ctx, _) = mods_ctx(id)?;
    let mut out = ModsNewest::default();
    for entry in mods::list().into_iter().filter(|e| e.runtimes.iter().any(|r| r == id)) {
        let (release, limited_until) = mods::newest(&entry, ask);
        out.limited_until = out.limited_until.max(limited_until);
        out.found.push(match release {
            Ok(r) => ModNewest { update: mods::update_available(&mods::state(&ctx, &entry.id)?, &r), id: entry.id, tag: Some(r.tag), size: r.size, error: None },
            Err(error) => ModNewest { id: entry.id, error: Some(error), ..ModNewest::default() },
        });
    }
    Ok(out)
}

/// What the Install and Update buttons offer: each mod's newest release, and whether it is newer than the installed one.
#[tauri::command]
async fn mods_newest(runtime: String, ask: bool) -> Result<ModsNewest, String> {
    tauri::async_runtime::spawn_blocking(move || mods_newest_of(&runtime, ask)).await.map_err(|e| failed("err.check", e))?
}

fn mod_entry(id: &str) -> Result<mods::Entry, String> {
    mods::list().into_iter().find(|e| e.id == id).ok_or_else(|| lang::trf("err.mod.unknown", &[("id", &id)]))
}

/// The result of an install or update: what the page shows now, and the files of the player's own that stayed.
#[derive(Serialize)]
struct ModDone {
    state: mods::State,
    kept: Vec<String>,
}

/// Installs or updates a mod from its newest release. The page asked the player first.
#[tauri::command]
async fn install_mod(state: tauri::State<'_, State>, runtime: String, id: String) -> Result<ModDone, String> {
    let (_, busy) = vise_change(&state, &runtime)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _busy = busy;
        let (ctx, _) = mods_ctx(&runtime)?;
        let entry = mod_entry(&id)?;
        let release = mods::newest(&entry, false).0?;
        mods::install_release(&ctx, &entry, &release).map(|(state, kept)| ModDone { state, kept })
    })
    .await
    .map_err(|e| failed("err.mod.install", e))?
}

/// Switches a mod off or on: its files move to VISE's off folders and back.
#[tauri::command]
async fn set_mod(state: tauri::State<'_, State>, runtime: String, id: String, on: bool) -> Result<(), String> {
    let (_, busy) = vise_change(&state, &runtime)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _busy = busy;
        mods::set_enabled(&mods_ctx(&runtime)?.0, &id, on)
    })
    .await
    .map_err(|e| failed("err.mod.switch", e))?
}

/// Removes a mod; the files the player changed stay and come back by name.
#[tauri::command]
async fn remove_mod(state: tauri::State<'_, State>, runtime: String, id: String) -> Result<Vec<String>, String> {
    let (_, busy) = vise_change(&state, &runtime)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _busy = busy;
        mods::remove(&mods_ctx(&runtime)?.0, &id)
    })
    .await
    .map_err(|e| failed("err.mod.remove", e))?
}

/// Switches VISE on again after a run without mods (the game ended, or Kira was closed meanwhile).
fn restore_vise(state: &State) {
    static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let Some(home) = config::data_home() else { return };
    if !vise::paused(&home) {
        return;
    }
    match vise::restore_paused(&home) {
        Ok(_) => lock(&state.lines).push(lang::tr("line.vise.on")),
        Err(e) if !SAID.swap(true, std::sync::atomic::Ordering::Relaxed) => {
            lock(&state.lines).push(failed("line.vise.still.off", e));
        }
        Err(_) => {}
    }
}

/// Start once without mods: VISE off in runtime `id`'s folder, noted so it comes back. `false`: nothing to switch off.
fn pause_vise(id: &str, state: &State) -> Result<bool, String> {
    let (Some(home), Ok(target)) = (config::data_home(), vise_target(id)) else { return Ok(false) };
    let paused = vise::pause_once(&home, &target)?;
    if paused {
        lock(&state.lines).push(lang::tr("line.vise.paused"));
    }
    Ok(paused)
}

fn play_now(state: &State, plain: bool) -> Result<u32, String> {
    not_moving(state)?;
    if updating(state) || runtimes::working(&state.runtimes) || VISE_BUSY.load(std::sync::atomic::Ordering::SeqCst) {
        return Err(lang::tr("err.wait.install"));
    }
    let mut run = lock(&state.run);
    if game_running(&mut run) {
        return Err(lang::tr("err.game.already"));
    }
    let choices = lock(&state.choices);
    let game = choices.game();
    if !game.is_file() {
        return Err(lang::trf("err.game.missing", &[("path", &game.display())]));
    }
    let preset = choices.preset(&state.presets.list).ok_or_else(|| lang::tr("err.no.preset.any"))?;
    settle(state, &mut run);
    let paused = plain && pause_vise(choices.runtime(), state)?;
    let result = (|| -> Result<u32, String> {
        // The profile's settings go in before the start is made: the original CNF's variables depend on them.
        let (saves, playing) = profile_in(&choices, choices.runtime())?;
        let start = start_for(choices.runtime(), &game, preset, choices.console() == "series-s")?;
        let first = lock(&state.lines).next();
        lock(&state.lines).push(start.said);
        for line in saves {
            lock(&state.lines).push(line);
        }
        if let Some(note) = start.note {
            lock(&state.lines).push(note);
        }
        let started = if added::own_window(choices.runtime()) {
            lock(&state.lines).push(lang::tr("run.note.window"));
            launch::start_in_window(&start.exe, &start.args, start.cwd.as_deref(), &start.env, &state.lines)?
        } else {
            launch::start(&start.exe, &start.args, start.cwd.as_deref(), &start.env, start.watch, start.save, &state.lines)?
        };
        // Under ReVIctory's own profile the time belongs to none of Kira's.
        let elsewhere = choices.runtime() == "revictory" && runtimes::revictory_own_profile().is_some();
        let profile = playing.as_ref().filter(|_| !elsewhere).map(|(_, name)| name.clone());
        if let Some((id, name)) = playing
            && let Err(e) = profiles_root().and_then(|root| profiles::mark_playing(&root, id, &name))
        {
            lock(&state.lines).push(failed("line.settings.stay", e));
        }
        let pid = started.pid;
        if choices.count_playtime() {
            count_session(state, pid, choices.runtime(), start.name, profile, &game);
            if choices.measure_fps()
                && let Some(home) = playtime::dir()
            {
                start_recording(state, &home, &start.exe, &game);
            }
        }
        *run = Some(started);
        *lock(&state.run_name) = run_label(added::find(choices.runtime()), start.name);
        *lock(&state.run_first) = first;
        Ok(pid)
    })();
    if paused && result.is_err() {
        restore_vise(state); // the game did not start: VISE must not stay off
    }
    result
}

#[tauri::command]
fn stop(state: tauri::State<'_, State>) -> Result<(), String> {
    let mut run = lock(&state.run);
    let Some(r) = run.as_mut() else { return Err(lang::tr("err.game.not.running")) };
    if r.ended().is_some() {
        return Err(lang::tr("err.game.not.running"));
    }
    r.stop()
}

#[tauri::command]
fn poll(state: tauri::State<'_, State>, since: usize) -> Poll {
    let (lines, next) = lock(&state.lines).since(since);
    let update = lock(&state.update).clone();
    let runtimes = runtimes::shown(&state.runtimes);
    let run_name = lock(&state.run_name).clone();
    let mut run = lock(&state.run);
    settle(&state, &mut run);
    let Some(r) = run.as_mut() else {
        let run_name = runtimes::shown_run(&run_name);
        let measured = state.measured.load(Ordering::Acquire);
        return Poll { lines, next, running: false, pid: None, exit: None, stopped: false, misfit: None, log: None, run_name, update, runtimes, measured };
    };
    let exit = r.ended();
    let log_path = lock(&r.log).clone();
    if let Some(code) = exit
        && code != 0
        && !r.stopped
        && !r.noted
    {
        r.noted = true;
        note_crash(&run_name, code, log_path.as_deref());
    }
    if exit.is_none()
        && let Some(home) = playtime::dir()
    {
        playtime::upkeep(&home, log_path.as_deref(), playtime::now());
        if let Some(game) = playtime::watched_game(&home) {
            track_own_launcher(&state, &home, &game);
        }
    }
    let misfit = if exit.is_some() { run_misfit(&state, r, &run_name) } else { None };
    let log = shown(log_path);
    let stopped = r.stopped;
    let run_name = runtimes::shown_run(&run_name);
    let measured = state.measured.load(Ordering::Acquire);
    Poll { lines, next, running: exit.is_none(), pid: Some(r.pid), exit, stopped, misfit, log, run_name, update, runtimes, measured }
}

/// A build with its own launcher: its session and recording end when the game program closes, and a new
/// recording waits for the next game.
fn track_own_launcher(state: &State, home: &Path, game: &str) {
    let seen = || playtime::read_open(home).is_some_and(|open| open.seen);
    let was = seen();
    match playtime::track_game(home, playtime::program_running(game), playtime::now()) {
        Ok(done) => {
            if was && !seen() {
                end_recording(state, home, done, None);
                if lock(&state.choices).measure_fps() {
                    start_recording(state, home, Path::new(game), Path::new(game));
                }
            }
        }
        Err(e) => lock(&state.lines).push(failed("line.session.lost", e)),
    }
}

/// An added build's run that ended within seconds with a usage text (WYc): its start command does not fit.
/// Writes what it printed and a hint to the log, once per run; gives the build's id so the page opens the
/// Runtimes page at its card.
fn run_misfit(state: &State, r: &mut launch::Run, label: &str) -> Option<String> {
    let lasted = r.lasted_settled().filter(|_| !r.misfit_checked)?;
    r.misfit_checked = true;
    let id = added::id_of(label);
    let entry = added::find(&id).filter(|_| added::launcher_exe(&id).is_none())?;
    let (output, _) = lock(&state.lines).since(r.output_from);
    let shown = launch::misfit_output(lasted, r.stopped, &output)?;
    let mut lines = lock(&state.lines);
    lines.push(lang::trf("run.misfit", &[("name", &entry.repo), ("secs", &lasted.as_secs())]));
    for line in shown {
        lines.push(format!("    {line}"));
    }
    lines.push(lang::tr("run.misfit.fix"));
    Some(id)
}

/// A run ended with an error: one line in `crashes.log` for the Crash page (`-1` stays a code too).
fn note_crash(run_name: &str, code: i32, log: Option<&Path>) {
    let Some(dir) = launch::logs_dir() else { return };
    let log = log.and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if let Err(e) = crash::record(&dir, playtime::now(), run_name, code as u32, &log) {
        log_line(&e);
    }
}

/// The Crash page: the newest crashes (the first is the last one) and the common problems.
#[derive(Serialize)]
struct CrashPage {
    last: Option<crash::Crash>,
    recent: Vec<crash::Crash>,
    problems: Vec<crash::Problem>,
}

#[tauri::command]
fn crash_info() -> CrashPage {
    let mut recent = launch::logs_dir().map(|dir| crash::recent(&dir, 10)).unwrap_or_default();
    for crash in &mut recent {
        crash.run = runtimes::shown_run(&crash.run); // crashes.log keeps the English name
    }
    CrashPage { last: recent.first().cloned(), recent, problems: crash::problems() }
}

/// What an exit code the player typed means.
#[tauri::command]
fn crash_lookup(code: String) -> Result<crash::Meaning, String> {
    crash::parse_code(&code).map(crash::meaning)
}

/// VISE and Kira's mods of runtime `id` as two report lines' content (English: the report is for whoever fixes the bug).
fn report_mods(id: &str) -> (String, Vec<String>) {
    let Ok(target) = vise_target(id) else { return ("VISE: the chosen build is not installed".into(), Vec::new()) }; // i18n: report
    let vise = match vise::installed(&target) {
        Some(v) => format!("VISE {}, {}", v.version.as_deref().unwrap_or("version not known"), if v.enabled { "on" } else { "off" }), // i18n: report
        None => "VISE not installed".to_owned(), // i18n: report
    };
    let mods = mods_view(id)
        .map(|view| {
            view.mods
                .into_iter()
                .filter(|m| m.state.installed)
                .map(|m| {
                    let version = m.state.version.as_deref().unwrap_or("?");
                    format!("{} {version}{}", m.entry.id, if m.state.enabled { "" } else { " (off)" })
                })
                .collect()
        })
        .unwrap_or_default();
    (vise, mods)
}

/// "Copy error report": the text for a bug report, without the Windows user name.
#[tauri::command]
async fn crash_report(state: tauri::State<'_, State>) -> Result<String, String> {
    let (game, runtime) = {
        let choices = lock(&state.choices);
        (choices.game(), choices.runtime().to_owned())
    };
    let run_name = lock(&state.run_name).clone();
    let log = lock(&state.lines).since(0).0;
    tauri::async_runtime::spawn_blocking(move || {
        let last = launch::logs_dir().and_then(|dir| crash::recent(&dir, 1).into_iter().next());
        // The report is for whoever fixes the bug: its PC lines stay English.
        let pc = lang::english(|| tools::pc_check(&game)).map(|r| report_pc(&r)).unwrap_or_else(|e| vec![e]);
        let (vise, mods) = report_mods(&runtime);
        let build = last.as_ref().map(|c| c.run.clone()).filter(|r| !r.is_empty()).unwrap_or(run_name);
        let build = if build.is_empty() { runtime } else { build };
        crash::report(&crash::ReportInput {
            version: env!("CARGO_PKG_VERSION"),
            build: &build,
            last: last.as_ref(),
            pc: &pc,
            vise: &vise,
            mods: &mods,
            log: &log,
            user: &std::env::var("USERNAME").unwrap_or_default(),
        })
    })
    .await
    .map_err(|e| failed("err.report", e))
}

/// The PC lines of the error report: CPU, card, memory, Windows and pagefile details, and what the PC check warns about.
fn report_pc(report: &tools::Report) -> Vec<String> {
    let groups = ["cpu.", "gpu.", "ram.", "win.", "page."];
    let details = report.details.iter().filter(|d| groups.iter().any(|g| d.id.starts_with(g)));
    let mut lines: Vec<String> = details.map(|d| format!("{}: {}", d.title, d.detail)).collect();
    for check in report.checks.iter().filter(|c| c.verdict == "warn" || c.verdict == "bad") {
        lines.push(format!("PC check ({}): {}. {}", check.verdict, check.title, check.detail)); // i18n: report
    }
    lines
}

/// The launcher's own log `%LOCALAPPDATA%\kira\logs\launcher.log`: start, normal end and any panic
/// with its place in the code (the window has no console, so a panic left no trace before 1.0.0).
fn launcher_log() -> Option<PathBuf> {
    Some(config::data_home()?.join("logs").join("launcher.log"))
}

fn log_line(text: &str) {
    use std::io::Write;
    let Some(path) = launcher_log() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let line = format!("{} UTC  {text}\n", profiles::stamp());
    // Best effort: a log that cannot be written must not stop the launcher.
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = file.write_all(line.as_bytes());
    }
}

/// Starts the log (a log over 1 MB starts again) and writes every panic into it.
fn start_log() {
    if let Some(path) = launcher_log()
        && std::fs::metadata(&path).is_ok_and(|m| m.len() > 1 << 20)
    {
        let _ = std::fs::remove_file(&path);
    }
    log_line(&format!("Kira Launcher {} started (process {})", env!("CARGO_PKG_VERSION"), std::process::id()));
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current().name().unwrap_or("unnamed").to_owned();
        log_line(&format!("PANIC in thread {thread}: {info}"));
        default(info);
    }));
}

fn main() {
    start_log();
    update::remove_old_files();
    let mut choices = config::load_choices();
    lang::set_current(&choices.language());
    let whats_new = choices.whats_new_at_start(env!("CARGO_PKG_VERSION"));
    if whats_new == config::WhatsNew::Remember {
        note_whats_new_seen(&mut choices);
    }
    let state = State {
        lines: Arc::default(),
        run: Mutex::default(),
        run_name: Mutex::default(),
        run_first: Mutex::default(),
        runtimes: runtimes::shared(&choices),
        choices: Arc::new(Mutex::new(choices)),
        presets: config::load_presets(config::presets_file()),
        update: update::Shared::default(),
        datamove: datamove::Shared::default(),
        measured: Arc::default(),
    };
    update::check(&state.update, false);
    restore_vise(&state); // Kira was closed during a run without mods
    follow_profile(&state); // Kira's data folder may have moved since the links were made
    let app = tauri::Builder::default()
        .manage(state)
        .setup(move |app| {
            use tauri::Manager;
            if lock(&app.state::<State>().choices).needs_setup() {
                let app = app.handle().clone();
                // Not on the main thread: building a window there blocks on Windows.
                std::thread::spawn(move || {
                    if let Err(e) = setup::open(&app) {
                        log_line(&e);
                    }
                });
            } else if whats_new == config::WhatsNew::Open {
                // The first start after an update: the notes open once (closing the window counts as seen).
                let app = app.handle().clone();
                std::thread::spawn(move || {
                    if let Err(e) = show_changelog(&app) {
                        log_line(&e);
                    }
                });
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // The changelog, console and setup windows never outlive the launcher's own window.
            use tauri::Manager;
            if !matches!(event, tauri::WindowEvent::Destroyed) {
                return;
            }
            if window.label() == "main" {
                window.app_handle().exit(0);
            } else if window.label() == setup::LABEL {
                setup_closed(window.app_handle());
            } else if window.label() == "changelog" {
                changelog_closed(window.app_handle());
            }
        })
        .invoke_handler(tauri::generate_handler![
            info,
            set_language,
            set_hide_while_playing,
            set_whats_new_after_update,
            set_console_window,
            console_lines,
            show_kira,
            set_preset,
            set_runtime,
            set_console,
            check_runtimes,
            set_runtime_build,
            set_test_releases,
            install_runtime,
            install_runtime_file,
            install_zip_runtime,
            remove_runtime,
            add_preview,
            add_link_preview,
            build_fork,
            add_build,
            save_start,
            set_own_launcher,
            cnf_settings,
            save_cnf_settings,
            undo_cnf_settings,
            analyze_cnf_settings,
            apply_analysis,
            keys_page,
            save_keys,
            undo_keys,
            save_profiles,
            set_profile,
            new_profile,
            copy_profile,
            rename_profile,
            delete_profile,
            open_profile,
            pick_library,
            open_library,
            load_save_zip,
            save_to_library,
            runtime_icon,
            find_games,
            check_game,
            set_game,
            choose_game,
            open_setup,
            setup_done,
            runtime_states,
            choose_data_folder,
            data_move_plan,
            move_data,
            data_move_state,
            pick_game,
            pick_sound,
            own_sound_name,
            own_sound,
            clear_sound,
            build_tools_size,
            remove_build_tools,
            open_folder,
            open_runtime_folder,
            pc_check,
            pc_live,
            save_dxdiag,
            portwatch,
            buildwatch,
            servers,
            join_server,
            open_link,
            changelog,
            update_feed,
            open_changelog,
            open_release,
            check_update,
            install_update,
            playtime_summary,
            set_playtime,
            fps_state,
            set_measure_fps,
            download_presentmon,
            set_fps_permission,
            crash_info,
            crash_lookup,
            crash_report,
            vise_info,
            set_vise,
            vise_newest,
            install_vise,
            remove_vise,
            vise_log,
            open_vise_folder,
            mods_list,
            mods_newest,
            install_mod,
            set_mod,
            remove_mod,
            play_without_mods,
            play,
            stop,
            poll
        ])
        .build(tauri::generate_context!());
    let app = match app {
        Ok(app) => app,
        Err(e) => {
            log_line(&format!("Could not start: {e}"));
            eprintln!("Kira Launcher could not start: {e}");
            std::process::exit(1);
        }
    };
    app.run(|_, event| {
        if let tauri::RunEvent::Exit = event {
            log_line("Kira Launcher closed normally");
        }
    });
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    #[test]
    fn window_titles_come_from_the_language_files() {
        for (label, key) in super::TITLES {
            assert_ne!(super::lang::tr(key), key, "the {label} window's title {key} is not in en.json");
        }
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// The command names inside `generate_handler![...]` of this file.
    fn registered() -> Vec<String> {
        let text = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("main.rs"));
        let start = text.find("generate_handler![").expect("generate_handler! in main.rs") + "generate_handler![".len();
        let end = start + text[start..].find(']').expect("end of generate_handler!");
        text[start..end].split(',').map(|c| c.trim().to_owned()).filter(|c| !c.is_empty()).collect()
    }

    /// The method names of demo.js' `HANDLERS` object (`    name(` or `    async name(`).
    fn demo_handlers() -> Vec<String> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        // Private repository: launcher\public\docs\demo; the public copy has public\ at its root.
        let file = [root.join("public/docs/demo/demo.js"), root.join("docs/demo/demo.js")]
            .into_iter()
            .find(|p| p.is_file())
            .expect("demo.js of the website demo");
        let text = read(&file);
        let start = text.find("const HANDLERS = {").expect("HANDLERS in demo.js");
        let end = start + text[start..].find("\n  };").expect("end of HANDLERS");
        text[start..end]
            .lines()
            .filter(|l| l.starts_with("    ") && !l.starts_with("     ") && l.trim_end().ends_with('{'))
            .filter_map(|l| {
                let name = l.trim().trim_start_matches("async ");
                let name = &name[..name.find('(')?];
                name.chars().all(|c| c.is_ascii_lowercase() || c == '_').then(|| name.to_owned())
            })
            .collect()
    }

    /// The command names app.js, changelog.js, console.js and setup.js pass as text to `invoke`, `act` or `profAct`.
    fn page_calls() -> Vec<String> {
        let mut found = Vec::new();
        for script in ["app.js", "changelog.js", "console.js", "datafolder.js", "fps.js", "keys.js", "servers.js", "setup.js"] {
            let text = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("ui").join(script));
            for call in ["invoke('", "act('", "profAct('", "send('"] {
                for (at, _) in text.match_indices(call) {
                    let rest = &text[at + call.len()..];
                    if let Some(end) = rest.find('\'') {
                        found.push(rest[..end].to_owned());
                    }
                }
            }
        }
        found.sort();
        found.dedup();
        found
    }

    #[test]
    fn added_build_runs_are_named_by_their_repository() {
        let entry = super::added::Added { repo: "kira-test/crash".into(), ..Default::default() };
        assert_eq!(super::run_label(Some(entry), "Added build"), "kira-test/crash");
        assert_eq!(super::run_label(None, "CNF AMD optimized"), "CNF AMD optimized");
    }

    #[test]
    fn demo_answers_every_command() {
        let commands = registered();
        assert!(commands.len() > 40, "{commands:?}");
        let demo = demo_handlers();
        let missing: Vec<_> = commands.iter().filter(|c| !demo.contains(c)).collect();
        assert!(missing.is_empty(), "demo.js has no answer for {missing:?}");
        let stale: Vec<_> = demo.iter().filter(|d| !commands.contains(d)).collect();
        assert!(stale.is_empty(), "demo.js answers commands the launcher no longer has: {stale:?}");
        let calls = page_calls();
        assert!(calls.len() > 30, "{calls:?}");
        let unknown: Vec<_> = calls.iter().filter(|c| !commands.contains(c)).collect();
        assert!(unknown.is_empty(), "app.js calls commands the launcher does not register: {unknown:?}");
    }

    // LG1: CNF keeps CNF Original; LarpCity is its own sidebar entry with LarpCity and
    // AMD optimized, and its own card list on the Runtimes page. The runtime ids stay, so saved choices keep working.
    #[test]
    fn larpcity_has_its_own_sidebar_entry() {
        let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
        let app = read(&ui.join("app.js"));
        assert!(app.contains("{ id: 'cnf-group', name: 'CNF', members: ['cnf'],"), "CNF holds CNF Original only");
        assert!(
            app.contains("{ id: 'larp-group', name: 'LarpCity', members: ['larp', 'larp-neo', 'cnf-amd'],"),
            "LarpCity holds LarpCity, LarpCity Neo (NEO1) and AMD optimized"
        );
        assert!(app.contains("const CARD_LIST = { cnf: 'cnf-cards', larp: 'larp-cards', 'larp-neo': 'larp-cards', 'cnf-amd': 'larp-cards' };"));
        let page = read(&ui.join("index.html"));
        assert!(page.contains(r#"id="cnf-cards""#) && page.contains(r#"id="larp-cards""#));
        let cnf = page.find(r#"id="cnf-cards""#).unwrap();
        assert!(cnf < page.find(r#"id="larp-cards""#).unwrap(), "CNF comes first on the Runtimes page");
    }

    // NEO1: LarpCity Neo starts as CNF AMD does (its package's launch.ps1), shares the save profiles and is
    // marked experimental; it has no settings page of Kira's (its options.ini has other keys).
    #[test]
    fn larpcity_neo_starts_like_a_package_and_is_marked_experimental() {
        assert!(super::SAVE_BUILDS.iter().any(|(id, _)| *id == "larp-neo"), "Neo uses the save profiles");
        assert!(!super::SETTINGS_BUILDS.contains(&"larp-neo"), "no settings page for Neo yet");
        let app = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("ui").join("app.js"));
        assert!(app.contains("const EXPERIMENTAL = ['larp-neo'];"));
        assert!(app.contains("const SETTINGS_IDS = ['cnf', 'larp', 'cnf-amd', 'darner'];"));
        let main = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("main.rs"));
        assert!(main.contains(r#""larp-neo" => package_start("larp-neo", "LarpCity Neo", lang::tr("run.note.neo"), game, series_s),"#));
        assert!(crate::lang::english(|| crate::lang::tr("run.note.neo")).contains("experimental"));
    }
}
