//! A minimal desktop GUI application built with [`eframe`] / [`egui`](eframe::egui).
//!
//! The crate is split into a library (this file and its modules) and a thin
//! binary (`src/main.rs`). Integration tests in `tests/` can only use the
//! library's public API, just like any other consumer of the crate.

mod app;

pub use app::HelloApp;

/// Machine-readable application id.
///
/// eframe uses it as the Wayland `app_id` (which desktop environments match
/// against `.desktop` files) and as the directory name for persisted state.
pub const APP_ID: &str = "learning-rust";

/// Human-readable title shown in the window's title bar.
pub const WINDOW_TITLE: &str = "Learning Rust";

/// Opens the application window and runs the event loop until it is closed.
///
/// # Errors
///
/// Returns an error if the native window or its graphics context cannot be
/// created, e.g. when no display server is available.
pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(WINDOW_TITLE)
            .with_inner_size([400.0, 200.0]),
        ..Default::default()
    };

    // The first argument is eframe's "app name". It doubles as the default
    // window title and app id, which is why the title is set explicitly above.
    eframe::run_native(
        APP_ID,
        options,
        Box::new(|_creation_context| Ok(Box::new(HelloApp::default()))),
    )
}
