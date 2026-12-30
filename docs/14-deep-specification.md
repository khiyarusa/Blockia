# Deep specification: node, command, behavior catalogues

## Overview

Authoritative catalogue for implementation. If a stage file and this document disagree, stop and fix the disagreement in the same commit — never silently pick one.

## How to read this catalogue

Every IR node kind, its fields, its authoring method, and its commands.
Stage files reference these names; codegen and validation implement exactly
these fields for the pinned version. Adding a field means updating this
catalogue, the form, validation, codegen, and golden tests in one commit.

## Node catalogue

| Node | Fields | Authoring | Key commands |
|---|---|---|---|
| Item | registry id, fa/en name, max stack, rarity, glint, fire-resistant, lore, tooltip color, model ref, texture ref, creative tab, components (advanced) | form + 3D preview | `CreateItem, SetItemField, RenameRegistryId` |
| Block | id, names, hardness, resistance, tool+tier, light, sound group, map color, shape/family, blockstate props, loot ref, tags | form + 3D preview | `CreateBlock, SetBlockField, GenerateBlockFamily` |
| FoodProfile | hunger, saturation, eat ticks, always edible, effects[], container return, eat animation, eat sound, consume particles | form section on item | `AttachFood, SetFoodField` |
| ToolProfile | kind (pickaxe/axe/shovel/hoe/sword/bow/crossbow), tier, mining speed, durability, enchantability, attack damage, attack speed, repair ingredient | form section | `AttachTool, SetToolField` |
| ArmorSet | material, defense[4], toughness, knockback resist, equip sound, textures per piece, layered sheets, trim note | set form + preview on stand | `CreateArmorSet, SetArmorField` |
| Recipe | type, pattern/grid or ingredients, result+count, cooking time/xp, group, unlock advancement | visual grid | `CreateRecipe, SetRecipeCell` |
| LootTable | context (block/mob/chest/fishing), pools with rolls, item entries (weight, min/max count, fortune bonus, silk touch, killed-by-player), raw JSON round-trip | visual cards + chance % + deterministic preview | `CreateLootTable, AddLootEntry, SetLootField, SetLootRawJson` |
| Mob | id, names, attributes, hitbox, model ref, animations, sounds, drops loot ref, spawn rules, presets (tame/breed/ride/boss) | form + model editor | `CreateMob, SetMobField` |
| BehaviorGraph | ordered sentences: trigger, condition, action, cooldown, priority | sentence builder | `AddBehaviorSentence, ReorderBehavior` |
| Biome | temperature, precipitation, colors, spawns[], features[], music/ambient | form + swatches | `CreateBiome` |
| Structure | block template ref, placement (biomes, rarity, terrain), loot chests | 3D editor / import | `CreateStructure` |
| Feature | kind (ore/tree/flower/...), params (depth, vein, count), targets | friendly sliders | `CreateFeature` |
| Enchantment | applicable, weight, max level, costs, exclusivity, effect spec | form | `CreateEnchantment` |
| Effect | category, color, attribute modifiers, tick sentence, particles, icon | form + sentence | `CreateEffect` |
| GuiScreen | cols×rows size, slots[], background texture, title fa/en, player inventory, shift-click rules | slot canvas | `CreateGui, MoveSlot, SetGuiField` |
| Sound | ogg ref, trim/fade, volume/pitch defaults, category, subtitle fa/en, music disc preset, block/mob wiring | waveform | `ImportSound, TrimSound, SetSoundField` |
| Particle | texture frames, motion preset, lifetime, size, color ramp, emitters | form + preview | `CreateParticle` |
| Command | literal tree, arguments (player/item/number/...), permission, action sentences | sentence builder | `CreateCommand` |
| Advancement | trigger kind+params, parent, display (icon/title fa/en), rewards | tree view | `CreateAdvancement` |
| Dimension | type params, sky/fog, time, portal block link, generation | advanced form | `CreateDimension` |
| Fluid | still/flow animation frames + frame ticks, color, viscosity, bucket item, block form | form + animated preview | `CreateFluid, SetFluidField, RestoreFluidState` |
| Crop | stages, growth speed, light need, drops per stage, seed item | form + stage preview | `CreateCrop` |
| Machine | preset furnace/crusher/chest/tank, slots, process recipes, fuel/redstone mode, GUI ref, comparator, persistence | preset form | `CreateMachine, SetMachineField` |
| TagSet | registry kind (block/item/entity_type), members[], replace flag; merges into 26.x singular tag files with replace=true warning + fix; file preview | visual picker + datapack preview | `CreateTagSet, ToggleTagMember, SetTagField` |
| Texture | size, pixels/frames, palette, provenance | pixel painter | `PaintTexturePixels, GenerateTexture` |
| Model | elements[] (from/to/rotation allowed axis/angle, per-face UV, origin), display transforms (gui/hand/ground), parent preset, texture, item/block model binding | box editor + UV atlas | `CreateModel, AddModelElement, SetElementUv, SetModelField` |
| Animation | keyframes per bone/part, easing, loop, length | timeline | `AddKeyframe, MoveKeyframe` |
| LangEntry | key, fa text, en text | inline fields + table | `SetLangEntry` |
| ConfigKey | type, default, range, fa/en label+comment, side (common/client) | form | `CreateConfigKey` |
| DirectJavaFile | package, source text, boundary marker | CodeMirror editor | `WriteDirectJava (diff-gated)` |

## Node: Item

- Fields: registry id, fa/en name, max stack, rarity, glint, fire-resistant, lore, tooltip color, model ref, texture ref, creative tab, components (advanced).
- Authoring: form + 3D preview; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateItem, SetItemField, RenameRegistryId` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Block

- Fields: id, names, hardness, resistance, tool+tier, light, sound group, map color, shape/family, blockstate props, loot ref, tags.
- Authoring: form + 3D preview; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateBlock, SetBlockField, GenerateBlockFamily` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: FoodProfile

- Fields: hunger, saturation, eat ticks, always edible, effects[], container return, eat animation (eat/drink), eat sound, consume particles.
- Authoring: form section on item; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `AttachFood, SetFoodField` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09). `RestoreFoodState` is the internal inverse patch used by undo.
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: ToolProfile

- Fields: kind (pickaxe/axe/shovel/hoe/sword/bow/crossbow), tier (wood/stone/iron/diamond/netherite mining level + preset), mining speed, durability, enchantability, attack damage, attack speed, repair ingredient.
- Authoring: form section; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `AttachTool, SetToolField` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09). `RestoreToolState` is the internal inverse patch used by undo.
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: ArmorSet

- Fields: material, defense[4], toughness, knockback resist, equip sound, textures per layer, trim note.
- Authoring: set form + preview on stand; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateArmorSet, SetArmorField` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09). `RestoreArmorState` is the internal inverse patch used by undo.
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Recipe

- Fields: type, pattern/grid or ingredients, result+count, cooking time/xp, group, unlock advancement.
- Authoring: visual grid; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateRecipe, SetRecipeCell` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: LootTable

- Fields: pools[], entries (item/tag/empty), weights, conditions, functions, context.
- Authoring: visual cards; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateLootTable, AddLootEntry, SetLootField, SetLootRawJson` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Mob

- Fields: id, names, attributes, hitbox, model ref, animations, sounds, drops loot ref, spawn rules, presets (tame/breed/ride/boss).
- Authoring: form + model editor; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateMob, SetMobField` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: BehaviorGraph

- Fields: ordered sentences: trigger, condition, action, cooldown, priority.
- Authoring: sentence builder; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `AddBehaviorSentence, ReorderBehavior` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Biome

- Fields: temperature, precipitation, colors, spawns[], features[], music/ambient.
- Authoring: form + swatches; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateBiome` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Structure

- Fields: block template ref, placement (biomes, rarity, terrain), loot chests.
- Authoring: 3D editor / import; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateStructure` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Feature

- Fields: kind (ore/tree/flower/...), params (depth, vein, count), targets.
- Authoring: friendly sliders; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateFeature` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Enchantment

- Fields: applicable, weight, max level, costs, exclusivity, effect spec.
- Authoring: form; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateEnchantment` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Effect

- Fields: category, color, attribute modifiers, tick sentence, particles, icon.
- Authoring: form + sentence; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateEffect` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: GuiScreen

- Fields: size, slots[], background texture, title, player inventory, shift-click rules.
- Authoring: slot canvas; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateGui, MoveSlot` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Sound

- Fields: ogg ref, trim/fade, volume/pitch defaults, category, subtitle fa/en.
- Authoring: waveform; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `ImportSound, TrimSound` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Particle

- Fields: texture frames, motion preset, lifetime, size, color ramp, emitters.
- Authoring: form + preview; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateParticle` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Command

- Fields: literal tree, arguments (player/item/number/...), permission, action sentences.
- Authoring: sentence builder; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateCommand` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Advancement

- Fields: trigger kind+params, parent, display (icon/title fa/en), rewards.
- Authoring: tree view; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateAdvancement` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Dimension

- Fields: type params, sky/fog, time, portal block link, generation.
- Authoring: advanced form; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateDimension` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Fluid

- Fields: still/flow textures, color, viscosity, bucket item, block form.
- Authoring: form + preview; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateFluid` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Crop

- Fields: stages, growth speed, light need, drops per stage, seed item.
- Authoring: form + stage preview; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateCrop` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Machine

- Fields: slots, process recipes, fuel/redstone mode, GUI ref, comparator, persistence.
- Authoring: preset form; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateMachine` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: TagSet

- Fields: registry kind, members[], replace flag.
- Authoring: visual picker; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateTagSet, ToggleTagMember, SetTagField` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Texture

- Fields: size, pixels/frames, palette, provenance.
- Authoring: pixel painter; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `PaintTexturePixels, GenerateTexture` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Model

