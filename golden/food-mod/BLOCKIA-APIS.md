# Fabric APIs used by firekitchen

Every Fabric/Minecraft API used in this generated mod is listed here so a
human can audit dependencies before shipping:

- `net.fabricmc.api.ClientModInitializer` — client-only entrypoint (client source set)
- `net.fabricmc.api.ModInitializer` — mod entrypoint (common source set)
- `net.minecraft.core.Registry` + `BuiltInRegistries` — item/block registration
- `net.minecraft.resources.Identifier` — mod namespaced ids
- `net.minecraft.sounds.SoundEvents` — eat/drink/honey sounds
- `net.minecraft.world.effect.MobEffectInstance`, `MobEffects` — food effect ids and strength
- `net.minecraft.world.food.FoodProperties` — nutrition/saturation/can-eat component
- `net.minecraft.world.item.ItemUseAnimation` — eat/drink use animation
- `net.minecraft.world.item.Item`, `Item.Properties`, `BlockItem` — item behavior
- `net.minecraft.world.item.Items` — vanilla container return items
- `net.minecraft.world.item.component.Consumable`, `Consumable.Builder` — consume time, animation, sound, particles
- `net.minecraft.world.item.consume_effects.ApplyStatusEffectsConsumeEffect` — effects on eat
- `net.minecraft.world.level.block.Block`, `BlockBehaviour.Properties` — block behavior

Mixins: none.
