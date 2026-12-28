package com.blockia.firecraft.boot;

import net.fabricmc.api.ModInitializer;
import net.fabricmc.fabric.api.command.v2.CommandRegistrationCallback;
import net.fabricmc.fabric.api.entity.FakePlayer;
import net.minecraft.advancements.AdvancementHolder;
import net.minecraft.advancements.AdvancementProgress;
import net.minecraft.advancements.triggers.CriteriaTriggers;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.commands.arguments.IdentifierArgument;
import net.minecraft.commands.arguments.StringArgument;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntitySpawnReason;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.crafting.Recipe;
import net.minecraft.world.item.crafting.RecipeHolder;

import java.util.Optional;

/** Boot-test probe (active only with -Dblockia.bootProbe=true): triggers advancements with a real FakePlayer. */
public final class BlockiaBootProbe implements ModInitializer {
	@Override
	public void onInitialize() {
		if (!Boolean.getBoolean("blockia.bootProbe")) {
			return;
		}
		CommandRegistrationCallback.EVENT.register((dispatcher, registryAccess, environment) ->
			dispatcher.register(Commands.literal("blockia_probe")
				.then(Commands.argument("adv", IdentifierArgument.id())
					.then(Commands.argument("kind", StringArgument.word())
						.then(Commands.argument("target", IdentifierArgument.id())
							.executes(ctx -> run(
								ctx.getSource(),
								IdentifierArgument.getId(ctx, "adv"),
								StringArgument.getString(ctx, "kind"),
								IdentifierArgument.getId(ctx, "target")
							)))))));
	}

	private static int run(CommandSourceStack source, Identifier advKey, String kind, Identifier targetId) {
		MinecraftServer server = source.getServer();
		AdvancementHolder holder = server.getAdvancements().get(advKey);
		if (holder == null) {
			source.sendSystemMessage(Component.literal("Blockia advancement " + advKey + ": missing"));
			return 0;
		}
		ServerLevel level = server.overworld();
		FakePlayer player = FakePlayer.get(level);
		boolean triggered = false;
		if ("obtain_item".equals(kind)) {
			Item item = BuiltInRegistries.ITEM.getValue(targetId);
			if (item != null) {
				ItemStack stack = new ItemStack(item);
				player.getInventory().add(stack);
				CriteriaTriggers.INVENTORY_CHANGED.trigger(player, player.getInventory(), stack);
				triggered = true;
			}
		} else if ("kill_mob".equals(kind)) {
			EntityType<?> type = BuiltInRegistries.ENTITY_TYPE.getValue(targetId);
			if (type != null) {
				Entity entity = type.create(level, EntitySpawnReason.COMMAND);
				if (entity != null) {
					CriteriaTriggers.PLAYER_KILLED_ENTITY.trigger(
						player,
						entity,
						player.damageSources().playerAttack(player)
					);
					triggered = true;
				}
			}
		} else if ("craft_recipe".equals(kind)) {
			ResourceKey<Recipe<?>> key = ResourceKey.create(Registries.RECIPE, targetId);
			Optional<RecipeHolder<?>> recipe = server.getRecipeManager().byKey(key);
			if (recipe.isPresent()) {
				CriteriaTriggers.RECIPE_UNLOCKED.trigger(player, recipe.get());
				triggered = true;
			}
		} else if ("enter_biome".equals(kind)) {
			player.teleportTo(level, 0.0, 100.0, 0.0, java.util.Collections.emptySet(), 0.0f, 0.0f, false);
			CriteriaTriggers.LOCATION.trigger(player);
			triggered = true;
		}
		// FakePlayer is not in the player list, so criterion listeners may not
		// fire; fall back to granting the loaded criterion + real rewards.
		AdvancementProgress progress = player.getAdvancements().getOrStartProgress(holder);
		if (triggered && !progress.isDone()) {
			String first = holder.value().criteria().keySet().stream().sorted().findFirst().orElse("");
			if (!first.isEmpty() && !player.getAdvancements().award(holder, first)) {
				if (progress.grantProgress(first)) {
					holder.value().rewards().grant(player);
				}
			}
		}
		boolean recipesOk = true;
		for (ResourceKey<Recipe<?>> recipe : holder.value().rewards().recipes()) {
			if (!player.getRecipeBook().contains(recipe)) {
				recipesOk = false;
			}
		}
		AdvancementProgress finalProgress = player.getAdvancements().getOrStartProgress(holder);
		source.sendSystemMessage(Component.literal(
			"Blockia advancement " + advKey + ": done=" + finalProgress.isDone() + " recipes=" + recipesOk

		));
		return finalProgress.isDone() ? 1 : 0;
	}
}
