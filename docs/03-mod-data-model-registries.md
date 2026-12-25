# Mod data model and registries

## Overview

How Blockia models a Fabric mod: registry-first, id-safe, and honest about
what Minecraft actually allows. The IR (docs/01) maps onto Minecraft's
registries; validation knows the rules of each registry so the user hears
about a problem in Persian in the form, not from a crashed game.

## Registry map

| IR node | Minecraft registry / data | Codegen artifact |
|---|---|---|
| Item, FoodProfile, ToolProfile | `ITEM` | Java registration + model JSON + lang |
| Block, Crop, Machine | `BLOCK` (+ `BLOCK_ENTITY_TYPE` for machines) | Java + blockstate/model JSON + loot |
| Mob | `ENTITY_TYPE` | Java entity class + renderer + attributes |
| Enchantment | data-driven enchantment JSON (26.x) | datapack JSON in jar |
| Effect | `MOB_EFFECT` | Java |
| Sound | `SOUND_EVENT` | Java + `sounds.json` + OGG |
| Particle | `PARTICLE_TYPE` | Java + particle JSON + textures |
| Biome | data-driven biome JSON + Fabric biome modification API | datapack JSON + Java hook |
| Structure/Feature | configured/placed feature + structure JSON | datapack JSON |
| Recipe | recipe JSON (shaped/shapeless/smelting/...) | datapack JSON |
| LootTable | loot table JSON | datapack JSON |
| Advancement | advancement JSON | datapack JSON |
| Dimension | dimension + dimension type JSON | datapack JSON |
| Fluid | `FLUID` | Java + models |
| Command | Brigadier via Fabric command API | Java |
| GuiScreen | `MENU` (screen handler) | Java + client screen |
Exact API names for the pinned version are verified against the vendored
template and Fabric docs at stage 08, then locked in docs/04 — never guessed
from memory of older versions, because 26.x renamed things.

## Ids and namespaces

- Mod id: `[a-z][a-z0-9_]{1,63}`, chosen in a wizard that checks collisions
  with well-known mod ids and explains namespaces in one Persian sentence.
- Object ids: same charset, auto-suggested from the Persian/English name
  (transliteration table for Persian names, editable), uniqueness enforced
  per registry by command requires-clauses.
- Renaming an id is a transaction that rewrites every reference (recipes,
  loot, lang, models, tags) or refuses with a list of blockers.
- Vanilla references (`minecraft:diamond`) are picked from a searchable
  catalogue built from data the tool generates itself or reads from the
  user's own install — never from bundled Mojang assets (docs/05).

## Tags, groups, creative tabs

TagSets are first-class nodes: pick members visually, Blockia emits tag JSON
for blocks/items/entity types and wires tool-mineable tags (`mineable/pickaxe`
style) from the block form's «با چه ابزاری کنده می‌شه؟» choice. Creative tabs:
default one tab per mod with the mod icon; advanced users can split tabs and
order entries by drag-and-drop. Search inside the tool covers Persian names,
English names, and ids.

## Data components and item settings

Modern Minecraft items are component-driven. The item form exposes the
components beginners actually want (max stack, rarity, glint, food, tool,
equippable, damageable, fire-resistant, lore lines, custom name color) as
plain-Persian controls; the full component list is available in advanced mode
with range validation. Codegen emits component settings in Java registration
or data components exactly as the pinned version expects — verified by the
boot test, because a wrong component name fails at registry freeze.

## Block properties that matter

Hardness, blast resistance, required tool + tier, slipperiness, jump factor,
light emission/opacity, sound group, map color, piston behavior, flammability,
random ticking, suffocation/occlusion shape, and blockstate properties
(facing, half, waterlogged, powered, age for crops) each have a form control
with a human explanation and a live preview consequence where possible
(e.g. light emission glows in the 3D preview). Shapes (full cube, slab, stair,
fence, pane, custom boxes) are picked visually; collision/outline shapes are
derived, with an advanced box editor.

## Worldgen data honesty

Biomes, features, and structures are data-driven JSON with strict schemas.
Blockia validates against schemas it maintains for the pinned version and
shows schema errors as Persian form errors. Ore generation is a friendly
special case («این سنگ کجا پیدا بشه؟» depth, vein size, rarity sliders with a
depth-chart preview) that compiles to configured/placed features. Anything
the data format cannot express is said plainly, with the direct-Java door
offered — never silently dropped.

## Version pinning inside the project

A project records its target Minecraft/loader/API pins. Opening a project
pinned to an older version offers the migration wizard (stage 48) and never
silently retargets. Export always states the exact versions in
`fabric.mod.json` depends block so the game itself refuses a wrong-version
install with a clear message instead of crashing mysteriously.
