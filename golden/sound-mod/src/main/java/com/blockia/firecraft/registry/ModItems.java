package com.blockia.firecraft.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.BlockItem;
import com.blockia.firecraft.registry.ModBlocks;
import net.minecraft.world.item.SpawnEggItem;
import com.blockia.firecraft.registry.ModEntities;
import net.minecraft.world.item.Rarity;
import com.blockia.firecraft.FirecraftMod;

public final class ModItems {
	private ModItems() {}

	public static final Item EMBER_SHARD = register("ember_shard", new Item(new Item.Properties().stacksTo(64).rarity(Rarity.UNCOMMON).fireResistant().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_shard")))));
	public static final Item EMBER_BLOCK = register("ember_block", new BlockItem(ModBlocks.EMBER_BLOCK, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_block")))));
	public static final Item EMBER_GOLEM_SPAWN_EGG = register("ember_golem_spawn_egg", new SpawnEggItem(new Item.Properties().spawns(ModEntities.EMBER_GOLEM).setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_golem_spawn_egg")))));
	public static final Item MUSIC_DISC_EMBER_CHIME = register("music_disc_ember_chime", new Item(new Item.Properties().stacksTo(1).jukeboxPlayable(ResourceKey.create(Registries.JUKEBOX_SONG, FirecraftMod.id("ember_chime"))).setId(ResourceKey.create(Registries.ITEM, FirecraftMod.id("music_disc_ember_chime")))));

	private static Item register(String name, Item item) {
		return Registry.register(BuiltInRegistries.ITEM, FirecraftMod.id(name), item);
	}

	public static void register() {
		// Registration happens at class-load time; this forces initialization.
	}
}