- Fields: elements[] (from/to/rotation/uv/texture), display transforms, parent preset.
- Authoring: box editor; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateModel, AddModelElement, SetElementUv, SetModelField` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: Animation

- Fields: keyframes per bone/part, easing, loop, length.
- Authoring: timeline; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `AddKeyframe, MoveKeyframe` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: LangEntry

- Fields: key, fa text, en text.
- Authoring: inline fields + table; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `SetLangEntry`, `SetProjectMeta` (stage 18: fa/en meta, version, authors, license) — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: ConfigKey

- Fields: type, default, range, fa/en label+comment, side (common/client).
- Authoring: form; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `CreateConfigKey` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Node: DirectJavaFile

- Fields: package, source text, boundary marker.
- Authoring: CodeMirror editor; at most three primary choices visible, rest behind
  «تنظیمات بیشتر»; every field has a one-sentence Persian explanation and a
  sensible default so a beginner can accept-and-continue.
- Commands: `WriteDirectJava (diff-gated)` — each with requires/ensures/inverse and Persian history
  label (docs/01, docs/09).
- Validation: registry-id rules, reference integrity, numeric ranges, and
  pinned-version schema checks run on every command; errors point at the
  exact field in Persian.
- Codegen: deterministic Java/data/assets per docs/04; golden-mod coverage
  required before the node kind is called done.
- Boot test: exported id must resolve in registries / data must load without
  log errors (docs/09).

## Command catalogue

- Create*/Delete* per node kind (delete is confirmation-gated for agent, undoable for all)
- Set<Field> commands with range/enum validation and Persian labels
- RenameRegistryId (transactional reference rewrite or refusal with blockers)
- PaintTexturePixels (stroke-batched), GenerateTexture (seeded procedural), ShadeTexture («خوشگلش کن» inverse patch), SetTextureProvenance (source/author/license required)
- AddRecipeCell/ClearRecipeCell, SetLootWeight, ToggleTagMember
- AddBehaviorSentence/ReorderBehavior, AddKeyframe/MoveKeyframe
- ImportAsset (provenance required), ExportJar, BootTest, PublishMod (confirmation-gated)
- ApplyTemplate (one transaction), ImportProject, MigrateProject
- Agent-only: OpenScreen, FocusObject, AskUser, ProposeTransaction
- Stage 09 agent v1 typed tool gateway: `create_item`, `set_item_properties`,
  `set_block_properties`, `paint_texture`, `add_recipe`, `set_recipe_cell`,
  `delete_object` (confirm), `run_validation`, `export_jar` (confirm),
  `boot_test`, `read_log_tail`, `open_screen`, `focus_object`, `ask_user`,
  `propose_transaction` (confirm). Keys live in the OS keyring only; per-session
  cost cap + instant stop; cursor, checklist and tool log are visible.
All commands share: actor, transaction id, Persian label, inverse patch,
audit-log entry. Agent access is the same list through typed tools with
confirmation gates for destructive/broad operations (docs/07).

## Behavior sentence catalogue

- وقتی بازیکن نزدیک شد (شعاع X) -> به سمتش برو / فرار کن / حمله کن
- وقتی آسیب دید -> فرار کن / حمله کن / صدا دربیار / ذره پخش کن
- اگر سلامتی کم شد -> غذا بخور / معجون بخور / عقب‌نشینی کن
- روزها -> بخواب؛ شب‌ها -> بیدار شو و گشت بزن
- اگر آیتم X دست بازیکن بود -> دنبالش برو (رام‌شدن)
- هر X ثانیه -> یک کار (صدا، ذره، تخم‌گذاری، تولید آیتم)
- وقتی مرد -> لوت خاص بده / انفجار کوچک / پیام در چت
- اگر در آب بود -> شنا کن / بیرون بپر؛ اگر در آتش بود -> فرار کن
- نزدیک بلوک X شد -> آن را بکن / رویش بایست / از آن دوری کن
- وقتی بازیکن سوارش شد -> کنترل‌پذیر شو (سرعت، پرش)
Sentences compile to goal/target selectors with explicit priorities shown as
«اول این، بعد این». Cooldowns and conditions are part of the sentence, not
hidden code. The catalogue grows only with sentences that boot-test clean.

## Validation rule families

- Identity: id charset/uniqueness/namespace, name presence (fa or en at least).
- References: recipe/loot/tag/model/texture/lang targets exist or are valid
  vanilla ids from the local catalogue.
- Numeric: hardness/resistance/damage/etc. ranges with soft warnings beyond
  vanilla-like values («این خیلی قویه، مطمئنی؟») vs hard errors beyond engine
  limits.
- Assets: texture sizes power-of-two, OGG validity, model element bounds,
  provenance present for every bundled/imported asset.
- Data schemas: recipe/loot/worldgen/enchantment JSON validated against
  pinned-version schemas before export.
- Performance lint: oversized textures, tick-heavy behavior, huge loot
  tables (docs/10).
- Legal lint: no asset without provenance; no Mojang-asset markers in exports.

## Validation rule codes (stage 10)

Every `ValidationIssue` carries a stable `code`, a `field` path, human
Persian `message_fa`, technical detail and an optional `fix` (one undoable
Command Bus transaction). Rule families and codes implemented in Rust:

- Identity: `identity.mod_id`, `identity.mod_name`, `identity.version`,
  `identity.license`, `identity.authors`, `identity.description`,
  `identity.registry_id`, `identity.duplicate_id`, `identity.namespace`,
  `identity.name_missing`, `identity.creative_tab`, `identity.empty_lore`,
  `identity.empty_tag`, `identity.tag_id`, `identity.lang_key`,
  `identity.lang_duplicate`, `identity.lang_text`.
- References: `reference.texture_missing`, `reference.loot_missing`,
  `reference.recipe_ingredient`, `reference.recipe_result`,
  `reference.recipe_no_result`, `reference.mob_drop_missing`,
  `reference.mob_biome`.
- Numeric: `numeric.max_stack`, `numeric.hardness_range`,
  `numeric.hardness_soft`, `numeric.resistance_range`,
  `numeric.resistance_soft`, `numeric.light_range`, `numeric.hex_color`,
  `numeric.map_color`, `numeric.recipe_count`, `numeric.mob_health`,
  `numeric.mob_attack`, `numeric.mob_speed`, `numeric.mob_armor`,
  `numeric.mob_knockback`, `numeric.mob_hitbox`, `numeric.mob_eye_height`,
  `numeric.mob_spawn_weight`, `numeric.mob_spawn_group`,
  `numeric.mob_drop_count`, `numeric.mob_drop_chance`.
- Mob-specific: `mob.sound_invalid`, `mob.spawn_no_biome`.
- Entity models: `model.bone_name`, `model.bone_pivot`, `model.bone_parent`,
  `model.bone_missing`, `assets.model_uv_overflow`.
- Assets: `assets.texture_size`, `assets.texture_pixels`,
  `assets.palette_color`.
- Data schemas: `data.recipe_grid`, `data.recipe_empty`,
  `data.recipe_gaps`, `data.blockstate_prop`,
  `data.shape_unimplemented`.
- Performance lint: `perf.oversized_texture`, `perf.palette_large`.
- Legal lint: `legal.provenance_missing`.


## Stage 18 — language and naming wizard

- `language.rs` owns Persian plural/count helpers (`fa_plural`, `fa_count`,
  ZWNJ-correct), English plural/count helpers and the derived language
  report. Missing fa/en strings are listed in `Snapshot.langReport` and
  warned in validation (`lang.missing_fa` / `lang.missing_en`) when only one
  side is missing; never silently exported.
- `SetProjectMeta` typed command with `ProjectMetaUpdate` (nameFa, nameEn,
  descriptionFa, descriptionEn, version, authors, license) validates at the
  exact field in Persian and records inverse/undo.
- `/api/lang/preview` exposes plural helpers to the language panel without
  moving logic into TypeScript. Explicit `LangEntry` overrides are applied
  last in `derived_lang()` so editing any key wins.

## Stage 19 — creative tabs, search, object browser

- `CreativeTabNode` IR (id, fa/en name, icon registry id, ordered items) with
  `CreateCreativeTab`, `SetCreativeTabField` (`CreativeTabFieldUpdate`),
  `RestoreCreativeTabState` commands; Persian field errors for duplicate,
  missing or invalid item/icon refs; validation codes
  `reference.tab_icon_missing`, `reference.tab_item_missing`,
  `identity.tab_duplicate_item`.
- Codegen generates `registry/ModCreativeTabs.java` using pinned Fabric
  creative-tab API (`FabricCreativeModeTab.builder()` +
  `BuiltInRegistries.CREATIVE_MODE_TAB`), translatable title keys
  `itemGroup.<mod>.<path>` in `fa_ir`/`en_us`, deterministic item order, and
  wires `ModCreativeTabs.register()` into the mod initializer.
- `search.rs` provides Rust global search (`POST /api/search`) over fa/en/id
  with ranking and timing; unit test proves a 500-object project searches
  under 50 ms.
- `CreativeTabsPanel.svelte` edits names/icon/items with drag reorder + undo;
  `thumbs.ts` caches 64-entry LRU data-URL thumbnails (bounded RAM, no live
  WebGL per object); object browser uses Rust search, Ctrl+F, ↑/↓/Enter
  keyboard navigation and cached thumbnails.

## Stage 20 — mob builder basics

- `MobNode` IR (id, fa/en names, behavior passive/neutral/hostile, attributes
  maxHealth/attackDamage/movementSpeed/armor/knockbackResistance, hitbox
  width/height/eyeHeight, ambient/hurt/death sounds, textureRef/modelRef,
  spawn group/weight/min/max/biomes and drops[]) with typed `CreateMob`,
  `SetMobField` (`MobFieldUpdate`) and internal `RestoreMobState` commands
  carrying requires/ensures/inverse and Persian history labels.
- Validation (`validate_mob` + Command Bus) enforces engine ranges, sound id
  format, biome ids, drop refs/counts/chances and texture/model refs at exact
  Persian fields (`numeric.mob_*`, `mob.sound_invalid`, `reference.mob_*`).
- Codegen emits `entity/<Mob>.java` (attributes + sounds), `registry/ModEntities.java`
  (EntityType + FabricDefaultAttributeRegistry), client `<Mob>Renderer.java`
  wired in the client initializer, a registered spawn-egg item/model/texture,
  entity loot tables under `data/<mod>/loot_table/entities/` and entity/egg
  lang keys; user `textureRef` is exported as `textures/entity/<path>.png`.
- `MobPanel.svelte` exposes primary name/behavior/health, «تنظیمات بیشتر» for
  attack/speed/armor/knockback/hitbox/eye/sounds/texture/model, spawn rules and
  drop rows; object browser creates mobs with suggested id + Persian duplicate
  feedback; Preview3D draws a lit hitbox-scaled mob preview.
- Boot test `boot-logs/stage20-mob-boot.json` asserts entity registration,
  `summon` by id, `max_health` attribute value, spawn-egg item registration and
  jar contents on real headless Fabric 26.4.1.

## Stage 21 — mob model and UV editor

- `ModelBone` IR + entity model fields on `ModelNode` (`entity`, `bones`,
  `resolution`) and `ModelElement.bone`; serde skips defaults so existing
  item/block golden models stay byte-identical.
- `ImportBbModel` typed command parses Blockbench `.bbmodel` text in Rust
  (size cap, cube bounds/rotation/UV checks, outliner groups -> bones, element
  bone assignment, resolution detection) and creates an entity model with
  inverse delete; `SetModelField` gains `Bones` and `Resolution` with Persian
  exact-field validation (bone names/pivots/parents/cycles, referenced bones,
  resolution 1–256, UV overflow inside resolution).
- Validation adds `model.bone_*`, `assets.model_uv_overflow`, and mob
  `textureRef`/`modelRef` referrer checks; `ModelPanel.svelte` shows entity
  bones (add/edit pivot/parent/remove), box-to-bone selector, resolution
  inputs, all-box UV guide overlay aligned to resolution, and a real
  `.bbmodel` file import with Persian errors; MobPanel opens the bound model.
- `Preview3D` resolves a mob's bound entity model, lights it and animates a
  deterministic idle bob/head sway (`getModelVisual().entityModel/bones/idleOffset`).
- Entity models are skipped from item/block model JSON export; boot test
  `boot-logs/stage21-mob-model-boot.json` verifies export/build/boot with the
  entity model bound to the mob on real headless Fabric 26.4.1.

## Stage 22 — animation timeline

- `ModelAnimation`, `AnimationTrack`, `AnimationKeyframe`,
  `AnimationEasing` IR attached to entity models (`ModelNode.animations`);
  determinism/validation keeps item/block goldens unchanged (empty list skipped).
- Commands `AddAnimationClip`, `AddKeyframe`, `MoveKeyframe`,
  `RemoveKeyframe` with requires/ensures/inverse (`RestoreModelState`) and
  Persian history labels; exact-field Persian range/duplicate/bone/clip
  rejection in both Command Bus and validation (`animation.clip_name`,
  `animation.length`, `animation.track_bone_missing`,
  `animation.keyframe_time`, `animation.keyframe_rotation`,
  `animation.keyframe_position`, `animation.keyframe_duplicate`).
- Codegen emits deterministic `<Mob>Animations.java` (clip lengths, loop flags,
  bone names and keyframe columns: time, rotation, position, easing) only for
  mobs whose bound model has clips; existing golden mods stay byte-identical.
- `ModelPanel.svelte` timeline: clip tabs (walk/idle/attack/hurt/death),
  play/pause, speed, bone tracks, keyframe add/edit time+rotation+easing/remove
  with Persian explanations and per-transaction undo; `Preview3D` resolves the
  active clip, interpolates bone rotations/offsets with easing, loops at the
  clipboard length/speed and exposes `getModelVisual().animation*` telemetry.
- `scripts/animation-test.mjs` gate covers fixture, walk cycle at correct
  speed/loop, idle clip switch, pause, speed, keyframe add/move/rotation/easing/
  remove + undo, UI/API Persian errors; boot test
  `boot-logs/stage22-animation-boot.json` asserts boot clean +
  `EmberGolemAnimations.class` in the real Fabric 26.4.1 jar.

## Stage 23 — behavior sentence builder

- `BehaviorSentence` IR (`trigger`, `action`, `condition`, `conditionValue`,
  `item`, `radius`, `cooldownSecs`) ordered on mobs, plus presets
  (`tameable`/`breedable`/`rideable` with `tameItem`/`breedItem`); catalogue
  compatibility table lives in Rust (`SentenceTrigger::allowed_actions`).
- Commands `AddBehaviorSentence`, `ReorderBehavior`, `RemoveBehaviorSentence`,
  `SetMobPreset` with requires/ensures/inverse (`RestoreMobState`) and Persian
  labels; exact-field Persian errors for invalid trigger/action combos,
  missing/invalid item, radius 1..32, cooldown 0..60, condition value 1..100,
  preset item requirements in Command Bus and validation (`behavior.*`).
- Codegen writes deterministic `<Mob>Behavior.java` (ordered sentences,
  goal selectors, presets/items) and entity `<Mob>.java` `registerGoals()`
  with priority `1..n` mapped to real goal classes (`MeleeAttackGoal`,
  `PanicGoal`, `RandomStrollGoal`, `FloatGoal`) plus preset marker methods;
  mobs without sentences/presets keep existing golden output byte-identical.
- `MobPanel.svelte` behavior section: sentence builder with filtered actions,
  condition/cooldown/radius/item fields, ordered «اول این، بعد این» list with
  move up/down, remove, Persian errors, and tame/breed/ride preset cards.
- Fixture `behavior_project()` = hostile Ember Golem + passive Ember Sheep +
  tameable/breedable/rideable Ember Hound; `scripts/behavior-test.mjs` checks
  reorder visible priority, undo, invalid combos, presets, export Java;
  boot test `boot-logs/stage23-behavior-boot.json` proves all three golden
  mobs register/summon/attributes and behavior classes compile on real
  headless Fabric 26.4.1.

## Stage 24 — spawning and biome hooks

- `MobSpawn` gains `dimension` (`overworld`/`nether`/`end`, default
  overworld), `time` (`any`/`day`/`night`, default any) and `light`
  (`any`/`bright`/`dark`, default any); `CreateMob` picks anti-flooding
  defaults per group (monster night+dark, creature day+bright, ambient
  any+dark) and `SetMobField` updates them through the Command Bus with
  inverse/undo; existing API payloads without the new fields stay valid via
  serde defaults.
- `spawn.rs` owns biome-dimension classification (`minecraft:the_nether`/
  `#minecraft:is_nether`, End ids/tag, overworld ids/tags), effective vs
  ignored biome splitting, relative weight chance buckets per (dimension,
  group), the Persian weight explanation «وزن یعنی شانس نسبی…» and the derived
  `Snapshot.spawnPreview` table rows (`relativePercent`, `bucketWeight`,
  `dimensionSelectorJava`, labels, notes).
- Validation adds warning `spawn.dimension_mismatch` at exact field
  `spawn.biomes[i]` in human Persian when every chosen biome belongs to a
  different dimension than the chosen spawn dimension; mixed lists keep the
  valid biomes and note the ignored ones in the preview table.
- Codegen writes `registry/ModSpawns.java`: Fabric `BiomeModifications.addSpawn`
  with `BiomeSelectors.foundInOverworld/TheNether/TheEnd()` combined with
  `includeByKey`/`tag` biome selectors (so a mob never spawns in the wrong
  dimension by default, and mismatched biomes are skipped), `SpawnPlacements`
  predicate enforcing time (`isBrightOutside`/`isDarkOutside`) and light
  (`getMaxLocalRawBrightness` >= 8 or < 8), plus a deterministic
  `Blockia spawns: …` summary line logged on startup; initializer calls
  `ModSpawns.register()`.
- `MobPanel.svelte` spawn section adds dimension/time/light selects, contextual
  relative-chance explanation and a project spawn preview table with biome,
  weight, relative percent, group size, time/light and note rows;
  `--spawn-demo` fixture `spawn_project()` has three overworld mobs (different
  weights/time/light) plus a nether-tagged Ember Wraith.
- `scripts/spawn-test.mjs` covers fixture, table, weight explanation, selector
  edits and undo, mismatch warning/undo, Persian rejects, exported Java;
  `scripts/spawn-boot-test.mjs` builds the exported mod and asserts on a real
  headless Fabric 26.4.1 server that `ModSpawns.class` is in the jar and the
  logged spawn entries match the fixture (`boot-logs/stage24-spawn-boot.json`).

## Stage 25 — biome editor

- `BiomeNode` IR (id, fa/en names, placement dimension, temperature, downfall,
  hasPrecipitation, sky/fog/water/grass/foliage colors, music sound + min/max
  delay, ambient sound loop, placement weight, `BiomeSpawnEntry[]`,
  `BiomeFeature[]` with 11-step `BiomeFeatureStep`) plus `CreateBiome`,
  `SetBiomeField` (`BiomeFieldUpdate`) and internal `RestoreBiomeState`
  commands with requires/ensures/inverse and Persian history labels.
- `biome.rs` owns exact-field Persian validation shared by Command Bus and
  validation engine (`numeric.biome_temperature/downfall/color/music_delay/
  placement_weight/spawn_weight/spawn_count`, `biome.sound_invalid`,
  `reference.biome_spawn_mob`, `reference.biome_feature`, duplicate-feature
  warning and the honest `biome.placement_overworld_limit` warning), plus the
  deterministic pinned 26.4.1 biome JSON writer (top-level `attributes`
  with `minecraft:gameplay/natural_mob_spawns` overlay + visual colors +
  music/ambient, `effects`, 11 `features` slots, `has_precipitation`,
  `temperature`, `downfall`, `carvers`).
- Codegen emits `data/<mod>/worldgen/biome/<id>.json` and
  `registry/ModBiomes.java`: End custom biomes use
  `TheEndBiomes.addHighlandsBiome(key, weight)`, Nether uses
  `NetherBiomes.addNetherBiome(key, Climate.target(...))` derived from the
  climate fields, Overworld is explicitly registry-only with a comment and
  UI/validation explanation; `Blockia biomes:` startup log lists placed
  summaries; initializer calls `ModBiomes.register()`; lang adds
  `biome.<mod>.<path>` in fa/en; golden `golden/biome-mod` committed.
- `BiomePanel.svelte` + `--biome-demo` fixture (`firecraft:ember_grove` End,
  `firecraft:ember_wastes` Nether): live color swatch strip + five color
  pickers/hex fields, climate/dimension form with honest limit note,
  spawn and feature lists with add/remove/edit + undo, advanced
  music/ambient section, raw JSON preview; `Preview3D` renders a lit biome
  diorama using the sky/fog/water/grass/foliage colors.
- `scripts/biome-test.mjs` covers fixture, swatches, Persian limit warning,
  climate/color/music edits + undo, spawn/feature add/remove + undo, API
  rejects, create/duplicate/undo, exported files/Java; `scripts/
  biome-boot-test.mjs` boots the exported mod on real headless Fabric 26.4.1
  and asserts biome JSON + `ModBiomes.class` in the jar, logged biome entries
  and clean biome registry log (`boot-logs/stage25-biome-boot.json`).

## Stage 26 — ores, features, structures

- `FeatureNode` IR (`featureKind` ore/tree/flower, block, replace/leafBlock,
  depth `minY..maxY`, `veinsPerChunk`, `veinSize`, `discardChance`,
  `treeHeight`, target biomes + dimension) and `StructureNode` IR (dimension,
  biomes, `spacing`/`separation`/`salt`/`size`, loot table, `StructureBlock[]`
  template 0..15) with `CreateFeature`, `SetFeatureField`
  (`FeatureFieldUpdate`), `RestoreFeatureState`, `CreateStructure`,
  `SetStructureField` (`StructureFieldUpdate`), `RestoreStructureState` typed
  commands, requires/ensures/inverse and Persian labels.
