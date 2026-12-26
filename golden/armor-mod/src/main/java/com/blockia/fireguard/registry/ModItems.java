package com.blockia.fireguard.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.item.Item;
import net.minecraft.tags.TagKey;
import java.util.Map;
import net.minecraft.world.item.equipment.ArmorMaterial;
import net.minecraft.world.item.equipment.ArmorType;
import net.minecraft.world.item.equipment.EquipmentAssets;
import net.minecraft.sounds.SoundEvents;
import com.blockia.fireguard.FireguardMod;

public final class ModItems {
	private ModItems() {}

	private static final ArmorMaterial EMBER_ARMOR_MATERIAL = new ArmorMaterial(15, Map.of(ArmorType.HELMET, 3, ArmorType.CHESTPLATE, 8, ArmorType.LEGGINGS, 6, ArmorType.BOOTS, 3), 12, SoundEvents.ARMOR_EQUIP_DIAMOND, 2.50f, 0.10f, TagKey.create(Registries.ITEM, FireguardMod.id("ember_armor_repair")), ResourceKey.create(EquipmentAssets.ROOT_ID, FireguardMod.id("ember_armor")));

	public static final Item EMBER_ARMOR_HELMET = register("ember_armor_helmet", new Item(new Item.Properties().humanoidArmor(EMBER_ARMOR_MATERIAL, ArmorType.HELMET).setId(ResourceKey.create(Registries.ITEM, FireguardMod.id("ember_armor_helmet")))));
	public static final Item EMBER_ARMOR_CHESTPLATE = register("ember_armor_chestplate", new Item(new Item.Properties().humanoidArmor(EMBER_ARMOR_MATERIAL, ArmorType.CHESTPLATE).setId(ResourceKey.create(Registries.ITEM, FireguardMod.id("ember_armor_chestplate")))));
	public static final Item EMBER_ARMOR_LEGGINGS = register("ember_armor_leggings", new Item(new Item.Properties().humanoidArmor(EMBER_ARMOR_MATERIAL, ArmorType.LEGGINGS).setId(ResourceKey.create(Registries.ITEM, FireguardMod.id("ember_armor_leggings")))));
	public static final Item EMBER_ARMOR_BOOTS = register("ember_armor_boots", new Item(new Item.Properties().humanoidArmor(EMBER_ARMOR_MATERIAL, ArmorType.BOOTS).setId(ResourceKey.create(Registries.ITEM, FireguardMod.id("ember_armor_boots")))));

	private static Item register(String name, Item item) {
		return Registry.register(BuiltInRegistries.ITEM, FireguardMod.id(name), item);
	}

	public static void register() {
		// Registration happens at class-load time; this forces initialization.
	}
}
