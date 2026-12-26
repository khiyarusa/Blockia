package com.blockia.firecraft.block;

import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.sounds.BlockSoundSets;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.material.MapColor;

/**
* Registered block `firecraft:ember_block` (shape: cube).
*/
public class EmberBlock extends Block {
	public EmberBlock() {
		super(BlockBehaviour.Properties.of().strength(3.5f, 6f).sound(BlockSoundSets.STONE).mapColor(MapColor.COLOR_ORANGE).lightLevel(state -> 10));
	}
}
