# Blockia

**Blockia** — مادساز ماینکرفت برای کسایی که برنامه‌نویسی بلد نیستن، بدون اینکه قدرت از دست بره.
A Minecraft Java mod maker for people who don't program — without losing power.

Build items, blocks, food, tools, armor, recipes, loot, mobs with behavior,
biomes, structures, enchantments, effects, GUIs and sounds through forms,
visual grids, sentence builders and timelines, with a live 3D preview — and
export a real, installable **Fabric mod jar** for Minecraft **26.4.1**.
An in-tool AI agent (your own API key, stored in the OS keyring) can build
alongside you, visibly, then compile, boot-test on a real Fabric server,
read the logs and fix its own errors.

- Stack: Tauri 2 + **Rust** heavy core, Svelte 5/TypeScript UI only,
  Three.js preview, Java 25 only as generated mod output.
- Target pins: Minecraft 26.4.1, Fabric Loader 0.20.1,
  Fabric API 0.170.1+26.4.1, Loom 1.20, Gradle 9.9.4, JDK 25.
- Persian-first, human copy, correct RTL. ساختهٔ امین.

## Status

Documentation-complete, pre-code. The 60-stage plan lives in
[`docs/13-stage-plan.md`](docs/13-stage-plan.md); building agents start at
[`MASTER-PROMPT.md`](MASTER-PROMPT.md). First slice = stages 00–09, then a
hard stop for the owner's visual approval.

## Legal

Blockia distributes no Mojang/Microsoft assets. Textures and models are made
by the tool, drawn by the user, or free-licensed with recorded provenance
(see `docs/05-texture-model-legal.md` and `docs/08-tools-versions-licenses.md`).
Minecraft is a trademark of Mojang/Microsoft; Blockia is not affiliated.
