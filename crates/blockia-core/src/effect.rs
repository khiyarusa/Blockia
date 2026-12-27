//! Stage 28 potion effects: shared validation, fallback icon pixels, brewing
//! recipe JSON and summary helpers.

use serde_json::json;

use crate::ir::{
    EffectCategory, EffectNode, EffectTickAction, ModProject, registry_namespace,
    validate_registry_id,
};

pub struct EffectIssue {
    pub code: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

fn fissue(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> EffectIssue {
    EffectIssue {
        code,
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

pub fn valid_hex_color(value: &str) -> bool {
    let v = value.trim();
    v.len() == 7 && v.starts_with('#') && v[1..].chars().all(|c| c.is_ascii_hexdigit())
}

pub fn parse_hex_rgb(value: &str) -> [u8; 3] {
    let v = value.trim().trim_start_matches('#');
    if v.len() != 6 {
        return [255, 138, 60];
    }
    let parse = |s: &str| u8::from_str_radix(s, 16).unwrap_or(0);
    [parse(&v[0..2]), parse(&v[2..4]), parse(&v[4..6])]
}

pub fn effect_java_color(value: &str) -> String {
    let [r, g, b] = parse_hex_rgb(value);
    format!("0x{r:02X}{g:02X}{b:02X}")
}

pub fn default_effect(
    uuid: String,
    id: String,
    name_fa: String,
    name_en: String,
    category: EffectCategory,
) -> EffectNode {
    EffectNode {
        uuid,
        id,
        name_fa,
        name_en,
        category,
        color: "#ff8a3c".to_string(),
        attribute: crate::ir::EffectAttribute::MaxHealth,
        modifier_amount: 4.0,
        modifier_operation: crate::ir::EffectModifierOperation::AddValue,
        tick_action: EffectTickAction::None,
        tick_amount: 1.0,
        tick_interval_ticks: 20,
        duration_seconds: 30,
        icon_texture_ref: None,
        brew_base_potion: String::new(),
        brew_reagent: String::new(),
    }
}

pub fn effect_issues(project: &ModProject, effect: &EffectNode) -> Vec<EffectIssue> {
    let mut out = Vec::new();
    if effect.name_fa.trim().is_empty() && effect.name_en.trim().is_empty() {
        out.push(fissue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای افکت بنویس.",
            "effect name fa/en both empty",
        ));
    }
    if !valid_hex_color(&effect.color) {
        out.push(fissue(
            "numeric.effect_color",
            "color",
            "رنگ افکت باید شبیه #ff8a3c باشه (هفت رقم: # و شش رقم hex).",
            format!("invalid effect color {:?}", effect.color),
        ));
    }
    if !effect.modifier_amount.is_finite()
        || effect.modifier_amount == 0.0
        || !(-1000.0..=1000.0).contains(&effect.modifier_amount)
    {
        out.push(fissue(
            "numeric.effect_modifier",
            "modifierAmount",
            "مقدار تغییر ویژگی باید عددی غیرصفر بین ۱۰۰۰- تا ۱۰۰۰ باشه.",
            format!("effect modifier_amount {} invalid", effect.modifier_amount),
        ));
    }
    if !effect.tick_amount.is_finite() || !(0.01..=100.0).contains(&effect.tick_amount) {
        out.push(fissue(
            "numeric.effect_tick_amount",
            "tickAmount",
            "مقدار کار دوره‌ای باید بین ۰٫۰۱ تا ۱۰۰ باشه.",
            format!(
                "effect tick_amount {} outside 0.01..=100",
                effect.tick_amount
            ),
        ));
    }
    if effect.tick_interval_ticks < 1 || effect.tick_interval_ticks > 200 {
        out.push(fissue(
            "numeric.effect_tick_interval",
            "tickIntervalTicks",
            "فاصلهٔ تکرار افکت باید بین ۱ تا ۲۰۰ تیک باشه (۲۰ تیک = یک ثانیه).",
            format!(
                "effect tick_interval_ticks {} outside 1..=200",
                effect.tick_interval_ticks
            ),
        ));
    }
    if effect.duration_seconds < 1 || effect.duration_seconds > 3600 {
        out.push(fissue(
            "numeric.effect_duration",
            "durationSeconds",
            "مدت اثر معجون باید بین ۱ تا ۳۶۰۰ ثانیه باشه.",
            format!(
                "effect duration_seconds {} outside 1..=3600",
                effect.duration_seconds
            ),
        ));
    }
    if let Some(tex) = &effect.icon_texture_ref {
        if !matches!(project.nodes.get(tex), Some(crate::ir::Node::Texture(_))) {
            out.push(fissue(
                "reference.effect_icon",
                "iconTextureRef",
                "بافت آیکون پیدا نشد؛ یه بافت از پروژه انتخاب کن یا با دکمهٔ ساخت آیکون، تازه بساز.",
                format!("effect icon texture {tex} missing"),
            ));
        }
    }
    if !effect.brew_reagent.trim().is_empty() {
        if !effect.brew_base_potion.trim().is_empty()
            && validate_registry_id(effect.brew_base_potion.trim()).is_err()
        {
            out.push(fissue(
                "reference.effect_brew",
                "brewBasePotion",
                "معجون پایه باید شبیه minecraft:awkward یا minecraft:water باشه.",
                format!("invalid brew base potion {:?}", effect.brew_base_potion),
            ));
        }
        let reagent = effect.brew_reagent.trim();
        if validate_registry_id(reagent).is_err() {
            out.push(fissue(
                "reference.effect_reagent",
                "brewReagent",
                "آیتم معجون‌ساز باید شناسهٔ درستی داشته باشه؛ شبیه firecraft:ember_shard یا minecraft:glistering_melon_slice.",
                format!("invalid brew reagent {reagent:?}"),
            ));
        } else if registry_namespace(reagent) == Some(project.meta.mod_id.as_str()) {
            let resolves = project.item_by_id(reagent).is_some()
                || project.block_by_id(reagent).is_some()
                || project
                    .armor_item_ids()
                    .iter()
                    .any(|(aid, _)| aid == reagent);
            if !resolves {
                out.push(fissue(
                    "reference.effect_reagent",
                    "brewReagent",
                    format!(
                        "آیتم معجون‌ساز «{reagent}» توی پروژه پیدا نشد؛ اول بسازش یا از آیتم خود بازی استفاده کن."
                    ),
                    format!("brew reagent {reagent:?} missing in project"),
                ));
            }
        }
    }
    out
}

pub fn effect_icon_pixels(effect: &EffectNode) -> Vec<u8> {
    let [r, g, b] = parse_hex_rgb(&effect.color);
    let mut out = Vec::with_capacity(16 * 16 * 4);
    let seed = effect
        .id
        .bytes()
        .fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    for y in 0..16u32 {
        for x in 0..16u32 {
            let dx = x as f32 - 7.5;
            let dy = y as f32 - 7.5;
            let rad = (dx * dx + dy * dy).sqrt();
            let angle = dy.atan2(dx);
            let swirl = ((angle * 2.0 + rad * 0.55).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            let inside = rad <= 7.1;
            if !inside {
                out.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                let edge = (rad / 7.1).clamp(0.0, 1.0);
                let bright = 0.55 + 0.45 * swirl - edge * 0.25;
                let jitter = ((seed.wrapping_add(x * 31 + y * 17)) % 7) as f32 / 100.0;
                let factor = (bright + jitter).clamp(0.2, 1.15);
                let shade = |c: u8| ((c as f32 * factor).clamp(0.0, 255.0)) as u8;
                out.extend_from_slice(&[shade(r), shade(g), shade(b), 255]);
            }
        }
    }
    out
}

pub fn brewing_recipe_json(effect: &EffectNode, mod_id: &str) -> Option<(String, Vec<u8>)> {
    if effect.brew_reagent.trim().is_empty() {
        return None;
    }
    let base = if effect.brew_base_potion.trim().is_empty() {
        "minecraft:awkward"
    } else {
        effect.brew_base_potion.trim()
    };
    let path = crate::ir::registry_path(&effect.id).unwrap_or(&effect.id);
    let safe = path.replace('/', "_");
    let value = json!({
        "type": "minecraft:brewing",
        "input": {
            "item": "minecraft:potion",
            "potion_contents": { "potions": base }
        },
        "output": {
            "id": "minecraft:potion",
            "components": {
                "minecraft:potion_contents": { "potion": effect.id }
            }
        },
        "reagent": { "item": effect.brew_reagent.trim() }
    });
    let mut s = serde_json::to_string_pretty(&value).unwrap_or_default();
    s.push('\n');
    Some((
        format!("data/{mod_id}/recipe/brewing/potion_{safe}.json"),
        s.into_bytes(),
    ))
}

pub fn effect_summary(effect: &EffectNode) -> String {
    let category = match effect.category {
        EffectCategory::Beneficial => "beneficial",
        EffectCategory::Harmful => "harmful",
        EffectCategory::Neutral => "neutral",
    };
    let op = match effect.modifier_operation {
        crate::ir::EffectModifierOperation::AddValue => "add_value",
        crate::ir::EffectModifierOperation::AddMultipliedBase => "add_multiplied_base",
        crate::ir::EffectModifierOperation::AddMultipliedTotal => "add_multiplied_total",
    };
    let tick = match effect.tick_action {
        EffectTickAction::None => "none",
        EffectTickAction::Heal => "heal",
        EffectTickAction::Harm => "harm",
    };
    format!(
        "{}|{}|color:{}|attr:{:?}|amount:{:.2}|op:{}|tick:{}:{:.2}:{}|duration:{}|icon:{}|brew:{}+{}",
        effect.id,
        category,
        effect.color.trim(),
        effect.attribute,
        effect.modifier_amount,
        op,
        tick,
        effect.tick_amount,
        effect.tick_interval_ticks,
        effect.duration_seconds,
        if effect.icon_texture_ref.is_some() {
            "texture"
        } else {
            "generated"
        },
        if effect.brew_reagent.trim().is_empty() {
            "none"
        } else {
            effect.brew_base_potion.trim()
        },
        if effect.brew_reagent.trim().is_empty() {
            "none"
        } else {
            effect.brew_reagent.trim()
        }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effect_icon_and_brewing_json_are_deterministic() {
        let project = crate::fixture::effect_project();
        let warm = project.effect_by_id("firecraft:ember_warmth").unwrap();
        let a = effect_icon_pixels(warm);
        let b = effect_icon_pixels(warm);
        assert_eq!(a, b);
        assert_eq!(a.len(), 16 * 16 * 4);
        let (path, bytes) = brewing_recipe_json(warm, "firecraft").unwrap();
        assert_eq!(
            path,
            "data/firecraft/recipe/brewing/potion_ember_warmth.json"
        );
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.contains("\"type\": \"minecraft:brewing\""));
        assert!(text.contains("\"potion\": \"firecraft:ember_warmth\""));
        assert!(text.contains("\"potions\": \"minecraft:awkward\""));
        assert!(text.contains("\"item\": \"firecraft:ember_shard\""));
        assert!(
            String::from_utf8(effect_summary(warm).into_bytes())
                .unwrap()
                .contains("firecraft:ember_warmth|beneficial|color:#ff8a3c")
        );
        assert!(
            effect_icon_pixels(project.effect_by_id("firecraft:ember_scorch").unwrap()).len()
                == 1024
        );
    }

    #[test]
    fn effect_issues_report_exact_persian_fields() {
        let project = crate::fixture::effect_project();
        let mut e = project
            .effect_by_id("firecraft:ember_warmth")
            .unwrap()
            .clone();
        e.color = "orange".to_string();
        e.modifier_amount = 0.0;
        e.tick_amount = 0.0;
        e.tick_interval_ticks = 0;
        e.duration_seconds = 0;
        e.icon_texture_ref = Some("missing-tex".to_string());
        e.brew_reagent = "firecraft:missing_item".to_string();
        let issues = effect_issues(&project, &e);
        let has =
            |code: &str, field: &str| issues.iter().any(|i| i.code == code && i.field == field);
        assert!(has("numeric.effect_color", "color"));
        assert!(has("numeric.effect_modifier", "modifierAmount"));
        assert!(has("numeric.effect_tick_amount", "tickAmount"));
        assert!(has("numeric.effect_tick_interval", "tickIntervalTicks"));
        assert!(has("numeric.effect_duration", "durationSeconds"));
        assert!(has("reference.effect_icon", "iconTextureRef"));
        assert!(has("reference.effect_reagent", "brewReagent"));
    }
}
