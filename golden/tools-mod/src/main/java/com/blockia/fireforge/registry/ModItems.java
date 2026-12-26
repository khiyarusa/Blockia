package com.blockia.fireforge.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.Rarity;
import net.minecraft.tags.TagKey;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.CrossbowItem;
import net.minecraft.tags.BlockTags;
import net.minecraft.world.item.ToolMaterial;
import com.blockia.fireforge.FireforgeMod;

public final class ModItems {
	private ModItems() {}

	private static final ToolMaterial EMBER_PICKAXE_MATERIAL = new ToolMaterial(BlockTags.INCORRECT_FOR_DIAMOND_TOOL, 1800, 9.50f, 3.00f, 18, TagKey.create(Registries.ITEM, FireforgeMod.id("ember_pickaxe_repair")));
	private static final ToolMaterial EMBER_SWORD_MATERIAL = new ToolMaterial(BlockTags.INCORRECT_FOR_IRON_TOOL, 250, 6.00f, 2.00f, 14, TagKey.create(Registries.ITEM, FireforgeMod.id("ember_sword_repair")));

	public static final Item EMBER_BOW = register("ember_bow", new BowItem(new Item.Properties().stacksTo(1).rarity(Rarity.UNCOMMON).durability(384).repairable(TagKey.create(Registries.ITEM, FireforgeMod.id("ember_bow_repair"))).enchantable(1).setId(ResourceKey.create(Registries.ITEM, FireforgeMod.id("ember_bow")))));
	public static final Item EMBER_CROSSBOW = register("ember_crossbow", new CrossbowItem(new Item.Properties().stacksTo(1).rarity(Rarity.UNCOMMON).durability(465).repairable(TagKey.create(Registries.ITEM, FireforgeMod.id("ember_crossbow_repair"))).enchantable(1).setId(ResourceKey.create(Registries.ITEM, FireforgeMod.id("ember_crossbow")))));
	public static final Item EMBER_PICKAXE = register("ember_pickaxe", new Item(new Item.Properties().stacksTo(1).rarity(Rarity.UNCOMMON).pickaxe(EMBER_PICKAXE_MATERIAL, 1.50f, -2.60f).setId(ResourceKey.create(Registries.ITEM, FireforgeMod.id("ember_pickaxe")))));
	public static final Item EMBER_SHARD = register("ember_shard", new Item(new Item.Properties().stacksTo(64).setId(ResourceKey.create(Registries.ITEM, FireforgeMod.id("ember_shard")))));
	public static final Item EMBER_SWORD = register("ember_sword", new Item(new Item.Properties().stacksTo(1).rarity(Rarity.UNCOMMON).sword(EMBER_SWORD_MATERIAL, 3.00f, -2.40f).setId(ResourceKey.create(Registries.ITEM, FireforgeMod.id("ember_sword")))));

	private static Item register(String name, Item item) {
		return Registry.register(BuiltInRegistries.ITEM, FireforgeMod.id(name), item);
	}

	public static void register() {
		// Registration happens at class-load time; this forces initialization.
	}
}
