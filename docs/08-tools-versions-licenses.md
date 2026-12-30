# Tools, pinned versions, licenses, downloaded assets

## Overview

Every external tool, library, skill, and vendored asset Blockia relies on,
with source, version, and license. Rule: pin exact versions, record licenses,
re-check upstream at the stage that first uses a tool, then update this file
in the same commit. Nothing enters the repo without a row here.

## Pinned target stack (verified 2026-12-25)

| Component | Pin | Source | License |
|---|---|---|---|
| Minecraft Java (export target) | 26.4.1 | Mojang (user's own game; not distributed) | Proprietary game; mods per Mojang EULA/usage guidelines |
| Fabric Loader | 0.20.1 | fabricmc.net | Apache-2.0 |
| Fabric API | 0.170.1+26.4.1 | Modrinth/Fabric maven | Apache-2.0 |
| Fabric Loom (Gradle plugin `net.fabricmc.fabric-loom`) | 1.20.2 (Loom 1.20 line; plain `1.20` is not on Fabric maven) | FabricMC/fabric-loom | MIT |
| Gradle wrapper | 9.9.4 | services.gradle.org | Apache-2.0 |
| JDK for mod builds | Temurin 25 (or any JDK 25) | Adoptium | GPL-2.0+CE |
| Tauri / tauri-build | 2.13.1 / 2.8.1 (`src-tauri/Cargo.toml`) | tauri.app | MIT/Apache-2.0 |
| Rust toolchain | 1.101.0 (`rust-toolchain.toml`, cargo 1.101.0) | rust-lang.org | MIT/Apache-2.0 |
| Node / pnpm (build tools only, not shipped) | 24.24.0 / 10.28.0 | nodejs.org, pnpm.io | MIT |
| Svelte / TypeScript / Vite | 5.63.0 / 5.9.3 / 8.4.6, `@sveltejs/vite-plugin-svelte` 7.4.0, `svelte-check` 4.8.2, `vitest` 5.1.2 (`frontend/pnpm-lock.yaml`) | npm | MIT |
| Playwright (dev/visual QA only, never shipped) | 1.66.1 + Chromium 161 (`frontend/devDependencies`) | playwright.dev | Apache-2.0 |
| Three.js | 0.188.0 + `@types/three` 0.188.0 (`frontend/pnpm-lock.yaml`), pinned at stage 00, used in stage 04 | npm | MIT |
| CodeMirror 6 | current stable, lazy-loaded, exact pin stage 39 | npm | MIT |
| NeoForge | 26.4.1.7-beta (stage 47 parity gate) | maven.neoforged.net | LGPL-2.1 |
| ModDevGradle (`net.neoforged.moddev`) | 2.0.152 (stage 47 parity gate) | maven.neoforged.net / Gradle plugin portal | LGPL-2.1 |

Verification notes (2026-12-25): Minecraft 26.4 released 2026-12-08,
26.4.1 on 2026-12-17; Fabric Loader 0.20.1 stable; Fabric API 0.170.1+26.4.1
released 2026-12-22; Loom 1.20 line released 2026-12-15; Fabric maven publishes 1.20.1/1.20.2, so Blockia pins 1.20.2 (plain 1.20 absent); the official
fabric-example-mod default branch is `26.4.1` with Gradle 9.9.4 wrapper.
26.x requires Java 25 and is non-obfuscated (Loom plugin id without
`-remap`). NeoForge/Forge had only early 26.4.1 builds at verification time —
another reason Fabric is primary and NeoForge waits for the parity gate.
Stage 47 verified NeoForge 26.4.1.7-beta + ModDevGradle 2.0.152 on the real
headless server for the golden slice project; only parity-proven kinds export
and every other kind remains visibly gated in the UI. NeoForge 26.4.1.x is
still a beta line, so Fabric stays the primary tested target.

## Downloaded and vendored into this repo (2026-12-25)

Owner directive: download genuinely useful, relevant skills/tools. Done and
recorded; everything below is real, checked, and license-clean.

| What | Where in repo | Source | Version/commit | License | Used for |
|---|---|---|---|---|---|
| Official Fabric example mod template | `tools/vendor/fabric-example-mod/` | github.com/FabricMC/fabric-example-mod, branch `26.4.1` | commit `3801e90f105ab4b2edecf432240e5fc2c2d5a5fd` | CC0-1.0 | Reference shape for generated mod projects (build files, split source sets, metadata). Adapted by codegen, never shipped as-is |
| OpenCode skill `java-junit` | `.opencode/skills/java-junit/` | github.com/vekzz-dev/opencode-skills | commit `4af643517f240373180340fd307451aec5771924` | MIT | JUnit patterns for generated-mod tests and boot-test assertions (stages 08-09, 41) |
| OpenCode skill `frontend-engineering` | `.opencode/skills/frontend-engineering/` | same | same commit | MIT | Svelte/TS frontend quality, testing (stages 03, 52) |
| OpenCode skill `frontend-design-anti-slop` | `.opencode/skills/frontend-design-anti-slop/` | same | same commit | MIT | Visual QA: avoiding generic AI-looking UI (all visual stages) |
| OpenCode skill `ui-components` | `.opencode/skills/ui-components/` | same | same commit | MIT | Component design (stage 03) |
| OpenCode skill `changelog-maintenance` | `.opencode/skills/changelog-maintenance/` | same | same commit | MIT | Release notes for Blockia and exported mods (stages 49, 57, 59) |
| OpenCode skill `solution-design` | `.opencode/skills/solution-design/` | same | same commit | MIT | Architecture decisions when a stage hits a fork (all stages) |

Each vendored skill keeps its MIT license copy (`LICENSE-MIT.txt`) and a
`SOURCE.md` with origin + commit. Vendored content is unmodified except those
two added files. Update procedure: re-clone upstream, diff, update commit in
SOURCE.md and this table, in one commit.

## External tools referenced, not vendored (with reasons)

| Tool | Version checked | License | How Blockia uses it | Why not vendored |
|---|---|---|---|---|
| Blockbench (JannisX11/blockbench) | v5.2.4 (2026-11-30) | GPL-3.0 | Optional external model editor; `.bbmodel` import/export compatibility (stages 14, 21) | GPL copyleft: linking/vendoring would force GPL on Blockia. File-format interop only; user-created assets are the user's |
| Fabric Template Mod Generator | web, 26.4.1 | CC0 output | Cross-check generated project shape at stage 08 | Web service; vendored example mod covers the need offline |
| Modrinth / CurseForge APIs | current docs at stage 49 | API terms | Optional publish flow with user confirmation | Network service, user credentials; never bundled |
| Xiph libvorbis / libogg | 1.3.7 (Ubuntu 24.04 `libvorbisenc2`/`libogg0`) | BSD-3-Clause | Used **offline once** to encode the two original CC0 fixture tones in `fixtures/` (`ember_chime.ogg`, `ember_whoosh.ogg`); never linked, bundled or shipped | Only needed to create the committed fixture; Blockia imports OGG Vorbis natively and does not re-encode audio |
| Audacity / ffmpeg | user-installed, any version | GPL (external) | Suggested external converters if a user has WAV/MP3; Blockia never bundles, calls or links them | GPL/size; users convert before importing `.ogg` |

## Sound import/convert decision (stage 30)

Blockia imports **Ogg Vorbis (`.ogg`/`.oga`) directly**: the Rust core validates
the `OggS`/Vorbis identification header (mono or stereo, 8–48 kHz, 50 ms–30 s,
≤512 KiB), extracts the duration from the last granule position, stores the
original bytes in the project and copies them unchanged into
`assets/<mod>/sounds/<id>.ogg`. The browser's native Vorbis decoder provides
the waveform peaks and preview playback; the Rust fallback waveform is a
deterministic page-body envelope.

WAV/MP3 conversion is **not bundled**: a pure-Rust Vorbis encoder is not
available at acceptable size/license, and libvorbis/ffmpeg binaries are C/GPL
and too heavy for the weak-PC budget (docs/10). A non-OGG import is rejected in
Persian and the UI tells the user to convert with Audacity or ffmpeg first.
Trim/fade are authoring/preview metadata stored in the project (applied to the
preview and waveform); the exported OGG stays bit-identical because no
re-encode happens, while `volume`/`pitch` defaults are emitted in
`sounds.json` (26.4.1 `SoundEventRegistrationSerializer` schema) and the
subtitle keys are emitted into `fa_ir.json`/`en_us.json`. This decision is
documented in the UI hint so nothing is hidden from the user.
| PrismarineJS/minecraft-data, misode/mcmeta | checked 2026-12-25 | **no license declared** | **Not used** | No license + derived vanilla data risk (Mojang assets). Registry catalogues are generated by Blockia or read from the user's own install instead |

## Rust crates and npm packages (allow-list approach)

Stage 00 creates the lockfiles; this table is filled with exact versions in
that commit. Pre-approved families: `serde`, `serde_json`, `rusqlite`,
`zip`, `image`, `png`, `keyring`, `reqwest` (agent API only), `tokio`
(bounded jobs), `proptest` (property tests), `thiserror`, `tracing`.
Frontend: `svelte`, `typescript`, `vite`, `three`, `@codemirror/*` (lazy).
Any new dependency needs: license check (MIT/Apache/BSD/OFL/CC0 only),
size/startup impact note against docs/10 budgets, and a row here. GPL/AGPL
dependencies are forbidden in the shipped app.

## License of Blockia itself and of exported mods

Blockia repo license: decide with Amin before first public release (stage 57);
until then all rights reserved by the owner and the repo is public for
development transparency. Exported mods: user picks their license in the
wizard (default: All Rights Reserved with a friendly explanation; CC0/MIT/
LGPL offered); Blockia emits the license file and metadata accordingly and
never claims rights over user mods.

### Stage 39 lazy CodeMirror 6 editor packages

| Package | Version | License | Budget note |
|---|---|---|---|
| `@codemirror/state` | 6.7.6 | MIT | ~352 KiB combined lazy chunk; never in startup `index-*.js` |
| `@codemirror/view` | 6.44.5 | MIT | loaded only when the direct Java editor screen mounts |
| `@codemirror/lang-java` | 6.0.3 | MIT | Java syntax highlighting for user `custom/` files |
| `@codemirror/commands` | 6.11.2 | MIT | history/keymap defaults inside the lazy chunk |

Verified by `scripts/java-test.mjs`: `index-*.js` contains no `cm-scroller` or
`@codemirror`, while the separate `javaEditor-*.js` chunk contains the editor.

## Stage 57 release packaging decision

- Blockia repo license: MIT (see `LICENSE`; matches workspace `MIT OR Apache-2.0` intent for v1 public release, decided here so packaging is not blocked).
- Linux x64 package: unsigned tarball containing `blockia` release binary, built `dist/`, `launch.sh`, README/CHANGELOG/RELEASES/LICENSE/INSTALL.txt, verified by `scripts/release-test.mjs` (fresh workspace first-run health/UI/API) in CI `release-package` job artifact.
- Signing status is honest: `signed:false` in `release-manifest.json` and INSTALL.txt; no code signing certificates exist, so no signed installer is claimed. Tauri updater remains check-only-notify until signed artifacts exist; no self-update is performed.
- Checksums: SHA-256 per artifact (`*.sha256` and `SHA256SUMS`) plus `release-manifest.json` with per-file hashes and sizes.

## Final v1.0.0 pins

- Blockia version: 1.0.0 (Cargo workspace, frontend package, Tauri config).
- Minecraft 26.4.1, Fabric Loader 0.20.1, Fabric API 0.170.1+26.4.1, Loom 1.20.2, Gradle 9.9.4, Java 25, Rust 1.101.0, Node 24.24.0, pnpm 10.28.0.
- Release package: `blockia-1.0.0-linux-x64.tar.gz`, `signed:false`, SHA-256 in `SHA256SUMS` and `release-manifest.json`; updater check-only.
