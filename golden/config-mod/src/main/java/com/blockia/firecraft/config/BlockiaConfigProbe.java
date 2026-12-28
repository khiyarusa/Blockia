package com.blockia.firecraft.config;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import net.fabricmc.api.ModInitializer;
import net.fabricmc.fabric.api.command.v2.CommandRegistrationCallback;
import net.minecraft.commands.Commands;
import net.minecraft.commands.arguments.StringArgument;
import net.minecraft.network.chat.Component;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;

/** Boot-test probe (active only with -Dblockia.bootProbe=true) for config defaults and clamping. */
public final class BlockiaConfigProbe implements ModInitializer {
	@Override
	public void onInitialize() {
		if (!Boolean.getBoolean("blockia.bootProbe")) {
			return;
		}
		CommandRegistrationCallback.EVENT.register((dispatcher, registryAccess, environment) ->
			dispatcher.register(Commands.literal("blockia_config_probe")
				.then(Commands.argument("action", StringArgument.word())
					.executes(ctx -> {
						String action = StringArgument.getString(ctx, "action");
						boolean clamp = "clamp".equals(action);
						if (clamp) {
							writeInvalid();
							ModConfig.load();
						}
						StringBuilder sb = new StringBuilder("Blockia config ");
						sb.append(clamp ? "clamped values " : "values ");
						String[] keys = ModConfig.keys();
						for (int i = 0; i < keys.length; i++) {
							if (i > 0) {
								sb.append(';');
							}
							sb.append(keys[i]).append('=').append(ModConfig.get(keys[i]));
						}
						ctx.getSource().sendSystemMessage(Component.literal(sb.toString()));
						return 1;
					}))));
	}

	private static void writeInvalid() {
		JsonObject obj = new JsonObject();
		obj.addProperty("ember_glow", 101D);
		obj.addProperty("greeting", 12345);
		obj.addProperty("max_ember_blocks", 1064L);
		obj.addProperty("show_hints", "notabool");
		try {
			Path path = ModConfig.configPath();
			if (path.getParent() != null) {
				Files.createDirectories(path.getParent());
			}
			Files.writeString(path, new GsonBuilder().setPrettyPrinting().create().toJson(obj), StandardCharsets.UTF_8);
		} catch (Exception e) {
			// Ignore, ModConfig.load will fall back to defaults if the file cannot be written.
		}
	}
}
