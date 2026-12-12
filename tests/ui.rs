//! Integration tests: compiled as a separate crate that only sees the public
//! API of `learning_rust`.
//!
//! `egui_kittest` runs the UI headlessly and exposes it through the AccessKit
//! accessibility tree, so we can query widgets by their label without needing
//! a display or a GPU.

use egui_kittest::{Harness, kittest::Queryable};
use learning_rust::HelloApp;

/// Runs the app exactly as `eframe` would in a real window, which exercises
/// the `eframe::App` implementation and not just `HelloApp::show`.
#[test]
fn app_shows_hello_world() {
    let harness = Harness::new_eframe(|_creation_context| HelloApp::default());

    harness.get_by_label("hello world!");
}

#[test]
fn shows_hello_world() {
    let app = HelloApp::default();
    let harness = Harness::new_ui(|ui| app.show(ui));

    // `get_by_label` panics (failing the test) if no node has this label.
    harness.get_by_label("hello world!");
}

#[test]
fn shows_custom_greeting() {
    let app = HelloApp::new("hallo Welt!");
    let harness = Harness::new_ui(|ui| app.show(ui));

    harness.get_by_label("hallo Welt!");
    assert!(harness.query_by_label("hello world!").is_none());
}
