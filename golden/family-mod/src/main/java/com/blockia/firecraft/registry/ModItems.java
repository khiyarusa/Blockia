package com.blockia.firecraft.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.BlockItem;
import com.blockia.firecraft.registry.ModBlocks;
import net.minecraft.world.item.Rarity;
import com.blockia.firecraft.FirecraftMod;

public final class ModItems {
	private ModItems() {}

	public static final Item EMBER_SHARD = register("ember_shard", new Item(new Item.Properties().stacksTo(64).rarity(Rarity.UNCOMMON).fireResistant().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_shard")))));
	public static final Item EMBER_BLOCK = register("ember_block", new BlockItem(ModBlocks.EMBER_BLOCK, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_block")))));
	public static final Item EMBER_BLOCK_BUTTON = register("ember_block_button", new BlockItem(ModBlocks.EMBER_BLOCK_BUTTON, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_block_button")))));
	public static final Item EMBER_BLOCK_DOOR = register("ember_block_door", new BlockItem(ModBlocks.EMBER_BLOCK_DOOR, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_block_door")))));
	public static final Item EMBER_BLOCK_FENCE = register("ember_block_fence", new BlockItem(ModBlocks.EMBER_BLOCK_FENCE, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_block_fence")))));
	public static final Item EMBER_BLOCK_FENCE_GATE = register("ember_block_fence_gate", new BlockItem(ModBlocks.EMBER_BLOCK_FENCE_GATE, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_block_fence_gate")))));
	public static final Item EMBER_BLOCK_PRESSURE_PLATE = register("ember_block_pressure_plate", new BlockItem(ModBlocks.EMBER_BLOCK_PRESSURE_PLATE, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_block_pressure_plate")))));
	public static final Item EMBER_BLOCK_SLAB = register("ember_block_slab", new BlockItem(ModBlocks.EMBER_BLOCK_SLAB, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_block_slab")))));
	public static final Item EMBER_BLOCK_STAIRS = register("ember_block_stairs", new BlockItem(ModBlocks.EMBER_BLOCK_STAIRS, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_block_stairs")))));
	public static final Item EMBER_BLOCK_TRAPDOOR = register("ember_block_trapdoor", new BlockItem(ModBlocks.EMBER_BLOCK_TRAPDOOR, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_block_trapdoor")))));
	public static final Item EMBER_BLOCK_WALL = register("ember_block_wall", new BlockItem(ModBlocks.EMBER_BLOCK_WALL, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_block_wall")))));

	private static Item register(String name, Item item) {
		return Registry.register(BuiltInRegistries.ITEM, FirecraftMod.id(name), item);
	}

	public static void register() {
		// Registration happens at class-load time; this forces initialization.
	}
}
