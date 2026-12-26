//! Loot tables (stage 16): pinned 26.4.1 JSON generation, schema validation,
//! weighted preview simulation and raw JSON round-trip.

use serde_json::{Value, json};

use crate::ir::{LootContext, LootEntry, LootPool, LootTableNode};

pub fn validate_loot_entry(entry: &LootEntry) -> Result<(), (String, &'static str, String)> {
    if crate::ir::validate_registry_id(&entry.item).is_err() {
        return Err((
            "شناسهٔ آیتم این ورودی لوت درست نیست؛ شکلش باید namespace:name باشه.".to_string(),
            "item",
            format!("invalid loot item id {:?}", entry.item),
        ));
    }
    if !(1..=1000).contains(&entry.weight) {
        return Err((
            "وزن ورودی لوت باید بین ۱ تا ۱۰۰۰ باشه.".to_string(),
            "weight",
            format!("weight {} outside 1..=1000", entry.weight),
        ));
    }
    if entry.max > 64 || entry.min > entry.max {
        return Err((
            "تعداد لوت باید بین ۰ تا ۶۴ باشه و کمینه از بیشینه بزرگ‌تر نباشه.".to_string(),
            "min",
            format!("min {} max {} invalid", entry.min, entry.max),
        ));
    }
    Ok(())
}

pub fn validate_pools(pools: &[LootPool]) -> Result<(), (String, String, &'static str, String)> {
    if pools.is_empty() || pools.len() > 8 {
        return Err((
            "جدول لوت باید بین ۱ تا ۸ استخر داشته باشه.".to_string(),
            "pools".to_string(),
            "pools",
            format!("pool count {} outside 1..=8", pools.len()),
        ));
    }
    for (pi, pool) in pools.iter().enumerate() {
        if pool.rolls_min == 0 || pool.rolls_max > 16 || pool.rolls_min > pool.rolls_max {
            return Err((
                "تعداد دفعات قرعه باید بین ۱ تا ۱۶ باشه و کمینه از بیشینه بزرگ‌تر نباشه."
                    .to_string(),
                format!("pools[{pi}].rollsMax"),
                "rolls",
                format!("rolls {}..{} invalid", pool.rolls_min, pool.rolls_max),
            ));
        }
        if pool.entries.len() > 64 {
            return Err((
                "این استخر ورودی‌های زیادی داره؛ حداکثر ۶۴ تا.".to_string(),
                format!("pools[{pi}].entries"),
                "entries",
                format!("entries count {} > 64", pool.entries.len()),
            ));
        }
        for (ei, entry) in pool.entries.iter().enumerate() {
            validate_loot_entry(entry).map_err(|(msg, field, detail)| {
                (
                    msg,
                    format!("pools[{pi}].entries[{ei}].{field}"),
                    field,
                    detail,
                )
            })?;
        }
    }
    Ok(())
}

/// Build the pinned 26.4.1 loot table JSON document.
pub fn loot_table_json(table: &LootTableNode, mod_id: &str) -> Value {
    let pools: Vec<Value> = table
        .pools
        .iter()
        .map(|pool| {
            let entries: Vec<Value> = pool
                .entries
                .iter()
                .map(|entry| {
                    let mut obj = serde_json::Map::new();
                    obj.insert("type".into(), json!("minecraft:item"));
                    obj.insert("name".into(), json!(entry.item));
                    if entry.weight != 1 {
                        obj.insert("weight".into(), json!(entry.weight));
                    }
                    if entry.silk_touch {
                        obj.insert("condition".into(), json!("minecraft:tool/can_silk_touch"));
                    } else if entry.killed_by_player {
                        obj.insert(
                            "condition".into(),
                            json!({ "type": "minecraft:killed_by_player" }),
                        );
                    }
                    let mut modifiers: Vec<Value> = Vec::new();
                    if entry.min != 1 || entry.max != 1 {
                        modifiers.push(json!({
                            "type": "minecraft:set_count",
                            "count": {
                                "type": "minecraft:uniform",
                                "min": entry.min,
                                "max": entry.max
                            }
                        }));
                    }
                    if entry.fortune_bonus {
                        modifiers.push(json!({
                            "type": "minecraft:apply_bonus",
                            "enchantment": "minecraft:fortune",
                            "formula": "minecraft:ore_drops"
                        }));
                    }
                    match modifiers.len() {
                        0 => {}
                        1 => {
                            obj.insert("modifier".into(), modifiers.remove(0));
                        }
                        _ => {
                            obj.insert("modifier".into(), json!(modifiers));
                        }
                    }
                    Value::Object(obj)
                })
                .collect();
            let rolls = if pool.rolls_min == pool.rolls_max {
                json!(pool.rolls_min)
            } else {
                json!({
                    "type": "minecraft:uniform",
                    "min": pool.rolls_min,
                    "max": pool.rolls_max
                })
            };
            json!({
                "rolls": rolls,
                "entries": entries
            })
        })
        .collect();
    let path = crate::ir::registry_path(&table.id).unwrap_or(&table.id);
    json!({
        "type": table.context.type_id(),
        "pools": pools,
        "random_sequence": format!("{mod_id}:{}", table.context.folder().replace('/', "_") + "/" + path)
    })
}

