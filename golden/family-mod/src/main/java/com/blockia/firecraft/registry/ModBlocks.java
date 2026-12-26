package com.blockia.firecraft.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.level.block.Block;
import com.blockia.firecraft.block.EmberBlock;
import com.blockia.firecraft.block.EmberBlockButton;
import com.blockia.firecraft.block.EmberBlockDoor;
import com.blockia.firecraft.block.EmberBlockFence;
import com.blockia.firecraft.block.EmberBlockFenceGate;
import com.blockia.firecraft.block.EmberBlockPressurePlate;
import com.blockia.firecraft.block.EmberBlockSlab;
import com.blockia.firecraft.block.EmberBlockStairs;
import com.blockia.firecraft.block.EmberBlockTrapdoor;
import com.blockia.firecraft.block.EmberBlockWall;
import com.blockia.firecraft.FirecraftMod;

public final class ModBlocks {
	private ModBlocks() {}

	public static final Block EMBER_BLOCK = register("ember_block", new EmberBlock());
	public static final Block EMBER_BLOCK_BUTTON = register("ember_block_button", new EmberBlockButton());
	public static final Block EMBER_BLOCK_DOOR = register("ember_block_door", new EmberBlockDoor());
	public static final Block EMBER_BLOCK_FENCE = register("ember_block_fence", new EmberBlockFence());
	public static final Block EMBER_BLOCK_FENCE_GATE = register("ember_block_fence_gate", new EmberBlockFenceGate());
	public static final Block EMBER_BLOCK_PRESSURE_PLATE = register("ember_block_pressure_plate", new EmberBlockPressurePlate());
	public static final Block EMBER_BLOCK_SLAB = register("ember_block_slab", new EmberBlockSlab());
	public static final Block EMBER_BLOCK_STAIRS = register("ember_block_stairs", new EmberBlockStairs());
	public static final Block EMBER_BLOCK_TRAPDOOR = register("ember_block_trapdoor", new EmberBlockTrapdoor());
	public static final Block EMBER_BLOCK_WALL = register("ember_block_wall", new EmberBlockWall());

	private static Block register(String name, Block block) {
		return Registry.register(BuiltInRegistries.BLOCK, FirecraftMod.id(name), block);
	}

	public static void register() {
		// Registration happens at class-load time; this forces initialization.
	}
}