- `worldgen.rs`: shared exact-field Persian validation (`numeric.feature_depth/
  veins/size/discard/tree_height`, `feature.block_props`,
  `feature.target_biomes_empty`, `reference.feature_*`/`target_biome`,
  `numeric.structure_*`, `structure.blocks_empty/many/block_duplicate`,
  `reference.structure_*` + mismatch warnings), deterministic pinned 26.4.1
  configured/placed feature JSON for ore (block_match target), tree
  (`minecraft:tree` with provider block states) and flower
  (`minecraft:simple_block`), plus structure `jigsaw` JSON, `structure_set`
  random_spread JSON, `single_pool_element` template pool, `has_structure`
  biome tag and a self-contained gzip+stored-deflate NBT template writer
  (DataVersion 5141, palette `id`, blocks/pos/state, chest `LootTable` nbt).
- Codegen emits `data/<mod>/worldgen/feature|placed_feature|structure|
  structure_set|template_pool|...`, `data/<mod>/structure/<path>.nbt`,
  `data/<mod>/tags/worldgen/biome/has_structure/<path>.json` and
  `registry/ModWorldgen.java` using `BiomeModifications.addFeature` with
  `GenerationStep.Decoration.UNDERGROUND_ORES`/`VEGETAL_DECORATION` and biome
  selectors + dimension filter; startup logs `Blockia features:` and
  `Blockia structures:`; initializer calls `ModWorldgen.register()`; lang adds
  feature/structure keys; golden `golden/worldgen-mod` committed.
- `FeaturePanel.svelte` ore depth chart (live SVG/CSS band from the same
  `minY/maxY/veins/size` values as generated JSON), tree/flower forms,
  target biomes/dimension, JSON preview; `StructurePanel.svelte` placement
  rules, template block editor (block + x/y/z rows, add/remove/edit + undo),
  loot chest table, JSON preview; `Preview3D` renders the structure voxel
  template with project block textures and a lit preview.
- `scripts/worldgen-test.mjs` gate checks depth-chart vs feature JSON
  equality, edits/undo, Persian rejects, structure template/loot edits, create
  flow and exported data/Java; boot harness in `boot.rs` places the generated
  ore feature in a controlled stone box and replace-counts the ore block
  (`BootView.worldgenOk`); `scripts/worldgen-boot-test.mjs` boots the exported
  mod on a fresh headless Fabric 26.4.1 world with fixed seed `blockia` and
  asserts ore generation, jar worldgen files, logged feature/structure entries
  and clean worldgen log (`boot-logs/stage26-worldgen-boot.json`).

## Stage 27 — enchantments

- `EnchantmentNode` IR (maxLevel, weight, anvilCost, linear min/max cost curves,
  supported/primary items tag-or-item, `EnchantSlot[]`, `EnchantEffectKind`
  damage/damage_protection/mining_efficiency/repair_with_xp with base +
  per-level values, exclusiveWith refs) with `CreateEnchantment`,
  `SetEnchantField` (`EnchantFieldUpdate`) and `RestoreEnchantState` commands
  (requires/ensures/inverse, Persian labels).
- `enchant.rs` shared exact-field Persian validation (`numeric.enchant_max_level/
  weight/anvil/cost/effect`, `reference.enchant_items`,
  `enchantment.slots_empty`, `enchantment.exclusive_self/duplicate`, unknown
  exclusive refs) + `enchantment.exclusive_asymmetric` warning with an undoable
  fix in validation; pinned 26.4.1 data-driven enchantment JSON (`anvil_cost`,
  `description.translate`, `effects` linear/attribute/repair_with_xp,
  `max_cost`/`min_cost`, `max_level`, `slots`, `supported_items`,
  `primary_items`, `weight`, `exclusive_set` tag), exclusive_set tag files, and
  Rust-computed linear cost curve points exposed in `Snapshot.enchantCurves` +
  `Snapshot.enchantJson`.
- Codegen writes `data/<mod>/enchantment/<path>.json` and exclusive-set tags;
  `registry/ModEnchantments.java` is log-only with an explicit no
  `Registry.register` note (26.4.1 data-driven trap avoided), initializer calls
  `ModEnchantments.register()`, lang adds `enchantment.<mod>.<path>` fa/en;
  golden `golden/enchant-mod` committed.
- `EnchantPanel.svelte`: effect/slot form, level/weight/anvil and linear cost
  fields, live SVG cost-curve graph (min/max lines + per-level points,
  data attrs matching generated JSON), exclusivity editor, JSON preview;
  `boot.rs` harness summons a mob holding an item, runs
  `/enchant @e[...] <id> <level>` for every enchantment and asserts the
  enchantment id appears in `data get entity ... equipment`
  (`BootView.enchantmentsOk`); `scripts/enchant-test.mjs` checks fixture,
  graph vs JSON, edits/undo, slot/exclusive Persian rejects, asymmetry warning
  + fix + undo, create/duplicate/undo, exported files; `scripts/
  enchant-boot-test.mjs` boots the real Fabric 26.4.1 server and asserts
  enchantmentsOk, jar enchantment JSON/tags/ModEnchantments.class, logged
  entries and clean enchantment log (`boot-logs/stage27-enchant-boot.json`).

## Stage 28 — potion effects and brewing

- `EffectNode` IR (category beneficial/harmful/neutral, color, `EffectAttribute`
  in 10 game attributes, `EffectModifierOperation` add_value /
  add_multiplied_base / add_multiplied_total with Persian explanations,
  periodic `EffectTickAction` none/heal/harm + amount + interval ticks,
  duration seconds, icon texture ref, brewing base potion + reagent) with
  `CreateEffect`, `SetEffectField` (`EffectFieldUpdate`) and
  `RestoreEffectState` commands (requires/ensures/inverse, Persian labels).
- `effect.rs` shared exact-field Persian validation (`numeric.effect_color/
  modifier/tick_amount/tick_interval/duration`, `reference.effect_icon`,
  `reference.effect_brew/reagent`), deterministic 16x16 fallback effect icon
  generator, pinned 26.4.1 `minecraft:brewing` recipe JSON and summary.
- Codegen generates per-effect `<Effect>Effect.java` classes extending
  `MobEffect` with attribute modifiers (`Attributes.*`, `AttributeModifier.
  Operation.*`), period tick overrides (`entity.heal`, `entity.hurtServer(...,
  level.damageSources().magic(), ...)`), `ModEffects.java` registering
  `BuiltInRegistries.MOB_EFFECT` via `Registry.registerForHolder` and custom
  `Potion`s via `Registry.register(BuiltInRegistries.POTION, ...)`, icon PNGs
  under `assets/<mod>/textures/mob_effect/` (user texture or generated
  fallback), brewing recipe under `data/<mod>/recipe/brewing/`, lang keys
  `effect.<mod>.<path>` + `potion.<mod>.<path>`, initializer call and
  `Blockia effects:` log; golden `golden/effect-mod` committed.
- `EffectPanel.svelte` form with Persian modifier-operation explanation, tick
  sentence preview, icon texture workflow (select project texture, create 16x16
  icon texture in one click, open painter, fallback swatch), brewing section;
  `Preview3D` lit colored effect orb; `boot.rs` effect harness summons zombies,
  applies each effect, asserts `active_effects` contains the effect id and
  observes real tick health changes (`BootView.effectsOk`); `scripts/
  effect-test.mjs` covers form/operation/tick/icon/brewing edits + undo,
  Persian rejects, create/duplicate/undo and exported files; `scripts/
  effect-boot-test.mjs` asserts jar classes/icons/brewing recipe, entries and
  clean effect log on real headless Fabric 26.4.1 (`boot-logs/
  stage28-effect-boot.json`).

## Stage 29 — particles

- `ParticleNode` IR (motion rise/fall/spiral/burst, color, frame count 1–8,
  frame ticks 1–20 with total lifetime = count × ticks ≤ 120, speed 0–2,
  emitter kind none/block/item/mob + target node UUID) with `CreateParticle`,
  `SetParticleField` (`ParticleFieldUpdate`) and `RestoreParticleState`
  commands (requires/ensures/inverse, Persian labels).
- `particle.rs` shared exact-field Persian validation (`numeric.particle_color/
  frames/frame_ticks/lifetime/speed`, `reference.particle_emitter` mismatch/
  missing target; unbound target warning `particle.emitter_unbound`),
  deterministic 16×16 frame pixel generator (`frame_at_age` + timing),
  particle description JSON, and `Snapshot.particlePreview` (frame pixels,
  total ticks, motion/emitter labels) for the UI.
- Codegen generates `assets/<mod>/particles/<path>.json` + 16×16 frame PNGs
  under `assets/<mod>/textures/particle/<path>_<n>.png`, common
  `registry/ModParticles.java` (`Registry.register(BuiltInRegistries.
  PARTICLE_TYPE, ... new SimpleParticleType(false))`, `Blockia particles:`
  log, initializer call), client `<Particle>Particle.java` extending
  `SingleQuadParticle` with deterministic `FRAME_TICKS`/`FRAME_COUNT`/
  `TOTAL_TICKS`, atlas sprite frame swaps, motion preset code and
  `ParticleProvider<SimpleParticleType>` registration through
  `BuiltInClientRegistries.PARTICLE_PROVIDER` in the client initializer;
  lang adds `particle.<mod>.<path>`; golden `golden/particle-mod` committed.
- `ParticlePanel.svelte`: animated frame preview strip with timing note,
  motion/color/frame/speed form, emitter kind + filtered target picker with
  Persian validation notes; `Preview3D` renders an animated 3D particle emitter
  (14 bounded planes, motion presets, frame timing telemetry via
  `getParticleVisual()`); `scripts/particle-test.mjs` covers fixture, timing
  math, frame animation advance, edits/undo, emitter binding + mismatch rejects,
  lifetime cap, create/duplicate/undo and exported client assets; `scripts/
  particle-boot-test.mjs` performs client asset check (description JSON, every
  16×16 frame PNG, client source provider registration, jar classes) and boots
  the exported mod on real headless Fabric 26.4.1 asserting logged entries and
  clean log (`boot-logs/stage29-particle-boot.json`, `stage29-particle-
  assets.json`).

## Stage 30 — sounds and music

- `SoundNode` IR (ogg file name/base64 bytes, parsed sample rate/channels/
  duration, trim start/end ms, fade in/out ms, volume 0–1, pitch 0.5–2,
  `SoundCategory` master/music/record/weather/block/hostile/neutral/player/
  ambient/voice, subtitle fa/en, `Provenance` license/author/note, music-disc
  flag + comparator 1–15, optional wired block UUID) with commands
  `ImportSound` (base64 OGG + file name + license/author/note),
  `TrimSound` (atomic trim/fade window), `SetSoundField`
  (`SoundFieldUpdate`) and `RestoreSoundState` (requires/ensures/inverse,
  Persian labels). No OGG re-encoder is bundled: WAV/MP3 import is rejected
  with a Persian hint to convert externally (decision in docs/08); the two
  CC0 fixture tones are recorded in `fixtures/PROVENANCE.md`.
- `sound.rs` shared exact-field Persian validation (`sound.ogg_invalid`
  header/size/duration/consistency, `numeric.sound_volume/pitch/trim/fade/
  disc_comparator`, `legal.sound_license/author`, `reference.sound_block`,
  `sound.disc_item_conflict`, duplicate wiring warning
  `sound.block_wiring_duplicate`, subtitle warning
  `sound.subtitle_missing` with undoable fix), pure-Rust base64, Ogg Vorbis
  header parser (OggS pages, identification header, last granulepos
  duration), deterministic waveform envelope fallback, sounds.json event data,
  jukebox_song JSON, block_sound_set JSON, original 16×16 procedural disc icon
  and `Snapshot.soundPreview` (waveform, trim, disc, wiring/mob labels).
- Codegen emits `assets/<mod>/sounds/<path>.ogg` (bit-identical import),
  schema-valid `assets/<mod>/sounds.json` (26.4.1 `SoundEventRegistration`
  fields: subtitle/sounds name/volume/pitch/weight/stream/attenuation_distance;
  no fake category key), `data/<mod>/jukebox_song/<path>.json` for music disc
  presets, music-disc item field in `ModItems.java` via
  `Item.Properties.jukeboxPlayable(ResourceKey<JukeboxSong>)` + model + disc
  PNG, `data/<mod>/block_sound_set/<path>.json` + block
  `.sound(ResourceKey.create(Registries.BLOCK_SOUND_SET, …))` for wired
  blocks, `SoundEvent.createVariableRangeEvent` for mob ambient/hurt/death
  sounds wired to a project sound, `ModSounds.java` registering every custom
  sound id in `BuiltInRegistries.SOUND_EVENT` so `jukebox_song`/`block_sound_set`
  references resolve (plus `Blockia sounds:` summary, initializer call), lang
  subtitles/jukebox_song/disc item keys;
  golden `golden/sound-mod` committed.
- `SoundPanel.svelte`: OGG import card with license/author/note (bad files
  rejected in Persian at the exact field), live waveform with trim window +
  fade bars (real browser-decoded peaks with Rust fallback), real preview
  playback (WebAudio trim/fade/volume/pitch with native audio fallback and
  playhead/telemetry), trim/fade/volume/pitch/category/subtitle editors with
  undo, music disc preset preview with generated icon/comparator, block
  wiring picker, mob ambient/hurt/death wiring buttons, provenance editor and
  export file list; `Preview3D` renders a lit vinyl/waveform ring scene with
  `getSoundVisual()` telemetry; `scripts/sound-test.mjs` covers fixture,
  waveform/trim/fade edits+undo, real playback state, disc toggle, duplicate
  wiring warning, block/mob wiring, provenance, Persian UI/API rejects, OGG
  import reject/accept/delete/undo/duplicate and exported files/Java/lang;
  `scripts/sound-boot-test.mjs` boots the exported mod on real headless Fabric
  26.4.1 asserting jar sound assets/data/classes, disc item harness
  (`BootView.soundsOk`), logged `Blockia sounds:` entries and clean log
  (`boot-logs/stage30-sound-boot.json`/`.log`); screenshots
  `stage30-sound-1280x800.png`, `stage30-sound-1024x640.png`,
  `stage30-sound-wiring-1280x800.png`, `stage30-sound-wiring-1024x640.png` in
  `screenshots/visual-report.json`.

## Stage 31 — GUI screens

- `GuiScreenNode` IR (cols 1–9, rows 1–6, background texture ref,
  player-inventory toggle, `GuiSlot[]` with explicit menu index + canvas
  col/row, `ShiftClickRule[]` ranges) with `CreateGui`, `MoveSlot` (swap with
  occupied cell, inverse swaps back), `SetGuiField` (`GuiFieldUpdate`) and
  `RestoreGuiState` commands (requires/ensures/inverse, Persian labels);
  `container.<mod>.<path>` lang keys.
- `gui.rs` shared exact-field Persian validation (`numeric.gui_cols/rows`,
  `gui.slots_count`, `gui.slot_index` out-of-range/duplicate/missing,
  `gui.slot_bounds`, `gui.slot_overlap`, `reference.gui_background`,
  `gui.background_mismatch` warning, `numeric.gui_shift_range`,
  `gui.shift_overlap`, `gui.shift_duplicate`, `gui.shift_rules_empty` warning
  with undoable default-rules fix), shared layout math (176 px width, slot
  pitch 18, container top 18, player inventory y = rows layout, height
  112+18×rows with inventory / 30+18×rows without), procedural original
  background generator (panel, title strip, recessed slot wells, gold corner
  accents) with user-texture crop/normalize, and `Snapshot.guiPreview`
  (pixels, slot/player-slot positions, labels, rule summaries).
