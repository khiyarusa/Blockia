# Stage plan (60 stages)

## Protocol

Earliest incomplete stage first. Load the skills named in the stage file.
Small steps, brief thinking, never wait for approval inside a stage.
Stage done = pushed commit + green CI + PROGRESS.md evidence
(+ screenshots for visual stages, + boot-test log where export is touched).
Red CI: read the failure log and fix first, same run.
Stuck >20 minutes on one bug: skip it, note it in PROGRESS.md, continue.

## Hard stop after the first slice

Stages 00-09 build the vertical slice: item + block + recipe + painted
textures, live 3D preview, one visible live agent edit, real jar booting on
a headless Fabric server. After stage 09: commit screenshots, record boot
evidence, and **STOP**. No stage 10+ work until Amin visually approves.

## The 60 stages

| Stage | Title | Skills |
|---|---|---|
| 00 | [Repo, CI and toolchain pins](stages/stage-00.md) | tauri-rust-core, frontend-engineering |
| 01 | [IR core and Command Bus](stages/stage-01.md) | tauri-rust-core, minecraft-registry-data |
| 02 | [Project format, save/load, recovery](stages/stage-02.md) | tauri-rust-core |
| 03 | [Design system and app shell (RTL)](stages/stage-03.md) | persian-rtl-ui, visual-qa-gate, frontend-design-anti-slop, ui-components |
| 04 | [3D preview engine](stages/stage-04.md) | threejs-weak-pc, visual-qa-gate |
| 05 | [Texture painter](stages/stage-05.md) | texture-model-legal, threejs-weak-pc |
| 06 | [Item builder](stages/stage-06.md) | minecraft-registry-data, persian-rtl-ui |
| 07 | [Block builder](stages/stage-07.md) | minecraft-registry-data, texture-model-legal |
| 08 | [Recipe grid and Fabric codegen v1](stages/stage-08.md) | fabric-mod-codegen, gradle-boot-test, java-junit |
| 09 | [Boot test, agent live slice, HARD STOP](stages/stage-09.md) | ai-tool-safety, gradle-boot-test, visual-qa-gate |
| 10 | [Validation engine deep](stages/stage-10.md) | minecraft-registry-data, tauri-rust-core |
| 11 | [Food system](stages/stage-11.md) | fabric-mod-codegen, minecraft-registry-data |
| 12 | [Tools and weapons](stages/stage-12.md) | fabric-mod-codegen, minecraft-registry-data |
| 13 | [Armor sets](stages/stage-13.md) | texture-model-legal, fabric-mod-codegen |
| 14 | [Block families and variants](stages/stage-14.md) | fabric-mod-codegen, texture-model-legal |
| 15 | [Model editor deep](stages/stage-15.md) | threejs-weak-pc, texture-model-legal |
| 16 | [Loot tables visual](stages/stage-16.md) | minecraft-registry-data, fabric-mod-codegen |
| 17 | [Tags and datapack generation](stages/stage-17.md) | minecraft-registry-data |
| 18 | [Language and naming wizard](stages/stage-18.md) | persian-rtl-ui |
| 19 | [Creative tabs, search, object browser](stages/stage-19.md) | frontend-engineering, threejs-weak-pc |
| 20 | [Mob builder basics](stages/stage-20.md) | fabric-mod-codegen, minecraft-registry-data |
| 21 | [Mob model and UV editor](stages/stage-21.md) | texture-model-legal, threejs-weak-pc |
| 22 | [Animation timeline](stages/stage-22.md) | threejs-weak-pc, visual-qa-gate |
| 23 | [Behavior sentence builder](stages/stage-23.md) | fabric-mod-codegen, persian-rtl-ui |
| 24 | [Spawning and biome hooks](stages/stage-24.md) | fabric-mod-codegen, minecraft-registry-data |
| 25 | [Biome editor](stages/stage-25.md) | minecraft-registry-data, fabric-mod-codegen |
| 26 | [Ores, features, structures](stages/stage-26.md) | fabric-mod-codegen, gradle-boot-test |
| 27 | [Enchantments](stages/stage-27.md) | fabric-mod-codegen, minecraft-registry-data |
| 28 | [Potion effects and brewing](stages/stage-28.md) | fabric-mod-codegen |
| 29 | [Particles](stages/stage-29.md) | threejs-weak-pc, fabric-mod-codegen |
| 30 | [Sounds and music](stages/stage-30.md) | texture-model-legal, fabric-mod-codegen |
| 31 | [GUI screens](stages/stage-31.md) | fabric-mod-codegen, visual-qa-gate |
| 32 | [Machines and block entities](stages/stage-32.md) | fabric-mod-codegen, gradle-boot-test |
| 33 | [Crops and plants](stages/stage-33.md) | fabric-mod-codegen, texture-model-legal |
| 34 | [Fluids](stages/stage-34.md) | fabric-mod-codegen |
| 35 | [Custom commands](stages/stage-35.md) | fabric-mod-codegen, persian-rtl-ui |
| 36 | [Advancements](stages/stage-36.md) | minecraft-registry-data |
| 37 | [Dimensions and portals](stages/stage-37.md) | fabric-mod-codegen, gradle-boot-test |
| 38 | [Config system](stages/stage-38.md) | fabric-mod-codegen |
| 39 | [Direct Java editor](stages/stage-39.md) | frontend-engineering, fabric-mod-codegen |
| 40 | [Agent full toolset and safety](stages/stage-40.md) | ai-tool-safety |
| 41 | [Agent compile-boot-fix loop](stages/stage-41.md) | ai-tool-safety, gradle-boot-test |
| 42 | [Import existing mod/datapack](stages/stage-42.md) | texture-model-legal, tauri-rust-core |
| 43 | [Standalone datapack/resourcepack export](stages/stage-43.md) | minecraft-registry-data |
| 44 | [Redstone components](stages/stage-44.md) | fabric-mod-codegen, minecraft-registry-data |
| 45 | [Villager professions and trades](stages/stage-45.md) | fabric-mod-codegen, minecraft-registry-data |
| 46 | [NeoForge abstraction layer](stages/stage-46.md) | fabric-mod-codegen, solution-design |
| 47 | [NeoForge codegen parity gate](stages/stage-47.md) | gradle-boot-test, fabric-mod-codegen |
| 48 | [Version migration wizard](stages/stage-48.md) | tauri-rust-core, gradle-boot-test |
| 49 | [Publish flow (Modrinth/CurseForge)](stages/stage-49.md) | ai-tool-safety, changelog-maintenance |
| 50 | [Project sharing and templates](stages/stage-50.md) | texture-model-legal, visual-qa-gate |
| 51 | [Performance profiler and mod lint](stages/stage-51.md) | threejs-weak-pc, tauri-rust-core |
| 52 | [Accessibility and English UI](stages/stage-52.md) | persian-rtl-ui, frontend-engineering |
| 53 | [Onboarding and in-tool help](stages/stage-53.md) | persian-rtl-ui, visual-qa-gate |
| 54 | [GameTest harness deep](stages/stage-54.md) | gradle-boot-test, java-junit |
| 55 | [Crash log analyzer](stages/stage-55.md) | gradle-boot-test, ai-tool-safety |
| 56 | [Client playtest orchestration](stages/stage-56.md) | gradle-boot-test |
| 57 | [Release packaging](stages/stage-57.md) | changelog-maintenance, tauri-rust-core |
| 58 | [Beta program and feedback loop](stages/stage-58.md) | visual-qa-gate, changelog-maintenance |
| 59 | [Hardening and v1](stages/stage-59.md) | visual-qa-gate, ai-tool-safety, frontend-design-anti-slop |

## Slice map

- 00-09 vertical slice + hard stop (Amin visual approval).
- 10-19 depth of items/blocks/data/language/browser.
- 20-29 mobs, behavior, world, enchantments/effects/particles.
- 30-39 sounds, GUI, machines, crops, fluids, commands, advancements, dimensions, config.
- 40-49 direct Java, full agent, import/export, NeoForge parity, migration, publishing.
- 50-59 sharing/templates, performance, accessibility/i18n, onboarding, crash analysis, client playtest, release, v1 hardening.
