//! Stage 33 crops and plants: validation, deterministic per-stage pixel
//! textures, blockstate/models/seed item/loot table builders and previews.

use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use crate::ir::{CropDrop, CropNode, ModProject};

pub const MIN_STAGES: u8 = 2;
pub const MAX_STAGES: u8 = 8;
pub const STAGE_PX: u32 = 16;

pub struct CropIssue {
    pub code: &'static str,
    pub severity: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

fn cissue(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> CropIssue {
    CropIssue {
        code,
        severity: "error",
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

fn cwarning(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> CropIssue {
    CropIssue {
        code,
        severity: "warning",
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

fn valid_id(value: &str) -> bool {
    crate::ir::validate_registry_id(value.trim()).is_ok()
}

pub fn default_crop(
    uuid: String,
    id: String,
    name_fa: String,
    name_en: String,
    stages: u8,
) -> CropNode {
    let mod_id = id.split(':').next().unwrap_or("mod").to_string();
    let path = crate::ir::registry_path(&id).unwrap_or(&id).to_string();
    CropNode {
        uuid,
        id,
        name_fa,
        name_en,
        stages,
        growth_speed: 5,
        light_need: 9,
        farmland_required: true,
        farmland_block: "minecraft:farmland".to_string(),
        bonemeal: true,
        bonemeal_stages: 2,
        seed_item: format!("{mod_id}:{path}_seeds"),
        leaf_color: "#3f8f4a".to_string(),
        fruit_color: "#ff8a3c".to_string(),
        drops: vec![
            CropDrop {
                stage: 0,
                item: format!("{mod_id}:{path}_seeds"),
                min: 1,
                max: 1,
                chance: 1.0,
            },
            CropDrop {
                stage: stages.saturating_sub(1),
                item: format!("{mod_id}:{path}_seeds"),
                min: 1,
                max: 1,
                chance: 1.0,
            },
        ],
    }
}

pub fn max_age(crop: &CropNode) -> u8 {
    crop.stages.saturating_sub(1)
}

pub fn crop_issues(project: &ModProject, crop: &CropNode) -> Vec<CropIssue> {
    let mut out = Vec::new();
    if crop.name_fa.trim().is_empty() && crop.name_en.trim().is_empty() {
        out.push(cissue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای گیاه بنویس.",
            "crop name fa/en both empty",
        ));
    }
    if !valid_id(&crop.id) {
        out.push(cissue(
            "crop.bad_id",
            "id",
            "شناسهٔ گیاه باید شبیه «اسم‌مود:اسم_گیاه» باشه.",
            format!("invalid crop id {:?}", crop.id),
        ));
    } else if project.block_by_id(&crop.id).is_some()
        || project.item_by_id(&crop.id).is_some()
        || project.machine_by_id(&crop.id).is_some()
    {
        out.push(cissue(
            "crop.id_conflict",
            "id",
            format!(
                "شناسهٔ «{}» از قبل برای یه بلوک، آیتم یا ماشین استفاده شده؛ یه اسم دیگه انتخاب کن.",
                crop.id
            ),
            format!(
                "crop id {} conflicts with existing block/item/machine",
                crop.id
            ),
        ));
    }
    if !(MIN_STAGES..=MAX_STAGES).contains(&crop.stages) {
        out.push(cissue(
            "numeric.crop_stages",
            "stages",
            "تعداد مراحل رشد باید بین ۲ تا ۸ مرحله باشه (مرحلهٔ صفر تا آخر).",
            format!("crop stages {} outside 2..=8", crop.stages),
        ));
    }
    if !(1..=10).contains(&crop.growth_speed) {
        out.push(cissue(
            "numeric.crop_growth",
            "growthSpeed",
            "سرعت رشد باید بین ۱ تا ۱۰ باشه؛ عدد بیشتر یعنی رشد سریع‌تر.",
            format!("crop growth_speed {} outside 1..=10", crop.growth_speed),
        ));
    }
    if crop.light_need > 15 {
        out.push(cissue(
            "numeric.crop_light",
            "lightNeed",
            "حداقل نور لازم باید بین ۰ تا ۱۵ باشه (۹ پیش‌فرض بقیهٔ گیاه‌هاست).",
            format!("crop light_need {} outside 0..=15", crop.light_need),
        ));
    }
    if !valid_id(&crop.farmland_block) {
        out.push(cissue(
            "crop.farmland_block",
            "farmlandBlock",
            "بلوکی که گیاه روش می‌شینه باید شناسهٔ درستی شبیه minecraft:farmland باشه.",
            format!("invalid crop farmland_block {:?}", crop.farmland_block),
        ));
    }
    if !(1..=4).contains(&crop.bonemeal_stages) {
        out.push(cissue(
            "numeric.crop_bonemeal",
            "bonemealStages",
            "هر بار کود استخوانی بین ۱ تا ۴ مرحله رشد می‌ده.",
            format!(
                "crop bonemeal_stages {} outside 1..=4",
                crop.bonemeal_stages
            ),
        ));
    }
    if !valid_id(&crop.seed_item) {
        out.push(cissue(
            "crop.seed_item",
            "seedItem",
            "شناسهٔ آیتم دانه باید شناسهٔ درستی شبیه firecraft:ember_seeds باشه.",
            format!("invalid crop seed_item {:?}", crop.seed_item),
        ));
    } else {
        let ns = crate::ir::registry_namespace(&crop.seed_item).unwrap_or("");
        if ns != project.meta.mod_id {
            out.push(cissue(
                "crop.seed_item",
                "seedItem",
                format!(
                    "شناسهٔ دانه باید با اسم مود تو شروع بشه: «{}:…».",
                    project.meta.mod_id
                ),
                format!(
                    "crop seed namespace {ns:?} != mod id {:?}",
                    project.meta.mod_id
                ),
            ));
        }
        if crop.seed_item == crop.id {
            out.push(cissue(
                "crop.seed_conflict",
                "seedItem",
                "شناسهٔ دانه نباید با شناسهٔ خود گیاه یکی باشه.",
                "crop seed_item equals crop id",
            ));
        } else if project.item_by_id(&crop.seed_item).is_some()
            || project.block_by_id(&crop.seed_item).is_some()
            || project.machine_by_id(&crop.seed_item).is_some()
            || project
                .crops()
                .into_iter()
                .any(|c| c.uuid != crop.uuid && c.seed_item == crop.seed_item)
        {
            out.push(cissue(
                "crop.seed_conflict",
                "seedItem",
                format!(
                    "آیتمی با شناسهٔ «{}» از قبل وجود داره؛ یه اسم دیگه برای دانه انتخاب کن.",
                    crop.seed_item
                ),
                format!(
                    "crop seed_item {} conflicts with existing id",
                    crop.seed_item
                ),
            ));
        }
    }
    if !crate::effect::valid_hex_color(&crop.leaf_color) {
        out.push(cissue(
            "numeric.crop_color",
            "leafColor",
            "رنگ برگ باید شبیه #3f8f4a باشه (هفت رقم: # و شش رقم hex).",
            format!("invalid crop leaf color {:?}", crop.leaf_color),
        ));
    }
    if !crate::effect::valid_hex_color(&crop.fruit_color) {
        out.push(cissue(
            "numeric.crop_color",
            "fruitColor",
            "رنگ میوه/محصول باید شبیه #ff8a3c باشه (هفت رقم: # و شش رقم hex).",
            format!("invalid crop fruit color {:?}", crop.fruit_color),
        ));
    }
    for (i, drop) in crop.drops.iter().enumerate() {
        if crop.stages > 0 && drop.stage >= crop.stages {
            out.push(cissue(
                "numeric.crop_drop_stage",
                format!("drops[{i}].stage"),
                format!(
                    "مرحلهٔ این جایزه ({}) از تعداد مراحل گیاه ({}) بیشتره؛ مرحله‌ها از ۰ تا {} هستن.",
                    drop.stage,
                    crop.stages,
                    crop.stages.saturating_sub(1)
                ),
                format!("crop drop stage {} >= stages {}", drop.stage, crop.stages),
            ));
        }
        if !valid_id(&drop.item) {
            out.push(cissue(
                "crop.drop_item",
                format!("drops[{i}].item"),
                format!(
                    "آیتم جایزهٔ {} باید شناسهٔ درستی شبیه minecraft:wheat باشه.",
                    i + 1
                ),
                format!("invalid crop drop item {:?}", drop.item),
            ));
        }
        if drop.min == 0 || drop.max == 0 || drop.min > drop.max || drop.max > 64 {
            out.push(cissue(
                "numeric.crop_drop_count",
                format!("drops[{i}].min"),
                "تعداد آیتم جایزه باید بین ۱ تا ۶۴ باشه و کمترین از بیشترین بیشتر نباشه.",
                format!("crop drop count {}..{} invalid", drop.min, drop.max),
            ));
        }
        if !drop.chance.is_finite() || !(0.05..=1.0).contains(&drop.chance) {
            out.push(cissue(
                "numeric.crop_drop_chance",
                format!("drops[{i}].chance"),
                "شانس ریختن جایزه باید بین ۰٫۰۵ تا ۱ باشه (۱ یعنی همیشه).",
                format!("crop drop chance {} outside 0.05..=1", drop.chance),
            ));
        }
    }
    let mature_has_drop = crop.drops.iter().any(|d| d.stage == max_age(crop));
    if !mature_has_drop {
        out.push(cwarning(
            "crop.no_mature_drop",
            "drops",
            "برای مرحلهٔ آخر (زمان برداشت) هیچ آیتمی نذاشتی؛ گیاه کامل می‌شه ولی چیزی نمی‌ده.",
            "crop has no drops at max age",
        ));
    }
    out
}

fn shade(color: [u8; 3], factor: f32) -> [u8; 3] {
    [
        ((color[0] as f32) * factor).clamp(0.0, 255.0) as u8,
        ((color[1] as f32) * factor).clamp(0.0, 255.0) as u8,
        ((color[2] as f32) * factor).clamp(0.0, 255.0) as u8,
    ]
}

/// Original 16x16 RGBA stage texture: transparent background with a growing
/// stem/leaf plant whose height and fruit blobs follow `age`.
pub fn crop_stage_pixels(crop: &CropNode, age: u8) -> Vec<u8> {
    let leaf = crate::effect::parse_hex_rgb(&crop.leaf_color);
    let fruit = crate::effect::parse_hex_rgb(&crop.fruit_color);
    let mut px = vec![0u8; (STAGE_PX * STAGE_PX * 4) as usize];
    let set = |px: &mut Vec<u8>, x: i32, y: i32, rgb: [u8; 3], a: u8| {
        if x < 0 || y < 0 || x >= STAGE_PX as i32 || y >= STAGE_PX as i32 {
            return;
        }
        let i = ((y as u32 * STAGE_PX + x as u32) * 4) as usize;
        px[i] = rgb[0];
        px[i + 1] = rgb[1];
        px[i + 2] = rgb[2];
        px[i + 3] = a;
    };
    let stages = crop.stages.max(1) as f32;
    let t = ((age.min(crop.stages.saturating_sub(1)) as f32) + 1.0) / stages;
    let height = (2.0 + t * 12.0).round() as i32;
    let base_y = 15i32;
    let seed = crop
        .id
        .bytes()
        .fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    // stem
    for row in 0..height {
        let y = base_y - row;
        let sway = if row < height / 2 {
            0
        } else if (seed + row as u32) % 5 == 0 {
            1
        } else {
            0
        };
        set(
            &mut px,
            7 + sway,
            y,
            shade(leaf, 0.78 + 0.05 * (row % 3) as f32),
            255,
        );
        set(&mut px, 8 + sway, y, shade(leaf, 0.92), 255);
    }
    // leaves in pairs up the stem
    let leaf_pairs = (1 + age as i32).min(5);
    for k in 0..leaf_pairs {
        let y = base_y - ((k + 1) * height / (leaf_pairs + 1)).max(1);
        let dir = if (seed as i32 + k) % 2 == 0 { -1 } else { 1 };
        let len = 1 + ((t * 3.0).round() as i32).min(3);
        for d in 1..=len {
            let yy = y - (d - 1) / 2;
            let shade_f = 0.82 + 0.08 * d as f32;
            set(&mut px, 7 + dir * d, yy, shade(leaf, shade_f), 255);
            set(&mut px, 8 + dir * d, yy, shade(leaf, shade_f + 0.05), 255);
        }
    }
    // fruit only on the last two stages
    let max_age = crop.stages.saturating_sub(1);
    if age + 1 >= max_age && crop.stages >= 2 {
        let fruit_spots = if age == max_age { 3 } else { 2 };
        for k in 0..fruit_spots {
            let fx = 5 + ((seed as i32 / (k + 1) + k * 3) % 5);
            let fy = base_y - height + 2 + k * 2;
            for dy in 0..2 {
                for dx in 0..2 {
                    set(
                        &mut px,
                        fx + dx,
                        fy + dy,
                        shade(fruit, if dx == 0 && dy == 0 { 1.08 } else { 0.92 }),
                        255,
                    );
                }
            }
        }
    }
    px
}

pub fn crop_stage_texture_path(crop: &CropNode, age: u8) -> String {
    let path = crate::ir::registry_path(&crop.id).unwrap_or(&crop.id);
    format!("assets/{mod}/textures/block/{path}_stage{age}.png", mod = crop.id.split(':').next().unwrap_or("mod"))
}

pub fn seed_texture_pixels(crop: &CropNode) -> Vec<u8> {
    let leaf = crate::effect::parse_hex_rgb(&crop.leaf_color);
    let fruit = crate::effect::parse_hex_rgb(&crop.fruit_color);
    let mut px = vec![0u8; (STAGE_PX * STAGE_PX * 4) as usize];
    let set = |px: &mut Vec<u8>, x: i32, y: i32, rgb: [u8; 3]| {
        if x < 0 || y < 0 || x >= STAGE_PX as i32 || y >= STAGE_PX as i32 {
            return;
        }
        let i = ((y as u32 * STAGE_PX + x as u32) * 4) as usize;
        px[i] = rgb[0];
        px[i + 1] = rgb[1];
        px[i + 2] = rgb[2];
        px[i + 3] = 255;
    };
    // little pile of seeds: 4 small oval seeds in leaf/fruit tinted palette
    let spots = [(4, 5), (9, 4), (6, 9), (10, 10)];
    for (k, (sx, sy)) in spots.into_iter().enumerate() {
        let c = if k % 2 == 0 { fruit } else { shade(leaf, 0.9) };
        for dy in 0..3 {
            for dx in 0..4 {
                if (dx == 0 || dx == 3) && (dy == 0 || dy == 2) {
                    continue;
                }
                set(
                    &mut px,
                    sx + dx,
                    sy + dy,
                    shade(c, if dy == 1 { 1.05 } else { 0.88 }),
                );
            }
        }
    }
    px
}

pub fn crop_blockstate_json(crop: &CropNode) -> serde_json::Value {
    let mod_id = crop.id.split(':').next().unwrap_or("mod");
    let path = crate::ir::registry_path(&crop.id).unwrap_or(&crop.id);
    let mut variants = serde_json::Map::new();
    for age in 0..crop.stages {
        variants.insert(
            format!("age={age}"),
            json!({ "model": format!("{mod_id}:block/{path}_stage{age}") }),
        );
    }
    json!({ "variants": serde_json::Value::Object(variants) })
}

pub fn crop_stage_model_json(crop: &CropNode, age: u8) -> serde_json::Value {
    let mod_id = crop.id.split(':').next().unwrap_or("mod");
    let path = crate::ir::registry_path(&crop.id).unwrap_or(&crop.id);
    json!({
        "parent": "minecraft:block/crop",
        "textures": { "crop": format!("{mod_id}:block/{path}_stage{age}") }
    })
}

/// Pinned 26.4.1 block loot table with per-stage `match_block` pools,
/// optional random chance and uniform set_count modifiers.
pub fn crop_loot_json(crop: &CropNode) -> serde_json::Value {
    let mod_id = crop.id.split(':').next().unwrap_or("mod");
    let path = crate::ir::registry_path(&crop.id).unwrap_or(&crop.id);
    let mut pools = Vec::new();
    for drop in &crop.drops {
        let mut entry = serde_json::Map::new();
        entry.insert("type".into(), json!("minecraft:item"));
        entry.insert("name".into(), json!(drop.item));
        if drop.chance < 0.999 {
            let chance = ((drop.chance as f64) * 1000.0).round() / 1000.0;
            entry.insert(
                "condition".into(),
                json!({ "type": "minecraft:random_chance", "chance": chance }),
            );
        }
        if drop.min != 1 || drop.max != 1 {
            entry.insert(
                "modifier".into(),
                json!({
                    "type": "minecraft:set_count",
                    "count": {
                        "type": "minecraft:uniform",
                        "min": drop.min,
                        "max": drop.max
                    }
                }),
            );
        }
        pools.push(json!({
            "condition": {
                "type": "minecraft:match_block",
                "blocks": crop.id,
                "state": { "age": drop.stage.to_string() }
            },
            "entries": [serde_json::Value::Object(entry)],
            "rolls": 1
        }));
    }
    json!({
        "pools": pools,
        "random_sequence": format!("{mod_id}:blocks/{path}"),
        "type": "minecraft:block"
    })
}

pub fn crop_summary(crop: &CropNode) -> String {
    format!(
        "{}|stages:{}|growth:{}|light:{}|farmland:{}:{}|bonemeal:{}:{}|seed:{}|leaf:{}|fruit:{}|drops:{}",
        crop.id,
        crop.stages,
        crop.growth_speed,
        crop.light_need,
        crop.farmland_required,
        crop.farmland_block.trim(),
        crop.bonemeal,
        crop.bonemeal_stages,
        crop.seed_item.trim(),
        crop.leaf_color.trim(),
        crop.fruit_color.trim(),
        crop.drops.len()
    )
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct CropStagePreview {
    pub age: u8,
    pub label_fa: String,
    pub pixels: Vec<u8>,
    pub texture_path: String,
    pub model_path: String,
    pub mature: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct CropPreview {
    pub stages: u8,
    pub growth_label_fa: String,
    pub light_label_fa: String,
    pub farmland_label_fa: String,
    pub bonemeal_label_fa: String,
    pub seed_label_fa: String,
    pub drop_labels_fa: Vec<String>,
    pub stage_strip: Vec<CropStagePreview>,
    pub blockstate_json: String,
    pub loot_json: String,
    pub seed_pixels: Vec<u8>,
}

pub fn crop_preview(crop: &CropNode) -> CropPreview {
    let mod_id = crop.id.split(':').next().unwrap_or("mod");
    let path = crate::ir::registry_path(&crop.id).unwrap_or(&crop.id);
    let max_age = max_age(crop);
    let stage_strip = (0..crop.stages)
        .map(|age| CropStagePreview {
            age,
            label_fa: if age == 0 {
                "تازه کاشته‌شده".to_string()
            } else if age == max_age {
                "کامل و آمادهٔ برداشت".to_string()
            } else {
                format!("مرحلهٔ {}", age + 1)
            },
            pixels: crop_stage_pixels(crop, age),
            texture_path: format!("assets/{mod_id}/textures/block/{path}_stage{age}.png"),
            model_path: format!("assets/{mod_id}/models/block/{path}_stage{age}.json"),
            mature: age == max_age,
        })
        .collect();
    let drop_labels_fa = crop
        .drops
        .iter()
        .map(|d| {
            format!(
                "مرحلهٔ {}: {} ×{} تا {} ({}٪)",
                d.stage,
                d.item,
                d.min,
                d.max,
                (d.chance * 100.0).round()
            )
        })
        .collect();
    CropPreview {
        stages: crop.stages,
        growth_label_fa: format!("سرعت رشد {} از ۱۰", crop.growth_speed),
        light_label_fa: format!("حداقل نور {}", crop.light_need),
        farmland_label_fa: if crop.farmland_required {
            format!("فقط روی {} می‌شینه", crop.farmland_block)
        } else {
            "به farmland نیاز نداره".to_string()
        },
        bonemeal_label_fa: if crop.bonemeal {
            format!(
                "کود استخوانی هر بار {} مرحله جلو می‌بره",
                crop.bonemeal_stages
            )
        } else {
            "کود استخوانی روش اثر نداره".to_string()
        },
        seed_label_fa: format!("دانه: {}", crop.seed_item),
        drop_labels_fa,
        stage_strip,
        blockstate_json: serde_json::to_string_pretty(&crop_blockstate_json(crop))
            .unwrap_or_default(),
        loot_json: serde_json::to_string_pretty(&crop_loot_json(crop)).unwrap_or_default(),
        seed_pixels: seed_texture_pixels(crop),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_fixture_is_clean_and_preview_generates_stages() {
        let project = crate::fixture::crop_project();
        let crop = project
            .crop_by_id("firecraft:ember_crop")
            .expect("crop fixture");
        let issues = crop_issues(&project, crop);
        assert!(
            issues.is_empty(),
            "crop issues: {:?}",
            issues
                .iter()
                .map(|i| (i.code, i.field.clone(), i.message_fa.clone()))
                .collect::<Vec<_>>()
        );
        assert_eq!(crop.stages, 4);
        assert_eq!(max_age(crop), 3);
        let preview = crop_preview(crop);
        assert_eq!(preview.stage_strip.len(), 4);
        assert_eq!(preview.stage_strip[0].pixels.len(), 16 * 16 * 4);
        assert_ne!(preview.stage_strip[0].pixels, preview.stage_strip[3].pixels);
        assert!(preview.stage_strip[3].mature);
        assert_eq!(preview.seed_pixels.len(), 16 * 16 * 4);
        assert_eq!(preview.drop_labels_fa.len(), 3);
        let bs = crop_blockstate_json(crop);
        assert_eq!(bs["variants"].as_object().unwrap().len(), 4);
        assert_eq!(
            bs["variants"]["age=3"]["model"],
            "firecraft:block/ember_crop_stage3"
        );
        let model = crop_stage_model_json(crop, 2);
        assert_eq!(
            model["textures"]["crop"],
            "firecraft:block/ember_crop_stage2"
        );
        let loot = crop_loot_json(crop);
        assert_eq!(loot["pools"].as_array().unwrap().len(), 3);
        assert_eq!(
            loot["pools"][0]["condition"]["type"],
            "minecraft:match_block"
        );
        assert_eq!(
            loot["pools"][0]["entries"][0]["name"],
            "firecraft:ember_seeds"
        );
        assert!(crop_summary(crop).contains(
            "firecraft:ember_crop|stages:4|growth:6|light:9|farmland:true:minecraft:farmland|bonemeal:true:2|seed:firecraft:ember_seeds|leaf:#4c9a53|fruit:#ff8a3c|drops:3"
        ));
    }

    #[test]
    fn crop_issues_catch_ranges_colors_seed_conflicts_and_drops() {
        let project = crate::fixture::crop_project();
        let mut crop = project.crop_by_id("firecraft:ember_crop").unwrap().clone();
        crop.id = "firecraft:ember_block".to_string();
        crop.stages = 12;
        crop.growth_speed = 0;
        crop.light_need = 20;
        crop.farmland_block = "bad block".to_string();
        crop.bonemeal_stages = 9;
        crop.seed_item = "firecraft:ember_shard".to_string();
        crop.leaf_color = "green".to_string();
        crop.fruit_color = "orange".to_string();
        crop.drops = vec![
            CropDrop {
                stage: 20,
                item: "bad item".to_string(),
                min: 0,
                max: 99,
                chance: 2.0,
            },
            CropDrop {
                stage: 3,
                item: "minecraft:apple".to_string(),
                min: 2,
                max: 1,
                chance: 0.01,
            },
        ];
        let issues = crop_issues(&project, &crop);
        let has =
            |code: &str, field: &str| issues.iter().any(|i| i.code == code && i.field == field);
        assert!(has("crop.id_conflict", "id"));
        assert!(has("numeric.crop_stages", "stages"));
        assert!(has("numeric.crop_growth", "growthSpeed"));
        assert!(has("numeric.crop_light", "lightNeed"));
        assert!(has("crop.farmland_block", "farmlandBlock"));
        assert!(has("numeric.crop_bonemeal", "bonemealStages"));
        assert!(has("crop.seed_conflict", "seedItem"));
        assert!(has("numeric.crop_color", "leafColor"));
        assert!(has("numeric.crop_color", "fruitColor"));
        assert!(has("numeric.crop_drop_stage", "drops[0].stage"));
        assert!(has("crop.drop_item", "drops[0].item"));
        assert!(has("numeric.crop_drop_count", "drops[0].min"));
        assert!(has("numeric.crop_drop_count", "drops[1].min"));
        assert!(has("numeric.crop_drop_chance", "drops[0].chance"));
        assert!(has("numeric.crop_drop_chance", "drops[1].chance"));
        crop.drops.clear();
        let issues = crop_issues(&project, &crop);
        assert!(issues.iter().any(|i| i.code == "crop.no_mature_drop"));
    }
}
