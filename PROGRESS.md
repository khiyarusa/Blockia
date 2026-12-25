# PROGRESS — Blockia

Evidence ledger. A stage is done only with: pushed commit + green CI +
evidence below (tests / boot log / screenshots). Never the agent's claim.

## Documentation phase (2026-12-25)

- Docs 00–14, stages 00–59, 10 Blockia skills written; 6 MIT OpenCode
  skills vendored (vekzz-dev/opencode-skills @ 4af6435) and the official
  Fabric example mod vendored as reference (FabricMC/fabric-example-mod
  branch 26.4.1 @ 3801e90, CC0). See docs/08 for source/license/version.
- Pins locked: Minecraft 26.4.1, Fabric Loader 0.20.1,
  Fabric API 0.170.1+26.4.1, Loom 1.20, Gradle 9.9.4, JDK 25.
- Next: stage 02 (project format, save/load, recovery), then the rest of the
  00–09 slice and the hard stop for Amin's visual approval.

## Stage log

| Stage | Commit | CI | Evidence |
|---|---|---|---|
| 00 | 6337ea0 | success (rust, frontend, docs) | Cargo workspace + Rust core/devserver, Svelte 5 + Vite + TS 5 frontend, Tauri 2 shell manifest, rust-toolchain 1.101.0, `Cargo.lock` + `frontend/pnpm-lock.yaml`, CI fmt/clippy/test + svelte-check + build + bundle budget, `scripts/perf.sh` skeleton, pins in docs/08; local: `cargo test --workspace` pass, `/api/health` returns pinned target |
| 01 | ff55cb7 | success (rust, frontend, docs) | `blockia-core` IR (Item/Block/Texture/Recipe/LangEntry), typed Command Bus with requires/ensures/inverse, transactions + undo/redo history with Persian labels/actors, canonical JSON `golden/canonical-project.json`; proptest: apply→undo identity, rollback exact, serialize roundtrip, validation no-panic, rename rewrite/refuse; `cargo test` 4 unit + 6 property cases pass |
| 02 | 5576461 | success (rust, frontend, docs) | `project_io`: canonical project folder + zip, atomic save + `.bak`, autosave isolated in `autosave.json` (never touches manual), recent projects, schema migration v0→v1, repair mode naming exact field/line; tests: kill-during-save, backup recovery, hand-edited JSON exact `nodes.<uuid>.maxStack`, autosave stale race, zip round-trip, migration; 16 Rust tests total pass |
| 03 | 588f7cc | success (rust, frontend, docs, visual) | Design system tokens + Vazirmatn v33.003 (OFL in repo), 24 original SVG icons, RTL shell with 36px top/right bars, floating glass inspector, creator corner «ساختهٔ امین», objects/history/settings panels, Persian command palette (Ctrl+K); docs/08 licenses; 8 screenshots at 1280x800 + 1024x640 with `screenshots/visual-report.json` (canvas 92.8%/91.1%, 0 vertical text, 0 overflow, Vazirmatn loaded); CI visual job green |
| 04 | 150c172 | success (rust, frontend, docs, visual) | Three.js r188 WebGL2 product-shot preview (`Preview3D.svelte`): lit key/rim/fill/hemisphere rig, ground shadow + pedestal, nearest-neighbor DataTexture, orbit drag + wheel zoom + idle rotation stop, adaptive pixel-ratio scaler, camera flight + `focus_object` API, texture in-place swap; `screenshots/preview-metrics.json`: camera flight & focus moved, paint swap **0.4–0.7 ms** (<16 ms), 12 draw calls / 1724 tris / 7 geometries (bounded), headless CI uses SwiftShader software GPU (measured ~1.5 fps there; 60 fps target applies to hardware GPU, noted honestly); 5 preview screenshots 1280x800 + 1024x640 pass visual report |
| 05 | bf64c81 | success (rust, frontend, docs, visual) | Rust `texture.rs`: 5 seeded procedural generators (ore/planks/stone/metal/leaves, palettes, 16/32/64/128), deterministic «خوشگلش کن» shading, Rust-only `encode_png` (valid PNG signature/dimensions/deterministic tested); new commands `GenerateTexture`, `ShadeTexture`, `SetTextureProvenance` (+ inverse patch, property tests); `PainterPanel.svelte`: 16/32/64 canvas grid, pencil/fill/line/rect/eyedropper/mirror, 6 palettes, custom color, generators+seed, provenance editor, new texture; `painter-test.mjs`: paint→live preview swap **0.4 ms**, undo exact round-trip, shading+undo, generator+provenance+undo; 4 painter screenshots 1280x800+1024x640 pass visual report; docs/14 commands updated |
| 06 | 8994d46 | success (rust, frontend, docs, visual) | Rust id suggestions/transliteration (`sughr.rs`, tested), `CreateItem` defaults + Persian duplicate-id at field test; `ItemPanel.svelte`: one-minute create flow with auto-suggested id + texture wiring, name fa/en, id rename with Persian collision at field, stack/rarity/glint, texture picker+painter shortcut, advanced lore/tooltip color/fire-resistant/creative tab, handheld/inventory preview toggle (`Preview3D` pose); `item-test.mjs`: create with defaults (4.9 s headless software incl. 450 ms suggest wait), edit stack 16, glint on, both view modes, Persian collision «این شناسه قبلاً…» at field with no extra item, create second, single undo; 4 item screenshots 1280x800+1024x640 pass visual report |
| 07 | 5559347 + CI fix 2c5f693 | success (rust, frontend, docs, visual) | Rust block codegen (`codegen.rs`): cube model, blockstate, self-drop loot table, mineable tags from tool+tier, determinism/golden tests; `BlockPanel.svelte`: hardness/resistance/tool+tier/light/sound/map color with real Persian validation at field; `Preview3D` block reactions; `block-test.mjs` + `screenshots/block-metrics.json`: roughness 0.923→0.902 on hardness 8, emissive 0.75 + lightIntensity 8.83→12.5 on light 15, tags `mineable/axe`+`needs_diamond_tool`, Persian range/collision errors, undo restores tier; 4 screenshots `stage07-*` 1280x800+1024x640 pass visual report (canvas 92.8%/91.0%); `preview-metrics.mjs` focus check polls off-axis camera movement up to 10s for slow SwiftShader (CI run 51864511004 all jobs green; includes earlier red run 51862012271 fixed in 2c5f693) |