- Codegen emits `registry/ModMenus.java` (`MenuType` via
  `BuiltInRegistries.MENU` + `FeatureFlags.VANILLA_SET`, `Blockia guis:` log,
  initializer call), `menu/<Name>Menu.java` (`AbstractContainerMenu` with
  pinned 26.4.1 `Slot(Container,index,x,y,Slot.Section.CONTAINER)`,
  `addStandardInventorySlots`, `quickMoveStack` driven by the shift-click
  ranges), `client/<Name>Screen.java` (`AbstractContainerScreen`, background
  `blit` on `GuiPipeline.TEXTURED` in `extractBackground`, title/inventory
  labels in `extractLabels`), client initializer registration through
  `MenuScreens.register` + `BuiltInClientRegistries.MENU_SCREEN`, background
  PNG `assets/<mod>/textures/gui/<path>.png` at 176×computed height, lang
  `container.*`, BLOCKIA-APIS entries; golden `golden/gui-mod`; old goldens
  stay free of GUI artifacts.
- `GuiPanel.svelte`: click/drag slot canvas with generated background canvas,
  ghost player slots, selected slot telemetry, cols/rows/player-inventory/
  background editors with Persian notes, title fields, shift-click rule rows
  (edit/add/remove/reset) with Persian range errors and default fix, explicit
  Persian server/client split card, export file list, create/duplicate/delete/
  undo; `Preview3D` lit floating GUI panel with container/player tiles and
  `getGuiVisual()` telemetry; `scripts/gui-test.mjs` covers fixture, export
  files/Java/client source/PNG/lang, canvas pixels/slot swap+undo, rows/cols/
  player toggles, background texture warning+preview change, title/rules
  edits+remove/add+reset, Persian UI/API rejects, duplicate create error,
  create/delete/undo, texture delete guard; `scripts/gui-boot-test.mjs`
  performs client check (compiled client Screen/MenuScreens registration/PNG)
  and boots the exported mod on real headless Fabric 26.4.1 asserting jar
  classes/PNG/lang, `BootView.guisOk` + logged GUI entries, clean shutdown
  (`boot-logs/stage31-gui-boot.json`/`.log`, `stage31-gui-client.json`);
  screenshots `stage31-gui-1280x800.png`, `stage31-gui-1024x640.png`,
  `stage31-gui-rules-1280x800.png`, `stage31-gui-rules-1024x640.png` in
  `screenshots/visual-report.json`.

## Stage 32 — machines and block entities

- `MachineNode` IR (preset furnace/crusher/chest/tank, slot count 2–27,
  input/fuel/output slot indices, `MachineProcess[]` with input/output item
  + counts + process ticks, fuel item + burn ticks, `MachineRedstoneMode`
  ignored/requires_signal/inverted, comparator flag, persistence flag,
  optional bound `gui_ref`) with `CreateMachine`, `SetMachineField`
  (`MachineFieldUpdate`) and `RestoreMachineState` commands
  (requires/ensures/inverse, Persian labels) and preset defaults
  (`furnace` 3 slots input0/fuel1/output2 + raw iron recipe + coal 200t,
  `crusher` cobblestone→gravel 80t, `chest` 27 storage slots no processes,
  `tank` 2 slots no fuel); `machine.rs` shared exact-field Persian validation
  (`numeric.machine_slots/input_slot/output_slot/fuel_slot/fuel_ticks/
  process_counts/process_ticks`, `machine.bad_id/id_conflict/slot_overlap/
  fuel_slot/fuel_item/chest_process/process_item/process_same_item/
  process_duplicate/gui_slots`, `reference.machine_gui`,
  `machine.no_process` + `machine.gui_unbound` warnings), procedural 16×16
  preset textures, slot-role/process/comparator preview data,
  `Snapshot.machinePreview`, and `machine_screen_model` binding machines to a
  GUI layout/background/shift rules (or an implicit compact layout).
- Codegen emits `registry/ModMachineBlocks.java` (machine blocks with sound
  group/map color), `registry/ModMachines.java` (`BlockEntityType` with
  `Set.of(block)` + `MenuType` + `Blockia machines:` summary log + initializer
  call), machine `BlockItem` in `ModItems.java`, `block/<Name>Block.java`
  (`BaseEntityBlock`, server ticker, right-click `player.openMenu(machine)`,
  `getAnalogOutputSignal`), `blockentity/<Name>BlockEntity.java`
  (`BlockEntity` implementing `Container`, `WorldlyContainer`, `MenuProvider`:
  slot roles, fuel burn/process tick with redstone mode, 26.4.1
  `ValueInput`/`ValueOutput` + `ContainerHelper.saveAllItems/loadAllItems`
  persistence, `getComparatorOutput` from container fullness/progress/burn,
  sided hopper slots, `MenuProvider.createMenu`),
  `menu/<Name>Menu.java` (machine menu bound to block entity container with
  bound GUI slot positions + shift-click rules), `client/<Name>Screen.java`
  (background blit from bound GUI or generated machine background, labels),
  client `MenuScreens.register` for machine menus, 16×16 block texture/model/
  blockstate/item model/self-drop loot table, unbound background PNG when no
  GUI is bound, lang `block.*`/`container.*`; golden `golden/machine-mod`.
- `MachinePanel.svelte`: preset picker, live machine texture + slot role chips
  + process/comparator/fuel/redstone/persistence/GUI preview, slot/fuel/
  redstone/comparator/persistence/GUI editors, process recipe rows with
  add/remove + Persian field errors, server/client split & hopper explanation,
  export file list, create/duplicate/delete/undo; `Preview3D` lit voxel
  machine per preset with `getMachineVisual()`; `scripts/machine-test.mjs`
  covers fixture, export files/Java/client/PNG/lang, 3D telemetry, slot/fuel/
  process/redstone/comparator/persistence/title/GUI edits+undo, preset
  chest/tank rebuild + undo, create/duplicate/delete/undo, Persian UI/API
  rejects and GUI delete guard; boot harness adds real machine checks: place
  machine + comparator, insert input/fuel via `/item replace block`, poll
  `/data get block` until processed output appears, assert comparator
  off→on, `save-all flush`, restart the same world and assert persisted output
  + hopper→chest extraction, exposed as `BootView.machinesOk`;
  `scripts/machine-boot-test.mjs` boots the exported mod on real headless
  Fabric 26.4.1 asserting jar classes/assets/lang, `machinesOk` and logged
  machine entry (`boot-logs/stage32-machine-boot.json`/`.log`); screenshots
  `stage32-machine-1280x800.png`, `stage32-machine-1024x640.png`,
  `stage32-machine-process-1280x800.png`, `stage32-machine-process-1024x640.png`
  in `screenshots/visual-report.json`.

## Stage 33 — crops and plants

- `CropNode` IR (id/names, stages 2–8, growth speed 1–10, light need 0–15,
  farmland required flag + farmland block id, bonemeal flag + stage jump
  1–4, seed item id, leaf/fruit hex colors, per-stage `CropDrop[]` with
  stage/item/min/max/chance) with `CreateCrop`, `SetCropField`
  (`CropFieldUpdate`) and `RestoreCropState` commands (requires/ensures/
  inverse, Persian labels); `crop.rs` shared exact-field Persian validation
  (`numeric.crop_stages/growth/light/bonemeal/crop_color/drop_stage/
  drop_count/drop_chance`, `crop.bad_id/id_conflict/farmland_block/
  seed_item/seed_conflict/drop_item`, `identity.name_missing`,
  `crop.no_mature_drop` warning), deterministic 16×16 RGBA stage textures
  driven by leaf/fruit colors and growth progress, original seed texture,
  blockstate/model/loot builders, and `Snapshot.cropPreview` stage strip +
  drop labels + JSON previews.
- Codegen emits `block/<Name>Block.java` (`CropBlock` subclass with custom
  `AGE` IntegerProperty 0..stages-1, `getMaxAge`, `createBlockStateDefinition`,
  `getBaseSeedId`, `mayPlaceOn` farmland check, light-gated `randomTick`
  growth, `isValidBonemealTarget`/`isBonemealSuccess`/`performBonemeal`
  stage jump, `getBonemealAgeIncrease`), `registry/ModCrops.java` (crop
  block registration + `Blockia crops:` summary log + initializer call),
  seed `BlockItem` in `ModItems.java`, per-stage block models with
  `minecraft:block/crop` parent + 16×16 stage textures, blockstate variants
  `age=0..max`, seed item model/texture, per-stage `match_block` loot table
  pools, lang `block.*`/`item.*`; golden `golden/crop-mod`.
- `CropPanel.svelte`: stage texture strip with seed swatch and mature badge,
  growth/light/farmland/bonemeal/seed/color editors with Persian field
  errors, per-stage drop rows with add/remove, server/client split note,
  export file list, create/duplicate/delete/undo, live preview pills;
  `Preview3D` lit crop diorama growing through stages with leaf/fruit
  animation and `getCropVisual()`; `scripts/crop-test.mjs` covers fixture,
  export files/Java/blockstate/stage models/textures/seed/loot/lang, 3D
  telemetry, all field edits + undo, remove-all drops warning, Persian UI/API
  rejects, create/delete/undo; boot harness adds real crop checks: place
  farmland + crop, dispenser bonemeal cycles reaching configured stage jump,
  natural random-tick growth under high tick speed, `/loot insert` per-stage
  young/mature drops into chests, exposed as `BootView.cropsOk`;
  `scripts/crop-boot-test.mjs` builds the exported mod and boots real
  headless Fabric 26.4.1 asserting jar classes/assets/loot/lang, `cropsOk`,
  `cropLogLine` and clean shutdown (`boot-logs/stage33-crop-boot.json`/`.log`);
  screenshots `stage33-crop-1280x800.png`, `stage33-crop-1024x640.png`,
  `stage33-crop-stages-1280x800.png`, `stage33-crop-stages-1024x640.png` in
  `screenshots/visual-report.json`.

## Stage 34 — fluids

- `FluidNode` IR (color hex, viscosity 1–10, frames 2–16, frame ticks 1–10,
  bucket item id, block form flag) with `CreateFluid`, `SetFluidField`
  (`FluidFieldUpdate`) and `RestoreFluidState` commands (requires/ensures/
  inverse, Persian labels); `fluid.rs` shared exact-field Persian validation
  (`numeric.fluid_viscosity/frames/frame_ticks/fluid_color`,
  `fluid.bad_id/id_conflict/bucket_item/bucket_conflict`,
  `identity.name_missing`, `fluid.block_form_off` warning), viscosity mapping
  (flow delay = 2×, drop-off 1 vs 2, slope find distance 4/3/2, entity drag
  0.95→0.50), deterministic animated 16×16 still + 32×32 flow RGBA frame
  generators with vertical animation strips and `.png.mcmeta` frametime,
  original 16×16 bucket icon, `Snapshot.fluidPreview` frames/labels/honest
  limits, and 26.4.1 blockstate/model/bucket model builders.
- Codegen emits `block/<Name>Fluid.java` (`FlowingFluid` subclass with
  explicit constructor, `FLOW_DELAY`/`DROP_OFF`/`SLOPE_FIND_DISTANCE`
  constants, `canConvertToSource` false, light checks, `canBeReplacedWith`
  water tag guard, `createLegacyBlock` wiring `LiquidBlock.LEVEL`),
  `block/<Name>FluidBlock.java` (`LiquidBlock` subclass when block form is
  on), `registry/ModFluids.java` (`BuiltInRegistries.FLUID` registration with
  `Fluid.Properties` bucket key/sound/drip/drag/fog, `Blockia fluids:` summary
  log, initializer call), `registry/ModFluidBlocks.java` (block registration,
  `BlockSoundSets.STONE`, replaceable/liquid/noLootTable), bucket `BucketItem`
  in `ModItems.java`, client `FluidRenderingRegistry.register(...)` with
  `FluidModel.Unbaked` + `Material(...).withForceTranslucent(true)` render
  layer wiring, animated `_still.png`/`_flow.png` strips + `.mcmeta`, bucket
  model/texture, 16-level blockstate + block model, lang `block.*`/
  `fluid_type.*`/`item.*`; golden `golden/fluid-mod`.
- `FluidPanel.svelte`: live animated still/flow frame canvas + bucket swatch,
  color/viscosity (number + رقیق/معمولی/غلیظ presets), animation frames/ticks,
  bucket id/block form editors with Persian field errors, honest limits card
  (FlowingFluid limits, no custom physics, no infinite source, water tag
  limits, four viscosity knobs), server/client + translucent/mcmeta note,
  export file list, create/duplicate/delete/undo; `Preview3D` lit fluid pool
  diorama with animated concentric waves + bucket and `getFluidVisual()`;
  `scripts/fluid-test.mjs` covers fixture/export files+Java+PNG/mcmeta/lang,
  3D telemetry, frame animation advance, viscosity/preset/color/frames/ticks/
  title/bucket/block-form edits+undo, block-form warning/export omission,
  Persian UI/API rejects, create/delete/undo; boot harness adds real fluid
  checks: place source LiquidBlock and assert `level=0`, wait for horizontal
  flow spread, dispenser empty-bucket pickup into the mod bucket item, bucket
  dispenser placement back into fluid source, exposed as `BootView.fluidsOk`;
  `scripts/fluid-boot-test.mjs` builds exported mod and boots real headless
  Fabric 26.4.1 asserting jar classes/client source/blockstate/model/animated
  PNG+mcmeta/bucket/lang, `fluidsOk`, `fluidLogLine` and clean shutdown
  (`boot-logs/stage34-fluid-boot.json`/`.log`); screenshots
  `stage34-fluid-1280x800.png`, `stage34-fluid-1024x640.png`,
  `stage34-fluid-flow-1280x800.png`, `stage34-fluid-flow-1024x640.png` in
  `screenshots/visual-report.json`.

## Stage 35 — custom commands

- `CommandNode` IR (id/names, literal without `/`, `CommandPermission`
  all/moderators/gamemasters/admins/owners, ordered `CommandBranch[]` with
  literal, `CommandArgument[]` name/kind integer|string|player|item|block_pos
  + min/max + choices, action message|sum|heal_player|give_item and text,
  default safe `gamemasters`) with `CreateCommand`, `SetCommandField`
  (`CommandFieldUpdate`: nameFa/nameEn/literal/permission/branches) and
  `RestoreCommandState` commands (requires/ensures/inverse, Persian labels);
  `command_tree.rs` shared exact-field Persian validation
  (`identity.name_missing`, `command.bad_id/id_conflict/literal_invalid/
  literal_vanilla/literal_duplicate/branch_literal/branch_duplicate/
  arg_name/arg_duplicate/choices_kind/choice_invalid/choice_duplicate/
  message_empty/placeholder_syntax/unknown_placeholder/sum_needs_integer/
  heal_needs_player/give_needs_player/unsafe_permission/reference.command_item`,
  `numeric.command_branches/command_args/command_arg_range/command_choices`,
  `command.branches_empty` and `command.permission_open` warnings), default literal suggestion, completion preview
  (`rootCompletions`, per-branch Persian path/action labels/choices,
  permission label fa, honest limits) exposed as `Snapshot.commandPreview`.
- Codegen emits `registry/ModCommands.java` (Brigadier `Commands.literal` root
  with `.requires(Commands.hasPermission(CommandPermissionLevels.*))`,
  registered branches with pinned 26.4.1 argument types
  `StringArgument.word()`/`EntityArgument.player()`/`ItemArgument.item()`/
  `BlockPosArgument.blockPos()`, `SuggestLiteralString.suggestLiteral` for
  string choices, `BlockiaCommandSupport` integer/choice/player/getItem/
  getBlockPos helpers, `setHealth`/give/item and Persian placeholder message
  actions, `Blockia commands:` summary log),
  `command/BlockiaCommandSupport.java` (Persian `عدد «…»`/`بازیکن «…»`/
  choice/item/pos argument errors), `FirecraftMod.java` initializer wiring
  `CommandRegistrationCallback.EVENT.register(... ModCommands.register ...)`,
  `BLOCKIA-APIS.md` command entries; golden `golden/command-mod`.
