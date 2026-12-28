package com.blockia.firecraft.registry;

import com.blockia.firecraft.FirecraftMod;

public final class ModDimensions {
	private ModDimensions() {}

	public static final String[] ENTRIES = { "firecraft:ember_realm|type:firecraft:ember_realm_type|skylight:true|ceiling:false|fixedtime:false|scale:1|minY:0|height:256|logical:256|sky:#6a8cff|fog:#b0c8ff|ambient:#101018|ambientLight:0.20|gen:flat|top:minecraft:grass_block|portal:firecraft:ember_block" };

	public static void log() {
		FirecraftMod.LOGGER.info("Blockia dimensions: {}", ENTRIES.length == 0 ? "(none)" : String.join(";", ENTRIES));
	}
}
