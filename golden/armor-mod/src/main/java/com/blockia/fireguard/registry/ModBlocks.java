package com.blockia.fireguard.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.level.block.Block;
import com.blockia.fireguard.FireguardMod;

public final class ModBlocks {
	private ModBlocks() {}


	private static Block register(String name, Block block) {
		return Registry.register(BuiltInRegistries.BLOCK, FireguardMod.id(name), block);
	}

	public static void register() {
		// Registration happens at class-load time; this forces initialization.
	}
}
