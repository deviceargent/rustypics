# RustyPics

**A native, ultra-lightweight image viewer for Windows.** Rust + egui, ~8 MB, no Electron, no WebView. Amber-on-near-black EVA-inspired UI, with vector icons drawn in egui.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078d6.svg)]()
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-dea584.svg)](https://www.rust-lang.org)

## Why RustyPics?

- **~8 MB single binary.** No runtime, no Electron, no WebView, no install bloat.
- **Native and fast.** Rendered with [egui](https://github.com/emilk/egui) on GPU (OpenGL via glow).
- **Animated images just work.** GIF and animated WebP play with per-frame delay, decoded in a background thread.
- **Honest decoding.** File format is sniffed from the magic bytes, not the extension. That PNG-with-a-.jpg-extension wallpaper from Microsoft? It opens.
- **HEIC / HEIF from iPhones.** Decoded through Windows WIC, using the HEIF Image Extension that ships with Windows, so your phone photos open without an extra codec.
- **EXIF orientation honored.** Phone shots that are stored sideways display upright, in JPEG and PNG.
- **Set as wallpaper** with one click (proper Unicode paths, including accents).
- **File associations** from the built-in options panel (gear icon), no regedit required.
- **Auto language detection:** Spanish for Spanish hosts, English for everyone else.

## Features

- Open via command-line argument, drag & drop, or `Ctrl+O`
- Auto-detects all supported images in the folder; navigate with ← / →
- Smooth zoom centered on the cursor (mouse wheel), pan with left-click drag
- Rotate 90° left/right, fit-to-window (double-click)
- Play/Pause for animated images (Space)
- Move to Recycle Bin with a keyboard-navigable confirmation dialog
- Set the current image as desktop wallpaper
- Textures of previous images are released on change to keep RAM minimal

## Supported formats

PNG, JPEG, GIF (animated), WebP (static and animated), BMP, ICO, TIFF, HEIC/HEIF (via Windows WIC).

The folder scan runs on a background thread: the first image opens immediately, even in a folder with tens of thousands of files, and the navigation list fills in when the scan finishes.

## Install

Download `rustypics-0.1.0-x86_64.msi` from the [latest release](../../releases) and run it. Per-user install, no admin required. Adds a Start Menu shortcut and registers in *Add or remove programs*.

## Build from source

```sh
git clone https://github.com/deviceargent/rustypics
cd rustypics
cargo build --release
# binary at target\release\rustypics.exe
```

Requires Rust (stable, MSVC toolchain) and, to build the MSI installer, `cargo install cargo-wix` plus the WiX v3 toolset binaries.

## Usage

```sh
rustypics.exe "C:\Path\To\folder-or-image.png"
```

## Keyboard shortcuts

| Key | Action |
|-----|--------|
| `Ctrl+O` | Open image |
| `←` / `→` | Previous / next image |
| `Space` | Play / pause animation |
| `+` / `-` | Zoom in / out |
| `Esc` | Reset zoom (fit to window) |
| `Del` | Move to Recycle Bin |
| Mouse wheel | Zoom centered on cursor |
| Left drag | Pan (when zoomed) |
| Double-click | Fit to window |

## Screenshots

<!-- TODO: add 3-4 screenshots/GIFs here: main UI, animated GIF playing, options panel, wallpaper dialog -->

## Tech stack

- [eframe/egui 0.31](https://github.com/emilk/egui) — native GPU window + UI
- [image 0.25](https://github.com/image-rs/image) — decoding (GIF via `AnimationDecoder`)
- [webp-animation](https://crates.io/crates/webp-animation) — animated WebP
- [rfd](https://crates.io/crates/rfd) — native file dialogs
- [trash](https://crates.io/crates/trash) — Recycle Bin
- Win32 FFI for wallpaper (`SystemParametersInfoW`), file associations (HKCR) and HEIC decoding (WIC), no extra dependencies

## License

MIT

---

# RustyPics (Español)

**Un visor de imágenes nativo y ultraligero para Windows.** Rust + egui, ~8 MB, sin Electron ni WebView, con estética EVA (ámbar sobre casi negro) e íconos vectoriales dibujados en egui.

## Características

- Binario único de ~8 MB, renderizado en GPU, sin runtime externo
- GIFs y WebP animados reproducidos respetando el delay de cada cuadro
- Detección de formato por firma de bytes (no por extensión): abre los PNG-disfrazados-de-JPG de Microsoft
- Establecer como fondo de pantalla con un clic
- Asociación de archivos desde el engranaje de opciones, sin regedit
- Idioma automático: español para hosts en español, inglés para el resto

## Instalar

Descargá `rustypics-0.1.0-x86_64.msi` desde [releases](../../releases). Instalación por usuario, sin admin.

## Compilar

```sh
git clone https://github.com/deviceargent/rustypics
cd rustypics
cargo build --release
```

## Licencia

MIT