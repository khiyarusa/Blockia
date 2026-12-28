package com.blockia.firecraft.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.BlockItem;
import com.blockia.firecraft.registry.ModBlocks;
import net.minecraft.core.dispenser.DispenseBehaviorIds;
import net.minecraft.world.item.BucketItem;
import com.blockia.firecraft.registry.ModFluids;
import net.minecraft.world.item.Rarity;
import com.blockia.firecraft.FirecraftMod;

public final class ModItems {
	private ModItems() {}

	public static final Item EMBER_SHARD = register("ember_shard", new Item(new Item.Properties().stacksTo(64).rarity(Rarity.UNCOMMON).fireResistant().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_shard")))));
	public static final Item EMBER_BLOCK = register("ember_block", new BlockItem(ModBlocks.EMBER_BLOCK, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_block")))));
	public static final Item EMBER_BUCKET = register("ember_bucket", new BucketItem(ModFluids.EMBER_FLUID, new Item.Properties().stacksTo(1).dispensed(DispenseBehaviorIds.FILLED_BUCKET).setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_bucket")))));

	private static Item register(String name, Item item) {
		return Registry.register(BuiltInRegistries.ITEM, FirecraftMod.id(name), item);
	}

	public static void register() {
		// Registration happens at class-load time; this forces initialization.
	}
}
