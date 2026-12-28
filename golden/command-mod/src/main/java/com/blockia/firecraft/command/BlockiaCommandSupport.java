package com.blockia.firecraft.command;

import com.mojang.brigadier.context.CommandContext;
import com.mojang.brigadier.exceptions.CommandSyntaxException;
import com.mojang.brigadier.exceptions.SimpleCommandExceptionType;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.arguments.EntityArgument;
import net.minecraft.commands.arguments.StringArgument;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerPlayer;

import java.util.Arrays;

/**
* Persian argument checks shared by generated Blockia commands.
*/
public final class BlockiaCommandSupport {
	private BlockiaCommandSupport() {}

	public static int integer(CommandContext<CommandSourceStack> ctx, String name, int min, int max) throws CommandSyntaxException {
		String raw = StringArgument.getString(ctx, name);
		try {
			int value = Integer.parseInt(raw);
			if (value >= min && value <= max) {
				return value;
			}
		} catch (NumberFormatException ignored) {
		}
		throw new SimpleCommandExceptionType(Component.literal("عدد «" + name + "» باید بین " + min + " تا " + max + " باشه.")).create();
	}

	public static String choice(CommandContext<CommandSourceStack> ctx, String name, String... choices) throws CommandSyntaxException {
		String raw = StringArgument.getString(ctx, name);
		if (Arrays.asList(choices).contains(raw)) {
			return raw;
		}
		throw new SimpleCommandExceptionType(Component.literal("برای «" + name + "» یکی از این‌ها رو بنویس: " + String.join("، ", choices))).create();
	}

	public static ServerPlayer player(CommandContext<CommandSourceStack> ctx, String name) throws CommandSyntaxException {
		try {
			return EntityArgument.getPlayer(ctx, name);
		} catch (CommandSyntaxException err) {
			throw new SimpleCommandExceptionType(Component.literal("بازیکن «" + name + "» پیدا نشد یا آنلاین نیست.")).create();
		}
	}
}
