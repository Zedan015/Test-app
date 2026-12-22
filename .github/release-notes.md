## Korean Brain Game

An offline Android vocabulary game for practicing everyday Korean phrases, written in pure Rust.

### Install

Download `app-release.apk` and install it on an Android device with a 64-bit ARM processor (`arm64-v8a`) running Android 6.0 (API 23) or newer. Verify the download with `app-release.apk.sha256` if desired.

### Highlights

- **30 Korean phrases across 3 levels** (Essentials, Cafe & Shop, Food & Out)
- **Two quiz modes** (`EN -> KO` and `KO -> EN`) with shuffled prompts and choices
- **Hint button & non-spoiling `?` popups** for pronunciation and formality
- **Full Phrasebook / Study mode** with meanings, romanizations, and usage notes
- **Dark & Light themes**, anti-aliased UI, local progress saving, and crisp Hangul icons
- **49x smaller font atlas** (336 KB A8 glyph atlas vs. 16.8 MB RGBA phrase atlas) and event-driven idle rendering for better battery life
- **No account, network access, or personal data collection**

> If this release was signed with a temporary debug key, uninstall any older copy before installing if Android reports a signature mismatch.
