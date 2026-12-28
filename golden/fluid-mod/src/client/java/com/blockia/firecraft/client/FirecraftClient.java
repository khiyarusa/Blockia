package com.blockia.firecraft.client;

import net.fabricmc.api.ClientModInitializer;
import net.minecraft.core.Registry;
import net.minecraft.resources.ResourceKey;
import com.blockia.firecraft.FirecraftMod;
import com.blockia.firecraft.registry.ModFluids;
import net.minecraft.client.renderer.block.FluidModel;
import net.minecraft.client.resources.model.sprite.Material;
import net.fabricmc.fabric.api.client.render.fluid.v1.FluidRenderingRegistry;

public class FirecraftClient implements ClientModInitializer {
	@Override
	public void onInitializeClient() {
		FluidRenderingRegistry.register(ModFluids.EMBER_FLUID, new FluidModel.Unbaked(new Material(FirecraftMod.id("block/ember_fluid_still")).withForceTranslucent(true), new Material(FirecraftMod.id("block/ember_fluid_flow")).withForceTranslucent(true), null, null));
	}
}
