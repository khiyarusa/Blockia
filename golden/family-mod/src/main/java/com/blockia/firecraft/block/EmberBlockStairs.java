package com.blockia.firecraft.block;

import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.StairBlock;
import com.blockia.firecraft.registry.ModBlocks;
import net.minecraft.world.level.block.sounds.BlockSoundSets;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.material.MapColor;
import com.blockia.firecraft.FirecraftMod;

/**
* Registered block `firecraft:ember_block_stairs` (shape: stair).
*/
public class EmberBlockStairs extends StairBlock {
	public EmberBlockStairs() {
		super(ModBlocks.EMBER_BLOCK.defaultBlockState(), BlockBehaviour.Properties.of().strength(3.5f, 6f).sound(BlockSoundSets.STONE).mapColor(MapColor.COLOR_ORANGE).lightLevel(state -> 10).setId(ResourceKey.create(Registries.BLOCK, FirecraftMod.id("ember_block_stairs"))));
	}
}
