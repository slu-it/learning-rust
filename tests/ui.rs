//! Integration tests: compiled as a separate crate that only sees the public
//! API of `learning_rust`.
//!
//! `egui_kittest` runs the UI headlessly and exposes it through the AccessKit
//! accessibility tree, so we can query widgets by their label without needing
//! a display or a GPU.

use egui_kittest::{Harness, kittest::Queryable};
use learning_rust::HelloApp;

/// The accessible name of the text field, taken from the label next to it.
const NAME_FIELD: &str = "Your name:";

/// Runs the app exactly as `eframe` would in a real window, which exercises
/// the `eframe::App` implementation and not just `HelloApp::show`.
#[test]
fn app_greets_the_world_by_default() {
    let harness = Harness::new_eframe(|_creation_context| HelloApp::default());

    // `get_by_label` panics (failing the test) if no node has this label.
    harness.get_by_label("Hello, World!");
    harness.get_by_label(NAME_FIELD);
}

#[test]
fn greets_the_initial_name() {
    // `new_ui_state` hands the app to the closure mutably on every frame,
    // which `show(&mut self, ..)` needs to write typed text into the state.
    let harness = Harness::new_ui_state(
        |ui, app: &mut HelloApp| app.show(ui),
        HelloApp::new("Ferris"),
    );

    harness.get_by_label("Hello, Ferris!");
    assert!(harness.query_by_label("Hello, World!").is_none());
}

#[test]
fn greeting_updates_while_typing() {
    let mut harness =
        Harness::new_ui_state(|ui, app: &mut HelloApp| app.show(ui), HelloApp::default());

    harness.get_by_label(NAME_FIELD).focus();
    harness.run();

    harness.get_by_label(NAME_FIELD).type_text("Fer");
    harness.run();
    harness.get_by_label("Hello, Fer!");

    harness.get_by_label(NAME_FIELD).type_text("ris");
    harness.run();
    harness.get_by_label("Hello, Ferris!");

    // The state is updated too, not just what is drawn.
    assert_eq!(harness.state().name(), "Ferris");
}
