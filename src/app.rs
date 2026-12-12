//! The application state and how it is drawn.

use eframe::egui;

/// Who is greeted while the name field is empty.
const DEFAULT_NAME: &str = "World";

/// The application: holds all state the UI needs to render itself.
///
/// Only the name the user typed is stored. The greeting is derived from it
/// whenever it is needed, so the two can never get out of sync.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HelloApp {
    name: String,
}

impl HelloApp {
    /// Creates an app whose name field starts out with the given text.
    ///
    /// Accepting `impl Into<String>` lets callers pass a `&str` or a `String`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    /// Returns the current content of the name field, exactly as typed.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the greeting for the current name.
    ///
    /// Surrounding whitespace is ignored. A blank name greets the whole world.
    ///
    /// # Examples
    ///
    /// ```
    /// use learning_rust::HelloApp;
    ///
    /// assert_eq!(HelloApp::new(" Ferris ").greeting(), "Hello, Ferris!");
    /// assert_eq!(HelloApp::default().greeting(), "Hello, World!");
    /// ```
    #[must_use]
    pub fn greeting(&self) -> String {
        let name = self.name.trim();
        let name = if name.is_empty() { DEFAULT_NAME } else { name };
        format!("Hello, {name}!")
    }

    /// Draws the app's content into the given [`egui::Ui`].
    ///
    /// egui is an *immediate mode* GUI: this runs every frame and rebuilds the
    /// whole UI from the current state. The text field writes keystrokes
    /// straight into `self.name` (hence `&mut self`), and the heading below it
    /// reads the new name in the same frame. That is all "live updating" takes.
    ///
    /// This is separate from [`eframe::App::ui`] so that tests can render the
    /// content without a native window (see `tests/ui.rs`).
    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            let label = ui.label("Your name:");
            ui.add(egui::TextEdit::singleline(&mut self.name).hint_text(DEFAULT_NAME))
                // Names the field after the label, for screen readers and tests.
                .labelled_by(label.id);

            ui.add_space(16.0);
            ui.heading(self.greeting());
        });
    }
}

impl eframe::App for HelloApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| self.show(ui));
    }
}

// Unit tests live next to the code they test and may access private items
// (such as the `name` field). `#[cfg(test)]` excludes them from normal builds.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stores_the_given_name() {
        // Reads the private `name` field directly, which only code inside
        // this module (including its child `tests` module) is allowed to do.
        assert_eq!(HelloApp::new("Ferris").name, "Ferris");
    }

    #[test]
    fn new_accepts_str_and_string() {
        assert_eq!(HelloApp::new("hi"), HelloApp::new(String::from("hi")));
    }

    #[test]
    fn greets_the_given_name() {
        assert_eq!(HelloApp::new("Ferris").greeting(), "Hello, Ferris!");
    }

    #[test]
    fn ignores_surrounding_whitespace() {
        assert_eq!(HelloApp::new("  Ferris\t").greeting(), "Hello, Ferris!");
    }

    #[test]
    fn greets_the_world_when_name_is_blank() {
        for blank in ["", " ", "\t\n"] {
            assert_eq!(HelloApp::new(blank).greeting(), "Hello, World!");
        }
    }
}
