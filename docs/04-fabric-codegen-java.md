# Fabric code generation (Java output)

## Overview

Codegen turns IR into a complete, professional Fabric mod project: Java
sources, `fabric.mod.json`, mixins config only when needed, data and asset
JSON, lang files (fa + en), textures, sounds, Gradle build files with pinned
versions (Minecraft 26.4.1, Loader 0.20.1, Fabric API 0.170.1+26.4.1, Loom 1.20.2,
Gradle 9.9.4, Java 25), and a README for the mod. The reference for
project shape is the vendored official template
`tools/vendor/fabric-example-mod` (CC0, commit recorded in its SOURCE.md) —
adapted, never shipped as-is.

## Generated project shape

```
<modid>/
  build.gradle  settings.gradle  gradle.properties  gradlew[.bat]
  gradle/wrapper/...
  src/main/java/<package>/  <Mod>Mod.java, registry/, item/, block/, entity/...
  src/client/java/<package>/client/  renderers, screens, particles
  src/main/resources/fabric.mod.json, <modid>.mixins.json (only if mixins used)
  src/main/resources/assets/<modid>/ models/, blockstates/, textures/, lang/, sounds.json
  src/main/resources/data/<modid>/ recipes/, loot_tables/, tags/, worldgen/, advancement/
  README.md  LICENSE (user-chosen)
```
Split client/common source sets exactly like the template; common code never
references client classes (a classic crash on dedicated servers — codegen
keeps them apart by construction and a lint checks imports).

## Java code quality bar

Generated Java must look hand-written by a careful modder: meaningful names,
one class per concept, registry helper classes, no 3000-line god file, no
dead code, comments in English explaining *why* where non-obvious, formatted
with a pinned formatter. It compiles warning-clean (`-Xlint:all`, documented
suppressions only). Direct-Java user files are preserved verbatim in a
`custom/` package with a clear boundary: codegen never overwrites user files,
and a merge report shows what changed on re-export.

## Registration patterns

Items/blocks/entities/effects/sounds register through generated registry
classes using the pinned version's official (Mojang) mappings — 26.x is
non-obfuscated, Loom plugin id `net.fabricmc.fabric-loom` (the `-remap`
variant is for <=1.21.11 and must not be used). Fabric API usage is limited
to stable, documented APIs; every API used is listed in a generated
`BLOCKIA-APIS.md` in the export so a human can audit dependencies. Mixins are
a last resort: each generated mixin needs a justification comment and a
boot-test assertion; behavior that Fabric API/events can do never uses mixins.

## Data and asset generation

Models/blockstates/recipes/loot/tags/lang/worldgen JSON are generated from IR
with canonical formatting and schema validation before writing. Texture PNGs
come from the texture engine (docs/05) at exact sizes (16x16 default, 32/64
allowed with a performance note). Lang files: `fa_ir.json` and `en_us.json`
always both emitted; missing translations fall back visibly in the tool, not
silently in game. `fabric.mod.json` carries id, version, authors, license,
icon, entrypoints, depends (minecraft/loader/fabric-api pins), and the
removable Blockia credit.

## Determinism and diffs

Same IR + same pins => byte-identical sources (sorted keys, stable ordering,
no timestamps in generated files; build timestamps live only in jar manifest
and are excluded from golden comparisons). Re-export shows a human diff
summary («۳ فایل عوض شد») before overwriting a previous export folder, and
never deletes files it did not generate.

## Build integration

Blockia bundles or downloads-on-first-use (with checksum verification and a
clear Persian explanation) a JDK 25 and the Gradle wrapper distribution;
export builds run `./gradlew build` as a bounded subprocess with streamed,
translated progress («در حال کامپایل…») and full log preserved. Offline
behavior is honest: first build needs network for Minecraft/Fabric artifacts
from official Mojang/Fabric mavens; afterwards the Gradle cache makes builds
offline-capable, and the tool says which state it is in.

## NeoForge abstraction (later stages)

Codegen has a target interface from stage 46: IR -> common data/assets
(shared) + loader-specific Java/metadata. NeoForge export ships only when the
parity gate (stage 47) proves the same golden mod boots on NeoForge with the
same registries. Until then the UI says «به‌زودی» and offers Fabric — never a
broken jar.
