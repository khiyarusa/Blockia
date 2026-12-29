# Fixture provenance

| File | Source | Author | License | Date | Note |
|---|---|---|---|---|---|
| `sample.bbmodel` | hand-authored original for Blockia | Blockia team | CC0-1.0 | 2026-12-25 | Cube model for `.bbmodel` round-trip tests |
| `sample-entity.bbmodel` | hand-authored original for Blockia | Blockia team | CC0-1.0 | 2026-12-26 | Two-bone entity model for `.bbmodel` import tests |
| `ember_chime.ogg` | synthesized 440 Hz sine tone with short attack/release, encoded once with Xiph libvorbis 1.3.7 (not bundled) | Blockia team | CC0-1.0 | 2026-12-28 | Mono 44.1 kHz 0.6 s Ogg Vorbis; no Mojang audio |
| `ember_whoosh.ogg` | synthesized 320→180 Hz falling sine with tremolo, encoded once with Xiph libvorbis 1.3.7 (not bundled) | Blockia team | CC0-1.0 | 2026-12-28 | Mono 44.1 kHz 0.45 s Ogg Vorbis; no Mojang audio |

## Stage 42 import test archives (2026-12-29)

- `fixtures/sample-datapack.zip`, `fixtures/malicious-slip.zip`, `fixtures/malicious-abs.zip`: original synthetic archives authored in this repo (CC0-1.0, Amin/Blockia) solely for import tests; no Mojang files or real game assets are included.

## Stage 55 crash log fixtures

`fixtures/crash/*.log` are original synthetic log snippets written for Blockia
(CC0-1.0, author: Blockia team) to test crash classification and secret/path
sanitization. They contain no real user paths or credentials.
