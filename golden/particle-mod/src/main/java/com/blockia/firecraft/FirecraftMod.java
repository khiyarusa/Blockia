package com.blockia.firecraft;

import net.fabricmc.api.ModInitializer;
import net.minecraft.resources.Identifier;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import com.blockia.firecraft.registry.ModItems;
import com.blockia.firecraft.registry.ModBlocks;
import com.blockia.firecraft.registry.ModEntities;
import com.blockia.firecraft.registry.ModSpawns;
import com.blockia.firecraft.registry.ModParticles;

public class FirecraftMod implements ModInitializer {
	public static final String MOD_ID = "firecraft";
	public static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);

	@Override
	public void onInitialize() {
		ModEntities.register();
		ModSpawns.register();
		ModBlocks.register();
		ModItems.register();
		ModParticles.register();
		LOGGER.info("Loaded {} {}", "firecraft", "1.0.0");
	}

	public static Identifier id(String path) {
		return Identifier.fromNamespaceAndPath(MOD_ID, path);
	}
}
