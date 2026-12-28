package com.blockia.firecraft.registry;

import com.blockia.firecraft.FirecraftMod;

public final class ModAdvancements {
	private ModAdvancements() {}

	public static final String[] ENTRIES = { "firecraft:ember_crafter|parent:firecraft:ember_root|trigger:craft_recipe:firecraft:ember_block_from_shards|icon:firecraft:ember_block|frame:goal|xp:25|recipes:", "firecraft:ember_root|parent:none|trigger:obtain_item:firecraft:ember_shard|icon:firecraft:ember_shard|frame:task|xp:10|recipes:firecraft:ember_block_from_shards" };

	public static void log() {
		FirecraftMod.LOGGER.info("Blockia advancements: {}", ENTRIES.length == 0 ? "(none)" : String.join(";", ENTRIES));
	}
}
