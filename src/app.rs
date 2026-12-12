//! The application state and how it is drawn.

use eframe::egui;

/// The application: holds all state the UI needs to render itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelloApp {
    greeting: String,
}

impl HelloApp {
    /// Creates an app that shows the given greeting.
    ///
    /// Accepting `impl Into<String>` lets callers pass a `&str` or a `String`.
    #[must_use]
    pub fn new(greeting: impl Into<String>) -> Self {
        Self {
            greeting: greeting.into(),
        }
    }

    /// Returns the greeting displayed in the window.
    ///
    /// # Examples
    ///
    /// ```
    /// use learning_rust::HelloApp;
    ///
    /// let app = HelloApp::default();
    /// assert_eq!(app.greeting(), "hello world!");
    /// ```
    #[must_use]
    pub fn greeting(&self) -> &str {
        &self.greeting
    }

    /// Draws the app's content into the given [`egui::Ui`].
    ///
    /// This is separate from [`eframe::App::ui`] so that tests can render the
    /// content without a native window (see `tests/ui.rs`).
    pub fn show(&self, ui: &mut egui::Ui) {
        ui.centered_and_justified(|ui| {
            ui.heading(&self.greeting);
        });
    }
}

impl Default for HelloApp {
    fn default() -> Self {
        Self::new("hello world!")
    }
}

impl eframe::App for HelloApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| self.show(ui));
    }
}

// Unit tests live next to the code they test and may access private items
// (such as the `greeting` field). `#[cfg(test)]` excludes them from normal builds.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stores_the_given_greeting() {
        // Reads the private `greeting` field directly, which only code inside
        // this module (including its child `tests` module) is allowed to do.
        assert_eq!(HelloApp::new("hallo Welt!").greeting, "hallo Welt!");
    }

    #[test]
    fn new_accepts_str_and_string() {
        assert_eq!(HelloApp::new("hi"), HelloApp::new(String::from("hi")));
    }
}
