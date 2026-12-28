package com.blockia.firecraft.client;

import com.blockia.firecraft.config.ModConfig;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

/** Generated in-game config screen, opened with the client command /blockia_config. */
public class ConfigScreen extends Screen {
	public ConfigScreen() {
		super(Component.translatable("config.firecraft.title"));
	}

	@Override
	public void extractRenderState(GuiGraphicsExtractor graphics) {
		super.extractRenderState(graphics);
		graphics.text(this.font, this.title, 16, 16, 0xffffff, false);
		graphics.text(this.font, Component.literal("/blockia_config"), 16, 28, 0x9c7bff, false);
		int y = 44;
		for (String key : ModConfig.keys()) {
			Component label = Component.translatable("config.firecraft." + key + ".label");
			String line = label.getString() + " : " + ModConfig.get(key) + (ModConfig.requiresRestart(key) ? " (restart)" : "");
			graphics.text(this.font, Component.literal(line), 16, y, 0xdddddd, false);
			y += 14;
		}
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}
}
