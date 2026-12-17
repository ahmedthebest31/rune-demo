# rune-demo

A small experimental demo project that uses the [Rune](https://github.com/anomalyco/rune) UI framework to test screen reader support. It is not the Rune framework itself and it is not affiliated with anomalyco or the Rune maintainers.

The app is a single dark-mode login screen: a heading, a username field, a masked password field, a Sign in button, a Reset button, three navigation links and a live status line. Credentials are `ahmed` / `ahmed`. There is no backend, no network access and nothing is stored.

Everything about the UI framework comes from the upstream Rune repository, pinned to the revision in `a11y-demo/Cargo.toml`.

## What it is for

Checking that a GPU-rendered native Rune window shows up to a screen reader as ordinary controls:

- a `heading` (level 1) for the screen title
- a `form` named "Sign in" holding two labelled text fields
- the password field is a `password-input`, so its value is never exposed to the accessibility tree
- a `button` for Sign in and one for Reset
- a `navigation` landmark with a `list` of three `link`s
- an `alert` (live assertive) when the sign-in fails, and a `status` line (live polite) for everything else

## Build

The builds run in GitHub Actions (`.github/workflows/build.yml`) because the machine that produced this repo had 2 GB of RAM and no toolchain for Windows or Android.

- **Windows**: `cargo build --release` on `windows-latest`, artifact `rune-demo-windows`.
- **Web (WebAssembly)**: `cargo build --target wasm32-unknown-unknown` plus `wasm-bindgen`, artifact `rune-demo-web`.

Locally, with Rust 1.99.1 installed:

```sh
cargo run -p a11y-demo                     # opens the window
cargo run -p a11y-demo -- --snap shot.png  # headless render
cargo run -p a11y-demo -- --tree tree.json # element + accessibility trees
```
