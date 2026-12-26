## RustyPics v1.0.1

First stable release of **RustyPics**, a native ultra-lightweight image viewer for Windows.

- 5.6 MB single binary — no Electron, no WebView, no runtime
- Rust + egui, GPU-rendered (OpenGL)
- Amber EVA-style UI with vector-drawn icons
- HEIC/HEIF via Windows Imaging Component (WIC) when the HEIF Image Extension is installed
- EXIF orientation: phone portraits show upright
- GIF and animated WebP playback with per-frame delay
- Large folders: first image decodes immediately, the rest of the directory lists in the background
- Format sniffing by magic bytes: opens mislabeled files (PNG with .jpg extension)
- Set as wallpaper (Unicode-safe paths)
- File associations from the built-in options panel (no regedit)
- Auto language: Spanish / English
- Keyboard-first: ←/→ navigate, Space play/pause, wheel zoom, Del to Recycle Bin
- Zero telemetry, zero network calls

### Install

Run `rustypics-1.0.1-x86_64.msi`. Per-user install, no admin required.

### Requirements

Windows 10 or 11 (x64). HEIC support needs the free Microsoft HEIF Image Extension.
