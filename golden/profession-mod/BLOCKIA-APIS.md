# Fabric APIs used by firecraft

Every Fabric/Minecraft API used in this generated mod is listed here so a
human can audit dependencies before shipping:

- `data/<mod>/villager_trade/`, `trade_set/`, `tags/` + `data/minecraft/tags/point_of_interest_type/acquirable_job_site.json` — trade tables, level sets and job-site tag
- `net.fabricmc.api.ClientModInitializer` — client-only entrypoint (client source set)
- `net.fabricmc.api.ModInitializer` — mod entrypoint (common source set)
- `net.minecraft.core.Registry` + `BuiltInRegistries` — item/block registration
- `net.minecraft.resources.Identifier` — mod namespaced ids
- `net.minecraft.sounds.SoundEvents` — vanilla villager work sound holder
- `net.minecraft.world.entity.ai.village.poi.PoiType` + `BuiltInRegistries.POINT_OF_INTEREST_TYPE` — workstation job-site POI matching the linked block states
- `net.minecraft.world.entity.npc.villager.VillagerProfession` + `BuiltInRegistries.VILLAGER_PROFESSION` — custom data-driven profession registered at mod init
- `net.minecraft.world.item.Item`, `Item.Properties`, `BlockItem` — item behavior
- `net.minecraft.world.item.trading.VillagerTrade`, `TradeSet` + `Registries.VILLAGER_TRADE` / `Registries.TRADE_SET` — 26.4.1 data-driven trade offers and level pools
- `net.minecraft.world.level.block.Block`, `BlockBehaviour.Properties` — block behavior

Mixins: none.
