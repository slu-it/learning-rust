//! Binary entry point.
//!
//! Kept deliberately thin: all real code lives in the library crate
//! (`src/lib.rs`), where it can be reused and tested.

fn main() -> eframe::Result {
    learning_rust::run()
}
