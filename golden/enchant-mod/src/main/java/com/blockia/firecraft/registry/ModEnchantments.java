package com.blockia.firecraft.registry;

import com.blockia.firecraft.FirecraftMod;

/**
* Enchantments in Minecraft 26.4.1 are data-driven JSON loaded from
* data/<mod>/enchantment/; no pre-26.x Java registry call is generated.
*/
public final class ModEnchantments {
	private ModEnchantments() {}
	public static final String[] ENTRIES = {"firecraft:ember_frost|damage_protection|max:4|weight:4|anvil:1|min:1+1|max:30+8|cost:10+8|items:#minecraft:enchantable/armor|slots:armor|exclusive:firecraft:ember_touch", "firecraft:ember_touch|damage|max:3|weight:5|anvil:2|min:1+0.5|max:25+10|cost:5+10|items:#minecraft:enchantable/durability|slots:mainhand|exclusive:firecraft:ember_frost"};

	public static void register() {
		FirecraftMod.LOGGER.info("Blockia enchantments: {}", ENTRIES.length == 0 ? "(none)" : String.join(";", ENTRIES));
	}
}
