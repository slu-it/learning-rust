# learning-rust

A small desktop GUI app, built with [egui](https://github.com/emilk/egui) / `eframe`, for learning idiomatic Rust. It opens a window with a name field and greets whoever you type in, e.g. **Hello, Ferris!**, updating as you type. With the field empty it says **Hello, World!**.

## Quick start

```sh
./local-dev.sh         # build (debug) and start the app (same as `cargo run`)
./local-dev.sh watch   # rebuild and restart the app on every code change
cargo test             # unit, integration and doc tests
cargo clippy --all-targets -- -D warnings   # lints
cargo fmt              # format the code
cargo build --release  # optimized binary in target/release/learning-rust
cargo doc --open       # browse the API docs of this crate and its dependencies
```

Watch mode needs [watchexec](https://github.com/watchexec/watchexec): `brew install watchexec` or `cargo install --locked watchexec-cli`. Rust compiles to native code, so there is no built-in hot reload as in web development. Restarting on save is the usual workflow, and with an incremental debug build it takes a few seconds. The app restarts with fresh state, so the name you typed is gone after a change.

You need [rustup](https://rustup.rs). The first `cargo` command in this directory installs the toolchain that `rust-toolchain.toml` pins.

## Project tour

| Path | Purpose |
| --- | --- |
| `Cargo.toml` | The package *manifest*: metadata, dependencies, lint levels and build profiles. |
| `Cargo.lock` | Exact versions of every dependency. Applications commit it so builds are reproducible. |
| `rust-toolchain.toml` | Pins the compiler version and components (clippy, rustfmt) for everyone, CI included. |
| `src/main.rs` | The **binary crate**: a thin `main` that calls into the library. |
| `src/lib.rs` | The **library crate** root: declares modules (`mod app;`), re-exports the public API (`pub use`) and holds `run()`. |
| `src/app.rs` | The `HelloApp` type: its state, how it draws itself and its unit tests. |
| `tests/ui.rs` | Integration tests that drive the UI headlessly. |
| `local-dev.sh` | Starts the app from source, optionally restarting it on every code change. |
| `packaging/macos/` | `Info.plist` template and `build-dmg.sh`, which wrap the binary in a macOS `.app` inside a `.dmg`. |
| `.github/workflows/ci.yml` | CI: fmt, clippy, tests and docs on Linux and macOS for every PR and every push to `master`; release builds for pushes to `master`. |
| `.github/dependabot.yml` | Weekly update PRs for crates, the pinned toolchain and GitHub Actions. |

Why split into a library and a binary? Code in `main.rs` can't be imported by integration tests or by other crates. Keeping `main` tiny and putting the logic in `lib.rs` makes everything testable. It is the usual layout for Rust applications.

## How testing works in Rust

`cargo test` runs three kinds of tests, and this project has one example of each:

1. **Unit tests** go inside the module they test, in a `#[cfg(test)] mod tests { ... }` block (see `src/app.rs`). They are compiled only for tests, and they can reach private items such as the `name` field.
2. **Integration tests** are files in `tests/`. Each one is compiled as its own crate and sees only the *public* API, the same view any other user of the crate gets. `tests/ui.rs` uses [`egui_kittest`](https://docs.rs/egui_kittest), which runs the UI without a window or GPU and finds widgets by label through the accessibility tree. One test runs the whole `eframe::App`, as the real window would; the others render just `HelloApp::show`.
3. **Doc tests** are the code blocks in `///` doc comments (see `HelloApp::greeting`). They prove that the documentation examples actually compile and run.

Tests are plain functions marked `#[test]`. A test fails if it panics, e.g. through `assert!`, `assert_eq!` or `unwrap()`.

## CI and downloadable binaries

Every push to `master` builds release binaries for:

- `x86_64-unknown-linux-gnu` (Linux, x86_64)
- `aarch64-apple-darwin` (macOS, Apple Silicon)

They are attached to the workflow run as artifacts and kept for 7 days:

| Artifact | Contents |
| --- | --- |
| `learning-rust-x86_64-unknown-linux-gnu.tar.gz` | Linux executable |
| `learning-rust-aarch64-apple-darwin.tar.gz` | macOS executable, for running from a terminal |
| `learning-rust-aarch64-apple-darwin.dmg` | macOS app: open it and drag **Learning Rust** onto **Applications** |

### macOS

The app is only ad-hoc signed, not signed with an Apple Developer ID or notarized, so Gatekeeper blocks the first launch. Either right-click the app, choose **Open** and confirm (on newer macOS: try to open it, then click **Open Anyway** under *System Settings → Privacy & Security*), or remove the quarantine flag:

```sh
xattr -dr com.apple.quarantine "/Applications/Learning Rust.app"
```

The plain executable in the `.tar.gz` runs from a terminal. Launched from Finder it also opens a Terminal window, which is what the `.app` avoids. If it was downloaded with a browser, clear its quarantine flag first. `xattr` reports an error if the flag isn't set (e.g. after `gh run download`); that is harmless:

```sh
tar -xzf learning-rust-aarch64-apple-darwin.tar.gz
xattr -d com.apple.quarantine learning-rust
./learning-rust
```

To build the `.dmg` locally on a Mac: `cargo build --release --target aarch64-apple-darwin && packaging/macos/build-dmg.sh aarch64-apple-darwin` (needs `jq`).

### Linux

The binary is built on `ubuntu-latest`, so it needs a glibc at least as new as that runner's. At runtime it also needs a graphical session (Wayland or X11), `libxkbcommon`, and an OpenGL or Vulkan driver; all of these are present on a normal desktop install. Without a display it exits with an error such as `Error: WinitEventLoop(...)`.
