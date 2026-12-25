<p align="center">
  <img src="assets/branding/DesignStrike-logo.svg" alt="DesignStrike product logo" width="128" height="128">
</p>

<p align="center">
  <img src="assets/branding/PWDS-logo.png" alt="PWDS publisher mark" width="120">
</p>
<p align="center"><strong>Published by PWDS</strong></p>

<h1 align="center">DesignStrike</h1>

**Open-source page layout in Rust.** Arrange text and artwork across pages in a native editor, keep editable documents, and export publications through a matching CLI.

**Status:** Early alpha. Source builds only; no installer or production release is offered.

## Rust direction and migration status

- **Target:** Rust-native page layout and publishing, adapting the selected DesignCraft foundation rather than restarting its existing Rust implementation.
- **Current implementation:** The [Cargo workspace](Cargo.toml) and [desktop entry point](apps/designcraft/src/main.rs) already use Rust for the editor, alongside document, text-composition, export and CLI crates.
- **Remaining migration:** Extend and validate that foundation. Real-publication text flow, font substitution, PDF appearance, IDML interoperability, print fidelity and packaging remain acceptance work; the early alpha is not production-publishing completion.

![DesignStrike current native editor with a repository-generated synthetic fixture](docs/images/designstrike-editor-windows2025-20261023.png)

