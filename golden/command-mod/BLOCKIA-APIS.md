# Fabric APIs used by firecraft

Every Fabric/Minecraft API used in this generated mod is listed here so a
human can audit dependencies before shipping:

- `com.mojang.brigadier` — literal/argument builders, executes handlers, suggestions providers
- `net.fabricmc.api.ClientModInitializer` — client-only entrypoint (client source set)
- `net.fabricmc.api.ModInitializer` — mod entrypoint (common source set)
- `net.fabricmc.fabric.api.command.v2.CommandRegistrationCallback` — register custom commands on server start
- `net.minecraft.commands.Commands.hasPermission` + `CommandPermissionLevels` — 26.4.1 permission checks (safe gamemaster default)
- `net.minecraft.commands.arguments.StringArgument`, `EntityArgument`, `ItemArgument`, `BlockPosArgument` — 26.4.1 serializable argument types
- `net.minecraft.core.Registry` + `BuiltInRegistries` — item/block registration
- `net.minecraft.resources.Identifier` — mod namespaced ids
- `net.minecraft.world.item.Item`, `Item.Properties`, `BlockItem` — item behavior
- `net.minecraft.world.level.block.Block`, `BlockBehaviour.Properties` — block behavior

Mixins: none.
