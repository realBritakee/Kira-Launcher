//! "Show a small console while playing" (Z1b): a small second window with the run's lines (Kira's own and the
//! game log's) that closes by itself a few seconds after the game ends. It is a normal window, never on top of the game.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Manager};

/// The console window's label (also its capability's window).
pub const LABEL: &str = "console";

/// A thread already waits for the running game's end to close the console.
static WATCHING: AtomicBool = AtomicBool::new(false);

/// Whether a new watcher is needed: false while one already waits, so reopening the console adds none.
fn start_watching() -> bool {
    !WATCHING.swap(true, Ordering::SeqCst)
}

/// How long the console stays open after the game ended, so its last lines and "has ended" are seen
/// (the page asks for new lines once a second).
const LINGER: Duration = Duration::from_secs(3);

/// Returns once the game has ended and stayed ended for `linger`; a run started meanwhile keeps it waiting.
fn wait_for_end(running: impl Fn() -> bool, tick: Duration, linger: Duration) {
    loop {
        while running() {
            std::thread::sleep(tick);
        }
        std::thread::sleep(linger);
        if !running() {
            return;
        }
    }
}

fn shown(e: tauri::Error) -> String {
    crate::lang::trf("err.console.open", &[("error", &e)])
}

/// Opens the console (an open one comes to the front) and closes it when `running` says the game ended.
/// Never call it on the main thread: building a window there blocks on Windows.
pub fn open(app: &AppHandle, running: fn(&AppHandle) -> bool) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.show();
        let _ = window.unminimize();
        window.set_focus().map_err(shown)?;
    } else {
        tauri::WebviewWindowBuilder::new(app, LABEL, tauri::WebviewUrl::App("console.html".into()))
            .title(crate::lang::tr("win.title.console"))
            .inner_size(560.0, 320.0)
            .min_inner_size(380.0, 200.0)
            // No Windows frame: Kira's own buttons in the top row (console.html), as the other windows.
            .decorations(false)
            .shadow(true)
            .theme(Some(tauri::Theme::Dark))
            .background_color(tauri::window::Color(0x0E, 0x0F, 0x11, 0xFF))
            .build()
            .map_err(shown)?;
    }
    if start_watching() {
        let app = app.clone();
        std::thread::spawn(move || {
            wait_for_end(|| running(&app), Duration::from_secs(1), LINGER);
            WATCHING.store(false, Ordering::SeqCst);
            if let Some(window) = app.get_webview_window(LABEL) {
                let _ = window.close();
            }
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_watcher_per_run() {
        WATCHING.store(false, Ordering::SeqCst);
        assert!(start_watching(), "the first console of a run gets a watcher");
        assert!(!start_watching(), "reopening the console adds no second one");
        WATCHING.store(false, Ordering::SeqCst); // what the watcher does when the game ends
        assert!(start_watching(), "the next run gets its own");
        WATCHING.store(false, Ordering::SeqCst);
    }

    #[test]
    fn waits_out_the_linger_and_a_new_run_in_it() {
        use std::cell::Cell;
        // running answers: run 1 (2 checks), ended, new run started within the linger (1 check), ended for good
        let answers = [true, true, false, true, true, false, false];
        let asked = Cell::new(0);
        let running = || {
            let i = asked.get();
            asked.set(i + 1);
            answers.get(i).copied().unwrap_or(false)
        };
        wait_for_end(running, Duration::ZERO, Duration::ZERO);
        assert_eq!(asked.get(), answers.len(), "the console closes only after the second run ended");
    }
}
