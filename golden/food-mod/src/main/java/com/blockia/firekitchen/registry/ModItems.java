package com.blockia.firekitchen.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.Rarity;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.world.food.FoodProperties;
import net.minecraft.world.item.ItemUseAnimation;
import net.minecraft.world.item.component.Consumable;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.effect.MobEffects;
import net.minecraft.world.item.consume_effects.ApplyStatusEffectsConsumeEffect;
import net.minecraft.world.item.Items;
import com.blockia.firekitchen.FirekitchenMod;

public final class ModItems {
	private ModItems() {}

	public static final Item EMBER_STEW = register("ember_stew", new Item(new Item.Properties().stacksTo(16).rarity(Rarity.UNCOMMON).food(new FoodProperties.Builder().nutrition(6).saturationModifier(1.00f).build(), Consumable.builder().consumeSeconds(1.60f).animation(ItemUseAnimation.EAT).sound(SoundEvents.GENERIC_EAT).onConsume(new ApplyStatusEffectsConsumeEffect(new MobEffectInstance(MobEffects.REGENERATION, 100, 0), 0.50f)).onConsume(new ApplyStatusEffectsConsumeEffect(new MobEffectInstance(MobEffects.FIRE_RESISTANCE, 200, 0), 1.00f)).build()).usingConvertsTo(Items.BOWL).setId(ResourceKey.create(Registries.ITEM, FirekitchenMod.id("ember_stew")))));

	private static Item register(String name, Item item) {
		return Registry.register(BuiltInRegistries.ITEM, FirekitchenMod.id(name), item);
	}

	public static void register() {
		// Registration happens at class-load time; this forces initialization.
	}
}
