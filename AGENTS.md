# AGENTS.md — RustyPics

Rust + egui Windows image viewer. Read `HANDOFF.md` first; it is the
verified state of the project as of the latest release.

## Ground rules

- Single source of truth is this repo, not chat history. If a chat
  summary contradicts the code, the code wins.
- Build with `cargo build --release`. Run tests with
  `cargo test --release --bin rustypics` (5 EXIF tests in `src/main.rs`).
- Only one UI theme: `src/eva.rs`. No skins, no SVG icon sets,
  no `egui_extras`.
- Never overwrite a release asset with `--clobber`. Bump
  `Cargo.toml`, build the MSI, tag, and create a new GitHub Release.
- The MSI is built with `cargo wix --bin-path "C:\Users\inmul\Tools\wix"`
  (WiX v3). Do not change the `UpgradeCode` in `wix/main.wxs`.
- Use the noreply git identity from `HANDOFF.md`
  (`GIT_AUTHOR_EMAIL` / `GIT_COMMITTER_EMAIL` env vars).
- Commit messages end with the Perch attribution trailers already
  configured. Do not add duplicate trailers.

## Structure

- `src/main.rs` — the whole app.
- `src/eva.rs` — theme tokens + vector icons.
- `wix/main.wxs` — installer, associations, `$(var.Version)`.
- `build.rs` — embeds `assets/icon.ico`.
- `tools/release_notes.md` — release notes template (updated per release).
- `docs/readme/cover.png` — README cover screenshot.
