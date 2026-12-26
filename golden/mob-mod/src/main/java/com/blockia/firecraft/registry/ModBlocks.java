package com.blockia.firecraft.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.level.block.Block;
import com.blockia.firecraft.block.EmberBlock;
import com.blockia.firecraft.FirecraftMod;

public final class ModBlocks {
	private ModBlocks() {}

	public static final Block EMBER_BLOCK = register("ember_block", new EmberBlock());

	private static Block register(String name, Block block) {
		return Registry.register(BuiltInRegistries.BLOCK, FirecraftMod.id(name), block);
	}

	public static void register() {
		// Registration happens at class-load time; this forces initialization.
	}
}
