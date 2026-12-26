package com.blockia.firecraft.registry;

import net.fabricmc.fabric.api.object.builder.v1.entity.FabricDefaultAttributeRegistry;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.MobCategory;
import com.blockia.firecraft.FirecraftMod;
import com.blockia.firecraft.entity.EmberGolem;

public final class ModEntities {
	private ModEntities() {}

	public static final EntityType<EmberGolem> EMBER_GOLEM = Registry.register(BuiltInRegistries.ENTITY_TYPE, FirecraftMod.id("ember_golem"), EntityType.Builder.of(EmberGolem::new, MobCategory.MONSTER).sized(0.80f, 2.10f).eyeHeight(1.80f).clientTrackingRange(8).build(ResourceKey.create(Registries.ENTITY_TYPE, FirecraftMod.id("ember_golem"))));

	public static void register() {
		FabricDefaultAttributeRegistry.register(EMBER_GOLEM, EmberGolem.createAttributes());
	}
}
