# Korean Brain Game

An offline Android vocabulary quiz for practicing everyday Korean phrases. The native app is written in pure Rust (`NativeActivity`) with a custom anti-aliased software renderer and a compact baked Hangul/Latin glyph atlas.

## Features

- **30 practical phrases across 3 levels**: Essentials, Cafe & Shop, and Food & Out
- **Two quiz directions**: `EN -> KO` and `KO -> EN` with shuffled rounds and choices
- **Hint & non-spoiling `?` info popups**: Toggle pronunciation/category hints on the prompt card, or tap `?` on any choice to inspect pronunciation and formality before answering
- **Answer feedback, lives & summary screens**: Instant visual feedback with countdown timer bar, 3 hearts for lives, stage clear / game over summaries, accuracy tracking, and restart/next-level actions
- **Phrasebook / Study mode**: Browse all 30 phrases by level with full meanings, romanizations, formality notes, and usage tips
- **Dark & Light themes**: High-contrast palettes with smooth rounded cards, soft shadows, and crisp vector icons
- **Persistent progress**: Saves best score, best streak, unlocked level, theme, and quiz direction locally on device
- **Tiny footprint & low battery use**: Uses a compact 336 KB A8 glyph atlas (down from a 16.8 MB RGBA phrase atlas) and event-driven redraws so the app sleeps when idle
- **Privacy-first**: Fully offline — no accounts, ads, trackers, or network permissions

## Play

1. Download `app-release.apk` from the [latest GitHub release](https://github.com/Zedan015/Test-app/releases/latest).
2. Verify the download with `app-release.apk.sha256` if desired.
3. Install the APK on an Android device with a 64-bit ARM processor (`arm64-v8a`), Android 6.0 (API 23) or newer. Android may ask you to allow installs from your browser or file manager.
4. Open **Korean Brain Game**, pick a mode and level, and tap **PLAY**.

Two consecutive correct answers on your highest unlocked level unlock the next level (completing a level also unlocks the next one). If GitHub Actions secrets (`ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`) are not configured, CI signs releases with a temporary debug key; uninstall an older build before installing a newer one if Android reports a signature mismatch.

## Architecture

- [`src/data.rs`](src/data.rs) — Single source of truth for vocabulary data, levels, romanizations, and integrity tests
- [`src/atlas.rs`](src/atlas.rs) — Compact `KGLY` A8 glyph atlas parser with binary lookup, bilinear sampling, and UTF-8 wrapping/auto-fit
- [`src/game.rs`](src/game.rs) — Pure Rust game state machine, RNG shuffling, feedback timer, hints, study mode, and persistence
- [`src/layout.rs`](src/layout.rs) — Shared responsive geometry and hit-testing across all screens (verified overlap-free across phone/tablet sizes)
- [`src/render.rs`](src/render.rs) — Anti-aliased software renderer (rounded cards, shadows, alpha blending, vector SDF icons, tinted glyph rendering)
- [`src/lib.rs`](src/lib.rs) — Android `NativeActivity` entry point with lifecycle handling, press feedback, and idle-sleeping event loop
- [`tools/bake_atlas/`](tools/bake_atlas/src/main.rs) — Host tool that scans `src/` for all used glyphs, bakes `src/glyph_atlas.bin`, and renders multi-density launcher icons

## Build & Test

### Run host tests and lints

Because Android-only crates are gated under `[target.'cfg(target_os = "android")'.dependencies]`, all core logic, vocabulary validation, glyph coverage, layout overlap checks, and rendering code build and test natively:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

### Build the Android native library

Requires Rust stable with `aarch64-linux-android`, Java 17, Android SDK platform 35, build-tools 35.0.0, and NDK 27.2.12479018:

```sh
rustup target add aarch64-linux-android
cargo run --release --manifest-path tools/bake_atlas/Cargo.toml -- \
  assets/NotoSansKR-Regular.ttf src/glyph_atlas.bin 52 src
cargo install cargo-ndk --locked
cargo ndk -t arm64-v8a build --release
```

APK packaging and signing are automated in [`.github/workflows/build-apk.yml`](.github/workflows/build-apk.yml). Run it from the **Actions** tab or push a `v*` tag to publish a release.

## Licensing

Original project code and documentation are released under the [MIT License](LICENSE). The bundled Noto Sans KR font is licensed under the SIL Open Font License 1.1; see [`assets/OFL.txt`](assets/OFL.txt). Rust dependencies retain their respective licenses.

## Contributing

Issues and pull requests are welcome. Please include your device model, Android version, and reproduction steps when reporting a bug.
