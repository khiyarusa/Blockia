package com.blockia.firekitchen;

import net.fabricmc.api.ModInitializer;
import net.minecraft.resources.Identifier;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import com.blockia.firekitchen.registry.ModItems;

public class FirekitchenMod implements ModInitializer {
	public static final String MOD_ID = "firekitchen";
	public static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);

	@Override
	public void onInitialize() {
		ModItems.register();
		LOGGER.info("Loaded {} {}", "firekitchen", "1.0.0");
	}

	public static Identifier id(String path) {
		return Identifier.fromNamespaceAndPath(MOD_ID, path);
	}
}
