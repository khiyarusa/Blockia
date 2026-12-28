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
import com.blockia.firecraft.client.EmberAshParticle;
import net.minecraft.client.particle.ParticleProvider;
import net.minecraft.core.particles.SimpleParticleType;
import com.blockia.firecraft.client.EmberSparkleParticle;
import net.minecraft.client.particle.ParticleProvider;
import net.minecraft.core.particles.SimpleParticleType;

public class FirecraftClient implements ClientModInitializer {
	@Override
	public void onInitializeClient() {
		Registry.register(BuiltInClientRegistries.ENTITY_RENDERER, ResourceKey.create(ClientRegistries.ENTITY_RENDERER, FirecraftMod.id("ember_golem")), (EntityRendererProvider<EmberGolem>) context -> new EmberGolemRenderer(context));
		ParticleProvider<SimpleParticleType> EMBER_ASHProvider = (type, level, x, y, z, xd, yd, zd, random) -> new EmberAshParticle(level, x, y, z, xd, yd, zd);
		Registry.register(BuiltInClientRegistries.PARTICLE_PROVIDER, ResourceKey.create(ClientRegistries.PARTICLE_PROVIDER, FirecraftMod.id("ember_ash")), EMBER_ASHProvider);
		ParticleProvider<SimpleParticleType> EMBER_SPARKLEProvider = (type, level, x, y, z, xd, yd, zd, random) -> new EmberSparkleParticle(level, x, y, z, xd, yd, zd);
		Registry.register(BuiltInClientRegistries.PARTICLE_PROVIDER, ResourceKey.create(ClientRegistries.PARTICLE_PROVIDER, FirecraftMod.id("ember_sparkle")), EMBER_SPARKLEProvider);
	}
}
