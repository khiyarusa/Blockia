# Fabric APIs used by firecraft

Every Fabric/Minecraft API used in this generated mod is listed here so a
human can audit dependencies before shipping:

- `net.fabricmc.api.ClientModInitializer` — client-only entrypoint (client source set)
- `net.fabricmc.api.ModInitializer` — mod entrypoint (common source set)
- `net.minecraft.client.gui.screens.MenuScreens.register` + `BuiltInClientRegistries.MENU_SCREEN` — client-only screen registration
- `net.minecraft.client.gui.screens.inventory.AbstractContainerScreen` — client screen (`extractBackground` / `extractLabels` with `GuiGraphicsExtractor`)
- `net.minecraft.core.Registry` + `BuiltInRegistries` — item/block registration
- `net.minecraft.resources.Identifier` — mod namespaced ids
- `net.minecraft.world.Container`, `WorldlyContainer` — inventory slots for hopper sided insertion/extraction
- `net.minecraft.world.MenuProvider`, `SimpleMenuProvider` — right-click opens the machine menu
- `net.minecraft.world.SimpleContainer` / `Container` — container backing slots
- `net.minecraft.world.inventory.AbstractContainerMenu` — server-side slot list, `addSlot(Slot)`, `addStandardInventorySlots`, `quickMoveStack`
- `net.minecraft.world.inventory.ContainerData` / `Slot` — machine menu slots tied to block entity container
- `net.minecraft.world.inventory.MenuType` + `BuiltInRegistries.MENU` — menu type registration (`FeatureFlags.VANILLA_SET`)
- `net.minecraft.world.inventory.Slot`, `Slot.Section` — pinned 26.4.1 slot definition with section enum
- `net.minecraft.world.item.Item`, `Item.Properties`, `BlockItem` — item behavior
- `net.minecraft.world.level.block.BaseEntityBlock` — machine block with `newBlockEntity`, `getTicker`, right-click menu and `getAnalogOutputSignal`
- `net.minecraft.world.level.block.Block`, `BlockBehaviour.Properties` — block behavior
- `net.minecraft.world.level.block.entity.BlockEntity`, `BlockEntityType` — registered machine block entity + ticker
- `net.minecraft.world.level.storage.ValueInput` / `ValueOutput` + `ContainerHelper.saveAllItems/loadAllItems` — 26.4.1 block entity persistence

Mixins: none.
