# Deep mod systems

## Overview

The systems that make Blockia deep rather than a form toy. Each system is
IR nodes + form/sentence/timeline authoring + codegen + validation + boot-test
assertions. Depth rule: if a beginner can imagine it in plain Persian, there
is a path; if the game cannot do it, the tool says so and offers the nearest
real thing.

## Items, food, tools, armor

Food: hunger, saturation, eat time, always-edible, eat animation/sound/particles, effects on eat (chance,
duration, amplifier), container return (bowl/bottle). Tools: material tiers
(custom tiers with mining speed/durability/enchantability/repair ingredient),
attack damage/speed, effective blocks via tags. Armor: full sets from one
form (helmet/chest/legs/boots share texture workflow), defense, toughness,
knockback resistance, equip sound, trim compatibility note. Weapons: sword/
axe/bow/crossbow/trident-like behaviors as behavior presets, not raw code.

## Blocks and machines

Block families generated from one base (stairs/slab/wall/fence/gate/door/
trapdoor/button/pressure plate) with correct models/blockstates/loot/tags —
the single biggest beginner time-saver. Crops with growth stages and bonemeal.
Block entities/machines: inventory slots, processing recipes (smelt/crush/
custom), energy-free v1 (fuel or redstone), GUI binding, comparator output,
hopper interaction, persistence (NBT/data components per pinned version),
client sync. Each machine preset (furnace-like, crusher, chest-like, tank)
is a form; custom logic goes through behavior sentences or direct Java.

## Mobs and behavior

Mob form: health, speed, attack, armor, size/hitbox, sounds, drops (loot
link), spawn rules, tameable/breedable/rideable presets, boss bar option.
Model editor boxes + UV + animation timeline (walk/idle/attack/hurt/death).
Behavior sentence builder compiles to goal/target selectors:
«وقتی بازیکن نزدیک شد، به سمتش برو», «اگر گرسنه بود، گندم بخور», «روزها بخواب،
شب‌ها بیدار شو». Sentences compose (conditions, cooldowns, priorities shown
as a simple ordered list «اول این، بعد این»). Anything beyond sentences:
direct Java entity class with generated scaffolding and TODO markers.

## World: biomes, structures, dimensions

Biome form: temperature, precipitation, colors (sky/fog/water/grass with live
preview swatches), mob spawns, features (trees/flowers/ores via friendly
controls), music/ambient sound. Structures: build from blocks in a 3D editor
or import a structure file the user made, placement rules (biomes, rarity,
terrain adaptation), loot chests. Dimensions: sky/fog, time behavior, portal
block linking, generation type — labelled advanced, with strong warnings and
boot-test world creation. Worldgen mistakes crash world creation, so every
worldgen export boot-tests with a fresh world seed.

## Enchantments, effects, particles

Enchantments are data-driven in 26.x: applicable items, weight, max level,
cost curves, exclusivity, effects via the data format where possible and
Java hooks where not — the form hides the split and validation explains
limits. Effects: beneficial/harmful, attribute modifiers, tick behavior
sentences («هر ثانیه نیم قلب کم کن»), particles, icon texture. Particles:
texture frames, motion presets (rise/fall/spiral), emitter binding to
blocks/items/mobs.

## GUI, commands, advancements, config

GUI editor: slot canvas, background texture, title, player-inventory toggle,
shift-click behavior, sync validation (server/client split explained in
Persian). Custom commands: sentence-built Brigadier trees («/heal <بازیکن>»)
with permission levels. Advancements: trigger picker (obtain item, kill mob,
enter biome, craft), parent tree view, rewards. Config: typed keys with a
generated in-game config screen and file; defaults and ranges validated.

## Recipes and loot depth

Recipe types: shaped, shapeless, smelting/blasting/smoking/campfire,
stonecutting, smithing (template/base/addition), brewing where the pinned
version allows data-driven brewing, custom machine recipes. Loot: pools,
entries, weights, conditions (killed by player, fortune, silk touch),
functions (set count, enchant randomly), block/mob/chest/fishing contexts —
all as visual cards; raw JSON always one click away and round-trips.

## Language and naming

Every object has Persian + English names; lang generation, plural/grammar
helpers for Persian item names, and a naming wizard that suggests registry
ids. Tooltips/lore lines with color picker. The mod description editor
supports Persian + English and emits both into metadata/README.
