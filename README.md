<p align="center">
  <a href="https://gerbzz.github.io/DesignStrike/"><strong>DesignStrike website</strong></a>
  &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/DesignStrike/releases/latest">Windows download</a>
  &nbsp; · &nbsp; <a href="https://gerbzz.github.io/DesignStrike/#ch-timeline">Gallery</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/DesignStrike/"><img src="assets/branding/DesignStrike-logo.png" alt="DesignStrike product logo" width="128" height="128" /></a>
</p>

<h1 align="center">DesignStrike</h1>

<p align="center">
  <strong>Open-source native page layout and publishing in pure Rust. Arrange multi-page spreads, threaded stories, and CMYK artwork in a desktop editor — or script print exports through a matching CLI and MCP server.</strong>
</p>

<p align="center">
  Pure Rust (<code>unsafe_code = "forbid"</code>) &nbsp; · &nbsp; Windows x64 &nbsp; · &nbsp; <a href="LICENSE-MIT">MIT</a> / <a href="LICENSE-APACHE">Apache-2.0</a> &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/DesignStrike/actions/workflows/release-windows.yml">Windows CI builds</a> &nbsp; · &nbsp; <a href="PROJECT.md">Architecture</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/DesignStrike/"><img src="docs/assets/designstrike-workspace.png" width="100%" alt="DesignStrike native editor showing a three-column magazine spread with Properties, Pages, and Layers panels" /></a>
</p>

<p align="center">
  <img src="docs/assets/designstrike-overview.svg" alt="DesignStrike pillars: Spreads & Grids, Type & Swatches, and PDF & CLI." width="100%" />
</p>

## Quick Start