*Unmodified 1024×768 native frame captured on a standard hosted Windows 2025 runner on 23 October 2026 in [successful run 40019662156](https://github.com/Gerbzz/DesignStrike/actions/runs/40019662156), exact source `3594b983788f2dc77e39be01ea22139374cc6160`. The real native page-layout editor showing page three of a generated five-page publication. The document was edited, saved and reopened. [Source, hashes and limits](docs/images/designstrike-editor-windows2025-20261023.provenance.json).*

Synthetic publication only; this native-editor image is not Windows PDF rasterization or production-print acceptance. Runtime and packaged icons are unchanged.

<details>
<summary>Earlier native capture and its original provenance</summary>

![DesignStrike native Windows editor showing the synthetic publication](docs/images/designstrike-editor-windows2025.png)

*An unmodified `ui.screenshot` from the real DesignStrike desktop process on a standard hosted Windows 2025 runner on 2026-10-15, showing page three of a synthetic publication. [See the green run](https://github.com/Gerbzz/DesignStrike/actions/runs/38746493794) and [the edited fifth page](docs/images/designstrike-edited-page-windows2025.png).*

</details>

DesignStrike is an independent early-alpha fork of the complete [DesignCraft](https://github.com/storytold/designcraft) Rust application. The workspace contains a native editor, document and layout engine, text composition, headless CLI, PDF and IDML interchange paths, and a web host. The features below are present in source; the [verification table](#validation-status) separates exercised behavior from untested capability.

## Features

- **Lay out publications:** pages and spreads, text frames, styles, images, parent pages, and bleeds are represented in the document model and editor.
- **Edit through commands:** the UI and control channel use the document engine. A synthetic five-page magazine was edited in the actual desktop process, saved, and reopened.
- **Export and interchange:** the CLI can export page PNGs and PDF and round-trip IDML in the tested synthetic workflow. Native `.designcraft` files and internal `designcraft-*` package names remain for compatibility.

![First page rasterized from a DesignStrike synthetic publication PDF on Ubuntu](docs/evidence/designstrike-pdf-page1.png)

*The cover rasterized from the **Ubuntu-generated** five-page synthetic PDF on 2026-10-15. [Pages two](docs/evidence/designstrike-pdf-page2.png), [three](docs/evidence/designstrike-pdf-page3.png), [four](docs/evidence/designstrike-pdf-page4.png), and [five](docs/evidence/designstrike-pdf-page5.png) are also retained. These are not Windows PDF renders.*

## Build and install

Install Rust 1.95 or newer and your platform's native graphics/windowing dependencies. The source keeps the compatible internal package names:

```sh
git clone https://github.com/Gerbzz/DesignStrike.git
cd DesignStrike
cargo build --locked -p designcraft -p designcraft-cli
cargo run --locked -p designcraft -- --sample
cargo run --locked -p designcraft-cli -- run --sample --export publication.pdf
```

These source commands do not create an installer. The [verification ledger](docs/DESIGNSTRIKE_STATUS.md) records exact tested commits, synthetic workflow evidence, and remaining publication gates.

## Validation status

| Environment | Result |
| --- | --- |
| [Windows 2025](https://github.com/Gerbzz/DesignStrike/actions/runs/38746493794) | Built the desktop editor and CLI; passed focused page-deletion and facing-page bleed regressions; drove the live editor to create and save a five-page document; captured [About](docs/images/designstrike-about-windows2025.png), the editor above, and [page five](docs/images/designstrike-edited-page-windows2025.png). A separate CLI process reopened the file and exported five PNG pages, PDF, and IDML. Its PDF was checked for page count and selectable text, **not rasterized on Windows**. |
| [Ubuntu 24.04](https://github.com/Gerbzz/DesignStrike/actions/runs/38729864589) | Built the full editor and CLI; passed 565 engine and 35 renderer library tests plus focused regressions; edited and reopened a five-page document; exported [the synthetic PDF](docs/evidence/designstrike-synthetic-publication.pdf) and page PNGs; rasterized and visually inspected all five PDF pages; and round-tripped five-page IDML. |
| Regression evidence | The [unfixed run](https://github.com/Gerbzz/DesignStrike/actions/runs/38729078701) reproduced page regeneration and inside-bleed faults; the [passing run](https://github.com/Gerbzz/DesignStrike/actions/runs/38729864589) verified the focused corrections. Scope and logs are in the [status ledger](docs/DESIGNSTRIKE_STATUS.md). |
| Text-wrap reflow | A [red run](https://github.com/Gerbzz/DesignStrike/actions/runs/38772114929) reproduced primary-story overset after enabling wrap. The [Ubuntu fix run](https://github.com/Gerbzz/DesignStrike/actions/runs/38772715516) passed the focused test, 566 engine and 35 renderer tests, and the five-page publication workflow; [Windows smoke](https://github.com/Gerbzz/DesignStrike/actions/runs/38772715620) also passed. |

The historical 2026-10-15 images and results in the table come from application work in [PR #1](https://github.com/Gerbzz/DesignStrike/pull/1). The new 2026-10-23 native capture above comes from [PR #5](https://github.com/Gerbzz/DesignStrike/pull/5), exact source `3594b983788f2dc77e39be01ea22139374cc6160`, in [run 40019662156](https://github.com/Gerbzz/DesignStrike/actions/runs/40019662156). The test publication is generated in code. Real publications still need checks for text flow, font substitution, overset, PDF appearance on Windows, preflight, IDML interoperability, and print fidelity. **No installer or production release is offered.**

## Credits and licenses

The full foundation is upgraded to [DesignCraft commit `aa3b8c146caf56966b5999a1df7563b81a8509a3`](https://github.com/storytold/designcraft/commit/aa3b8c146caf56966b5999a1df7563b81a8509a3) (v0.23.0, +9,326 commits ahead of the prior `a930276fd7462f3d9abd2fbb38544c94c0c911c8` baseline). The original [MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE) licences, [NOTICE](NOTICE), [ATTRIBUTION.md](ATTRIBUTION.md), [SOURCE_SCOPE.md](SOURCE_SCOPE.md), and [asset credits](ASSETS.md) remain. Upstream ArtCraft brand marks and app icons have been removed and replaced with DesignStrike's original editorial-D icon artwork (`assets/branding/DesignStrike.ico`, `DesignStrike-128.png`, `DesignStrike-256.png`).

DesignStrike is published by PWDS. Its existing mark has [separate brand terms](assets/branding/LICENSE-brand.txt). DesignStrike is independent of and not endorsed by ArtCraft.

## Product artwork

The DesignStrike product mark above has an original [SVG master](assets/branding/DesignStrike-logo.svg) and matching PNG. [Asset provenance](assets/branding/DesignStrike-logo.provenance.json) records how it was created and the exact file hashes. The PWDS publisher artwork and inherited software credits are unchanged. Existing screenshots retain the artwork visible in their original captured builds.