- `CommandPanel.svelte`: completion preview root chips + per-branch paths and
  limits, title/literal/permission editors with Persian field errors, branch
  cards with literal/action/action hint/text/item id + argument rows
  (name/kind/min/max/choices) add/remove, server/client split note with
  `SuggestLiteralString`/`BlockiaCommandSupport`, export file list,
  create/duplicate/delete/undo; `Preview3D` lit command console scene with
  branch bars/floating argument cubes and `getCommandVisual()`;
  `scripts/command-test.mjs` (`screenshots/command-metrics.json` ok:true:
  fixture/export files+Java+support+main+APIs, 3D telemetry, completion DOM,
  title/literal/permission/branch/argument edits+undo, UI Persian rejects,
  warning-only branchless+open-permission states, create defaults/delete/undo,
  API Persian rejects across all branches/args/actions/create); boot harness
  executes the fixture command branches on a real server with valid args and
  asserts an integer argument error is Persian, exposed as
  `BootView.commandsOk`; `scripts/command-boot-test.mjs` builds exported mod
  and boots real headless Fabric 26.4.1 asserting jar classes/source/log
  entry and clean shutdown (`boot-logs/stage35-command-boot.json`/`.log`);
  screenshots `stage35-command-1280x800.png`, `stage35-command-1024x640.png`,
  `stage35-command-branches-1280x800.png`,
  `stage35-command-branches-1024x640.png` in `screenshots/visual-report.json`.

## Stage 36 — advancements

- `AdvancementNode` IR (id/names, description fa/en, icon item id,
  `AdvancementFrame` task/goal/challenge, optional parent advancement id,
  `AdvancementTriggerKind` obtain_item/kill_mob/enter_biome/craft_recipe +
  trigger target, reward xp 0–10000, reward recipe ids for recipe unlock) with
  `CreateAdvancement`, `SetAdvancementField` (`AdvancementFieldUpdate`) and
  `RestoreAdvancementState` commands (requires/ensures/inverse, Persian
  labels); `advancement.rs` shared exact-field Persian validation
  (`identity.name_missing`, `advancement.bad_id/id_conflict/parent_cycle/
  duplicate_reward_recipe`, `reference.advancement_icon/item/mob/biome/
  recipe/parent/reward_recipe`, `numeric.advancement_reward_xp`,
  `advancement.description_missing` warning), parent-chain walk with depth
  and cycle detection, `Snapshot.advancementPreview` (Persian trigger/parent/
  frame/icon/reward labels, tree depth, summary, pretty 26.4.1 JSON preview,
  lang keys).
- Codegen emits deterministic 26.4.1
  `data/<mod>/advancement/<path>.json` (optional parent, display icon
  `{"id": ...}`, translated title/description keys, frame when not task,
  root background `minecraft:gui/advancements/backgrounds/stone`, criteria
  triggers `minecraft:inventory_changed` items / `minecraft:player_killed_entity`
  entity_properties `minecraft:entity_type` / `minecraft:location` biome
  predicate / `minecraft:recipe_unlocked` recipes, requirements, rewards
  experience + recipes), lang keys
  `advancements.<mod>.<path>.title`/`.description` in fa/en,
  `registry/ModAdvancements.java` with `Blockia advancements:` startup summary
  log and main-initializer call, and `boot/BlockiaBootProbe.java` main
  entrypoint (active only with `-Dblockia.bootProbe=true`, registers
  `/blockia_probe` using `FakePlayer`, real item/criteria triggers and
  recipe-reward verification); golden `golden/advancement-mod`.
- `AdvancementPanel.svelte`: indented tree view with depth data attrs and
  selection, trophy preview card with title/description/trigger/parent/frame/
  icon/rewards/depth + wrapped JSON preview, trigger kind/target pickers with
  Persian field errors, title/description/icon pickers, parent select + frame,
  reward xp input and project recipe checkboxes, server/client split note,
  export file list, create/duplicate/delete/undo; `Preview3D` lit advancement
  trophy pedestal with frame-colored cup/star/recipe ribbons and
  `getAdvancementVisual()`; `scripts/advancement-test.mjs`
  (`screenshots/advancement-metrics.json` ok:true: fixture/export JSON/Java/
  lang/APIs, 3D telemetry, human copy/tree DOM/selection, all field edits+
  undo, parent detach+undo, UI Persian rejects, description warning, create
  defaults/warning/delete/undo, 14 API rejects including tree cycles and
  every trigger reference); boot harness calls `/blockia_probe` for each
  advancement and asserts FakePlayer grant `done=true recipes=true` exposed as
  `BootView.advancementsOk`; `scripts/advancement-boot-test.mjs` real headless
  Fabric 26.4.1 boot (`boot-logs/stage36-advancement-boot.json`/`.log`:
  `advancementsOk` true, probe responses for both requirements, logged summary
  entries, jar classes/JSON/lang, clean shutdown); screenshots
  `stage36-advancement-1280x800.png`, `stage36-advancement-1024x640.png`,
  `stage36-advancement-tree-1280x800.png`,
  `stage36-advancement-tree-1024x640.png` in `screenshots/visual-report.json`.

## Stage 37 implementation notes — Dimensions and portals

- `DimensionNode` IR (`DimensionGenerator` flat/noise, sky/fog/ambient
  colors, ambient light, skylight/ceiling/fixed time flags, coordinate
  scale, minY/height/logical height, top block, portal block) with
  `CreateDimension`/`SetDimensionField` (`DimensionFieldUpdate`)/
  `RestoreDimensionState` commands (requires/ensures/inverse, Persian
  labels; rename/delete/undo supported on the shared Command Bus).
- `dimension.rs` shared exact-field Persian validation
  (`identity.name_missing`, `dimension.bad_id/id_conflict`,
  `numeric.dimension_sky_color/fog_color/ambient_color/ambient_light/
  coordinate_scale/min_y/height/logical_height`, `dimension.bad_top_block`,
  `reference.dimension_top_block/portal`), honest warnings
  `dimension.portal_data_only`, `dimension.portal_not_linked` and
  `dimension.noise_heavy`, deterministic 26.4.1 dimension type JSON
  (attributes `minecraft:visual/sky_color`, `fog_color`,
  `ambient_light_color`, `minecraft:gameplay/bed_rule`,
  `respawn_anchor_works`, `timelines`, `default_clock` only when time
  advances, height/min_y/coordinate scale/light limits), dimension JSON
  (flat layered generator with top block or noise multi_noise overworld
  preset), data-only portal link metadata and `Snapshot.dimensionPreview`
  (labels, warnings, JSON previews, summary).
- Codegen emits `data/<mod>/dimension/<path>.json`,
  `data/<mod>/dimension_type/<path>_type.json`,
  `data/<mod>/dimension_portal/<path>.json` (honest data-only link),
  `registry/ModDimensions.java` with `Blockia dimensions:` startup summary
  log and main-initializer call, `BLOCKIA-APIS.md` entries; golden
  `golden/dimension-mod`.
- `DimensionPanel.svelte` advanced form with sky/fog preview, labelled
  flags/generator/scale/height/color controls, top/portal block pickers,
  strong portal/teleport limits note and warnings, JSON previews, server/
  client/portal split note, export file list, create/duplicate/delete/undo;
  `Preview3D` lit dimension diorama with glowing portal ring and
  `getDimensionVisual()`; `scripts/dimension-test.mjs`
  (`screenshots/dimension-metrics.json`); boot harness executes
  `/execute in <dimension> run setblock` + block check on a fresh headless
  Fabric 26.4.1 world (`BootView.dimensionsOk`); `scripts/dimension-boot-test.mjs`
  (`boot-logs/stage37-dimension-boot.json`/`.log`); screenshots
  `stage37-dimension-1280x800.png`, `stage37-dimension-1024x640.png`,
  `stage37-dimension-portal-1280x800.png`,
  `stage37-dimension-portal-1024x640.png` in `screenshots/visual-report.json`.

## Stage 37 — dimensions and portals

- `DimensionNode` IR (id/names, skylight/ceiling/fixed-time flags,
  coordinate scale 0.1–16, min_y -64..0, height 16–384 multiple of 16,
  logical height, ambient light 0..1, sky/fog/ambient colors, generator
  flat/noise, top block, portal block link) with `CreateDimension`,
  `SetDimensionField` (`DimensionFieldUpdate`) and `RestoreDimensionState`
  commands (requires/ensures/inverse, Persian labels); `dimension.rs` shared
  exact-field Persian validation (`identity.name_missing`, `dimension.bad_id/
  id_conflict/bad_top_block`, `reference.dimension_top_block/dimension_portal`,
  `numeric.dimension_sky_color/fog_color/ambient_color/ambient_light/
  coordinate_scale/min_y/height/logical_height`, warnings
  `dimension.portal_data_only`, `dimension.portal_not_linked`,
  `dimension.noise_heavy`), deterministic dimension type + LevelStem JSON
  builders and `Snapshot.dimensionPreview` (type id, swatch colors, flags/
  time/portal/generator Persian labels, honest advanced limits note,
  warnings_fa, summary, both pretty JSON previews).
- Codegen emits `data/<mod>/dimension/<path>.json` (type ref, flat layered
  generator with chosen top block or noise overworld preset) and
  `data/<mod>/dimension_type/<path>_type.json` (26.4.1 attributes sky/fog/
  ambient colors, bed rules, skylight/ceiling/fixed time, height/min_y/
  logical height, coordinate scale, timelines), `registry/ModDimensions.java`
  with `Blockia dimensions:` startup summary including the portal link entry
  and main initializer call, `BLOCKIA-APIS.md` dimension notes; golden
  `golden/dimension-mod`.
- `DimensionPanel.svelte`: color swatch preview + Persian flags/time/portal/
  height/generator summary, honest warnings box (data-only portal, noise
  heavy), wrapped dimension/type JSON previews, title fields, skylight/
  ceiling/fixed-time toggles, sky/fog/ambient color text inputs with color
  dots, ambient light/scale/min_y/height/logical height numeric fields with
  Persian field errors, generator picker with explanatory hints, top block
  input, portal block select from project blocks with data-only warning,
  server/client split note, export list, create/duplicate/delete/undo;
  `Preview3D` lit dimension diorama (platform, glowing portal arch, ceiling,
  clouds, sun/moon orb, crystals) with `getDimensionVisual()`;
  `scripts/dimension-test.mjs` (`screenshots/dimension-metrics.json` ok:true:
  fixture/export JSON/Java/APIs, 3D telemetry, human copy/warnings/JSON DOM,
  title/colors/flags/ambient light/scale/min_y/logical+height/generator/top
  block/portal edits+undo, UI Persian rejects, create defaults/warnings/
  delete/undo, 13 API rejects); boot harness executes a real `/setblock`
  inside each custom dimension via `/execute in <id>` and verifies the block,
  exposed as `BootView.dimensionsOk`; `scripts/dimension-boot-test.mjs` real
  headless Fabric 26.4.1 fresh-world boot (`boot-logs/stage37-dimension-boot.json`/`.log`:
  `dimensionsOk` true, dimension command log, expected summary entries, jar
  classes/JSON, clean shutdown); screenshots `stage37-dimension-1280x800.png`,
  `stage37-dimension-1024x640.png`, `stage37-dimension-portal-1280x800.png`,
  `stage37-dimension-portal-1024x640.png` in `screenshots/visual-report.json`.

## Stage 38 — config system

- `ConfigKeyNode` IR (snake_case key, fa/en label + comment, `ConfigValueType`
  bool/int/float/string, default string, min/max range, `ConfigSide`
  common/client, requires_restart) with `CreateConfigKey`,
  `SetConfigKeyField` (`ConfigKeyFieldUpdate`: key/names/comments/type/default/
  min/max/side/restart) and `RestoreConfigKeyState` commands (requires/ensures/
  inverse, Persian labels); `config.rs` shared exact-field Persian validation
  (`config.bad_key/key_conflict/secret_forbidden/default_invalid/
  default_out_of_range`, `numeric.config_range/string_length`,
  `config.missing_comment` warning), default normalization, typed JSON values,
  summary and `Snapshot.configPreview` (type/default/range/side/restart Persian
  labels, warnings, label/comment lang keys, one-key and all-defaults JSON
  previews, in-game screen lines).
- Codegen emits `config/ModConfig.java` (typed KEYS/TYPES/DEFAULTS/MINS/MAXS/
  SUMMARY arrays, `FabricLoader` config path `config/<mod>.json`, Gson
  load/save, default file write with log note, missing/wrong-type/out-of-range
  clamping with `Blockia config clamped` warnings, `Blockia config:` summary
  log, `get`/`keys`/`requiresRestart`), `config/BlockiaConfigProbe.java`
  (active with `-Dblockia.bootProbe=true`, `/blockia_config_probe`
  `defaults`/`clamp`), `client/ConfigScreen.java` (26.4.1 `Screen` rendering
  title/labels/current values and restart markers) wired by
  `FirecraftClient` via `ClientCommandRegistrationCallback` +
  `ClientCommands.literal("blockia_config")` + `setScreenAndShow`, lang
  `config.<mod>.<key>.label`/`.comment` + `config.<mod>.title`; golden
  `golden/config-mod`.
- `ConfigPanel.svelte`: key tabs, preview card with labels, warnings, simulated
  `/blockia_config` screen lines and wrapped config/defaults JSON previews,
  key/name/comment editors with Persian field errors, type picker with hints,
  default/min/max values, common/client side select, restart checkbox, server/
  client note, export list, create/duplicate/delete/undo; `Preview3D` lit
  settings console with slider knobs/gears/restart beacon and
  `getConfigVisual()`; `scripts/config-test.mjs`
  (`screenshots/config-metrics.json` ok:true: fixture/export files+Java+lang+
  APIs, 3D telemetry, human copy/key tabs/screen preview, all field edits+
  undo, UI Persian rejects incl secret key, create defaults/warning/delete/
  undo, 10 API rejects); boot harness probes defaults matching IR, summary
  log, default file write and clamp result/log (`BootView.configOk`);
  `scripts/config-boot-test.mjs` real headless Fabric 26.4.1 boot plus client
  check compiled `ConfigScreen`/registration (`boot-logs/stage38-config-boot.json`/
  `.log`, `stage38-config-client.json`: `configOk` true, clamp log, defaults
  probe, cleanLog, classes in jar); screenshots
  `stage38-config-1280x800.png`, `stage38-config-1024x640.png`,
  `stage38-config-screen-1280x800.png`, `stage38-config-screen-1024x640.png`
  in `screenshots/visual-report.json`.

## Stage 39 — direct Java editor

- `DirectJavaNode` IR (class name, package under `custom/`, source text stored
  verbatim, boundary marker `// BLOCKIA-CUSTOM`) with `CreateDirectJava`,
  `WriteDirectJava` (diff-gated `baseSource` must equal current source) and
  `RestoreDirectJavaState` commands (requires/ensures/inverse, Persian labels);
  `direct_java.rs` validation (`direct_java.bad_class_name/bad_package/
  class_conflict/missing_boundary/too_large/client_import/package_mismatch/
  class_mismatch`) plus deterministic comment/string-aware Java diagnostics
  (`JavaDiagnostic` line/column/code/Persian summary: missing package,
  unmatched/unclosed braces and parens, unclosed string/comment, missing
  semicolon) exposed through `Snapshot.directJavaPreview` and
  `POST /api/java/diagnose`.
- Codegen emits user files verbatim under
  `src/main/java/<pkg>/custom/<Class>.java`, never overwriting or deleting
  unowned custom files on re-export; `BLOCKIA-APIS.md` documents the boundary
  and common-source client-import guard; golden `golden/java-mod`; broken
  golden fixture `fixtures/broken/DirectJavaBroken.java` maps missing
  semicolon at line 8 and unclosed brace with Persian summaries.
