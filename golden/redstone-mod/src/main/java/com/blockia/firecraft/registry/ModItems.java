package com.blockia.firecraft.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.BlockItem;
import com.blockia.firecraft.registry.ModBlocks;
import net.minecraft.world.item.BlockItem;
import com.blockia.firecraft.registry.ModMachineBlocks;
import net.minecraft.world.item.BlockItem;
import com.blockia.firecraft.registry.ModRedstoneBlocks;
import net.minecraft.world.item.Rarity;
import com.blockia.firecraft.FirecraftMod;

public final class ModItems {
	private ModItems() {}

	public static final Item EMBER_SHARD = register("ember_shard", new Item(new Item.Properties().stacksTo(64).rarity(Rarity.UNCOMMON).fireResistant().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_shard")))));
	public static final Item EMBER_BLOCK = register("ember_block", new BlockItem(ModBlocks.EMBER_BLOCK, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_block")))));
	public static final Item EMBER_BUTTON = register("ember_button", new BlockItem(ModRedstoneBlocks.EMBER_BUTTON, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_button")))));
	public static final Item EMBER_LAMP = register("ember_lamp", new BlockItem(ModRedstoneBlocks.EMBER_LAMP, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_lamp")))));
	public static final Item EMBER_LEVER = register("ember_lever", new BlockItem(ModRedstoneBlocks.EMBER_LEVER, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_lever")))));
	public static final Item EMBER_OBSERVER = register("ember_observer", new BlockItem(ModRedstoneBlocks.EMBER_OBSERVER, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_observer")))));
	public static final Item EMBER_FURNACE = register("ember_furnace", new BlockItem(ModMachineBlocks.EMBER_FURNACE, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_furnace")))));

	private static Item register(String name, Item item) {
		return Registry.register(BuiltInRegistries.ITEM, FirecraftMod.id(name), item);
	}

	public static void register() {
		// Registration happens at class-load time; this forces initialization.
	}
}
