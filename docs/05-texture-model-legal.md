# Textures, models, and legal asset rules

## Overview

Blockia must never distribute Mojang/Microsoft assets, and must still make
beautiful mods. The answer: a real pixel-art texture painter, procedural
texture generation from user-chosen palettes/patterns, a box model editor,
and free-licensed starter assets with recorded provenance. The user's own
Minecraft installation may be read on their machine for reference; nothing
from it is copied into exports or uploads.

## Hard legal rules

1. No Mojang textures, models, sounds, lang files, or code in this repo, in
   the app bundle, in templates, or in exported mods. CI includes an asset
   audit (hash denylist approach is *not* used since that itself needs the
   assets; instead: every bundled asset must have a provenance record).
2. Every bundled/starter asset has `provenance`: source, author, license,
   URL, date. No provenance = does not ship. Licenses allowed: CC0, CC-BY
   (with attribution emitted into export credits), MIT/OFL for fonts/icons.
3. GPL assets/code (e.g. Blockbench itself, GPL-3.0) are **not** vendored or
   linked; Blockbench is supported as an external optional editor via
   `.bbmodel` import/export compatibility only (docs/08). Assets a user
   creates in Blockbench are theirs, per its README.
4. Reading the user's own Minecraft jar/install is local-only, opt-in, and
   used for reference previews/catalogues; exports never embed copied assets.
   The UI states this in plain Persian before first use.
5. User-imported textures/models/sounds: the import dialog asks «این فایل از
   کجاست؟» and records the answer in project provenance; exporting shows a
   credits/licence summary. Blockia does not police, but it never launders.

## Texture painter

- Canvas 16x16 default (32/64/128 selectable), zoom with pixel grid, pencil,
  fill, line, rectangle, eyedropper, mirror modes, palette management,
  onion-skin for animation frames, undo through the Command Bus
  (`PaintTexturePixels` batches strokes into one transaction).
- Live 3D preview updates per stroke (texture re-upload throttled to frame
  rate; Rust encodes PNG only on save/export).
- Starter palettes and pattern generators (ore speckles, planks, stone noise,
  gradient metal, leaves) are procedural Rust generators with seeds — original
  output, no copied pixels. A «خوشگلش کن» button applies tasteful shading
  (edge darkening, highlight) the user can undo.
- Armor, mob, and GUI textures use UV templates drawn by Blockia (original
  guide overlays) so beginners paint in the right places.

## Model editor

Box-based editor (elements with from/to, rotation, per-face UV, texture
assignment) matching Minecraft Java model JSON capabilities, with the same
>=90% canvas and lit preview. Presets: cube, slab, stair, fence, pane, cross
(plant), handheld item, bow/tool silhouettes. Validation enforces model JSON
limits (element bounds, rotation angles/origins) with Persian explanations.
`.bbmodel` import/export for Blockbench interop; glTF import is out of scope
for v1 (Minecraft models are boxes; honesty over breadth).

## Sounds

Stage 30 decision (details in docs/08): import **Ogg Vorbis directly** and
copy the original bytes into the export; no audio converter is bundled
(WAV/MP3 users convert externally with Audacity/ffmpeg, explained in Persian
in the import card). Waveform comes from the browser's native Vorbis decoder
with a deterministic Rust fallback; trim/fade are stored and applied in the
preview (the exported OGG is unchanged), volume/pitch defaults go into
`sounds.json`, subtitles into both lang files. The two fixture tones
(`fixtures/ember_chime.ogg`, `fixtures/ember_whoosh.ogg`) are original CC0
synthesized tones recorded in `fixtures/PROVENANCE.md`. No Mojang sounds;
user imports record license/author/note provenance. Recording from
microphone is optional and local-only.

## Icons and fonts

UI icons: original SVG set drawn for Blockia or an MIT/ISC icon set with
license file in repo (decide stage 03, record in docs/08). Persian font:
Vazirmatn (OFL) or equivalent, bundled with license. Mod icon generator:
compose the mod's own item/block render + background into a 128x128 icon —
original art from the user's own mod, always legal.