- `DirectJavaPanel.svelte`: file tabs under custom/, create/delete/undo,
  lazy-loaded CodeMirror 6 Java editor (`javaEditor.ts` dynamic import chunk
  excluded from startup bundle), live Persian diagnostics list with `data-line`
  markers and CodeMirror error line decoration, dirty diff summary, diff-gated
  save button with conflict error, boundary/package/line pills, export path
  card; `Preview3D` code-page scene with `getJavaVisual()`;
  `scripts/java-test.mjs` (`screenshots/java-metrics.json` ok:true: fixture,
  golden broken file diagnostics, export verbatim + APIS, lazy chunk proof
  before/after open, Persian diagnostics via real CodeMirror + blocked save,
  valid save+undo, stale-base conflict gate, create/duplicate/delete/undo,
  10 API rejects); `scripts/java-boot-test.mjs` builds exported mod with custom
  class compiled into jar, plants user-owned sibling file and proves re-export
  preserves both, boots fresh headless Fabric 26.4.1 clean
  (`boot-logs/stage39-java-boot.json`/`.log`); screenshots
  `stage39-java-1280x800.png`, `stage39-java-1024x640.png`,
  `stage39-java-diagnostics-1280x800.png`,
  `stage39-java-diagnostics-1024x640.png` in `screenshots/visual-report.json`.

## Stage 40 — agent full toolset and safety

- Agent tool catalogue extended beyond the stage-09 slice: generic typed
  node tools (`create_crop`, `create_fluid`, `create_machine`, `create_mob`,
  `create_biome`, `create_feature`, `create_structure`, `create_enchantment`,
  `create_effect`, `create_particle`, `create_gui`, `create_armor_set`,
  `create_model`, `create_loot_table`, `create_tag_set`, `create_command`,
  `create_advancement`, `create_dimension`, `create_config_key`,
  `create_direct_java`, `set_*_field` for config/advancement/dimension,
  `set_lang_entry`, `set_project_meta`) all routed through the same Command
  Bus as `Actor::Agent` with transaction labels `دستیار: …` and per-tool audit
  entries; destructive/broad tools (`delete_object`, `rename_object`,
  `export_jar`, `propose_transaction`, `publish_release`) create confirmation
  proposals with Persian summaries and require explicit `/api/agent/confirm`;
  `write_direct_java` is diff-gated (`baseSource` must match current source)
  and shows added/removed line counts before confirmation; `publish_release`
  refuses without Amin's certificate; every tool call (including blocked and
  failed ones) is appended to the session audit log `agent.toolLog` which
  persists across runs, capped in memory, and displayed in the AgentPanel
  «ثبت کارها (Audit)» list; manual user commands while the agent is running
  set the stop flag and log a `manual_pause` audit entry; cost cap still stops
  a session with the Persian cap message. `scripts/agent-tools-test.mjs`
  (`screenshots/agent-tools-metrics.json` ok:true: mock provider invokes
  `create_crop` through bus as agent with undoable history, `delete_object`
  blocked pending confirmation and reject keeps node, cost cap stops session,
  audit UI lists all tool calls including blocked one); screenshots
  `stage40-agent-audit-1280x800.png`, `stage40-agent-audit-1024x640.png` in
  `screenshots/visual-report.json`.

## Stage 41 — agent compile-boot-fix loop

- `AgentFixLoopView` on `AgentView` (active, iteration/maxIterations,
  spendCents/maxSpendCents, phase/phaseLabelFa, stopReason, success,
  summaryFa, lastLogLines) with `POST /api/agent/fix-loop`
  (`AgentFixLoopRequest` prompt/maxIterations/maxSpendCents/exportDir/
  timeoutSecs and `AgentFixLoopResponse`), defaults 3 iterations and 60
  cents, clamped bounds 1–6 iterations and 0.01–10000 cents; `fixture::
  fix_loop_project` seeds a real missing-semicolon `custom/EmberHelper.java`
  for the broken-mod gate.
- `Bridge::run_agent_fix_loop` orchestrates export → Gradle build → real
  headless Fabric boot test (`fix_boot_passed` requires state passed + done +
  modLoaded + registriesOk + recipeOk + cleanShutdown, never compile alone)
  → log slice selection (`fix_tail_nonempty`, fallback to validation/build
  failure text) → provider-proposed diff-gated `write_direct_java` fix
  transaction through the shared bus as `Actor::Agent` with `دستیار: …`
  history label and per-tool audit log → retry. Non-`write_direct_java`
  provider tools go through the same confirmation gates; destructive fixes
  stop pending `/api/agent/confirm`. Iteration and spend caps stop with
  human Persian summaries including exact last log lines; provider errors
  and instant stop are recorded.
- `AgentPanel.svelte` «حلقهٔ ساخت، تست و رفع خطا» card shows iteration and
  spend bounds, phase, summary, log slice and a run button (`data-testid`
  `agent-fix-loop*`); `scripts/agent-loop-test.mjs` (boot-test job) runs
  the seeded broken fixture with a mock provider: iteration 1 fails real
  validation/build, provider returns diff-gated fix, iteration 2 builds and
  passes real Fabric boot assertions, exported custom source is fixed, audit
  and agent history record the fix; max-iteration bound stops after exactly
  2 iterations with Persian summary + exact log line; spend cap stops with
  Persian cost summary (`screenshots/agent-loop-metrics.json`,
  `boot-logs/stage41-agent-loop-boot.json`/`.log`); screenshots
  `stage41-agent-loop-1280x800.png`, `stage41-agent-loop-1024x640.png` in
  `screenshots/visual-report.json`.


## Stage 42 — import existing mod/datapack

- `import.rs` zip analyzer reads user jar/datapack/resourcepack as inert data
  with caps (8 MiB archive, 2 MiB per entry, 16 MiB total uncompressed, 512
  entries) and rejects zip-slip (`..`), absolute paths, backslashes/NUL,
  oversized entries and zip bombs with Persian security messages; never
  executes Java and never copies `assets/minecraft/` or `data/minecraft/`
  paths. Maps `data/<ns>/recipe/*.json` shaped/shapeless recipes with custom
  items, `data/<ns>/tags/<registry>/*.json` block/item/entity tags and
  `assets/<ns>/lang/*.json` fa/en entries into an `ImportPlan` (items,
  recipes with 3x3 item-id cells, tags, lang, unmapped list, provenance,
  summary); unsupported recipe kinds, vanilla ingredients, Java files,
  Mojang-namespace assets and other unmapped files are listed honestly with
  Persian reasons, never silently dropped.
- `Command::ImportDatapack { plan: ImportPlan }` with requires/ensures and
  inverse `RestoreImportState { createdUuids, oldLang, plan }` creates
  editable IR items/recipes/tags/lang through the shared Command Bus
  (agent/user history, single undo/redo, namespace mapping into project mod
  id, lang override restore); `Snapshot.importReport` and
  `POST /api/import/analyze` (`ImportAnalyzeRequest` fileName/dataBase64,
  `ImportAnalyzeResponse` report/snapshot); `--import-demo` loads the
  committed original CC0 `fixtures/sample-datapack.zip`; malicious fixtures
  `fixtures/malicious-slip.zip` and `malicious-abs.zip` (provenance recorded
  in `fixtures/PROVENANCE.md`).
- `ImportPanel.svelte` screen «ورود آرشیو» (file picker, sandbox/security
  human copy, report cards with mapped item/recipe/tag/lang rows, provenance
  card, unmapped list showing Java + Mojang guard reasons, apply button via
  `ImportDatapack` command and undo); `scripts/import-test.mjs`
  (`screenshots/import-metrics.json` ok:true: golden datapack analysis +
  editable apply + undo, malicious zip-slip/abs rejected in Persian, Java
  reported, Mojang asset blocked, provenance, UI report/unmapped text);
  screenshots `stage42-import-1280x800.png`, `stage42-import-1024x640.png`
  in `screenshots/visual-report.json`.

## Stage 43 — standalone datapack/resourcepack export

- Pinned pack formats checked from the official 26.4.1 `version.json`:
  data pack `min_format`/`max_format` = 129, resource pack = 104. No new IR
  nodes/commands: the standalone plan is derived from the existing IR with
  validation run before export (`validate_project` errors block export).
- `standalone.rs` (`analyze_standalone`, `export_standalone`, `zip_bytes`,
  `provenance_is_legal`) builds two deterministic packs:
  - **datapack**: `pack.mcmeta` + vanilla-safe `data/<ns>/...` only.
    Included families: tags whose members all exist vanilla/in included
    tags; data-driven enchantments with vanilla item/tag sets and
    `exclusive_set` tags; advancements with vanilla icon/target/parent/
    rewards; loot tables with vanilla entries; recipes with vanilla
    ingredients/result; flat/noise dimensions + dimension_type with vanilla
    top block; biomes with vanilla spawns/sounds and included features;
    features with vanilla blocks (`worldgen/feature` + placed_feature);
    jigsaw structures with vanilla blocks + vanilla loot tables (NBT
    template + structure/type/template_pool/tag JSON). Excluded with exact
    Persian warnings: mod-bound recipe/loot/tag/enchantment/advancement/
    feature/biome/structure/dimension, dimension_portal link (mod-only),
    feature natural biome placement note, biome placement note, and every
    mod-only node family grouped with the exact ids (`standalone.mod_only_*`).
  - **resourcepack**: pinned `pack.mcmeta`, legal assets from project
    codegen (`assets/<mod>/...`: lang, models, blockstates, particles,
    equipment, sounds, generated textures) and `provenance.json` manifest.
    Legal-provenance gate blocks any texture/sound whose provenance
    mentions Mojang/Microsoft or whose license is not CC0/CC-BY/MIT/OFL/ISC/
    Apache/BSD/public-domain, removes the asset and rebuilds `sounds.json`,
    with warning `standalone.asset_provenance_blocked`; no
    `assets/minecraft` path is ever emitted.
- Export outcome: `datapack/`, `resourcepack/` folders + deterministic
  `<mod>-<ver>-standalone-datapack.zip` / `-resourcepack.zip` +
  `STANDALONE-README.md` (summary + warnings) + `.blockia-standalone.json`;
  rewriting a non-empty folder requires explicit `confirmOverwrite`.
- API/snapshot: `StandaloneView` in `Snapshot.standalone` (formats, files,
  zip names, warnings, capabilities matrix, summary/provenance fa, last
  export message, boot view), `StandaloneExportRequest`,
  `StandaloneBootRequest`, `GET /api/standalone/preview`,
  `POST /api/standalone/export`, `POST /api/standalone/boot`; `--standalone-demo`
  fixture `standalone_project()` adds vanilla tag/enchantment/advancement/
  dimension/biome/feature/structure + legal sound + one stolen-provenance
  texture to exercise the gate; advancement validation now accepts valid
  vanilla `minecraft:` refs for icon/target/reward alongside project refs.
- Vanilla-profile boot gate (`boot::run_vanilla_datapack_boot`): official
  `server.jar` with no mods, fresh temp world, datapack zip in
  `world/datapacks`, asserts Done, pack enabled, `/reload` success, loaded
  advancements count > vanilla baseline, real `/enchant` on a held item,
  real `/place feature` ore block generation, `/execute in <dimension>`
  setblock check, clean log and clean `stop`. `boot-logs/stage43-standalone-boot.json`/`.log`.
- `StandalonePanel.svelte` screen «دیتاپک و ریسورس‌پک تنها» (format pins,
  summary/provenance, export + vanilla boot buttons with pass chips,
  capability table دیتاپک/ریسورس‌پک vs فقط با مود, warning list with exact
  reasons, datapack/resourcepack file previews);
  `scripts/standalone-test.mjs` (`screenshots/standalone-metrics.json`:
  warning codes, pinned pack.mcmeta, legal asset gate, included/excluded
  files, zip, overwrite confirmation, UI text) and
  `scripts/standalone-boot-test.mjs`; screenshots
  `stage43-standalone-1280x800.png`, `stage43-standalone-1024x640.png` in
  `screenshots/visual-report.json`.

## Stage 44 — redstone components

- `RedstoneNode` IR (`RedstonePreset` lever/button/lamp/observer,
  `power` 0..=15 source strength, `pulse_ticks` 1..=200, `threshold` 0..=15
  lamp input threshold, `side_strength` 0..=15 comparator side input,
  `RedstoneComparatorMode` compare/subtract, `piston_movable`,
  `behavior_sentence` Persian human sentence) with
  `CreateRedstone`/`SetRedstoneField` (`RedstoneFieldUpdate`)/
  `RestoreRedstoneState` typed commands (requires/ensures/inverse, Persian
  history labels, preset switch resets defaults + sentence).
- `redstone.rs`: shared exact-field Persian validation
  (`identity.name_missing`, `redstone.bad_id/id_conflict`,
  `numeric.redstone_power` «قدرت سیگنال باید بین ۰ تا ۱۵ باشه…»,
  `numeric.redstone_pulse` 1..=200, `numeric.redstone_threshold` 0..=15,
  `numeric.redstone_side` 0..=15, `redstone.sentence_too_long`,
  `redstone.sentence_missing` warning, `redstone.observer_pulse_fixed`
  warning, `redstone.piston_blocked` warning), deterministic procedural
  16×16 preset textures, `redstone_preview` wiring math (wire decay
  strength-distance 0..=15, compare `side > main ? 0 : main`, subtract
  `max(0, main - side)`, active comparator output, piston/sentence/limits
  labels, texture pixels), `redstone_summary` log format,
  `Snapshot.redstonePreview`.
- Codegen: `block/<Name>Block.java` per preset — lever extends `LeverBlock`
  overriding `ownSignal`/`getSignal`/`getDirectSignal` to configured power;
  button extends `ButtonBlock(BlockSetType.DEFAULT_WOOD, ticks, properties)`
  with configurable pulse and power; lamp extends `Block` with `lit`
  property, custom `THRESHOLD` using `level.getBestNeighborSignal(pos) >=
  THRESHOLD`, placement lit state and 4-tick turn-off scheduling; observer
  extends `ObserverBlock` overriding signal to configured power toward the
  back (`DirectionalBlock.FACING`); `registry/ModRedstoneBlocks.java`
  registers blocks with `pushReaction(NORMAL/BLOCK)`, lamp `.lightLevel`
  from `LIT`, `Blockia redstone:` summary log, main initializer call,
  `BlockItem`s in `ModItems.java`, cube block/item models, blockstates with
  full variant maps (lever/button 24, lamp lit true/false, observer 12),
  16×16 textures, self-drop loot tables, lang `block.<mod>.<id>`; golden
  `golden/redstone-mod` (based on machine fixture so comparator remains
  covered).
- `boot.rs` redstone harness: places fixture lever + lamp, asserts lamp
  `lit=false`, powers lever (`face=wall,facing=north,powered=true`), nudges
  neighbor, asserts lamp `lit=true`, cuts lever power + waits tick, asserts
  `lit=false` (`BootView.redstonesOk`); fixture `redstone_project()` builds
  on `machine_project()` so the existing machine comparator off→on harness
  is re-verified in the same boot (`machinesOk`).
- `RedstonePanel.svelte` screen «قطعه‌های ردستون و سیم‌کشی»: preset create
  form, preset select, power/threshold/pulse/side inputs with Persian exact
  errors, comparator mode, piston toggle, behavior sentence, live signal
  wire decay bar chart, comparator compare/subtract outputs, pixel swatch,
  duplicate/delete + undo, export file list; `Preview3D` lit redstone
  diorama with animated lever/lamp glow and `getRedstoneVisual()`;
  `scripts/redstone-test.mjs` (`screenshots/redstone-metrics.json` ok:true
  all checks incl. 0..15 rejects, preview math, undo, create/duplicate
  reject, export Java/assets, 3D telemetry, UI) and
  `scripts/redstone-boot-test.mjs` (`boot-logs/stage44-redstone-boot.json`/
  `.log`); screenshots `stage44-redstone-1280x800.png`,
  `stage44-redstone-1024x640.png` in `screenshots/visual-report.json`.

