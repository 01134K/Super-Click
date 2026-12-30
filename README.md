<p align="center">
  <img src="docs/assets/cover.png" alt="Super-Click: hold, slide, done" width="100%" />
</p>

<p align="center">
  <b>Hold. Slide. Done.</b><br>
  Super-Click opens a ring of tools under your pointer: turn photos into a PDF, AirDrop, zip, control music and more. Free, fast, native.
</p>

<p align="center">
  <a href="../../releases/latest"><img src="https://img.shields.io/github/v/release/01134K/Super-Click?label=download&color=ffd21e" alt="Download"></a>
  <img src="https://img.shields.io/badge/macOS-13%2B-black?logo=apple" alt="macOS 13+">
  <img src="https://img.shields.io/badge/Apple%20Silicon%20%2B%20Intel-universal-555" alt="Universal">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-32d74b" alt="MIT"></a>
</p>

<p align="center">
  <b>English</b> · <a href="README.th.md">ภาษาไทย</a>
</p>

## Install in one line

Open **Terminal** and paste:

```bash
curl -fsSL https://raw.githubusercontent.com/01134K/Super-Click/main/install.sh | bash
```

It downloads the latest release, puts **Super-Click** in Applications and opens it, with no "could not verify" prompts. Run it again any time to update; your settings are kept.

<details>
<summary>Uninstall</summary>

```bash
curl -fsSL https://raw.githubusercontent.com/01134K/Super-Click/main/install.sh | bash -s -- --uninstall
```

Add `--purge` at the end to delete your settings too.
</details>

## Why Super-Click?

- 🖱️ **One gesture, any app.** Hold the middle mouse button (or a three-finger click on the trackpad) and the ring opens right where you are.
- 📄 **File tools without opening anything.** Select files in Finder, then make a PDF, AirDrop them, zip them or copy their paths.
- 🎯 **Slide and let go.** The slice you point at pops out; letting go runs it. No aiming at tiny menu items.
- 🎵 **Music and system shortcuts.** Play/pause, next, screenshot, Mission Control, lock screen and more.
- 🔒 **Private by design.** No account, no tracking, no analytics. Your files are never uploaded; everything runs on your Mac.
- 🪶 **Light and native.** Rust + Tauri, a few MB, in the menu bar.

## Features

- **Open the ring** by holding a button for a moment (0.1–1 s, you choose). A circle fills around the pointer while you hold, and the ring grows out of it.
  - **Mouse:** the middle button by default. Pick the back or forward button, or any other button: choose **Press a button…** and press it.
  - **Trackpad:** press with three fingers and hold.
  - A short press stays a normal click, a short three-finger click stays a left click, and moving while pressed stays a normal drag, so nothing you already do changes.
- **Pick a slice** by sliding toward it: it pops out of the ring and its name shows in the center. Let go to run it, or let go in the center to either keep the ring open for a click or close it (you choose).
- **Selected files in Finder:**
  - **Make PDF:** combines the selected images (JPG, PNG, HEIC…) and PDFs into one PDF next to them, named after the first, in name order (`2.jpg` before `10.jpg`).
  - **AirDrop:** opens the AirDrop panel with the selected files.
  - **Compress:** zips the selection next to it.
  - **Copy Path:** copies the full paths, one per line.
- **Music:** previous, play/pause and next, for whatever is playing.
- **System:** Mission Control, Show Desktop, Spotlight, Screenshot, Mute and Lock Screen.
- **Open** an app, a website, or a file or folder.
- **A small notice** in the corner says what happened ("PDF created: beach.pdf"), or why not (no files selected, Finder not in front…).
- **Settings:** 2 to 8 slices in any order, with a live ring preview; every menu shows icons, and the app list shows each app's own icon.
- **English and Thai.**

## Other ways to install

### Download the .dmg instead

Prefer installing by hand?

Get the latest `.dmg` from [GitHub Releases](../../releases/latest). One file works on Apple Silicon and Intel Macs. The app is not notarized by Apple, so the first time macOS blocks both the `.dmg` and the app:

1. Open the `.dmg`. If macOS says it "could not verify" it, click **Done**, then go to **System Settings → Privacy & Security** and click **Open Anyway**.
2. Drag **Super-Click** to **Applications** and open it.
3. macOS blocks the app once more: click **Open Anyway** in the same place.

Or skip the prompts by running this in Terminal before opening the `.dmg`:

```bash
xattr -d com.apple.quarantine ~/Downloads/Super-Click_*.dmg
```

### Build from source

You need macOS 13 or later, the Xcode Command Line Tools, [Rust](https://rustup.rs) and the Tauri CLI:

```bash
cargo install tauri-cli --version "^2" --locked
```

```bash
scripts/setup-signing.sh   # once: a free local signing certificate
scripts/build.sh           # → target/release/bundle/macos/Super-Click.app
scripts/build.sh dmg       # also → target/release/bundle/dmg/Super-Click_<version>_<arch>.dmg
cargo test --workspace
```

## Permissions

| Permission | Needed for | Asked |
|---|---|---|
| **Accessibility** | Noticing the mouse button and three-finger clicks, and passing short clicks on to apps | From the menu bar icon or the settings window |
| **Automation → Finder** | Reading which files are selected, for the file tools | The first time you use a file tool |

Music, system and open-app slices need nothing more. Super-Click only asks Finder for the selection, and only when you run a file tool.

## How it works

- **Rust + Tauri v2.** A Cargo workspace:
  - `crates/core`: pure logic (settings, ring geometry, and the hold/click/drag state machine), with unit tests.
  - `crates/platform-macos`: the mouse event tap, the trackpad finger count, the file tools and the actions.
  - `src-tauri`: the app: menu bar, the ring and notice windows, settings commands.
  - `ui/`: plain HTML, CSS and JavaScript for the settings, the ring and the notice. The settings preview draws the real ring.
- **The trigger:** an event tap holds back each press of the trigger button. If it is let go quickly, or the pointer moves, the press is replayed so apps see a normal click or drag; held long enough, the ring opens instead.
- **Three fingers:** the trackpad's finger count comes from the MultitouchSupport framework, so a click with three fingers down can be told apart from a normal click.
- **File tools:** PDFs are built with PDFKit, archives with `ditto`/`zip`, and AirDrop uses `NSSharingService`. The Finder selection is read with AppleScript.

Super-Click uses private Apple frameworks (MultitouchSupport, MediaRemote), so it cannot be sold on the Mac App Store.

## License

[MIT](LICENSE)
