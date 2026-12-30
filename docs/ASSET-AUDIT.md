# v1.0.0 asset provenance audit

Audited by `scripts/audit-v1.mjs` in CI `release-package` job (`screenshots/audit-v1.json`):

- No `assets/minecraft` directory and no Mojang/Microsoft textures, models, sounds, lang or code in repo/templates/exports. All textures/icons/music discs/particles/emblem art are procedurally generated in Rust from user colors/provenance or original SVG/CC0 art.
- `fixtures/` binaries (Ogg Vorbis tones, sample datapacks/zips, crash logs) are documented in `fixtures/PROVENANCE.md` with source/license; fixture audio synthesized offline once with Xiph libvorbis (not bundled/linked).
- Vendored Fabric example mod `tools/vendor/fabric-example-mod`: CC0-1.0 + SOURCE.md + LICENSE retained; vendored MIT skills keep LICENSE-MIT.txt + SOURCE.md; Vazirmatn font OFL license retained; repo license MIT (`LICENSE`).
- Original Blockia templates (`ember_lantern_tpl`, `camp_bite_tpl`, `ember_tiles_tpl`) use procedural 16×16 textures with CC0-1.0 provenance recorded on nodes and in `PROVENANCE.md` inside share bundles; no Mojang-like copied assets.
- Screenshots are real captures of the Blockia UI/Three.js preview (own app, not Minecraft assets).
- Import from user's own Minecraft install remains local-only reference; exports never embed copied Mojang files; archive analyzer blocks `assets/minecraft`/`data/minecraft`.