1. Download **`DesignStrike-windows-x64.zip`** from the [latest GitHub Release](https://github.com/Gerbzz/DesignStrike/releases/latest) (verified against `DesignStrike-windows-x64.zip.sha256` and `build-manifest.json`), extract it, and run **`designcraft.exe`**.
2. Click **Open sample magazine** on the Welcome screen — or start a new document from built-in presets (`Letter`, `Legal`, `Tabloid`, `A3–A6`, `B5`, `Business Card`, `Postcard`).
3. Use **`designcraft-cli.exe`** for reproducible headless exports (`PDF`, `PNG`, `IDML`, `EPUB`) or register **`designcraft-cli.exe mcp`** as a stdio MCP server for agent-assisted layout work.
4. User settings and crash recovery stay isolated in `%APPDATA%\DesignStrike` (never touching upstream feeds). Create an empty `portable.txt` next to `designcraft.exe` to store everything inside `.\DesignStrikeData`.

> **Compatibility & status:** DesignStrike is an independent early-alpha PWDS fork of [DesignCraft](https://github.com/storytold/designcraft) (`v0.23.0`), retaining compatible `.designcraft` document files and internal `designcraft-*` binary/crate names. Real-publication print acceptance (font substitution, overset, Windows PDF raster appearance, IDML round-trip depth) remains ongoing; see the [verification ledger](docs/DESIGNSTRIKE_STATUS.md).

## Workspace & Output Gallery

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/designstrike-welcome.png"><img src="docs/assets/designstrike-welcome.png" width="100%" alt="Welcome to DesignStrike start screen with document presets and sample magazine" /></a>
      <br/><strong>Start screen &amp; print presets</strong><br/>
      Jump into Letter, Legal, Tabloid, A3–A6, B5, Business Card, Postcard, or the built-in multi-page sample magazine.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/designstrike-live-edit.png"><img src="docs/assets/designstrike-live-edit.png" width="100%" alt="Live text-frame editing with floating formatting bar and baseline grid" /></a>
      <br/><strong>Threaded stories &amp; live editing</strong><br/>
      Contextual text-frame controls (<code>Fit Text</code>, <code>Source Serif 4</code>, alignment), Knuth–Plass paragraph composition, Smart Text Reflow, and facing-page bleeds.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/designstrike-export-cover.png"><img src="docs/assets/designstrike-export-cover.png" width="100%" alt="Exported magazine cover titled The Quiet Art of Layout" /></a>
      <br/><strong>Print PDF &amp; raster exports</strong><br/>
      Native <code>vello_cpu</code> rendering and <code>craft-pdf</code> / Krilla export with subset fonts, bleed and crop marks, PDF/X-4, PDF/A-2b, and EPUB 3.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/designstrike-export-color.png"><img src="docs/assets/designstrike-export-color.png" width="100%" alt="Exported Color, Ink & Paper swatch page with CMYK recipe table" /></a>
      <br/><strong>CMYK swatches &amp; tables</strong><br/>
      ICC-managed CMYK/RGB/Gray working spaces, named process and spot swatches, tints, gradients, and styled multi-column tables.
    </td>
  </tr>
</table>

<p align="center">
  <a href="https://gerbzz.github.io/DesignStrike/#ch-timeline">Explore all 6 interactive captures and the 18-module architecture index on the DesignStrike website &rarr;</a>
</p>

## Development & Verification

<details>
<summary><strong>Workspace guide</strong> · Pure-Rust Cargo workspace (17 crates + 3 apps + xtask)</summary>

| Package | What it does |
| --- | --- |
| [`apps/designcraft`](apps/designcraft) | Native desktop GUI (`designcraft.exe`) on `eframe` / `egui` / `wgpu` with embedded `DesignStrike.ico`, isolated `%APPDATA%\DesignStrike` recovery, and automatic GPU fallback. |
| [`apps/designcraft-cli`](apps/designcraft-cli) | Headless CLI (`designcraft-cli.exe`) for `run`, `script`, `validate-pdf`, PNG/PDF/IDML/EPUB export, and `mcp` JSON-RPC 2.0 server mode. |
| [`apps/designcraft-web`](apps/designcraft-web) | WebAssembly frontend host (`WebGPU` with `WebGL2` fallback). |
| [`crates/doc`](crates/doc), [`geom`](crates/geom), [`color`](crates/color) | Copy-on-write (`Arc`) document model, pica/mm/inch geometry, Bézier paths, CMYK/RGB/ICC swatches, gradients, and blend modes. |
| [`crates/fonts`](crates/fonts), [`compose`](crates/compose) | Font catalog, `skrifa` outlines, `harfrust` shaping, Knuth–Plass paragraph composer, Liang hyphenation, columns, tables, footnotes, bidi, and CJK. |
| [`crates/images`](crates/images), [`render`](crates/render) | Placed image/PDF decoding (`hayro`, CMYK TIFF/JPEG, PSD composite, SVG) and multithreaded SIMD tile rendering with `vello_cpu`. |
| [`crates/pdf`](crates/pdf), [`idml`](crates/idml), [`epub`](crates/epub), [`pptx`](crates/pptx), [`textimport`](crates/textimport), [`format`](crates/format) | `.designcraft` persistence, PDF/X-4 & PDF/A-2b export, bidirectional IDML, `.indd` opening, EPUB 3, Word `.docx`, Excel `.xlsx`, RTF, and Markdown import. |
| [`crates/engine`](crates/engine), [`tools`](crates/tools), [`ui-egui`](crates/ui-egui), [`mcp`](crates/mcp) | 446-command undoable `Session` engine, live preflight, tool state machines, egui workspace UI, loopback `--control` protocol, and MCP backend. |

</details>

<details>
<summary><strong>Build, CLI usage, and SHA-256 release verification</strong></summary>

Verify a downloaded Windows release ZIP in PowerShell:

```powershell
Get-FileHash .\DesignStrike-windows-x64.zip -Algorithm SHA256
```

Build from source (requires Rust **1.95+** and platform graphics/windowing dependencies):

```powershell
git clone https://github.com/Gerbzz/DesignStrike.git
cd DesignStrike
cargo build --release --locked -p designcraft -p designcraft-cli --target x86_64-pc-windows-msvc
cargo run --locked -p designcraft -- --sample
cargo run --locked -p designcraft-cli -- run --sample --export publication.pdf
```

See [`PROJECT.md`](PROJECT.md) for `WGPU_BACKEND` / `WGPU_ADAPTER_NAME` graphics overrides and the automated `.github/workflows/release-windows.yml` packaging & Azure Artifact Signing pipeline.

</details>

<details>
<summary><strong>Validation &amp; native capture provenance ledger</strong></summary>

- **Hosted Windows 2025 native capture (2026-10-23):** Unmodified 1024×768 native frame in [`docs/images/designstrike-editor-windows2025-20261023.png`](docs/images/designstrike-editor-windows2025-20261023.png) ([run 40019662156](https://github.com/Gerbzz/DesignStrike/actions/runs/40019662156), [provenance &amp; hashes](docs/images/designstrike-editor-windows2025-20261023.provenance.json)).
- **Hosted Ubuntu 24.04 &amp; Windows 2025 CI proofs (2026-10-15):** Full desktop editor + CLI builds, 566 engine tests, 35 renderer tests, five-page synthetic magazine edit/save/reopen, PNG/PDF/IDML export, and text-wrap reflow regressions documented in [`docs/DESIGNSTRIKE_STATUS.md`](docs/DESIGNSTRIKE_STATUS.md).
- **Retained evidence:** Earlier Windows captures ([`designstrike-editor-windows2025.png`](docs/images/designstrike-editor-windows2025.png), [`designstrike-edited-page-windows2025.png`](docs/images/designstrike-edited-page-windows2025.png), [`designstrike-about-windows2025.png`](docs/images/designstrike-about-windows2025.png)) and Ubuntu-rasterized PDF pages (`docs/evidence/designstrike-pdf-page1.png`–`page5.png`) remain archived in `docs/`.

</details>

## Credits, Licensing & Brand Terms

- **Upstream foundation:** Upgraded to [DesignCraft commit `aa3b8c146caf56966b5999a1df7563b81a8509a3`](https://github.com/storytold/designcraft/commit/aa3b8c146caf56966b5999a1df7563b81a8509a3) (`v0.23.0`, +9,326 commits ahead of the prior `a930276fd7462f3d9abd2fbb38544c94c0c911c8` baseline).
- **Software licenses:** Dual-licensed under the [MIT License](LICENSE-MIT) or [Apache License, Version 2.0](LICENSE-APACHE), at your option. All original contributor notices remain in [`NOTICE`](NOTICE), [`ATTRIBUTION.md`](ATTRIBUTION.md), [`SOURCE_SCOPE.md`](SOURCE_SCOPE.md), [`ASSETS.md`](ASSETS.md), and `contributors/`.
- **Independent branding:** Upstream ArtCraft brand marks and app icons have been removed and replaced with DesignStrike's first-party icon artwork (`assets/branding/DesignStrike.ico`, `DesignStrike-128.png`, `DesignStrike-256.png`, `DesignStrike-logo.png`, `DesignStrike-logo.svg`; see [asset provenance](assets/branding/DesignStrike-logo.provenance.json)). DesignStrike is independent of and not endorsed by ArtCraft.
- **Publisher:** Published by **Pro WebDev Solutions (PWDS)** as part of the PWDS Strike Suite. The PWDS publisher mark (`assets/branding/PWDS-logo.png`) has [separate brand terms](assets/branding/LICENSE-brand.txt).
