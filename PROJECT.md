# DesignStrike

**DesignStrike** is an open-source native page-layout and publishing workspace in Rust, published as part of the **PWDS Strike Suite**. It provides multi-page spreads, master/parent pages, linked text frames, paragraph and character styles, color management, IDML/INDD/PDF/EPUB/PPTX interchange, and a headless automation CLI + MCP server.

---

## Architecture

DesignStrike is organized as a Rust 2024 Cargo workspace (MSRV 1.95):

- **`apps/designcraft` (`designcraft.exe`)** — Native desktop GUI editor built on `eframe` / `egui` / `wgpu` with custom Windows titlebar integration, embedded `DesignStrike.ico` resources, crash recovery, and GPU adapter fallback.
- **`apps/designcraft-cli` (`designcraft-cli.exe`)** — Headless CLI for scripted layout edits, PNG/PDF/IDML/EPUB/PPTX export, PDF/X validation, thumbnail extraction, and stdio MCP (`designcraft-cli mcp`) automation.
- **`apps/designcraft-web`** — WebAssembly frontend host (`trunk`-compatible).
- **`crates/*`** — Core libraries:
  - `designcraft-doc`, `designcraft-geom`, `designcraft-color`: document model, spreads, Bézier geometry, ICC/CMYK color spaces.
  - `designcraft-fonts`, `designcraft-compose`: font catalog, HarfBuzz (`harfrust`) shaping, hyphenation, line breaking, and multi-frame text composition.
  - `designcraft-images`, `designcraft-render`: image decoding and `vello_cpu` page/spread rendering with damage tracking.
  - `designcraft-pdf`, `designcraft-idml`, `designcraft-epub`, `designcraft-pptx`, `designcraft-textimport`, `designcraft-format`: `.designcraft` persistence and document import/export pipelines.
  - `designcraft-engine`, `designcraft-tools`, `designcraft-mcp`, `designcraft-ui-egui`: command-driven editing engine, interactive tools, JSON-RPC MCP backend, and egui workspace UI.
- **`xtask`** — Workspace maintenance tooling (icon generation, dependency gates, parity reports, release notes).

---

## Upstream Baseline

- **Upstream project:** [`storytold/designcraft`](https://github.com/storytold/designcraft)
- **Pinned baseline:** `v0.23.0` (`aa3b8c146caf56966b5999a1df7563b81a8509a3`)
- **License:** Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), retaining all original contributor credits ([`ATTRIBUTION.md`](ATTRIBUTION.md), [`NOTICE`](NOTICE), [`ASSETS.md`](ASSETS.md), `contributors/`).
- **Compatibility:** Internal `designcraft-*` crate/binary names and the `.designcraft` document format are intentionally retained for interchange and launcher compatibility.

---

## DesignStrike Branding & Customizations

- **Independent brand & artwork:** Upstream ArtCraft brand assets and app icons are stripped and replaced with first-party DesignStrike editorial-D artwork (`assets/branding/DesignStrike.ico`, `DesignStrike-128.png`, `DesignStrike-256.png`, `DesignStrike-logo.svg`) and the PWDS publisher mark (`assets/branding/PWDS-logo.png`, separate terms in [`assets/branding/LICENSE-brand.txt`](assets/branding/LICENSE-brand.txt)).
- **Isolated user data & recovery:**
  - Windows: `%APPDATA%\DesignStrike` (recovery under `%APPDATA%\DesignStrike\Recovery`)
  - macOS: `~/Library/Application Support/DesignStrike`
  - Linux: `$XDG_CONFIG_HOME/designstrike` / `$XDG_DATA_HOME/designstrike/recovery`
  - Portable mode: creating `portable.txt` next to `designcraft.exe` stores all settings, logs, and recovery data in `.\DesignStrikeData`.
- **Disabled upstream updater:** `app.disable_updates()` marks updates as managed by **PWDS Strike Launcher** so DesignStrike never contacts upstream `storytold/designcraft` release feeds.
- **Identity & links:** App ID `io.github.gerbzz.DesignStrike`, MCP server identity `designstrike` / `DesignStrike`, and all project/support links routed to `https://github.com/Gerbzz/DesignStrike` and `https://github.com/Gerbzz/PWDS-Strike-Launcher`.
- **Launcher metadata:** Canonical PWDS Strike Launcher metadata lives at [`strike-app.json`](strike-app.json).

---

## Graphics Backend and Processor

DesignStrike selects a display-attached GPU adapter automatically via `wgpu` and falls back cleanly if a driver fails during startup. To override the backend or adapter manually, set environment variables before launching `designcraft.exe`:

- `WGPU_BACKEND` — Force a graphics backend (`dx12`, `vulkan`, `gl`, or `metal` on macOS).
- `WGPU_POWER_PREF` — Choose adapter preference (`low-power` or `high-performance`).
- `WGPU_ADAPTER_NAME` — Case-insensitive substring matching a specific GPU adapter name.

Startup graphics diagnostics are written to the log file under `%APPDATA%\DesignStrike\logs`.

---

## Build & Windows Release Workflow

### Local Source Build

Requires Rust **1.95+** with the `x86_64-pc-windows-msvc` target and Windows SDK resource tools (`rc.exe`):

```powershell
cargo build --release --locked -p designcraft -p designcraft-cli --target x86_64-pc-windows-msvc
```

### Automated Windows x64 Release (`.github/workflows/release-windows.yml`)

Triggered via **Actions → Release Windows x64 (`workflow_dispatch`)** or by pushing a `v*` git tag:

1. Compiles `designcraft.exe` (Windows GUI subsystem) and `designcraft-cli.exe` (Windows console subsystem) on `windows-latest` with `-C target-feature=+crt-static` and `DESIGNCRAFT_REQUIRE_WINRES=1` (embedded `DesignStrike.ico` and `VERSIONINFO`).
2. Verifies COFF x64 (`0x8664`) PE headers, GUI/console subsystems, embedded icon resources, non-nightly `ProductName`, and `designcraft-cli.exe --version`.
3. Packages **`DesignStrike-windows-x64.zip`**, **`DesignStrike-windows-x64.zip.sha256`**, and **`build-manifest.json`** (SHA-256 checksums for every staged file and archive, version, commit SHA, target, and binary names).
4. Uploads workflow artifacts on every run and publishes a GitHub Release automatically on `v*` tags.
