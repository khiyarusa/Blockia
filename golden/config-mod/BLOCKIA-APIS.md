# Fabric APIs used by firecraft

Every Fabric/Minecraft API used in this generated mod is listed here so a
human can audit dependencies before shipping:

- `com.google.gson` — read/write the runtime `config/<mod>.json` file with typed defaults and clamped values
- `net.fabricmc.api.ClientModInitializer` — client-only entrypoint (client source set)
- `net.fabricmc.api.ModInitializer` — mod entrypoint (common source set)
- `net.fabricmc.loader.api.FabricLoader` — locate the game config directory for the generated config file
- `net.minecraft.client.gui.screens.Screen`, `net.minecraft.client.Minecraft.setScreenAndShow` + `ClientCommandRegistrationCallback` — in-game `/blockia_config` screen
- `net.minecraft.core.Registry` + `BuiltInRegistries` — item/block registration
- `net.minecraft.resources.Identifier` — mod namespaced ids
- `net.minecraft.world.item.Item`, `Item.Properties`, `BlockItem` — item behavior
- `net.minecraft.world.level.block.Block`, `BlockBehaviour.Properties` — block behavior

Mixins: none.
