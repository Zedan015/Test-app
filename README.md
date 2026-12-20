# Korean Brain Game

A small Android vocabulary game for practicing common Korean phrases. Read the English prompt, then tap the matching Korean phrase. The native app is written in Rust and renders its Hangul text from a generated font atlas.

## Play

1. Download `app-release.apk` from the [latest GitHub release](https://github.com/Zedan015/Test-app/releases/latest).
2. Verify the download with the accompanying `app-release.apk.sha256` checksum if desired.
3. Install the APK on an Android device with a 64-bit ARM processor (arm64-v8a), Android 6.0 (API 23) or newer. Android may ask you to allow installation from your browser or file manager.
4. Open **Korean Brain Game** and tap the Korean phrase that matches the prompt.

The game has three levels, six sample prompts, a score/streak model, and three lives. Two consecutive correct answers unlock the next level. This initial release is a small offline prototype: progress is not saved, and it has no sound or network features. The APK is signed with a temporary debug key by CI; uninstall an older copy before installing a newer release if Android rejects the update signature.

## Build from source

### Requirements

- Rust stable and Cargo
- Java 17
- Android SDK command-line tools with `platform-tools`, Android platform 35, build-tools 35.0.0, and NDK 27.2.12479018
- Rust target `aarch64-linux-android`

### Build

From the repository root:

```sh
rustup target add aarch64-linux-android
cargo run --release --manifest-path tools/bake_atlas/Cargo.toml -- \
  assets/NotoSansKR-Regular.ttf src/hangul_atlas.bin
cargo install cargo-ndk --locked
cargo ndk -t arm64-v8a build --release
```

The Android APK packaging and signing steps are maintained in [`.github/workflows/build-apk.yml`](.github/workflows/build-apk.yml). Run that workflow from the **Actions** tab to produce a downloadable CI artifact. Pushing a version tag such as `v0.0.0.1` builds the APK and publishes a GitHub release with the APK and its SHA-256 checksum.

## Licensing

Original project code and documentation are available under the [MIT License](LICENSE). The bundled Noto Sans KR font is separately licensed under the SIL Open Font License 1.1; see [`assets/OFL.txt`](assets/OFL.txt). Rust dependencies retain their respective licenses.

## Contributing

Issues and pull requests are welcome. Please include the device/Android version and reproduction steps when reporting a gameplay or installation problem.
