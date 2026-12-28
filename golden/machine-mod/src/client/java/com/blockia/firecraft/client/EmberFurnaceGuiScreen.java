package com.blockia.firecraft.client;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.GuiPipeline;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.world.entity.player.Inventory;
import com.blockia.firecraft.menu.EmberFurnaceGuiMenu;

/**
* Client screen for `firecraft:ember_furnace_gui` (3x1 slots, original background texture).
*/
public class EmberFurnaceGuiScreen extends AbstractContainerScreen<EmberFurnaceGuiMenu> {
	private static final Identifier BACKGROUND = Identifier.fromNamespaceAndPath("firecraft", "textures/gui/ember_furnace_gui.png");

	public EmberFurnaceGuiScreen(EmberFurnaceGuiMenu menu, Inventory inventory, Component title) {
		super(menu, inventory, title, 176, 130);
		this.titleLabelX = 8;
		this.titleLabelY = 6;
		this.inventoryLabelX = 8;
		this.inventoryLabelY = 36;
	}

	@Override
	public void extractBackground(GuiGraphicsExtractor graphics) {
		graphics.blit(GuiPipeline.TEXTURED, BACKGROUND, this.leftPos, this.topPos, 0.0F, 0.0F, this.imageWidth, this.imageHeight, this.imageWidth, this.imageHeight);
	}

	@Override
	protected void extractLabels(GuiGraphicsExtractor graphics) {
		graphics.text(this.font, this.title, this.titleLabelX, this.titleLabelY, 0x404040, false);
		graphics.text(this.font, this.playerInventoryTitle, this.inventoryLabelX, this.inventoryLabelY, 0x404040, false);
	}
}
