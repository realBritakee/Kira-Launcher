//! The first-start setup window: Game, PC, Runtime and Options, one screen each with Back / Next,
//! and "Done" on the last. It opens at the first start and at every start while the saved game file is missing
//! (`config::Choices::needs_setup`), and from Settings > Launcher > "Run setup again".

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const LABEL: &str = "setup";
/// Sent to the main window when the setup window closed: it reads the game and runtime again.
pub const CLOSED: &str = "setup-closed";

fn shown(e: tauri::Error) -> String {
    crate::lang::trf("err.setup.open", &[("error", &e)])
}

/// Opens the setup window in front of the launcher's window (an open one comes to the front).
/// Never call it on the main thread: building a window there blocks on Windows.
pub fn open(app: &AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.unminimize();
        return window.set_focus().map_err(shown);
    }
    let mut builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("setup.html".into()))
        .title(crate::lang::tr("setup.title"))
        .inner_size(560.0, 640.0)
        .min_inner_size(440.0, 520.0)
        .center()
        // No Windows frame: Kira's own title bar with minimise and close (setup.html), as the main window.
        .decorations(false)
        .shadow(true)
        .theme(Some(tauri::Theme::Dark))
        .background_color(tauri::window::Color(0x16, 0x17, 0x1A, 0xFF));
    // Owned by the launcher's window: always above it, and closed with it.
    if let Some(main) = app.get_webview_window("main") {
        builder = builder.parent(&main).map_err(shown)?;
    }
    builder.build().map(|_| ()).map_err(shown)
}

/// Closes the setup window ("Done"); closing it marks the setup as seen (main.rs `setup_closed`).
pub fn close(app: &AppHandle) -> Result<(), String> {
    match app.get_webview_window(LABEL) {
        Some(window) => window.close().map_err(|e| crate::lang::trf("err.setup.close", &[("error", &e)])),
        None => Ok(()),
    }
}