## Stage 45 — villager professions and trades

- `ProfessionNode` IR (`profession_kind` villager/wandering_trader,
  workstation block id, vanilla work sound id, `trade_set_amount` 1..=10,
  `trades: VillagerTradeOffer[]` with id, `TradePool` level 1..5 or
  wandering common/uncommon/buying, wants item/count, optional additional
  wants item/count, gives item/count, max uses, xp, reputation discount)
  with `CreateProfession`/`SetProfessionField` (`ProfessionFieldUpdate`)/
  `RestoreProfessionState` typed commands (requires/ensures/inverse,
  Persian history labels; kind switch clears villager-only workstation for
  wandering trader; agent aliases `create_profession`/`set_profession_field`).
- `profession.rs` shared exact-field Persian validation: identity/namespace/
  id conflict, villager workstation required + existing project block
  reference, work sound whitelist of 12 vanilla villager work sounds,
  trade pool vs kind mismatch, trade slug/duplicate, item id syntax plus
  custom mod-namespace item reference check (`reference.profession_trade_item`
  against project items/blocks/machines/redstone/seeds/buckets/eggs),
  wants/additional/gives counts 1..=64, max uses 1..=64, xp 0..=1000,
  discount 0..=1, `profession.no_trades`, generous-economy warning,
  missing-level warning; deterministic 16×16 profession emblem pixels,
  level/amount counts, Persian workstation linking explanation and
  `Snapshot.professionPreview`.
- Codegen: `data/<mod>/villager_trade/<prof>/<level>/<trade>.json` (pinned
  26.4.1 `wants`/`additional_wants`/`gives`/`max_uses`/`xp`/
  `reputation_discount` schema), `data/<mod>/tags/villager_trade/<prof>/
  level_<n>.json`, `data/<mod>/trade_set/<prof>/level_<n>.json` (amount +
  random sequence + tag link), wandering trader trades under
  `villager_trade/wandering_trader/` + `tags/villager_trade/wandering_trader/
  {common,uncommon,buying}.json`, `data/minecraft/tags/point_of_interest_type/
  acquirable_job_site.json`, `registry/ModProfessions.java` (26.4.1
  `PoiType` from workstation block states, `TradeSet` resource keys,
  `VillagerProfession` registration with work sound and level trade map,
  `blockia_profession_probe` command verifying every registry key,
  `Blockia professions:` summary log), main initializer call, lang
  `entity.<mod>.villager.<path>`, `BLOCKIA-APIS.md` entries, golden
  `golden/profession-mod`; fixture `profession_project()` adds
  `firecraft:ember_smith` (levels 1/2, 3 trades, `ember_block` workstation)
  and `firecraft:ember_wanderer` (2 wandering offers).
- `boot.rs` profession harness: places each villager workstation, runs
  probe asserting 9/9 trade/trade_set/profession/POI keys loaded, summons a
  real villager with the custom profession and reads back its
  `VillagerData.profession` (`BootView.professionsOk`).
- `ProfessionPanel.svelte` screen «شغل‌ها، ایستگاه کار و معامله‌ها»: create
  form (kind/workstation), Persian workstation linking & wandering notes,
  emblem swatch, level trade/amount grid, trade preview rows with discount/
  xp/max uses, full trade editor with add/remove and exact Persian field
  errors, amount/workstation/work sound/kind editors, duplicate/delete +
  undo, export file list; `Preview3D` lit profession diorama (villager/
  wandering trader figure, workstation, trade cards, glowing emblem) with
  `getProfessionVisual()`; `scripts/profession-test.mjs`
  (`screenshots/profession-metrics.json`) and
  `scripts/profession-boot-test.mjs` (`boot-logs/stage45-profession-boot
  .json`/`.log`); screenshots `stage45-profession-1280x800.png`,
  `stage45-profession-1024x640.png` in `screenshots/visual-report.json`.

## Stage 46 — NeoForge abstraction layer

- New `target.rs` loader target interface: `TargetMatrix` + per-kind
  `TargetCapabilityRow` (`shared_data`, `shared_assets`, `loader_java`,
  `fabric_supported`, `neoforge_supported`, Persian `neoforge_status_fa`,
  `unsupported_note_fa`) covering all 31 IR node kinds; pins mirror
  `TARGET_*` constants; `NEOFORGE_GATE_PASSED` stays false until stage 47;
  `Snapshot.targetMatrix` derived read-only view.
- Committed `docs/TARGET-CAPABILITY-MATRIX.md` with per-kind shared data /
  shared assets / loader Java split and Fabric reference vs NeoForge
  «به‌زودی — منتظر تست پاریتی» status.
- `TargetPanel.svelte` screen «سازگاری لودرها و ماتریس قابلیت»: Fabric
  active card with pins, disabled NeoForge pending card, summary pills,
  per-kind matrix table with shared-data/assets/loader-Java columns,
  «به‌زودی» badges and explicit Persian unsupported notes, unsupported-kind
  chip list; ExportPanel target card adds `NeoForge: به‌زودی` badge
  (`export-neoforge-pending`) and never emits NeoForge metadata on Fabric
  export.
- `scripts/target-test.mjs` (`screenshots/target-metrics.json` ok:true:
  matrix coverage all 31 kinds, separation flags, Fabric golden
  `golden/slice-mod` 27 files byte-identical, no NeoForge metadata in
  Fabric export, UI unsupported labels + disabled NeoForge control); golden
  slice output unchanged.
- Screenshots `stage46-loaders-1280x800.png`, `stage46-loaders-1024x640.png`
  in `screenshots/visual-report.json`.


## Stage 47 — NeoForge codegen parity gate

- `neoforge.rs` loader-specific codegen for parity-proven kinds
  (`item`, `block`, `texture`, `recipe`, `lang_entry`): copies shared
  `data/` + `assets/` bytes from the Fabric reference output and emits
  NeoForge-only `META-INF/neoforge.mods.toml`, main `@Mod` class with
  `DeferredRegister.Items`/`Blocks` on the mod event bus, block classes with
  `BlockBehaviour.Properties` operator, `ModBlocks`/`ModItems`, NeoForge
  `README.md`, `BLOCKIA-APIS.md`, `build.gradle` pinned to ModDevGradle
  2.0.152 + NeoForge 26.4.1.7-beta, `settings.gradle`, `gradle.properties`;
  unsupported node kinds and non-cube blocks are rejected with Persian
  messages instead of emitting a half-broken jar.
- `ExportRequest.loader` (`fabric` default / `neoforge`), `ExportView.
  loaderTarget`, `export::plan_export_for`/`export_project_for`, bridge
  gate enforcement; `target.rs` now reports 5 NeoForge-supported kinds, 26
  still «به‌زودی», `projectReadyForNeoforge` per project and gate true only
  after the parity boot; `ExportPanel` loader picker enables NeoForge only
  when gate + project support hold, `TargetPanel` shows supported kinds and
  project readiness.
- NeoForge main class logs a deterministic `Blockia neoforge parity:` line
  at `ServerStartingEvent` asserting item/block/block-item/recipe/lang
  presence; golden slice Fabric output remains byte-identical
  (`golden/slice-mod` unchanged).
- `scripts/neoforge-boot-test.mjs`: exports + builds the real NeoForge jar
  (ModDevGradle), verifies shared data/assets byte-identical to
  `golden/slice-mod`, installs NeoForge 26.4.1.7-beta server into an
  isolated temp directory, boots with the golden jar, asserts the parity log
  (all `=true`), clean shutdown and no firecraft errors; writes
  `boot-logs/stage47-neoforge-boot.json`/`.log`. `docs/NEOFORGE-PARITY-
  REPORT.md` committed with registry parity table; docs/08 updated with
  NeoForge/ModDevGradle pins + LGPL-2.1 license notes.
- `scripts/target-test.mjs` updated for gated capability statuses + enabled
  NeoForge picker; screenshots `stage47-neoforge-1280x800.png`,
  `stage47-neoforge-1024x640.png` in `screenshots/visual-report.json`.

## Stage 48 — Version migration wizard

- `migration.rs`: `MigrationPlan` + `ApiChange` Persian breaking-change
  report (target pins old→new, toolchain/Java change, data schema
  regeneration for recipe/loot/tag/advancement/biome/worldgen/etc present
  kinds, manual review warning for `direct_java`, IR schema upgrade note),
  `TargetPins` pin validator with exact Persian field errors, backup helpers
  (`migration-backup.json` beside project), old-pin fixture
  `fixture::migration_project()` (slice content pinned to MC 1.21.4 / Loader
  0.16.0 / Loom 1.7 / Gradle 8.10 / Java 21), legacy schema v0→v1 migration
  test; `Snapshot.migrationPlan` derived view.
- Commands `RetargetProject { pins }` (requires exact locked current pins,
  ensures target updated, inverse `RestoreProjectTarget`) and
  `RestoreProjectBackup { project }` (full backup restore, inverse restores
  pre-restore state), both on shared Command Bus with Persian labels and
  undo/audit; bridge routes `POST /api/migration/apply` (refuses without
  backup, writes backup first, applies `RetargetProject` as
  `Actor::Migration`) and `POST /api/migration/restore` (reads backup JSON,
  applies restore command).
- `MigrationPanel.svelte` screen «مهاجرت نسخه و هدف خروجی»: old/new pin
  table, Persian breaking-change cards with «شکستن سازگاری»/«خودکار» vs
  «بازبینی دستی» badges, backup path/note, apply/restore buttons + message,
  after-migration steps with export/server-test guidance, schema note;
  devserver `--migration-demo`.
- `scripts/migration-test.mjs` (`screenshots/migration-metrics.json`
  ok:true: plan old pins/breaking list/backup required, exact Persian pin
  reject, no-backup refusal, apply command + backup file old pins + audit
  history, undo, restore backup, migrated export pins 26.4.1/Loader 0.20.1/
  Java 25, UI apply→restore→apply flow); `scripts/migration-boot-test.mjs`
  (`boot-logs/stage48-migration-boot.json`/`.log`: old-pin project migrated
  with backup, real Gradle build + headless Fabric 26.4.1 boot passed,
  registries/recipe/clean shutdown true, backup holds old target).
- Screenshots `stage48-migration-1280x800.png`,
  `stage48-migration-1024x640.png` in `screenshots/visual-report.json`.

## Stage 49 — Publish flow (Modrinth/CurseForge)

- `publish.rs` + `Snapshot.publish` (`PublishView`): project metadata
  (`modId/name/version/summary/description/license/authors/loaders/
  gameVersions/environment`), Keep a Changelog `CHANGELOG.md` generation
  (`# Changelog`, Unreleased, version section dated, Added/Changed entries
  from real project nodes), Modrinth + CurseForge dry-run payload builders
  with FNV-1a payload hash, validation errors in Persian + jar-readiness
  notes, `PublishPlatform` (modrinth/curseforge), `dry_run` validation,
  `upload_gate` requiring explicit confirmation + valid payload + built jar
  + keyring token, Modrinth curl upload sending token via stdin config
  (never argv/logs), honest CurseForge project-id note, PNG-only screenshot
  save (`publish-screenshot.png`, 4 MiB cap) using pure-Rust base64 + PNG
  signature check.
- `PublishKeyring` abstraction: `OsPublishKeyring` uses OS keyring entries
  `service=blockia account=publish_modrinth|publish_curseforge`;
  `MemoryPublishKeyring` only under devserver `--test-memory-keyring`;
  tokens never returned in responses, snapshots, views or logs (only
  `*TokenPresent` booleans).
- Bridge routes `POST /api/publish/token` (save/clear, never echoes token),
  `/api/publish/dry-run`, `/api/publish/upload` (records
  `confirmed/status/message_fa`; blocks before any network when
  unconfirmed), `/api/publish/screenshot`; `PublishResponse`; Snapshot view.
- `PublishPanel.svelte` screen «انتشار در Modrinth و CurseForge»: metadata
  cards, platform picker, password token input with save/clear + present
  pill, dry-run buttons + payload previews + hash result, Keep a Changelog
  preview, explicit confirmation checkbox gating upload button, upload
  status, preview screenshot button using `Preview3D.captureScreenshot()`
  (`preserveDrawingBuffer` canvas PNG) with saved path; `--test-memory-keyring`
  wires memory publish keyring in devserver.
- `scripts/publish-test.mjs` (`screenshots/publish-metrics.json` ok:true:
  metadata, Keep a Changelog content, Modrinth/CurseForge payload fields,
  keyring save/clear with secret absent from responses/DOM/logs, dry-run
  both platforms, upload confirm=false blocked and confirm=true without jar
  blocked before network, UI password input/confirm gating/dry-run/screenshot
  PNG 133194 bytes real capture); docs/08 already records Modrinth/CurseForge
  API use; screenshots `stage49-publish-1280x800.png`,
  `stage49-publish-1024x640.png` in `screenshots/visual-report.json`.

## Stage 50 — Project sharing and templates

- `share.rs` project share builder: `share_files()` deterministic bundle
  containing `project.json` (canonical IR), `share-manifest.json` (file
  list/size/FNV hash/`secretsIncluded:false`), `README.md` (Persian/English
  open-in-Blockia guide), `PROVENANCE.md` (all texture + sound provenance
  with source/author/license/date/note and explicit no-Mojang-assets line),
  `.gitignore`; `ShareFilePreview` inclusion preview with Persian reason per
  file + explicit excluded-secrets notes (keyring/API tokens, migration
  backups, publish screenshot); zip and folder export with zip-slip-safe
  simple deflate writer and validation pre-check; `ShareView` on Snapshot.
- Original Blockia template gallery `template_cards()` (3 templates:
  `ember_lantern_tpl`, `camp_bite_tpl`, `ember_tiles_tpl`) with original
  procedural 16×16 textures provenance `source=blockia-template`,
  `author=تیم بلاکیا`, `license=CC0-1.0`, no Mojang assets; template node
  builders add self-contained texture/item/block/recipe nodes with unique
  project-namespace ids; `Command::ApplyTemplate { template_id }` on shared
  Command Bus requires valid template/unique ids/validation and adds all
  nodes in ONE transaction with inverse `RestoreProjectBackup` (full undo).
- Bridge routes `POST /api/share/export` (zip/folder default project
  share dir) and `POST /api/templates/apply`; `ShareResponse` /
  `TemplateApplyResponse`; `SharePanel.svelte` screen «اشتراک‌گذاری پروژه و
  قالب‌های آماده»: inclusion preview rows with kind/path/reason/size/hash,
  excluded-secrets card, zip/folder export buttons + saved path, 3-card
  template gallery with accent swatch/provenance/apply buttons + message.
- `scripts/share-test.mjs` (`screenshots/share-metrics.json` ok:true:
  inclusion preview all 5 files + excluded notes, 3 templates provenance,
  zip/folder exports with exact entries and no keyring secret in zip/files/
  logs, template apply one history transaction + nodes + validation clean,
  duplicate/unknown Persian rejects, undo restores exact project, UI file
  rows/template apply/zip export/path); `scripts/share-boot-test.mjs`
  (`boot-logs/stage50-share-boot.json` + per-template `.log`: all 3 templates
  apply → Gradle build → real headless Fabric 26.4.1 boot passed with
  registries/recipe/cleanShutdown true, template nodes registered and
  counted in server message).
- Screenshots `stage50-share-1280x800.png`, `stage50-share-1024x640.png` in
  `screenshots/visual-report.json`.

## Stage 51 — Performance profiler and mod lint

- `perf.rs` real profiler report (`PerfReport` / `PerfMetric` /
  `LintIssue` / `PerfReportResponse`): measures actual
  `validate_project` time, `codegen::project_files` time, average single
  Command Bus apply (20 rounds) and generated data/asset bytes for the
  kitchen-sink fixture `fixture::perf_project()` (502 objects: slice + 495
  items + 128×128 texture + 30-entry loot table), plus last real boot
  duration when available; budgets from docs/10 (`validation < 100ms`,
  `codegen < 2s`, `single command < 5ms`, generated data+assets < 20MB,
  boot < 120s) with `budget_ok` gate.
