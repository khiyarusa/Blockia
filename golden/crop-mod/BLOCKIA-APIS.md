# Fabric APIs used by firecraft

Every Fabric/Minecraft API used in this generated mod is listed here so a
human can audit dependencies before shipping:

- `data/<mod>/loot_table/blocks/<id>.json` + `minecraft:match_block` age condition — per-stage drops
- `net.fabricmc.api.ClientModInitializer` — client-only entrypoint (client source set)
- `net.fabricmc.api.ModInitializer` — mod entrypoint (common source set)
- `net.minecraft.core.Registry` + `BuiltInRegistries` — item/block registration
- `net.minecraft.resources.Identifier` — mod namespaced ids
- `net.minecraft.world.item.BlockItem` — seed item placing the crop block on farmland
- `net.minecraft.world.item.Item`, `Item.Properties`, `BlockItem` — item behavior
- `net.minecraft.world.level.block.Block`, `BlockBehaviour.Properties` — block behavior
- `net.minecraft.world.level.block.BonemealableBlock` + `BonemealSource` — 26.4.1 bonemeal target/success/perform
- `net.minecraft.world.level.block.CropBlock` — age property/random tick/bonemeal/farmland base
- `net.minecraft.world.level.block.state.properties.IntegerProperty` — per-crop age 0..stages-1 property matching blockstate models

Mixins: none.
