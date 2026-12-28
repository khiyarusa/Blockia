package com.blockia.firecraft.config;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import net.fabricmc.loader.api.FabricLoader;
import com.blockia.firecraft.FirecraftMod;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.LinkedHashMap;
import java.util.Locale;
import java.util.Map;

/** Generated config file manager: typed defaults, ranges and clamp logging. */
public final class ModConfig {
	private ModConfig() {}

	public static final String[] KEYS = { "ember_glow", "greeting", "max_ember_blocks", "show_hints" };
	public static final String[] TYPES = { "float", "string", "int", "bool" };
	public static final String[] DEFAULTS = { "0.5", "سلام از بلاکیا", "8", "true" };
	public static final double[] MINS = { 0, 0, 1, 0 };
	public static final double[] MAXS = { 1, 0, 64, 1 };
	public static final String[] SUMMARY = { "ember_glow|type:float|default:0.5|range:0..1|side:common|restart:false", "greeting|type:string|default:سلام از بلاکیا|range:any|side:client|restart:false", "max_ember_blocks|type:int|default:8|range:1..64|side:common|restart:true", "show_hints|type:bool|default:true|range:any|side:client|restart:false" };
	private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
	private static final Map<String, String> VALUES = new LinkedHashMap<>();

	public static Path configPath() {
		return FabricLoader.getInstance().getConfigDir().resolve("firecraft.json");
	}

	public static String[] keys() {
		return KEYS;
	}

	public static String get(String key) {
		return VALUES.getOrDefault(key, "");
	}

	public static boolean requiresRestart(String key) {
		for (int i = 0; i < KEYS.length; i++) {
			if (KEYS[i].equals(key)) {
				return SUMMARY[i].contains("restart:true");
			}
		}
		return false;
	}

	private static void clampLog(int index, String from, String to) {
		FirecraftMod.LOGGER.warn("Blockia config clamped {} from {} to {}", KEYS[index], from, to);
	}

	private static String trimFloat(double v) {
		if (Math.abs(v - Math.rint(v)) < 1e-4) {
			return String.valueOf((long) Math.rint(v));
		}
		String s = String.format(Locale.ROOT, "%.3f", v);
		s = s.replaceAll("0+$", "");
		s = s.replaceAll("\\.$", "");
		return s;
	}

	private static String normalize(int i, JsonObject obj) {
		String type = TYPES[i];
		String def = DEFAULTS[i];
		JsonElement elem = obj.get(KEYS[i]);
		String raw = elem == null || elem.isJsonNull() ? null : (elem.isJsonPrimitive() ? elem.getAsString() : null);
		if ("bool".equals(type)) {
			if (raw == null) {
				clampLog(i, "(missing)", def);
				return def;
			}
			if (raw.equalsIgnoreCase("true") || raw.equalsIgnoreCase("false")) {
				return raw.toLowerCase(Locale.ROOT);
			}
			clampLog(i, raw, def);
			return def;
		}
		if ("int".equals(type)) {
			if (raw == null) {
				clampLog(i, "(missing)", def);
				return def;
			}
			long v;
			try {
				v = Long.parseLong(raw.trim());
			} catch (Exception e) {
				clampLog(i, raw, def);
				return def;
			}
			long min = Math.round(MINS[i]);
			long max = Math.round(MAXS[i]);
			long clamped = Math.max(min, Math.min(max, v));
			if (clamped != v) {
				clampLog(i, raw, String.valueOf(clamped));
			}
			return String.valueOf(clamped);
		}
		if ("float".equals(type)) {
			if (raw == null) {
				clampLog(i, "(missing)", def);
				return def;
			}
			double v;
			try {
				v = Double.parseDouble(raw.trim());
			} catch (Exception e) {
				clampLog(i, raw, def);
				return def;
			}
			double clamped = Math.max(MINS[i], Math.min(MAXS[i], v));
			String out = trimFloat(clamped);
			if (Math.abs(clamped - v) > 1e-9) {
				clampLog(i, raw, out);
			}
			return out;
		}
		if (elem == null || elem.isJsonNull()) {
			clampLog(i, "(missing)", def);
			return def;
		}
		if (!elem.isJsonPrimitive() || !elem.getAsJsonPrimitive().isString()) {
			clampLog(i, raw == null ? "?" : raw, def);
			return def;
		}
		return elem.getAsString();
	}

	public static void save() {
		try {
			Path path = configPath();
			if (path.getParent() != null) {
				Files.createDirectories(path.getParent());
			}
			JsonObject out = new JsonObject();
			for (int i = 0; i < KEYS.length; i++) {
				String value = VALUES.getOrDefault(KEYS[i], DEFAULTS[i]);
				String type = TYPES[i];
				if ("bool".equals(type)) {
					out.addProperty(KEYS[i], Boolean.parseBoolean(value));
				} else if ("int".equals(type)) {
					out.addProperty(KEYS[i], Long.parseLong(value));
				} else if ("float".equals(type)) {
					out.addProperty(KEYS[i], Double.parseDouble(value));
				} else {
					out.addProperty(KEYS[i], value);
				}
			}
			Files.writeString(path, GSON.toJson(out) + "\n", StandardCharsets.UTF_8);
		} catch (Exception e) {
			FirecraftMod.LOGGER.warn("Blockia config save failed: {}", e.getMessage());
		}
	}

	public static void load() {
		VALUES.clear();
		for (int i = 0; i < KEYS.length; i++) {
			VALUES.put(KEYS[i], DEFAULTS[i]);
		}
		try {
			Path path = configPath();
			if (!Files.exists(path)) {
				save();
				FirecraftMod.LOGGER.info("Blockia config wrote defaults: {}", path.getFileName());
			} else {
				String text = Files.readString(path, StandardCharsets.UTF_8);
				JsonElement parsed = JsonParser.parseString(text);
				JsonObject obj = parsed != null && parsed.isJsonObject() ? parsed.getAsJsonObject() : new JsonObject();
				for (int i = 0; i < KEYS.length; i++) {
					VALUES.put(KEYS[i], normalize(i, obj));
				}
				save();
			}
		} catch (Exception e) {
			FirecraftMod.LOGGER.warn("Blockia config load failed, using defaults: {}", e.getMessage());
		}
		FirecraftMod.LOGGER.info("Blockia config: {}", SUMMARY.length == 0 ? "(none)" : String.join(";", SUMMARY));
		FirecraftMod.LOGGER.info("Blockia config loaded {} keys", KEYS.length);
	}
}
