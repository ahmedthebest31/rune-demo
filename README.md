# rune-demo

A small demo app that uses the [Rune](https://github.com/anomalyco/rune) UI framework to test screen reader support. It is not the Rune framework itself and it is not affiliated with anomalyco.

One dark-mode login screen: a heading, a username field, a masked password field, a Sign in button, a Reset button, three navigation links and a live status line. Credentials are `ahmed` / `ahmed`. No backend, no network, nothing stored.

## Run it

- **Windows**: unzip `rune-demo-windows.zip` and press Enter on `a11y-demo.exe`.
- **Web**: unzip `rune-demo-web.zip` and double-click `Open the demo.bat`, then it opens `http://localhost:8765/`.
- **Android**: install `rune-demo-android.apk` (arm64-v8a, release build signed with a debug key). Allow installing from an unknown source when the phone asks.

Downloads are on the [releases page](https://github.com/ahmedthebest31/rune-demo/releases).

## Build

Built on GitHub Actions because internet access in Egypt is very limited, so the app is not built locally.
