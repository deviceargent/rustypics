## RustyPics v0.1.0

First public release of **RustyPics**, a native ultra-lightweight image viewer for Windows.

- ~8 MB single binary — no Electron, no WebView, no runtime
- Rust + egui, GPU-rendered (OpenGL)
- GIF and animated WebP playback with per-frame delay
- Format sniffing by magic bytes: opens mislabeled files (PNG with .jpg extension)
- Set as wallpaper (Unicode-safe paths)
- File associations from the built-in options panel (no regedit)
- Auto language: Spanish / English
- Keyboard-first: ←/→ navigate, Space play/pause, wheel zoom, Del to Recycle Bin

### Install

Run `rustypics-0.1.0-x86_64.msi`. Per-user install, no admin required.

### Requirements

Windows 10 or 11 (x64).