package com.blockia.firecraft.client;

import net.fabricmc.api.ClientModInitializer;
import net.minecraft.client.core.registries.BuiltInClientRegistries;
import net.minecraft.client.core.registries.ClientRegistries;
import net.minecraft.core.Registry;
import net.minecraft.resources.ResourceKey;
import com.blockia.firecraft.FirecraftMod;
import net.minecraft.client.gui.screens.MenuScreens;
import net.minecraft.core.WritableRegistry;
import com.blockia.firecraft.registry.ModMenus;
import com.blockia.firecraft.registry.ModMachines;
import com.blockia.firecraft.client.EmberChestScreen;
import com.blockia.firecraft.client.EmberFurnaceGuiScreen;
import com.blockia.firecraft.client.EmberFurnaceScreen;

@SuppressWarnings("unchecked")
public class FirecraftClient implements ClientModInitializer {
	@Override
	public void onInitializeClient() {
		WritableRegistry<MenuScreens.ScreenConstructor<?, ?>> screenRegistry = (WritableRegistry<MenuScreens.ScreenConstructor<?, ?>>) (Object) BuiltInClientRegistries.MENU_SCREEN;
		MenuScreens.register(screenRegistry, ModMenus.EMBER_CHEST, EmberChestScreen::new);
		MenuScreens.register(screenRegistry, ModMenus.EMBER_FURNACE_GUI, EmberFurnaceGuiScreen::new);
		MenuScreens.register(screenRegistry, ModMachines.EMBER_FURNACE_MENU, EmberFurnaceScreen::new);
	}
}
