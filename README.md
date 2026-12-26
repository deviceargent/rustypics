<p align="center"> <b>English</b> · <a href="#rustypics-español">Español</a> </p>

<img alt="RustyPics: a native Windows image viewer, amber EVA-style control bar over a photo" src="docs/readme/cover.png" width="100%">

<p align="center"> <b>The image viewer that never waits on the disk.</b><br> HEIC from your phone, EXIF upright, animated GIFs and WebP.<br> One native binary, no Electron, no WebView. </p>

<table align="center">
<tr>
<td align="center" width="25%"><h3>5.6 MB</h3>single binary<br><sub>no runtime, no installer framework</sub></td>
<td align="center" width="25%"><h3>~0 ms</h3>to show the first image<br><sub>folder scan runs in the background</sub></td>
<td align="center" width="25%"><h3>10</h3>formats, magic bytes first<br><sub>HEIC via Windows WIC</sub></td>
<td align="center" width="25%"><h3>0</h3>telemetry, accounts, ads<br><sub>MIT, every line here to read</sub></td>
</tr>
</table>

<p align="center">
<a href="https://github.com/deviceargent/rustypics/releases/latest"><img alt="Latest version" src="https://img.shields.io/github/v/release/deviceargent/rustypics?label=download&labelColor=232326&color=f08724"></a>
<img alt="Windows 10 / 11, x64" src="https://img.shields.io/badge/Windows_10%2F11-x64-3d3d44?labelColor=232326">
<img alt="Built with Rust" src="https://img.shields.io/badge/built_with-Rust-dea584?labelColor=232326">
<img alt="egui 0.31" src="https://img.shields.io/badge/UI-egui_0.31-3d3d44?labelColor=232326">
<a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
<a href="https://github.com/deviceargent/rustypics/releases/latest/download/rustypics-1.0.1-x86_64.msi"><img alt="Download for Windows" src="https://img.shields.io/badge/Download_for_Windows-F08724?style=for-the-badge&logo=windows11&logoColor=white"></a>
<br>
<sub>Per-user install, no admin. Adds a Start Menu shortcut and registers in <i>Add or remove programs</i>.</sub>
</p>

<table>
<tr>
<td width="33%" valign="top"><b>Opens what others refuse</b><br>Format is sniffed from the magic bytes, not the extension. HEIC/HEIF decodes through Windows WIC, and EXIF orientation is honored, so phone shots show upright.</td>
<td width="33%" valign="top"><b>Never blocks on the folder</b><br>The first image opens immediately; the folder listing runs on a background thread. A folder with tens of thousands of files feels instant.</td>
<td width="33%" valign="top"><b>Small and honest</b><br>GPU-rendered with egui, previous textures released on change, animated GIFs and WebP respect each frame's delay. No telemetry.</td>
</tr>
</table>

## What it does

- **Open** via command-line argument, drag &amp; drop, or `Ctrl+O`.
- **Browse** the whole folder with ← / →. The navigation list fills in as the background scan finishes.
- **Zoom** centered on the cursor (mouse wheel), pan with a left-click drag, double-click to fit.
- **Rotate** 90° left/right, fit-to-window.
- **Play / pause** animated GIFs and WebP with `Space`, respecting each frame's delay.
- **Move to Recycle Bin** with a keyboard-navigable confirmation dialog (`Del`).
- **Set as wallpaper** in one click, with proper Unicode paths.
- **Associate image extensions** from the built-in options panel (gear icon), no regedit.
- **Auto language**: Spanish for Spanish hosts, English for everyone else.

<details>
<summary><b>Every feature in detail</b></summary>

**Decoding.** Static formats: PNG, JPEG, BMP, ICO, TIFF. Animated: GIF (`AnimationDecoder`) and WebP (`webp-animation`). HEIC/HEIF through Windows WIC (manual FFI, no extra dependencies) when the HEIF Image Extension is installed; without it, HEIC falls back to a normal decode error. JPEG `APP1/Exif` and PNG `eXIf` orientation is parsed with a minimal TIFF reader and applied before the texture is uploaded, so portrait phone shots are not sideways. Decoding runs on a background thread, so the window never freezes on a big file.

**Performance.** Textures of previous images are released the moment a new one loads. The folder scan never blocks the UI thread: the first image is decoded at once, and the full list arrives over a channel. The window is a single GPU-rendered egui surface; the binary is ~5.6 MB and the installer ~3.1 MB.

**File associations.** The gear opens an options panel that writes `RustyPics.<ext>` ProgIDs with `shell\open\command` and `DefaultIcon` (HKCR, needs admin), plus `FriendlyAppName` so Explorer shows "RustyPics" instead of `rustypics.exe`. The MSI installer ships the same associations; removing them is one click in the same panel.

</details>

## Supported formats

PNG, JPEG, GIF (animated), WebP (static and animated), BMP, ICO, TIFF, HEIC/HEIF (via Windows WIC).

## Install