/// Parse a raw loot table JSON subset back into cards. Unsupported constructs
/// are rejected with a clear Persian explanation instead of being dropped.
pub fn parse_raw_loot_json(text: &str) -> Result<(LootContext, Vec<LootPool>), String> {
    if text.len() > 256 * 1024 {
        return Err("فایل JSON لوت خیلی بزرگه؛ حداکثر ۲۵۶ کیلوبایت قبول می‌شه.".to_string());
    }
    let value: Value = serde_json::from_str(text)
        .map_err(|e| format!("JSON لوت خوانده نشد: خطای نگارشی ({e})."))?;
    let type_id = value.get("type").and_then(|v| v.as_str()).ok_or_else(|| {
        "JSON لوت باید یه فیلد «type» داشته باشه (مثلاً minecraft:block).".to_string()
    })?;
    let context = LootContext::from_type_id(type_id).ok_or_else(|| {
        format!(
            "نوع جدول «{type_id}» رو نمی‌شناسیم؛ فقط بلوک، موجود، صندوق و ماهی‌گیری پشتیبانی می‌شن."
        )
    })?;
    let pools_json = value
        .get("pools")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "JSON لوت باید آرایهٔ «pools» داشته باشه.".to_string())?;
    if pools_json.is_empty() || pools_json.len() > 8 {
        return Err("جدول لوت باید بین ۱ تا ۸ استخر داشته باشه.".to_string());
    }
    let mut pools = Vec::new();
    for (pi, pool_value) in pools_json.iter().enumerate() {
        let (rolls_min, rolls_max) =
            parse_rolls(pool_value.get("rolls")).map_err(|e| format!("استخر {}: {e}", pi + 1))?;
        let entries_json = pool_value
            .get("entries")
            .and_then(|v| v.as_array())
            .ok_or_else(|| format!("استخر {}: آرایهٔ entries پیدا نشد.", pi + 1))?;
        if entries_json.len() > 64 {
            return Err(format!("استخر {}: بیشتر از ۶۴ ورودی داره.", pi + 1));
        }
        let mut entries = Vec::new();
        for (ei, entry_value) in entries_json.iter().enumerate() {
            let kind = entry_value
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("minecraft:item");
            if kind != "minecraft:item" {
                return Err(format!(
                    "ورودی {}/{} نوع «{kind}» داره؛ فعلاً فقط ورودی‌های «minecraft:item» توی کارت‌های بلاکیا قابل ویرایش‌ان (alternatives/group پشتیبانی نمی‌شه).",
                    pi + 1,
                    ei + 1
                ));
            }
            let item = entry_value
                .get("name")
                .and_then(|v| v.as_str())
                .ok_or_else(|| format!("ورودی {}/{} فیلد name نداره.", pi + 1, ei + 1))?
                .to_string();
            let weight = entry_value
                .get("weight")
                .and_then(|v| v.as_u64())
                .unwrap_or(1) as u32;
            let mut entry = LootEntry {
                item,
                weight,
                min: 1,
                max: 1,
                fortune_bonus: false,
                silk_touch: false,
                killed_by_player: false,
            };
            if let Some(cond) = entry_value.get("condition") {
                match cond {
                    Value::String(s) if s == "minecraft:tool/can_silk_touch" => {
                        entry.silk_touch = true;
                    }
                    Value::Object(o)
                        if o.get("type").and_then(|v| v.as_str())
                            == Some("minecraft:killed_by_player") =>
                    {
                        entry.killed_by_player = true;
                    }
                    _ => {
                        return Err(format!(
                            "ورودی {}/{} یه شرط داره که توی ویرایشگر کارتی نیست؛ فقط «can_silk_touch» و «killed_by_player» پشتیبانی می‌شن.",
                            pi + 1,
                            ei + 1
                        ));
                    }
                }
            }
            if let Some(modifier) = entry_value.get("modifier") {
                let items: Vec<&Value> = match modifier {
                    Value::Array(a) => a.iter().collect(),
                    Value::Object(_) => vec![modifier],
                    _ => vec![],
                };
                for m in items {
                    let mt = m.get("type").and_then(|v| v.as_str()).unwrap_or("");
                    match mt {
                        "minecraft:set_count" => {
                            if let Some(count) = m.get("count") {
                                if let Some(n) = count.as_u64() {
                                    entry.min = n as u32;
                                    entry.max = n as u32;
                                } else {
                                    let min = count
                                        .get("min")
                                        .and_then(|v| v.as_u64())
                                        .ok_or_else(|| {
                                            format!(
                                                "ورودی {}/{}: کمینهٔ count خوانده نشد.",
                                                pi + 1,
                                                ei + 1
                                            )
                                        })?;
                                    let max = count
                                        .get("max")
                                        .and_then(|v| v.as_u64())
                                        .ok_or_else(|| {
                                            format!(
                                                "ورودی {}/{}: بیشینهٔ count خوانده نشد.",
                                                pi + 1,
                                                ei + 1
                                            )
                                        })?;
                                    entry.min = min as u32;
                                    entry.max = max as u32;
                                }
                            }
                        }
                        "minecraft:apply_bonus"
                            if m.get("enchantment").and_then(|v| v.as_str())
                                == Some("minecraft:fortune") =>
                        {
                            entry.fortune_bonus = true;
                        }
                        "minecraft:explosion_decay" => {}
                        other => {
                            return Err(format!(
                                "ورودی {}/{} یه تغییردهندهٔ «{other}» داره که توی کارت‌ها نیست؛ فعلاً set_count، fortune و explosion_decay پشتیبانی می‌شن.",
                                pi + 1,
                                ei + 1
                            ));
                        }
                    }
                }
            }
            validate_loot_entry(&entry)
                .map_err(|(msg, _, _)| format!("ورودی {}/{}: {msg}", pi + 1, ei + 1))?;
            entries.push(entry);
        }
        pools.push(LootPool {
            rolls_min,
            rolls_max,
            entries,
        });
    }
    validate_pools(&pools).map_err(|(msg, _, _, _)| msg)?;
    Ok((context, pools))
}

