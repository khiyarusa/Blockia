//! Stage 27 data-driven enchantments (26.4.1): validation, cost curve,
//! exclusive tags and pinned-schema enchantment JSON.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use crate::ir::{
    EnchantEffectKind, EnchantSlot, EnchantmentNode, ModProject, registry_namespace,
    validate_registry_id,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct EnchantCostPoint {
    pub level: u8,
    pub min_cost: u32,
    pub max_cost: u32,
}

pub struct EnchantIssue {
    pub code: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

fn eissue(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> EnchantIssue {
    EnchantIssue {
        code,
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

pub fn valid_tag_or_item(value: &str) -> bool {
    let v = value.trim();
    if let Some(tag) = v.strip_prefix('#') {
        return valid_biome_like_id(tag);
    }
    validate_registry_id(v).is_ok()
}

fn valid_biome_like_id(value: &str) -> bool {
    let Some((ns, path)) = value.split_once(':') else {
        return false;
    };
    !ns.is_empty()
        && !path.is_empty()
        && ns
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && path
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '/')
}

pub fn default_enchantment(
    uuid: String,
    id: String,
    name_fa: String,
    name_en: String,
    effect_kind: EnchantEffectKind,
) -> EnchantmentNode {
    let (slots, supported, base, per, max_level) = match effect_kind {
        EnchantEffectKind::Damage => (
            vec![EnchantSlot::Mainhand],
            "#minecraft:enchantable/sharp_weapon",
            1.0,
            0.5,
            3u8,
        ),
        EnchantEffectKind::DamageProtection => (
            vec![EnchantSlot::Armor],
            "#minecraft:enchantable/armor",
            1.0,
            1.0,
            3u8,
        ),
        EnchantEffectKind::MiningEfficiency => (
            vec![EnchantSlot::Mainhand],
            "#minecraft:enchantable/mining",
            1.0,
            0.5,
            3u8,
        ),
        EnchantEffectKind::RepairWithXp => (
            vec![EnchantSlot::Any],
            "#minecraft:enchantable/durability",
            2.0,
            0.0,
            1u8,
        ),
    };
    EnchantmentNode {
        uuid,
        id,
        name_fa,
        name_en,
        max_level,
        weight: 5,
        anvil_cost: 2,
        min_cost_base: 5,
        min_cost_per_level: 10,
        max_cost_base: 25,
        max_cost_per_level: 10,
        supported_items: supported.to_string(),
        primary_items: String::new(),
        slots,
        effect_kind,
        effect_base: base,
        effect_per_level: per,
        exclusive_with: Vec::new(),
    }
}

pub fn cost_curve(enchantment: &EnchantmentNode) -> Vec<EnchantCostPoint> {
    (1..=enchantment.max_level.max(1) as u32)
        .map(|level| {
            let above = level.saturating_sub(1);
            EnchantCostPoint {
                level: level as u8,
                min_cost: enchantment.min_cost_base as u32
                    + above * enchantment.min_cost_per_level as u32,
                max_cost: enchantment.max_cost_base as u32
                    + above * enchantment.max_cost_per_level as u32,
            }
        })
        .collect()
}

pub fn enchantment_issues(
    project: &ModProject,
    enchantment: &EnchantmentNode,
) -> Vec<EnchantIssue> {
    let mut out = Vec::new();
    if enchantment.name_fa.trim().is_empty() && enchantment.name_en.trim().is_empty() {
        out.push(eissue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای طلسم بنویس.",
            "enchantment name fa/en both empty",
        ));
    }
    if enchantment.max_level < 1 || enchantment.max_level > 10 {
        out.push(eissue(
            "numeric.enchant_max_level",
            "maxLevel",
            "بیشترین سطح طلسم باید بین ۱ تا ۱۰ باشه.",
            format!(
                "enchantment max_level {} outside 1..=10",
                enchantment.max_level
            ),
        ));
    }
    if enchantment.weight < 1 || enchantment.weight > 1024 {
        out.push(eissue(
            "numeric.enchant_weight",
            "weight",
            "وزن طلسم (شانس پیدا شدنش) باید بین ۱ تا ۱۰۲۴ باشه.",
            format!("enchantment weight {} outside 1..=1024", enchantment.weight),
        ));
    }
    if enchantment.anvil_cost > 100 {
        out.push(eissue(
            "numeric.enchant_anvil",
            "anvilCost",
            "هزینهٔ سندان باید بین ۰ تا ۱۰۰ باشه؛ عدد کم یعنی ارزون‌تر.",
            format!("enchantment anvil_cost {} > 100", enchantment.anvil_cost),
        ));
    }
    for (field, label, value, max) in [
        (
            "minCostBase",
            "کمترین هزینهٔ پایه",
            enchantment.min_cost_base,
            10000u16,
        ),
        (
            "minCostPerLevel",
            "افزایش کمترین هزینه هر سطح",
            enchantment.min_cost_per_level,
            1000u16,
        ),
        (
            "maxCostBase",
            "بیشترین هزینهٔ پایه",
            enchantment.max_cost_base,
            10000u16,
        ),
        (
            "maxCostPerLevel",
            "افزایش بیشترین هزینه هر سطح",
            enchantment.max_cost_per_level,
            1000u16,
        ),
    ] {
        if value > max {
            out.push(eissue(
                "numeric.enchant_cost",
                field,
                format!("{label} باید حداکثر {max} باشه."),
                format!("enchantment {field} {value} > {max}"),
            ));
        }
    }
    if enchantment.min_cost_base == 0 {
        out.push(eissue(
            "numeric.enchant_cost",
            "minCostBase",
            "کمترین هزینهٔ پایه باید حداقل ۱ باشه.",
            "enchantment min_cost_base is 0",
        ));
    }
    if enchantment.max_cost_base == 0 {
        out.push(eissue(
            "numeric.enchant_cost",
            "maxCostBase",
            "بیشترین هزینهٔ پایه باید حداقل ۱ باشه.",
            "enchantment max_cost_base is 0",
        ));
    }
    for point in cost_curve(enchantment) {
        if point.max_cost < point.min_cost {
            out.push(eissue(
                "numeric.enchant_cost",
                "maxCostBase",
                format!(
                    "توی سطح {} بیشترین هزینه ({}) از کمترین هزینه ({}) کمتر شده؛ منحنی هزینه رو درست کن.",
                    point.level, point.max_cost, point.min_cost
                ),
                format!("enchantment level {} max {} < min {}", point.level, point.max_cost, point.min_cost),
            ));
            break;
        }
    }
    if !valid_tag_or_item(&enchantment.supported_items) {
        out.push(eissue(
            "reference.enchant_items",
            "supportedItems",
            "آیتم‌های پشتیبانی‌شده باید یه تگ (مثل #minecraft:enchantable/sharp_weapon) یا شناسهٔ آیتم باشن.",
            format!("invalid supported_items {:?}", enchantment.supported_items),
        ));
    }
    if !enchantment.primary_items.trim().is_empty()
        && !valid_tag_or_item(&enchantment.primary_items)
    {
        out.push(eissue(
            "reference.enchant_items",
            "primaryItems",
            "آیتم‌های اصلی پیشنهادی باید یه تگ یا شناسهٔ آیتم درست باشن (می‌تونی خالی بذاری).",
            format!("invalid primary_items {:?}", enchantment.primary_items),
        ));
    }
    if enchantment.slots.is_empty() {
        out.push(eissue(
            "enchantment.slots_empty",
            "slots",
            "حداقل یه جا انتخاب کن که طلسم روش کار کنه (مثلاً دست اصلی).",
            "enchantment slots empty",
        ));
    }
    if !enchantment.effect_base.is_finite()
        || !enchantment.effect_per_level.is_finite()
        || enchantment.effect_base < 0.0
        || enchantment.effect_per_level < 0.0
        || enchantment.effect_base > 1000.0
        || enchantment.effect_per_level > 1000.0
    {
        out.push(eissue(
            "numeric.enchant_effect",
            if !enchantment.effect_base.is_finite()
                || enchantment.effect_base < 0.0
                || enchantment.effect_base > 1000.0
            {
                "effectBase"
            } else {
                "effectPerLevel"
            },
            "قدرت اثر طلسم باید عددی بین ۰ تا ۱۰۰۰ باشه.",
            format!(
                "enchantment effect base {} per_level {} invalid",
                enchantment.effect_base, enchantment.effect_per_level
            ),
        ));
    }
    if enchantment.effect_kind == EnchantEffectKind::RepairWithXp
        && (!(0.1..=100.0).contains(&enchantment.effect_base))
    {
        out.push(eissue(
            "numeric.enchant_effect",
            "effectBase",
            "ضریب ترمیم با تجربه باید بین ۰٫۱ تا ۱۰۰ باشه (۲ یعنی دو برابر تجربه ترمیم می‌کنه).",
            format!(
                "repair_with_xp factor {} outside 0.1..=100",
                enchantment.effect_base
            ),
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    for (i, other) in enchantment.exclusive_with.iter().enumerate() {
        let id = other.trim();
        if validate_registry_id(id).is_err() {
            out.push(eissue(
                "reference.enchantment_exclusive",
                format!("exclusiveWith[{i}]"),
                format!(
                    "شناسهٔ طلسم ناسازگار «{other}» درست نیست؛ شبیه firecraft:ember_touch بنویس."
                ),
                format!("invalid exclusive enchantment id {other:?}"),
            ));
            continue;
        }
        if id == enchantment.id {
            out.push(eissue(
                "enchantment.exclusive_self",
                format!("exclusiveWith[{i}]"),
                "یه طلسم نمی‌تونه با خودش ناسازگار باشه؛ این شناسه رو بردار.",
                "enchantment lists itself in exclusive_with",
            ));
        } else if !seen.insert(id) {
            out.push(eissue(
                "enchantment.exclusive_duplicate",
                format!("exclusiveWith[{i}]"),
                "این طلسم یه بار دیگه هم توی لیست ناسازگاری‌هاست؛ تکراری رو بردار.",
                format!("duplicate exclusive enchantment {id}"),
            ));
        } else if registry_namespace(id) == Some(project.meta.mod_id.as_str())
            && project.enchantment_by_id(id).is_none()
        {
            out.push(eissue(
                "reference.enchantment_exclusive",
                format!("exclusiveWith[{i}]"),
                format!(
                    "طلسم «{id}» توی پروژه پیدا نشد؛ اول بسازش یا از طلسم‌های خود بازی استفاده کن."
                ),
                format!("exclusive enchantment {id:?} missing in project"),
            ));
        }
    }
    out
}

fn item_set(value: &str) -> serde_json::Value {
    let v = value.trim();
    if v.starts_with('#') {
        json!(v)
    } else {
        json!([v])
    }
}

pub fn enchantment_json(enchantment: &EnchantmentNode) -> serde_json::Value {
    let effects = match enchantment.effect_kind {
        EnchantEffectKind::Damage => json!({
            "minecraft:damage": [{
                "effect": {
                    "type": "minecraft:add",
                    "value": {
                        "type": "minecraft:linear",
                        "base": enchantment.effect_base,
                        "per_level_above_first": enchantment.effect_per_level
                    }
                }
            }]
        }),
        EnchantEffectKind::DamageProtection => json!({
            "minecraft:damage_protection": [{
                "effect": {
                    "type": "minecraft:add",
                    "value": {
                        "type": "minecraft:linear",
                        "base": enchantment.effect_base,
                        "per_level_above_first": enchantment.effect_per_level
                    }
                },
                "requirements": {
                    "type": "minecraft:damage_source_properties",
                    "predicate": {
                        "tags": [{ "id": "#minecraft:bypasses_invulnerability", "expected": false }]
                    }
                }
            }]
        }),
        EnchantEffectKind::MiningEfficiency => {
            let path = crate::ir::registry_path(&enchantment.id).unwrap_or(&enchantment.id);
            let ns = registry_namespace(&enchantment.id).unwrap_or("minecraft");
            json!({
                "minecraft:attributes": [{
                    "amount": {
                        "type": "minecraft:linear",
                        "base": enchantment.effect_base,
                        "per_level_above_first": enchantment.effect_per_level
                    },
                    "attribute": "minecraft:mining_efficiency",
                    "id": format!("{ns}:enchantment.{path}"),
                    "operation": "add_value"
                }]
            })
        }
        EnchantEffectKind::RepairWithXp => json!({
            "minecraft:repair_with_xp": [{
                "effect": {
                    "type": "minecraft:multiply",
                    "factor": enchantment.effect_base
                }
            }]
        }),
    };
    let path = crate::ir::registry_path(&enchantment.id).unwrap_or(&enchantment.id);
    let ns = registry_namespace(&enchantment.id).unwrap_or("minecraft");
    let mut obj = serde_json::Map::new();
    obj.insert("anvil_cost".into(), json!(enchantment.anvil_cost));
    obj.insert(
        "description".into(),
        json!({ "translate": format!("enchantment.{ns}.{}", path.replace('/', ".")) }),
    );
    obj.insert("effects".into(), effects);
    if !enchantment.exclusive_with.is_empty() {
        obj.insert(
            "exclusive_set".into(),
            json!(format!("#{ns}:exclusive_set/{path}")),
        );
    }
    obj.insert(
        "max_cost".into(),
        json!({
            "base": enchantment.max_cost_base,
            "per_level_above_first": enchantment.max_cost_per_level
        }),
    );
    obj.insert("max_level".into(), json!(enchantment.max_level));
    obj.insert(
        "min_cost".into(),
        json!({
            "base": enchantment.min_cost_base,
            "per_level_above_first": enchantment.min_cost_per_level
        }),
    );
    if !enchantment.primary_items.trim().is_empty() {
        obj.insert("primary_items".into(), item_set(&enchantment.primary_items));
    }
    obj.insert(
        "slots".into(),
        json!(
            enchantment
                .slots
                .iter()
                .map(|s| s.mc_name())
                .collect::<Vec<_>>()
        ),
    );
    obj.insert(
        "supported_items".into(),
        item_set(&enchantment.supported_items),
    );
    obj.insert("weight".into(), json!(enchantment.weight));
    serde_json::Value::Object(obj)
}

pub fn exclusive_tag_files(enchantment: &EnchantmentNode) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    if enchantment.exclusive_with.is_empty() {
        return files;
    }
    let path = crate::ir::registry_path(&enchantment.id).unwrap_or(&enchantment.id);
    let ns = registry_namespace(&enchantment.id).unwrap_or("minecraft");
    let mut values: Vec<String> = enchantment
        .exclusive_with
        .iter()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .collect();
    values.push(enchantment.id.clone());
    values.sort();
    values.dedup();
    let value = json!({ "replace": false, "values": values });
    let mut s = serde_json::to_string_pretty(&value).unwrap_or_default();
    s.push('\n');
    files.insert(
        format!("data/{ns}/tags/enchantment/exclusive_set/{path}.json"),
        s.into_bytes(),
    );
    files
}

pub fn enchantment_summary(enchantment: &EnchantmentNode) -> String {
    let effect = match enchantment.effect_kind {
        EnchantEffectKind::Damage => "damage",
        EnchantEffectKind::DamageProtection => "damage_protection",
        EnchantEffectKind::MiningEfficiency => "mining_efficiency",
        EnchantEffectKind::RepairWithXp => "repair_with_xp",
    };
    let effect_range = format!(
        "{}+{}",
        enchantment.effect_base, enchantment.effect_per_level
    );
    let max_cost = format!(
        "{}+{}",
        enchantment.max_cost_base, enchantment.max_cost_per_level
    );
    let min_cost = format!(
        "{}+{}",
        enchantment.min_cost_base, enchantment.min_cost_per_level
    );
    let slots = enchantment
        .slots
        .iter()
        .map(|s| s.mc_name())
        .collect::<Vec<_>>()
        .join("+");
    let exclusive = if enchantment.exclusive_with.is_empty() {
        "none".to_string()
    } else {
        enchantment.exclusive_with.join("+")
    };
    format!(
        "{}|{}|max:{}|weight:{}|anvil:{}|min:{}|max:{}|cost:{}|items:{}|slots:{}|exclusive:{}",
        enchantment.id,
        effect,
        enchantment.max_level,
        enchantment.weight,
        enchantment.anvil_cost,
        effect_range,
        max_cost,
        min_cost,
        enchantment.supported_items.trim(),
        slots,
        exclusive
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cost_curve_matches_linear_json_and_is_deterministic() {
        let project = crate::fixture::enchant_project();
        let touch = project.enchantment_by_id("firecraft:ember_touch").unwrap();
        let curve = cost_curve(touch);
        assert_eq!(curve.len(), touch.max_level as usize);
        assert_eq!(curve[0].min_cost, touch.min_cost_base as u32);
        assert_eq!(
            curve.last().unwrap().max_cost,
            touch.max_cost_base as u32
                + (touch.max_level as u32 - 1) * touch.max_cost_per_level as u32
        );
        let json = enchantment_json(touch);
        assert_eq!(json["min_cost"]["base"], touch.min_cost_base);
        assert_eq!(
            json["max_cost"]["per_level_above_first"],
            touch.max_cost_per_level
        );
        assert_eq!(json["max_level"], touch.max_level);
        assert_eq!(
            json["exclusive_set"],
            "#firecraft:exclusive_set/ember_touch"
        );
        let tag = exclusive_tag_files(touch);
        let text = String::from_utf8(tag.values().next().unwrap().clone()).unwrap();
        assert!(text.contains("firecraft:ember_touch"));
        assert!(text.contains("firecraft:ember_frost"));
        assert!(enchantment_summary(touch).contains("firecraft:ember_touch|damage|max:3"));
    }

    #[test]
    fn enchantment_issues_catch_costs_and_exclusivity() {
        let project = crate::fixture::enchant_project();
        let mut e = project
            .enchantment_by_id("firecraft:ember_touch")
            .unwrap()
            .clone();
        e.max_level = 0;
        e.weight = 0;
        e.anvil_cost = 255;
        e.min_cost_base = 50;
        e.max_cost_base = 10;
        e.supported_items = "BAD ITEMS".to_string();
        e.slots.clear();
        e.effect_base = -1.0;
        e.exclusive_with = vec![
            "firecraft:ember_touch".to_string(),
            "firecraft:missing_ench".to_string(),
            "firecraft:ember_frost".to_string(),
            "firecraft:ember_frost".to_string(),
        ];
        let issues = enchantment_issues(&project, &e);
        let has =
            |code: &str, field: &str| issues.iter().any(|i| i.code == code && i.field == field);
        assert!(has("numeric.enchant_max_level", "maxLevel"));
        assert!(has("numeric.enchant_weight", "weight"));
        assert!(has("numeric.enchant_anvil", "anvilCost"));
        assert!(has("numeric.enchant_cost", "maxCostBase"));
        assert!(has("reference.enchant_items", "supportedItems"));
        assert!(has("enchantment.slots_empty", "slots"));
        assert!(has("numeric.enchant_effect", "effectBase"));
        assert!(has("enchantment.exclusive_self", "exclusiveWith[0]"));
        assert!(has("reference.enchantment_exclusive", "exclusiveWith[1]"));
        assert!(has("enchantment.exclusive_duplicate", "exclusiveWith[3]"));
    }
}
