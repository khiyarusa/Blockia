# Fabric APIs used by firecraft

Every Fabric/Minecraft API used in this generated mod is listed here so a
human can audit dependencies before shipping:

- `data/<mod>/dimension/<id>.json` — 26.4.1 LevelStem (dimension type link + flat/noise chunk generator)
- `data/<mod>/dimension_portal/<id>.json` — portal block link is generated as data-only metadata; automatic portal teleport or custom portal logic is not promised
- `data/<mod>/dimension_type/<id>_type.json` — 26.4.1 DimensionType with sky/fog colors, skylight, ceiling, time, height and coordinate scale
- `net.fabricmc.api.ClientModInitializer` — client-only entrypoint (client source set)
- `net.fabricmc.api.ModInitializer` — mod entrypoint (common source set)
- `net.minecraft.core.Registry` + `BuiltInRegistries` — item/block registration
- `net.minecraft.resources.Identifier` — mod namespaced ids
- `net.minecraft.world.item.Item`, `Item.Properties`, `BlockItem` — item behavior
- `net.minecraft.world.level.block.Block`, `BlockBehaviour.Properties` — block behavior

Mixins: none.
