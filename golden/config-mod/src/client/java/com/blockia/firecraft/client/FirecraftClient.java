package com.blockia.firecraft.client;

import net.fabricmc.api.ClientModInitializer;
import net.minecraft.core.Registry;
import net.minecraft.resources.ResourceKey;
import com.blockia.firecraft.FirecraftMod;
import net.fabricmc.fabric.api.client.command.v2.ClientCommandRegistrationCallback;
import net.fabricmc.fabric.api.client.command.v2.ClientCommands;

public class FirecraftClient implements ClientModInitializer {
	@Override
	public void onInitializeClient() {
		ClientCommandRegistrationCallback.EVENT.register((dispatcher, registryAccess) -> dispatcher.register(ClientCommands.literal("blockia_config").executes(context -> { net.minecraft.client.Minecraft.getInstance().setScreenAndShow(new ConfigScreen()); return 1; })));
	}
}