- Mod perf lint in Persian with exact fix suggestions + safe auto-fix
  commands (reusing `ValidationFix`/Command Bus/undo):
  `perf.lint_oversized_texture` (≥128 texture, text fix), `perf.lint_large_loot_table`
  (>24 entries, auto-fix truncates pools undoably), `perf.lint_model_elements`
  (>24 elements, auto-fix RemoveElement), `perf.lint_food_effects` (>8
  effects, auto-fix truncate), `perf.lint_long_sound` (>15s, auto-fix
  TrimSound via command), `perf.lint_feature_density` (>64/chunk, auto-fix
  clamp); each carries Persian title/message/fix instructions and optional
  one-click fix.
- Command Bus perf fix: structural full-project validation now runs only
  when a transaction can change pixels/grid/restore/template/delete nodes,
  keeping single-command apply inside 5 ms on 500-object projects while
  still enforcing structural invariants for all risky commands.
- Bridge `GET /api/perf/report`; devserver `--perf-demo` kitchen-sink
  fixture; `PerfPanel.svelte` screen «کارایی، بودجه‌ها و لینت مود» with live
  budget pill/bar rows, measured values, lint cards with «پیشنهاد رفع» and
  undoable fix buttons, generated-size breakdown; `scripts/perf-test.mjs`
  (`screenshots/perf-metrics.json` ok:true + budget regression exits CI on
  any `ok:false` metric: 502 objects, validation ~7ms, codegen ~255ms,
  command ~1.9ms, 113210 bytes generated, 2 Persian lint warnings, auto-fix
  applied/undo restored, UI metric rows/lint fix/message); added to CI
  visual job so budget regressions fail CI.
- Screenshots `stage51-perf-1280x800.png`, `stage51-perf-1024x640.png` in
  `screenshots/visual-report.json`.

## Stage 52 — Accessibility and English UI

- `frontend/src/lib/i18n.svelte.ts`: Persian-reference dictionary `t(fa)`
  (missing keys fall back to Persian so new copy can never lose reference
  language), reactive `i18n.locale`, localStorage persistence, `setLocale`
  updates `<html lang/dir>` + title, `toggleLocale`; topbar `EN/فا` toggle
  (`locale-toggle`) switches shell, rail/tooltips/aria labels, panel titles,
  command palette, Objects/Item/Export/Validation/Settings key strings to
  English and flips document direction RTL↔LTR without changing the canvas
  layout law.
- Accessibility: skip link «رفتن به پنل اصلی», `<nav class="rail">` with
  translated aria-label, `aria-current="page"` on active rail button,
  `aria-label`s on topbar controls/toast/panel, palette dialog
  `role="dialog" aria-modal`, combobox/listbox/option semantics with
  `aria-activedescendant`, ArrowUp/ArrowDown/Enter/Escape keyboard
  navigation + auto-focused input + active option highlight; global
  `:focus-visible` ring with high-contrast outline + glow; reduced-motion
  media query; `.skip-link` visible on focus; `--faint` lightened from
  #647286 to #7f8fa6 so all text/UI color pairs pass WCAG AA 4.5:1.
- `ShortcutsPanel.svelte` screen «میانبرهای صفحه‌کلید» with general
  shortcut table and complete keyboard-only path from new item to mod
  export; palette actions `ساخت آیتم`/`ساخت بلوک`/`میانبرها` added.
- `scripts/a11y-test.mjs` (`screenshots/a11y-metrics.json` ok:true):
  contrast audit of all CSS color pairs (min 5.88:1, all >=4.5), a11y DOM
  semantics, palette keyboard focused/arrow/escape, keyboard-only slice flow
  using only Tab/Enter/Ctrl+K/Ctrl+Z/Ctrl+E (open item screen → fill new
  item form → create `firecraft:keyboard_item` → undo → export sources
  written), shortcuts panel render, English UI layout law test (lang=en,
  dir=ltr, canvas 92.8%, 0 vertical/overflow, font loaded, translated
  Objects/Export strings/Built by Amin); added to CI visual job.
- `scripts/capture.mjs` supports `english` scenarios (LTR pass law) and
  screenshots `stage52-en-objects-1280x800.png`,
  `stage52-en-objects-1024x640.png` in `screenshots/visual-report.json`.

## Stage 53 — Onboarding and in-tool help

- First-run wizard `OnboardingWizard.svelte` (shown automatically on an empty
  project until `blockia.onboarded` is stored): mod id (validated lowercase
  slug), Persian/English mod names, first item Persian/English/id; creates
  project meta + first item through ONE Command Bus transaction (undoable)
  using new `ProjectMetaUpdate::ModId` (validates slug and refuses changing
  mod id once nodes exist), then opens the interactive tutorial panel.
- Interactive tutorial `TutorialPanel.svelte` screen «آموزش گام‌به‌گام ساخت
  مود»: five live project-derived steps (item, texture attached, block,
  recipe, exported jar + real server boot) with progress bar, one-click undoable
  helpers (create 16×16 CC0 tutorial texture and attach, create tutorial
  block, create 2×2 tutorial recipe), and «ساخت jar و تست سرور واقعی» button
  calling export build + boot test with elapsed time and live pass pill;
  original `fixture::tutorial_project()` + devserver `--tutorial-demo`.
- Offline help `HelpPanel.svelte` screen «راهنمای داخل برنامه»: 8 searchable
  Persian topics (quick start, objects/textures, recipes/loot, export/server
  test, history/undo/assistant, publish/share, migration, offline/weak PC),
  accordion, offline badge, shortcuts link, `open-help` topbar button; all
  content bundled locally with zero network requests.
- `scripts/onboarding-test.mjs` (`screenshots/onboarding-metrics.json`
  ok:true, visual job with Playwright): wizard on empty project creates
  exactly `wizardmod:first_item` in one history transaction + tutorial opens;
  tutorial fixture shows 4/5 steps done, clicking timed build reaches real
  exported jar + headless Fabric boot passed under 240s budget (`elapsedMs`
  measured); writes `boot-logs/stage53-tutorial-boot.json`/`.log`
  (doneSeen/modLoaded/registriesOk/recipeOk/cleanShutdown true, jar path);
  `scripts/help-test.mjs`
  (`screenshots/help-metrics.json` ok:true: 8 topics, offline
  `context.setOffline(true)` search «خروجی» filters to export topic, empty
  search message, shortcuts link, zero failed network requests); item-test
  sets onboarded flag so existing empty-project tests remain deterministic.
- Capture scenarios `stage53-wizard-*`, `stage53-tutorial-*`,
  `stage53-help-1280x800.png`/`1024x640` in `screenshots/visual-report.json`.

## Stage 54 — GameTest harness deep

- `gametest.rs` GameTest-style in-world assertion planner for the
  kitchen-sink fixture `fixture::gametest_project()` (slice block/recipe +
  GUI + machine + mob + loot table): generates per-object tests for every
  block (`block_place_*`), mob (`mob_spawn_*`), machine (`machine_run_*`)
  and loot table (`loot_table_*`) with Persian title/assertion/failure copy
  tied to exact IR uuid/kind/id/name; `evaluate(project, boot)` fills real
  pass/fail from the real Fabric boot flags (blocks: registries+components,
  mobs: mobsOk, machines: machinesOk, loot: recipeOk+modLoaded) and maps any
  failure to the IR object in Persian; `harness_source()` generates
  `gametest/BlockiaGameTests.java` (FabricGameTest + @GameTest helpers,
  BLOCKIA-GAMETEST-HARNESS marker, explicit NOT part of user export jar);
  report exposes `harnessExcludedFromJar` and unit tests assert
  `project_files()` never contains gametest/BlockiaGameTests paths.
- Bridge `GET /api/gametest/report`; devserver `--gametest-demo`; new fixture
  `fixture::gametest_project()` merges machine/mob/loot kitchen-sink content.
- `GametestPanel.svelte` screen «تست‌های درون‌دنیایی (GameTest)»: summary
  pills (total/passed/failed + harness excluded badge), per-object cards with
  kind pill, title, IR id, assertion, pass/pending/fail status and Persian
  failure block when boot ran, harness source preview + exclusion note,
  refresh button.
- `scripts/gametest-test.mjs` (`screenshots/gametest-metrics.json` ok:true:
  4 tests covering block/mob/machine/loot_table, Persian failure mapping
  contains node id/name/«رد شد», harness source @GameTest/TEST_COUNT,
  export folder 55 files with no gametest harness path, UI cards/harness/
  exclusion); `scripts/gametest-boot-test.mjs` (`boot-logs/stage54-gametest-
  boot.json`/`.log`: real Gradle build + headless Fabric 26.4.1 boot of
  kitchen-sink, 4/4 tests passed with mobsOk/machinesOk/componentsOk/
  registriesOk/recipeOk/cleanShutdown true, jarNoHarness true and
  harnessExcluded true); added to CI boot/visual jobs; screenshots
  `stage54-gametest-1280x800.png`, `stage54-gametest-1024x640.png` in
  `screenshots/visual-report.json`.

## Stage 55 — Crash log analyzer

- `fixtures/crash/` original CC0 golden logs (`missing_dependency`,
  `java_version`, `out_of_memory`, `mod_init`, `missing_asset`, `map_color`
  with synthetic `/home/amin/...` path + `sk-...`/`ghp_...` secrets) +
  provenance note; `crash_project()` fixture (slice with invalid block
  map color so validation offers a real safe fix).
- `crash.rs`: `CrashAnalysis` / `CrashDiagnosis` Persian classifier for
  missing dependency, unsupported Java version, OOM/heap, missing
  texture/model asset, mixin incompatibility, mod initializer exception,
  block data/mapColor error, malformed JSON and unknown fallback; each
  diagnosis has human Persian explanation + actionable guidance steps;
  referenced project node ids (`firecraft:ember_block` etc) are matched and
  validation-backed `ValidationFix` commands become `safeFix` only when
  safe/undoable (no auto-delete/Destructive fixes); golden tests assert
  missing_dependency/java_version/OOM/missing_asset have zero safe fixes,
  map_color has exactly one `SetBlockField`-family fix that fixes + undo
  restores; sanitized bundle builder redacts credential lines
  (`<REDACTED>`) and absolute user paths (`<PATH>`) with counts, leaving
  zero secrets/paths in preview/export; 512 KiB cap and empty-log Persian
  rejects.
- Bridge `POST /api/crash/analyze`, `POST /api/crash/export` (writes
  `crash-report.txt`, never uploads anything); devserver `--crash-demo`
  preloads map_color analysis; `Snapshot.crashAnalysis`.
- `CrashPanel.svelte` screen «تحلیل کرش و گزارش مشکل»: real file input
  (`.log/.txt/.crash`) + filename + paste textarea + analyze button,
  diagnosis cards with severity/title/explanation/guidance/matched IR node,
  safe-fix button only when present (runs Command Bus transaction, undoable)
  + message, sanitized preview `<pre>` + redaction/path/safe-fix count
  pills, export problem-report bundle button/path.
- `scripts/crash-test.mjs` (`screenshots/crash-metrics.json` ok:true:
  fixture seed map_color analysis with bundle `<REDACTED>`/`<PATH>` and no
  `/home/amin`/`sk-secret`/`ghp_`; all 6 golden logs classified correctly
  with exact safe-fix expectations; unknown fallback; empty/oversized
  rejects; safe fix apply→stone/undo→weirdcolor; exported bundle file clean;
  UI preload/file-upload analyze/OOM diagnosis/safe-fix/undo/bundle preview)
  added to CI visual job; screenshots `stage55-crash-1280x800.png`,
  `stage55-crash-1024x640.png` in `screenshots/visual-report.json`.

## Stage 56 — Client playtest orchestration

- `crates/blockia-core/src/playtest.rs`: isolated test world under the temp
  project directory (`saves/blockia-playtest-world` + `.blockia-isolated-playtest`
  marker, `mods/` copy of the exported jar, `options.txt`), never touching the
  user's real Minecraft saves. `run_preflight` opens the real exported jar,
  asserts `fabric.mod.json`, client entrypoint, all expected models/textures
  from `codegen::project_files`, fa/en lang files, GameTest harness exclusion,
  and counts missing-model/texture log lines as failures.
- `PlaytestReport`/`PlaytestCheck` on Snapshot plus `POST /api/playtest/run`
  (`PlaytestRequest`/`PlaytestResponse`), Persian summaries and exact checks.
- `PlaytestPanel.svelte` screen «تست کلاینت و دنیای جدا» with run button,
  checklist rows, isolated world path, missing asset counts and honest note
  that CI uses dev-server asset preflight while full graphics client launch is
  local with the user's own Minecraft install.
- `scripts/playtest-test.mjs` in boot-test job exports/boots the golden jar
  and asserts report state passed, asset checks ok, isolated world outside
  user saves, missing jar rejected, missing models/textures = failure;
  screenshots `stage56-playtest-1280x800.png` / `1024x640.png`.

## Stage 57 — Release packaging

- `scripts/release-package.mjs`: builds unsigned `release/blockia-<version>-linux-x64.tar.gz`
  with release `blockia` binary, built `dist/`, `launch.sh`, README/CHANGELOG/
  RELEASES/LICENSE/INSTALL.txt; writes `.sha256`, `SHA256SUMS` and
  `release-manifest.json` with per-file sizes/hashes and `signed:false`.
- `scripts/release-test.mjs`: validates checksums/manifest/signing honesty,
  extracts tarball to fresh temp dir, spawns packaged binary with fresh empty
  workspace, asserts `/api/health`, UI shell, `/api/snapshot` first-run state
  (appName Blockia, target 26.4.1, publish/share views) and install guidance;
  writes `screenshots/release-metrics.json`.
- CI `release-package` job builds frontend + release Rust binary, packages,
  runs fresh-install test and uploads `release-package` artifact.
- `docs/08` records MIT license decision and unsigned install/update honesty.

## Stage 58 — Beta program and feedback loop

- `docs/BETA-PROGRAM.md`: closed beta artifact rules, weak-profile flags,
  measured automated beginner path 65.5s vs 900s budget, intake fields,
  crash-report triage statuses and first cycle (6 crash fixtures + 2 logged
  feedback rows), known issues link, rollback plan and scope rule.
- `docs/BETA-FEEDBACK-TEMPLATE.md` with B-001/B-002 cycle entries and intake
  fields; `docs/KNOWN-ISSUES.md`; `docs/ROLLBACK.md`.
- `scripts/beta-test.mjs` in release-package job asserts docs completeness,
  triage/rollback text, manifest `signed:false`, fresh packaged install health
  and weak-profile startup within 15-minute beginner budget; writes
  `screenshots/beta-metrics.json` (uploaded in release artifact).

## Stage 59 — Hardening and v1.0.0

- Version 1.0.0 across workspace/frontend/Tauri + Cargo.lock; `CHANGELOG.md`
  1.0.0 entry, `RELEASES.md`, `docs/V1-RELEASE-NOTES.md`,
  `docs/SECURITY-REVIEW.md`, `docs/ASSET-AUDIT.md`.
- `scripts/audit-v1.mjs` in release-package CI job checks weak-PC budgets
  from `screenshots/perf-metrics.json` (validation 7.05ms<100,
  codegen 255.49ms<2000, command 1.94ms<5, generated 113KB<20MB, 502
  objects), release/playtest metrics, bundle <1.5MB gzip, visual report all
  pass + final screenshots, asset provenance/no-Mojang path/fixture binaries
  documented/license files, secrets scan, version pins; writes
  `screenshots/audit-v1.json`.
- Final screenshots `stage59-final-1280x800.png`, `stage59-final-1024x640.png`
  in visual report; tag `v1.0.0` on green CI commit with public GitHub release
  assets + SHA-256 checksums + manifest `signed:false`.
