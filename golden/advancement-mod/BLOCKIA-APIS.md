# Fabric APIs used by firecraft

Every Fabric/Minecraft API used in this generated mod is listed here so a
human can audit dependencies before shipping:

- `advancements.<mod>.<path>.title` / `.description` — advancement lang keys in both languages
- `data/<mod>/advancement/<id>.json` — 26.4.1 data-driven advancement (parent, display icon/title/description, criteria triggers, requirements, rewards)
- `minecraft:inventory_changed` / `minecraft:player_killed_entity` / `minecraft:location` / `minecraft:recipe_unlocked` — trigger criteria with item/entity/biome/recipe conditions
- `net.fabricmc.api.ClientModInitializer` — client-only entrypoint (client source set)
- `net.fabricmc.api.ModInitializer` — mod entrypoint (common source set)
- `net.minecraft.core.Registry` + `BuiltInRegistries` — item/block registration
- `net.minecraft.resources.Identifier` — mod namespaced ids
- `net.minecraft.world.item.Item`, `Item.Properties`, `BlockItem` — item behavior
- `net.minecraft.world.level.block.Block`, `BlockBehaviour.Properties` — block behavior

Mixins: none.
