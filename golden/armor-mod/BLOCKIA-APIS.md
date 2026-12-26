# Fabric APIs used by fireguard

Every Fabric/Minecraft API used in this generated mod is listed here so a
human can audit dependencies before shipping:

- `net.fabricmc.api.ClientModInitializer` — client-only entrypoint (client source set)
- `net.fabricmc.api.ModInitializer` — mod entrypoint (common source set)
- `net.minecraft.core.Registry` + `BuiltInRegistries` — item/block registration
- `net.minecraft.resources.Identifier` — mod namespaced ids
- `net.minecraft.sounds.SoundEvents` — armor equip sound holder
- `net.minecraft.world.item.Item.Properties.humanoidArmor` — armor durability/attributes/equippable wiring
- `net.minecraft.world.item.Item`, `Item.Properties`, `BlockItem` — item behavior
- `net.minecraft.world.item.equipment.ArmorMaterial` — defense/toughness/knockback/equip-sound material
- `net.minecraft.world.item.equipment.ArmorType` — helmet/chestplate/leggings/boots slots
- `net.minecraft.world.item.equipment.EquipmentAssets` — equipment asset registry key for layered armor textures
- `net.minecraft.world.level.block.Block`, `BlockBehaviour.Properties` — block behavior

Mixins: none.
