# RustyPics — handoff for the next agent

> If you are an AI agent (or a future version of this one) picking this up
> cold, read this first, then `README.md`, then `src/main.rs`.
> Last verified: 2026-12-26, release **v1.0.1** (`a2d5370`).

## TL;DR

Native, ultra-lightweight Windows image viewer. Rust + egui 0.31, GPU via
glow. Single binary, no Electron, no WebView, no runtime, no telemetry.
Bin: `rustypics.exe` (5.6 MB), MSI: `rustypics-1.0.1-x86_64.msi` (3.1 MB).

Repo: https://github.com/deviceargent/rustypics (public, MIT).
Local folder used for development: `C:\Users\inmul\Projects\visor`
(the folder name is legacy; the product is RustyPics).
Owner: deviceargent. Commits carry `Co-authored-by: Perch <agent@perchai.app>`
and `Made-with: Perch` trailers (see "Git identity" below).

## What exists

- `src/main.rs` (~2.2k lines): the whole app — decoding, WIC/HEIC, EXIF,
  folder scan, wallpaper, trash, associations, i18n, dialogs, EVA bar.
- `src/eva.rs`: the only UI theme (EVA-UI tokens ported to egui, vector
  icons drawn with the `Painter`). There is no skin switch anymore.
- `wix/main.wxs`: WiX v3 installer. Version comes from `$(var.Version)`
  (cargo-wix reads it from `Cargo.toml`), `UpgradeCode` is fixed:
  `5F71BCF2-0603-400F-AE18-D4599B6434B2`. Associations for all formats,
  including `.heic` / `.heif`, are components in this file.
- `build.rs`: embeds `assets/icon.ico` via `winres` (camera outline,
  rust-oxide palette). The same icon is set as the window title icon.
- `tools/`: helper scripts. `reinstall_heic.ps1` is the current installer
  test helper (untracked on purpose — see below). The `reinstall*.ps1`
  and `publish*.ps1` files are historical one-offs pinned to old
  versions; do not trust them.

## Build, test, package

```powershell
cargo build --release          # target\release\rustypics.exe
cargo test --release --bin rustypics   # 5 EXIF unit tests, in src/main.rs
cargo wix --bin-path "C:\Users\inmul\Tools\wix"
# -> target\wix\rustypics-<version>-x86_64.msi
```

`cargo-wix` is not installed by default. The WiX v3 binaries live at
`C:\Users\inmul\Tools\wix` on this machine; on a fresh machine install
them (e.g. from the WiX v3 releases) and pass `--bin-path <dir>`.

Tests are only the 5 EXIF orientation tests. There is no CI workflow in
this repo yet. Smoke tests done by hand (recorded here so they are not
lost): open a PNG/JPG/GIF/WebP, a mislabeled PNG-with-.jpg, the HEIC
samples on the Desktop, and confirm the MSI associations after install.

## Decisions already made (do not re-litigate)

- **HEIC via WIC with manual FFI** (no `windows` crate WIC features):
  decode the first frame through `IWICImagingFactory` when the HEIF
  Image Extension is installed. Sniffed by the ISO-BMFF `ftyp` signature.
- **EXIF orientation** with a hand-written minimal TIFF parser (JPEG
  `APP1/Exif`, PNG `eXIf`), applied before uploading the texture.
- **Folder listing on a background thread**: first image decodes at once,
  the full list arrives over a channel. Stale lists never overwrite a
  newer selection.
- **Format sniffing by magic bytes** before falling back to the
  extension (fixes PNG files renamed to `.jpg`).
- **i18n**: host detection (`LANG` / `LC_ALL` / `LC_MESSAGES`); Spanish
  when the host is Spanish, English otherwise. Tables `ES` / `EN` in
  `main.rs`, accessed via `self.tr()`.
- **EVA theme is the UI.** The old WLM 2009 SVG set and `egui_extras`
  were deleted in `7000975`. Do not bring back skins.
- **MSI uses `Id='*'`** (new ProductId per build) with a fixed
  `UpgradeCode` + `MajorUpgrade`, so each new version replaces the
  previous one. `tools/reinstall_heic.ps1` uninstalls *all* registered
  RustyPics ProductCodes first, for exactly this reason.
- **Versioning**: every release is a real tag + a new GitHub Release,
  never a `--clobber` overwrite. `v0.1.0` and `v1.0.1` both exist.

## Open items / known state (2026-12-26)

- `cargo build --release` passes with 12 warnings: unused constants
  (`INK`, `INK_ON_ACCENT`), unread fields (`status_open_hint`,
  `opt_assoc_done`), unused variable `canvas_rect`, and a deprecated
  `f32` from `f64` fallback. Cosmetic only.
- **Untracked by design**: `tools/reinstall_heic.ps1` (local helper;
  decides whether to commit it). It was updated to the 1.0.1 MSI path.
- **No CI yet** for rustypics. `agent-capture` and `clip-persist` have
  `.github/workflows/release.yml` (tag-triggered); rustypics does not.
- **Pending from the user** (decides when confirmed): strip
  development/debug references and any telemetry before a final
  release. The current release is marked as stable by the user but the
  final clean-up has not been done.
- Screenshots for the README: only `docs/readme/cover.png` exists.
  The user planned 3-4 more (animated GIF, gear panel, trash dialog)
  in `C:\Users\inmul\Pictures\rustypics-shots\` — they do not exist yet.

## Git identity

The Perch CLI wrapper injects a private email in commits. Use the
noreply address, either with `-c` flags (the wrapper re-adds its own
after yours, so use the env vars — they win over CLI flags):

```powershell
$env:GIT_AUTHOR_EMAIL="deviceargent@users.noreply.github.com"
$env:GIT_COMMITTER_EMAIL="deviceargent@users.noreply.github.com"
$env:GIT_AUTHOR_NAME="deviceargent"
$env:GIT_COMMITTER_NAME="deviceargent"
```

`gh` is authenticated as deviceargent. Releases are made with
`gh release create vX.Y.Z <msi> --title "RustyPics vX.Y.Z" --notes-file tools/release_notes.md`.

## Do not touch

- Do not re-add the 12 WLM SVG icons or `egui_extras`.
- Do not change `UpgradeCode` in `wix/main.wxs`.
- Do not publish a release by overwriting an existing tag's asset.
- Do not invent feature claims in the README without checking the code.
