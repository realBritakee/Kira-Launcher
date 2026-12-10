//! "Hide Kira while the game runs" (Z1): Kira's window goes to a tray icon after a start and comes back when
//! the game ends. Only a window Kira hid itself is brought back to the front, so a window the player opened
//! from the tray is left as it is.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

/// The tray icon's id; there is at most one, for the running game.
const TRAY: &str = "kira-run";

/// Kira hid its window for the running game and the player has not brought it back yet.
static HIDDEN: AtomicBool = AtomicBool::new(false);

/// The tray menu's handler is registered. Tauri keeps a menu handler for the whole app, also after its tray
/// icon is removed, so one per run would answer each click once per earlier run (5 consoles after 5 runs).
static MENU_HANDLED: AtomicBool = AtomicBool::new(false);

/// What a tray menu entry does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Show,
    Console,
    Stop,
    Quit,
}

/// The tray menu: entry id, text and action, in the order shown.
const MENU: [(&str, &str, Action); 4] = [
    ("show", "Show Kira", Action::Show),
    ("console", "Show console", Action::Console),
    ("stop", "Stop the game", Action::Stop),
    ("quit", "Quit Kira", Action::Quit),
];

/// What the tray asks of the launcher: whether the game still runs, stop it, open the console window.
pub struct Hooks {
    pub running: fn(&AppHandle) -> bool,
    pub stop: fn(&AppHandle),
    pub console: fn(&AppHandle),
}

/// The action of the menu entry with this id.
pub fn action(id: &str) -> Option<Action> {
    MENU.iter().find(|(i, _, _)| *i == id).map(|(_, _, a)| *a)
}

/// The game ended: whether Kira's window comes back to the front (only when Kira hid it and it is still hidden).
fn take_hidden() -> bool {
    HIDDEN.swap(false, Ordering::SeqCst)
}

/// Whether the menu handler still has to be registered: true once per Kira process.
fn first_menu_handler() -> bool {
    !MENU_HANDLED.swap(true, Ordering::SeqCst)
}

fn text(e: tauri::Error) -> String {
    format!("The tray icon could not be made: {e}")
}

/// Shows Kira's main window in front; the player has it now, so the game's end leaves it alone.
pub fn show_window(app: &AppHandle) {
    HIDDEN.store(false, Ordering::SeqCst);
    let Some(window) = app.get_webview_window("main") else { return };
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
}

/// Called on the main thread right after a successful start. The tray icon is made first: when that fails the
/// window stays, so the player never loses it.
pub fn hide_for_run(app: &AppHandle, label: &str, hooks: Hooks) -> Result<(), String> {
    let Hooks { running, stop, console } = hooks;
    drop(app.remove_tray_by_id(TRAY)); // one left by an earlier run
    let mut items = Vec::new();
    for (id, name, _) in MENU {
        items.push(MenuItem::with_id(app, id, name, true, None::<&str>).map_err(text)?);
    }
    let refs: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = items.iter().map(|i| i as _).collect();
    let menu = Menu::with_items(app, &refs).map_err(text)?;
    if first_menu_handler() {
        app.on_menu_event(move |app, event| match action(event.id().as_ref()) {
            Some(Action::Show) => show_window(app),
            Some(Action::Console) => console(app),
            Some(Action::Stop) => stop(app),
            Some(Action::Quit) => app.exit(0),
            None => {}
        });
    }
    let mut builder = TrayIconBuilder::with_id(TRAY)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip(format!("Kira: {label} is running"))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app).map_err(text)?;
    let window = app.get_webview_window("main").ok_or("Kira's window was not found.")?;
    window.hide().map_err(|e| format!("Kira's window could not be hidden: {e}"))?;
    HIDDEN.store(true, Ordering::SeqCst);
    let app = app.clone();
    std::thread::spawn(move || {
        while running(&app) {
            std::thread::sleep(Duration::from_secs(1));
        }
        let main = app.clone();
        // The tray icon belongs to the main thread, so it is removed there.
        let _ = app.run_on_main_thread(move || {
            drop(main.remove_tray_by_id(TRAY));
            if take_hidden() {
                show_window(&main);
            }
        });
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_entries_have_their_actions() {
        assert_eq!(action("show"), Some(Action::Show));
        assert_eq!(action("console"), Some(Action::Console));
        assert_eq!(action("stop"), Some(Action::Stop));
        assert_eq!(action("quit"), Some(Action::Quit));
        assert_eq!(action("other"), None);
    }

    #[test]
    fn only_a_window_kira_hid_comes_back() {
        HIDDEN.store(true, Ordering::SeqCst);
        assert!(take_hidden(), "Kira hid it: the game's end brings it back");
        assert!(!take_hidden(), "brought back once, never twice");
        HIDDEN.store(true, Ordering::SeqCst);
        HIDDEN.store(false, Ordering::SeqCst); // what "Show Kira" does
        assert!(!take_hidden(), "the player opened it from the tray: left as it is");
    }

    #[test]
    fn one_menu_handler_for_all_runs() {
        MENU_HANDLED.store(false, Ordering::SeqCst);
        assert!(first_menu_handler(), "the first run registers it");
        assert!(!first_menu_handler(), "later runs add none, so a click is answered once");
        assert!(!first_menu_handler());
    }
}
