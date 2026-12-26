# Fabric APIs used by firecraft

Every Fabric/Minecraft API used in this generated mod is listed here so a
human can audit dependencies before shipping:

- `assets/<mod>/models/` JSON — custom box elements, per-face UV, rotation and display transforms
- `net.fabricmc.api.ClientModInitializer` — client-only entrypoint (client source set)
- `net.fabricmc.api.ModInitializer` — mod entrypoint (common source set)
- `net.minecraft.core.Registry` + `BuiltInRegistries` — item/block registration
- `net.minecraft.resources.Identifier` — mod namespaced ids
- `net.minecraft.world.item.Item`, `Item.Properties`, `BlockItem` — item behavior
- `net.minecraft.world.level.block.Block`, `BlockBehaviour.Properties` — block behavior

Mixins: none.
