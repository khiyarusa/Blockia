package com.blockia.firecraft.client;

import net.fabricmc.api.ClientModInitializer;
import net.minecraft.client.core.registries.BuiltInClientRegistries;
import net.minecraft.client.core.registries.ClientRegistries;
import net.minecraft.client.renderer.entity.EntityRendererProvider;
import net.minecraft.core.Registry;
import net.minecraft.resources.ResourceKey;
import com.blockia.firecraft.FirecraftMod;
import com.blockia.firecraft.client.EmberGolemRenderer;
import com.blockia.firecraft.entity.EmberGolem;

public class FirecraftClient implements ClientModInitializer {
	@Override
	public void onInitializeClient() {
		Registry.register(BuiltInClientRegistries.ENTITY_RENDERER, ResourceKey.create(ClientRegistries.ENTITY_RENDERER, FirecraftMod.id("ember_golem")), (EntityRendererProvider<EmberGolem>) context -> new EmberGolemRenderer(context));
	}
}
