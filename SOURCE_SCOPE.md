# DesignStrike Source Scope

This repository tracks an independent PWDS Strike Suite build of **DesignStrike**, upgraded onto the `storytold/designcraft` v0.23.0 engine and UI foundation (`aa3b8c146caf56966b5999a1df7563b81a8509a3`).

## Inherited Upstream Engine & UI

- Full Rust workspace (`crates/*`, `apps/designcraft`, `apps/designcraft-cli`, `apps/designcraft-web`, `xtask`) from `storytold/designcraft@aa3b8c146caf56966b5999a1df7563b81a8509a3` (v0.23.0).
- Compatible `.designcraft` document format, IDML/INDD/PDF/EPUB/PPTX interchange, and internal `designcraft-*` crate/package names retained for compatibility.

## Stripped Upstream Infrastructure & Trademarks

- Removed upstream `.github/workflows/*`, `AGENTS.md`, `CLAUDE.md`, `docs/brand/`, and `assets/app-icon/`.
- Disabled upstream `craft-update` auto-update checks and Windows self-update hooks so DesignStrike never contacts `storytold/designcraft` release feeds (`app.disable_updates()`).

## First-Party DesignStrike Customizations

- **Branding & icons:** Original DesignStrike editorial-D SVG/PNG/ICO artwork (`assets/branding/DesignStrike*`) and PWDS publisher mark (`assets/branding/PWDS-logo.png`) wired into `apps/designcraft/build.rs`, `apps/designcraft/src/main.rs`, `crates/ui-egui/src/brand.rs`, `crates/ui-egui/src/chrome/app_bar.rs`, `crates/ui-egui/src/chrome/start_screen.rs`, and `crates/ui-egui/src/about.rs`.
- **Isolated user data & recovery paths:** Settings and crash recovery are isolated to `%APPDATA%\DesignStrike` (Windows), `~/Library/Application Support/DesignStrike` (macOS), and `$XDG_CONFIG_HOME/designstrike` / `$XDG_DATA_HOME/designstrike/recovery` (Linux), with portable data directory `DesignStrikeData`.
- **App identity & links:** Window title `DesignStrike`, app ID `io.github.gerbzz.DesignStrike`, MCP server identity `designstrike` / `DesignStrike`, and project/support links pointing to `https://github.com/Gerbzz/DesignStrike` and `https://github.com/Gerbzz/PWDS-Strike-Launcher`.
- **Manifest hygiene:** `license.workspace = true` stripped from all 6 modified first-party crate manifests (`apps/designcraft`, `apps/designcraft-web`, `crates/ui-egui`, `crates/engine`, `crates/mcp`, `xtask`).