fn parse_rolls(value: Option<&Value>) -> Result<(u8, u8), String> {
    let Some(v) = value else {
        return Ok((1, 1));
    };
    if let Some(n) = v.as_u64() {
        if !(1..=16).contains(&n) {
            return Err("تعداد قرعه باید بین ۱ تا ۱۶ باشه.".to_string());
        }
        return Ok((n as u8, n as u8));
    }
    let min = v
        .get("min")
        .and_then(|x| x.as_u64())
        .ok_or_else(|| "کمینهٔ rolls خوانده نشد.".to_string())?;
    let max = v
        .get("max")
        .and_then(|x| x.as_u64())
        .ok_or_else(|| "بیشینهٔ rolls خوانده نشد.".to_string())?;
    if min == 0 || max > 16 || min > max {
        return Err("بازهٔ rolls باید بین ۱ تا ۱۶ و کمینه ≤ بیشینه باشه.".to_string());
    }
    Ok((min as u8, max as u8))
}

pub type LootChance = (usize, usize, f32);
pub type LootDropSample = (String, u32);

/// Weighted chance display + deterministic simulation (docs/16 deliverable).
pub fn simulate(table: &LootTableNode, seed: u64) -> (u32, Vec<LootChance>, Vec<LootDropSample>) {
    let mut total_weight = 0u32;
    let mut chances = Vec::new();
    for (pi, pool) in table.pools.iter().enumerate() {
        let sum: u32 = pool.entries.iter().map(|e| e.weight).sum();
        for (ei, e) in pool.entries.iter().enumerate() {
            let pct = if sum > 0 {
                (e.weight as f32 / sum as f32) * 100.0
            } else {
                0.0
            };
            chances.push((pi, ei, pct));
        }
    }
    let mut state = seed.wrapping_add(0x9E3779B97F4A7C15);
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 33) as u32
    };
    let mut sample = Vec::new();
    for pool in &table.pools {
        let sum: u32 = pool.entries.iter().map(|e| e.weight).sum();
        if sum == 0 {
            continue;
        }
        let rolls = if pool.rolls_max > pool.rolls_min {
            pool.rolls_min as u32 + next() % (pool.rolls_max - pool.rolls_min + 1) as u32
        } else {
            pool.rolls_min as u32
        };
        for _ in 0..rolls.min(16) {
            let mut pick = next() % sum;
            for entry in &pool.entries {
                if pick < entry.weight {
                    let count = if entry.max > entry.min {
                        entry.min + next() % (entry.max - entry.min + 1)
                    } else {
                        entry.min
                    };
                    if count > 0 {
                        sample.push((entry.item.clone(), count));
                    }
                    break;
                }
                pick = pick.saturating_sub(entry.weight);
            }
        }
    }
    for (_, _, pct) in &chances {
        total_weight = total_weight.max(*pct as u32);
    }
    let _ = total_weight;
    let sum_weight: u32 = table
        .pools
        .first()
        .map(|p| p.entries.iter().map(|e| e.weight).sum())
        .unwrap_or(0);
    (sum_weight, chances, sample)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{LootEntry, LootPool, LootTableNode};

    fn sample() -> LootTableNode {
        LootTableNode {
            uuid: "loot-uuid".into(),
            id: "firecraft:ember_ore_loot".into(),
            name_fa: "لوت سنگ اخگر".into(),
            name_en: "Ember Ore Loot".into(),
            context: LootContext::Block,
            pools: vec![LootPool {
                rolls_min: 1,
                rolls_max: 1,
                entries: vec![
                    LootEntry {
                        item: "firecraft:ember_shard".into(),
                        weight: 3,
                        min: 1,
                        max: 3,
                        fortune_bonus: true,
                        silk_touch: false,
                        killed_by_player: false,
                    },
                    LootEntry {
                        item: "minecraft:coal".into(),
                        weight: 1,
                        min: 1,
                        max: 1,
                        fortune_bonus: false,
                        silk_touch: false,
                        killed_by_player: true,
                    },
                ],
            }],
        }
    }

    #[test]
    fn generated_json_matches_pinned_schema_shape() {
        let table = sample();
        let value = loot_table_json(&table, "firecraft");
        assert_eq!(value["type"], "minecraft:block");
        assert_eq!(value["pools"][0]["rolls"], 1);
        let e0 = &value["pools"][0]["entries"][0];
        assert_eq!(e0["type"], "minecraft:item");
        assert_eq!(e0["weight"], 3);
        assert_eq!(e0["modifier"][0]["type"], "minecraft:set_count");
        assert_eq!(e0["modifier"][1]["type"], "minecraft:apply_bonus");
        let e1 = &value["pools"][0]["entries"][1];
        assert_eq!(e1["condition"]["type"], "minecraft:killed_by_player");
        let text = serde_json::to_string_pretty(&value).unwrap();
        let (ctx, pools) = parse_raw_loot_json(&text).expect("raw roundtrip");
        assert_eq!(ctx, LootContext::Block);
        assert_eq!(pools[0].entries[0].weight, 3);
        assert_eq!(pools[0].entries[0].max, 3);
        assert!(pools[0].entries[0].fortune_bonus);
        assert!(pools[0].entries[1].killed_by_player);
    }

    #[test]
    fn weighted_preview_reports_percentages_and_deterministic_drops() {
        let table = sample();
        let (sum, chances, sample_drops) = simulate(&table, 42);
        assert_eq!(sum, 4);
        let pct0 = chances[0].2;
        let pct1 = chances[1].2;
        assert!((pct0 - 75.0).abs() < 0.01);
        assert!((pct1 - 25.0).abs() < 0.01);
        let (_, _, again) = simulate(&table, 42);
        assert_eq!(sample_drops, again);
        assert_eq!(sample_drops.len(), 1);
        assert!(sample_drops[0].1 >= 1);
    }

    #[test]
    fn unsupported_raw_json_explains_in_persian() {
        let raw = r#"{"type":"minecraft:block","pools":[{"rolls":1,"entries":[{"type":"minecraft:alternatives","children":[]}]}]}"#;
        let err = parse_raw_loot_json(raw).unwrap_err();
        assert!(err.contains("alternatives") || err.contains("ورودی"));
        let bad_condition = r#"{"type":"minecraft:block","pools":[{"rolls":1,"entries":[{"type":"minecraft:item","name":"minecraft:stone","condition":{"type":"minecraft:weird"}}]}]}"#;
        let err2 = parse_raw_loot_json(bad_condition).unwrap_err();
        assert!(err2.contains("شرط"));
        let bad_json = parse_raw_loot_json("{not json").unwrap_err();
        assert!(bad_json.contains("JSON"));
    }
}
