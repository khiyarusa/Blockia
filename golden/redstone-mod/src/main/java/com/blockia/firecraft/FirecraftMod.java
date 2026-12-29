package com.blockia.firecraft;

import net.fabricmc.api.ModInitializer;
import net.minecraft.resources.Identifier;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import com.blockia.firecraft.registry.ModItems;
import com.blockia.firecraft.registry.ModBlocks;
import com.blockia.firecraft.registry.ModMenus;
import com.blockia.firecraft.registry.ModMachineBlocks;
import com.blockia.firecraft.registry.ModMachines;
import com.blockia.firecraft.registry.ModRedstoneBlocks;

public class FirecraftMod implements ModInitializer {
	public static final String MOD_ID = "firecraft";
	public static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);

	@Override
	public void onInitialize() {
		ModBlocks.register();
		ModItems.register();
		ModMenus.register();
		ModMachineBlocks.register();
		ModMachines.register();
		ModRedstoneBlocks.register();
		LOGGER.info("Loaded {} {}", "firecraft", "1.0.0");
	}

	public static Identifier id(String path) {
		return Identifier.fromNamespaceAndPath(MOD_ID, path);
	}
}