Download `rustypics-1.0.1-x86_64.msi` from the [latest release](https://github.com/deviceargent/rustypics/releases/latest) and run it. Per-user install, no admin required.

## Build from source

```sh
git clone https://github.com/deviceargent/rustypics
cd rustypics
cargo build --release
# binary at target\release\rustypics.exe
cargo test --release --bin rustypics
```

Requires Rust (stable, MSVC toolchain) and, to build the MSI installer, `cargo install cargo-wix` plus the WiX v3 toolset binaries:

```sh
cargo wix --bin-path <path-to-wix-v3-binaries>
# installer at target\wix\rustypics-<version>-x86_64.msi
```

The installer version comes from `Cargo.toml`; `wix/main.wxs` reads it via `$(var.Version)`.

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

The cover above is the current build (EVA theme, amber control bar). More shots — options panel, wallpaper dialog, animated GIF — are coming; if you have a good one, open an issue with it attached.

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

<p align="center"> <a href="#rustypics">English</a> · <b>Español</b> </p>

<img alt="RustyPics: visor de imágenes nativo para Windows, barra de controles estilo EVA ámbar sobre una foto" src="docs/readme/cover.png" width="100%">

<p align="center"> <b>El visor de imágenes que no espera al disco.</b><br> HEIC de tu teléfono, EXIF derecho, GIFs y WebP animados.<br> Un binario nativo, sin Electron, sin WebView. </p>

<table align="center">
<tr>
<td align="center" width="25%"><h3>5,6 MB</h3>binario único<br><sub>sin runtime ni framework de instalador</sub></td>
<td align="center" width="25%"><h3>~0 ms</h3>para mostrar la primera imagen<br><sub>el escaneo de carpeta corre en segundo plano</sub></td>
<td align="center" width="25%"><h3>10</h3>formatos, primero los bytes mágicos<br><sub>HEIC vía Windows WIC</sub></td>
<td align="center" width="25%"><h3>0</h3>telemetría, cuentas, publicidad<br><sub>MIT, cada línea acá para leer</sub></td>
</tr>
</table>

<p align="center">
<a href="https://github.com/deviceargent/rustypics/releases/latest/download/rustypics-1.0.1-x86_64.msi"><img alt="Descargar para Windows" src="https://img.shields.io/badge/Descargar_para_Windows-F08724?style=for-the-badge&logo=windows11&logoColor=white"></a>
<br>
<sub>Instalación por usuario, sin admin. Agrega acceso directo en el menú Inicio.</sub>
</p>

<table>
<tr>
<td width="33%" valign="top"><b>Abre lo que otros rechazan</b><br>El formato se detecta por los bytes mágicos, no por la extensión. HEIC/HEIF decodifica por Windows WIC y la orientación EXIF se respeta, así las fotos del teléfono quedan derechas.</td>
<td width="33%" valign="top"><b>Nunca bloquea en la carpeta</b><br>La primera imagen se abre de inmediato; el listado corre en un hilo de fondo. Una carpeta con decenas de miles de archivos se siente instantánea.</td>
<td width="33%" valign="top"><b>Chico y honesto</b><br>Renderizado en GPU con egui, texturas anteriores liberadas al cambiar, GIFs y WebP animados respetando el delay de cada cuadro. Sin telemetría.</td>
</tr>
</table>

## Características

- Abrir por argumento de línea de comandos, arrastrando y soltando, o con `Ctrl+O`
- Navegar toda la carpeta con ← / →; la lista se completa cuando termina el escaneo en segundo plano
- Zoom centrado en el cursor (rueda), arrastre para desplazar, doble clic para ajustar
- Rotar 90° a izquierda/derecha, ajustar a ventana
- Reproducir/pausar GIFs y WebP animados con `Espacio`, respetando el delay de cada cuadro
- Mover a la Papelera con diálogo de confirmación navegable por teclado (`Supr`)
- Establecer como fondo de pantalla con un clic, con rutas Unicode correctas
- Asociar extensiones desde el engranaje de opciones, sin regedit
- Idioma automático: español para hosts en español, inglés para el resto

<details>
<summary><b>Cada característica en detalle</b></summary>

**Decodificación.** Estáticos: PNG, JPEG, BMP, ICO, TIFF. Animados: GIF (`AnimationDecoder`) y WebP (`webp-animation`). HEIC/HEIF por Windows WIC (FFI manual, sin dependencias extra) cuando está instalada la HEIF Image Extension; sin ella, HEIC cae al error de decodificación normal. La orientación EXIF de JPEG `APP1/Exif` y PNG `eXIf` se parsea con un lector TIFF mínimo y se aplica antes de subir la textura. La decodificación corre en un hilo de fondo, así la ventana no se congela con archivos grandes.

**Rendimiento.** Las texturas de las imágenes anteriores se liberan al cargar una nueva. El escaneo de carpeta nunca bloquea el hilo de la UI: la primera imagen se decodifica al instante y la lista completa llega por un canal. La ventana es una sola superficie GPU con egui; el binario pesa ~5,6 MB y el instalador ~3,1 MB.

**Asociaciones.** El engranaje abre un panel que escribe ProgIDs `RustyPics.<ext>` con `shell\open\command` y `DefaultIcon` (HKCR, requiere admin), más `FriendlyAppName` para que Explorador muestre "RustyPics" en vez de `rustypics.exe`. El MSI trae las mismas asociaciones; quitarlas es un clic en el mismo panel.

</details>

## Formatos soportados

PNG, JPEG, GIF (animado), WebP (estático y animado), BMP, ICO, TIFF, HEIC/HEIF (vía Windows WIC).

## Instalar

Descargá `rustypics-1.0.1-x86_64.msi` desde [releases](https://github.com/deviceargent/rustypics/releases/latest). Instalación por usuario, sin admin.

## Compilar

```sh
git clone https://github.com/deviceargent/rustypics
cd rustypics
cargo build --release
```

## Licencia

MIT
