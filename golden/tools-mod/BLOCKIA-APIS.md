# Fabric APIs used by fireforge

Every Fabric/Minecraft API used in this generated mod is listed here so a
human can audit dependencies before shipping:

- `net.fabricmc.api.ClientModInitializer` — client-only entrypoint (client source set)
- `net.fabricmc.api.ModInitializer` — mod entrypoint (common source set)
- `net.minecraft.core.Registry` + `BuiltInRegistries` — item/block registration
- `net.minecraft.resources.Identifier` — mod namespaced ids
- `net.minecraft.tags.BlockTags` — incorrect-blocks-for-drops material tags
- `net.minecraft.tags.TagKey` — generated repair item tag and material tags
- `net.minecraft.world.item.BowItem` — bow behavior preset
- `net.minecraft.world.item.CrossbowItem` — crossbow behavior preset
- `net.minecraft.world.item.Item`, `Item.Properties`, `BlockItem` — item behavior
- `net.minecraft.world.item.ToolMaterial` — custom tier durability, speed, enchantability, repair tag
- `net.minecraft.world.level.block.Block`, `BlockBehaviour.Properties` — block behavior

Mixins: none.
