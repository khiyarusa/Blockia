//! Stage 37 dimensions and portals: type params, sky/fog, time, portal block
//! link validation, honest warnings and deterministic 26.4.1 JSON.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::{DimensionGenerator, DimensionNode, ModProject, Node};

fn valid_id(value: &str) -> bool {
    crate::ir::validate_registry_id(value.trim()).is_ok()
}

fn valid_hex(value: &str) -> bool {
    let v = value.trim();
    v.len() == 7 && v.starts_with('#') && v.chars().skip(1).all(|c| c.is_ascii_hexdigit())
}

fn project_block_ids(project: &ModProject) -> Vec<String> {
    let mut ids: Vec<String> = project
        .nodes
        .values()
        .filter_map(|n| match n {
            Node::Block(b) => Some(b.id.clone()),
            Node::Machine(m) => Some(m.id.clone()),
            Node::Redstone(r) => Some(r.id.clone()),
            _ => None,
        })
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

pub fn dimension_path(node: &DimensionNode) -> String {
    let ns = crate::ir::registry_namespace(&node.id).unwrap_or("mod");
    let path = crate::ir::registry_path(&node.id).unwrap_or(&node.id);
    format!("{ns}:{path}")
}

pub fn dimension_type_id(node: &DimensionNode) -> String {
    let path = crate::ir::registry_path(&node.id).unwrap_or(&node.id);
    format!(
        "{}:{}_type",
        dimension_path(node).split(':').next().unwrap_or("mod"),
        path
    )
}

pub fn dimension_file_path(node: &DimensionNode) -> String {
    let path = crate::ir::registry_path(&node.id).unwrap_or(&node.id);
    format!("dimension/{path}.json")
}

pub fn dimension_type_file_path(node: &DimensionNode) -> String {
    let path = crate::ir::registry_path(&node.id).unwrap_or(&node.id);
    format!("dimension_type/{path}_type.json")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DimensionIssue {
    pub severity: &'static str,
    pub code: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

fn dissue(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> DimensionIssue {
    DimensionIssue {
        severity: "error",
        code,
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

fn dwarn(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> DimensionIssue {
    DimensionIssue {
        severity: "warning",
        code,
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

pub fn default_dimension(
    uuid: String,
    id: String,
    name_fa: String,
    name_en: String,
) -> DimensionNode {
    let fa = if name_fa.trim().is_empty() {
        "بعد تازه".to_string()
    } else {
        name_fa.trim().to_string()
    };
    let en = if name_en.trim().is_empty() {
        "New Dimension".to_string()
    } else {
        name_en.trim().to_string()
    };
    DimensionNode {
        uuid,
        id,
        name_fa: fa,
        name_en: en,
        has_skylight: true,
        has_ceiling: false,
        has_fixed_time: false,
        coordinate_scale: 1.0,
        min_y: 0,
        height: 256,
        logical_height: 256,
        ambient_light: 0.2,
        sky_color: "#78a7ff".to_string(),
        fog_color: "#c0d8ff".to_string(),
        ambient_color: "#0a0a0a".to_string(),
        generator: DimensionGenerator::Flat,
        top_block: "minecraft:grass_block".to_string(),
        portal_block: String::new(),
    }
}

pub fn dimension_issues(project: &ModProject, node: &DimensionNode) -> Vec<DimensionIssue> {
    let mut out = Vec::new();
    if node.name_fa.trim().is_empty() && node.name_en.trim().is_empty() {
        out.push(dissue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای بعد بنویس.",
            "dimension name fa/en both empty",
        ));
    }
    if !valid_id(&node.id) {
        out.push(dissue(
            "dimension.bad_id",
            "id",
            "شناسهٔ بعد باید شبیه «اسم‌مود:اسم_بعد» باشه.",
            format!("invalid dimension id {:?}", node.id),
        ));
    } else if project
        .dimensions()
        .into_iter()
        .any(|other| other.uuid != node.uuid && other.id == node.id)
    {
        out.push(dissue(
            "dimension.id_conflict",
            "id",
            format!(
                "بعد دیگه‌ای با شناسهٔ «{}» داری؛ یه اسم دیگه انتخاب کن.",
                node.id
            ),
            format!("duplicate dimension id {}", node.id),
        ));
    }
    if !valid_hex(&node.sky_color) {
        out.push(dissue(
            "numeric.dimension_sky_color",
            "skyColor",
            format!(
                "رنگ آسمان باید کد رنگ شش‌رقمی مثل #6a8cff باشه (الان «{}»).",
                node.sky_color.trim()
            ),
            format!("invalid sky color {:?}", node.sky_color),
        ));
    }
    if !valid_hex(&node.fog_color) {
        out.push(dissue(
            "numeric.dimension_fog_color",
            "fogColor",
            format!(
                "رنگ مه باید کد رنگ شش‌رقمی مثل #b0c8ff باشه (الان «{}»).",
                node.fog_color.trim()
            ),
            format!("invalid fog color {:?}", node.fog_color),
        ));
    }
    if !valid_hex(&node.ambient_color) {
        out.push(dissue(
            "numeric.dimension_ambient_color",
            "ambientColor",
            format!(
                "رنگ نور محیطی باید کد رنگ شش‌رقمی مثل #101018 باشه (الان «{}»).",
                node.ambient_color.trim()
            ),
            format!("invalid ambient color {:?}", node.ambient_color),
        ));
    }
    if !(0.0..=1.0).contains(&node.ambient_light) {
        out.push(dissue(
            "numeric.dimension_ambient_light",
            "ambientLight",
            "نور محیطی باید بین ۰ تا ۱ باشه (۰ تاریک، ۱ روشن).",
            format!("ambient light {} outside 0..=1", node.ambient_light),
        ));
    }
    if !(0.1..=16.0).contains(&node.coordinate_scale) {
        out.push(dissue(
            "numeric.dimension_coordinate_scale",
            "coordinateScale",
            "مقیاس مختصات باید بین ۰.۱ تا ۱۶ باشه (دنیای معمولی ۱، دوزخ ۸).",
            format!(
                "coordinate scale {} outside 0.1..=16",
                node.coordinate_scale
            ),
        ));
    }
    if !(-64..=0).contains(&node.min_y) {
        out.push(dissue(
            "numeric.dimension_min_y",
            "minY",
            "کمترین ارتفاع بعد باید بین ۱-۶۴ تا ۰ باشه.",
            format!("min y {} outside -64..=0", node.min_y),
        ));
    }
    if !(16..=384).contains(&node.height) || node.height % 16 != 0 {
        out.push(dissue(
            "numeric.dimension_height",
            "height",
            "ارتفاع بعد باید مضربی از ۱۶ و بین ۱۶ تا ۳۸۴ باشه.",
            format!("dimension height {} invalid", node.height),
        ));
    }
    if node.logical_height <= 0 || node.logical_height > node.height {
        out.push(dissue(
            "numeric.dimension_logical_height",
            "logicalHeight",
            "ارتفاع منطقی بعد باید بیشتر از صفر و از ارتفاع کل بیشتر نباشه.",
            format!(
                "logical height {} invalid for height {}",
                node.logical_height, node.height
            ),
        ));
    }
    let top = node.top_block.trim();
    if !valid_id(top) {
        out.push(dissue(
            "dimension.bad_top_block",
            "topBlock",
            format!("بلوک رویی «{top}» شناسهٔ درستی نیست؛ مثل minecraft:grass_block بنویس."),
            format!("invalid top block {:?}", node.top_block),
        ));
    } else {
        let ns = crate::ir::registry_namespace(top).unwrap_or("");
        if ns == project.meta.mod_id && !project_block_ids(project).iter().any(|b| b == top) {
            out.push(dissue(
                "reference.dimension_top_block",
                "topBlock",
                format!(
                    "بلوک «{top}» توی این پروژه ساخته نشده؛ یا از بلوک‌های خود پروژه انتخاب کن یا از minecraft: استفاده کن."
                ),
                format!("dimension top block {top:?} missing"),
            ));
        }
    }
    let portal = node.portal_block.trim();
    if !portal.is_empty() {
        let portal_ok = valid_id(portal)
            && (crate::ir::registry_namespace(portal).unwrap_or("") != project.meta.mod_id
                || project_block_ids(project).iter().any(|b| b == portal));
        if !portal_ok {
            out.push(dissue(
                "reference.dimension_portal",
                "portalBlock",
                format!(
                    "بلوک پورتال «{portal}» توی پروژه پیدا نشد؛ اول یه بلوک بساز یا گزینهٔ «بدون پورتال» رو بذار."
                ),
                format!("dimension portal block {portal:?} missing"),
            ));
        } else {
            out.push(dwarn(
                "dimension.portal_data_only",
                "portalBlock",
                format!(
                    "بلوک «{portal}» فقط به‌عنوان بلوک پورتال این بعد ثبت می‌شه؛ ساخت پورتال خودکار و تله‌پورت توی این مرحله انجام نمی‌شه و باید با دستور یا منطق سرور وصلش کنی."
                ),
                "portal block link is data-only",
            ));
        }
    } else {
        out.push(dwarn(
            "dimension.portal_not_linked",
            "portalBlock",
            "هنوز بلوک پورتالی انتخاب نکردی؛ این بعد فقط با دستور /execute in یا منطق سرور قابل دسترسیه.",
            "portal block not chosen",
        ));
    }
    if node.generator == DimensionGenerator::Noise {
        out.push(dwarn(
            "dimension.noise_heavy",
            "generator",
            "تولید زمین نویزی مثل دنیای اصلی سنگین‌تره و روی سیستم ضعیف می‌تونه بار اول کندتر لود بشه.",
            "noise generator heavier than flat",
        ));
    }
    out
}

pub fn dimension_summary(node: &DimensionNode) -> String {
    let portal = {
        let p = node.portal_block.trim();
        if p.is_empty() {
            "none".to_string()
        } else {
            p.to_string()
        }
    };
    format!(
        "{}|type:{}|skylight:{}|ceiling:{}|fixedtime:{}|scale:{}|minY:{}|height:{}|logical:{}|sky:{}|fog:{}|ambient:{}|ambientLight:{}|gen:{}|top:{}|portal:{}",
        node.id,
        dimension_type_id(node),
        node.has_skylight,
        node.has_ceiling,
        node.has_fixed_time,
        trim_float(node.coordinate_scale),
        node.min_y,
        node.height,
        node.logical_height,
        node.sky_color.trim(),
        node.fog_color.trim(),
        node.ambient_color.trim(),
        format_args!("{:.2}", node.ambient_light),
        node.generator.as_str(),
        node.top_block.trim(),
        portal
    )
}

fn trim_float(v: f64) -> String {
    if (v - v.round()).abs() < 1e-4 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{:.2}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn generator_label_fa(generator: DimensionGenerator) -> &'static str {
    match generator {
        DimensionGenerator::Flat => "زمین تخت (سریع و سبک)",
        DimensionGenerator::Noise => "زمین نویزی (شبیه دنیای اصلی)",
    }
}

pub fn dimension_type_json_value(node: &DimensionNode) -> serde_json::Value {
    let mut attributes = serde_json::Map::new();
    attributes.insert(
        "minecraft:gameplay/bed_rule".into(),
        serde_json::json!({
            "can_set_spawn": if node.has_ceiling { "never" } else { "when_dark" },
            "can_sleep": if node.has_ceiling { "never" } else { "when_dark" }
        }),
    );
    attributes.insert(
        "minecraft:gameplay/respawn_anchor_works".into(),
        serde_json::json!(!node.has_ceiling),
    );
    attributes.insert(
        "minecraft:visual/ambient_light_color".into(),
        serde_json::json!(node.ambient_color.trim()),
    );
    attributes.insert(
        "minecraft:visual/fog_color".into(),
        serde_json::json!(node.fog_color.trim()),
    );
    attributes.insert(
        "minecraft:visual/sky_color".into(),
        serde_json::json!(node.sky_color.trim()),
    );
    let mut obj = serde_json::Map::new();
    obj.insert(
        "ambient_light".into(),
        serde_json::json!(node.ambient_light),
    );
    obj.insert("attributes".into(), serde_json::Value::Object(attributes));
    obj.insert(
        "coordinate_scale".into(),
        serde_json::json!(node.coordinate_scale),
    );
    if !node.has_fixed_time {
        obj.insert(
            "default_clock".into(),
            serde_json::json!("minecraft:overworld"),
        );
    }
    obj.insert("has_ceiling".into(), serde_json::json!(node.has_ceiling));
    obj.insert("has_ender_dragon_fight".into(), serde_json::json!(false));
    obj.insert(
        "has_fixed_time".into(),
        serde_json::json!(node.has_fixed_time),
    );
    obj.insert("has_skylight".into(), serde_json::json!(node.has_skylight));
    obj.insert("height".into(), serde_json::json!(node.height));
    obj.insert(
        "infiniburn".into(),
        serde_json::json!("#minecraft:infiniburn_overworld"),
    );
    obj.insert(
        "logical_height".into(),
        serde_json::json!(node.logical_height),
    );
    obj.insert("min_y".into(), serde_json::json!(node.min_y));
    obj.insert(
        "monster_spawn_block_light_limit".into(),
        serde_json::json!(0),
    );
    obj.insert(
        "monster_spawn_light_level".into(),
        serde_json::json!({
            "type": "minecraft:uniform",
            "max_inclusive": 7,
            "min_inclusive": 0
        }),
    );
    obj.insert(
        "timelines".into(),
        serde_json::json!("#minecraft:in_overworld"),
    );
    serde_json::Value::Object(obj)
}

/// Data-only portal link metadata generated alongside the dimension JSON.
/// Vanilla 26.4.1 does not read portal links from JSON, so this file is an
/// honest record for tooling and server logic, never a teleport promise.
pub fn dimension_portal_link_value(node: &DimensionNode) -> serde_json::Value {
    let portal = node.portal_block.trim();
    serde_json::json!({
        "dimension": dimension_path(node),
        "portal_block": if portal.is_empty() { serde_json::Value::Null } else { serde_json::json!(portal) },
        "data_only": true,
        "note": "Portal block link metadata only; automatic portal teleport is not generated in this stage."
    })
}

pub fn dimension_json_value(node: &DimensionNode) -> serde_json::Value {
    let generator = match node.generator {
        DimensionGenerator::Flat => serde_json::json!({
            "type": "minecraft:flat",
            "settings": {
                "biome": "minecraft:plains",
                "features": false,
                "lakes": false,
                "layers": [
                    { "block": "minecraft:bedrock", "height": 1 },
                    { "block": "minecraft:stone", "height": 8 },
                    { "block": "minecraft:dirt", "height": 2 },
                    { "block": node.top_block.trim(), "height": 1 }
                ]
            }
        }),
        DimensionGenerator::Noise => serde_json::json!({
            "type": "minecraft:noise",
            "biome_source": {
                "type": "minecraft:multi_noise",
                "preset": "minecraft:overworld"
            },
            "settings": "minecraft:overworld"
        }),
    };
    serde_json::json!({
        "type": dimension_type_id(node),
        "generator": generator
    })
}

fn pretty_string(value: &serde_json::Value) -> String {
    let mut s = serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".to_string());
    s.push('\n');
    s
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct DimensionPreview {
    pub dimension_id: String,
    pub type_id: String,
    pub sky_color: String,
    pub fog_color: String,
    pub ambient_color: String,
    pub flags_label_fa: String,
    pub time_label_fa: String,
    pub portal_label_fa: String,
    pub generator_label_fa: String,
    pub advanced_note_fa: String,
    pub warnings_fa: Vec<String>,
    pub summary: String,
    pub dimension_json_preview: String,
    pub type_json_preview: String,
}

pub fn dimension_preview(project: &ModProject, node: &DimensionNode) -> DimensionPreview {
    let flags_label_fa = format!(
        "آسمان و نور خورشید: {} • سقف: {}",
        if node.has_skylight {
            "دارد"
        } else {
            "ندارد"
        },
        if node.has_ceiling {
            "دارد"
        } else {
            "ندارد"
        }
    );
    let time_label_fa = if node.has_fixed_time {
        "زمان ثابت (مثل دوزخ؛ خورشید حرکت نمی‌کنه)".to_string()
    } else {
        "چرخهٔ روز و شب عادی".to_string()
    };
    let portal_label_fa = {
        let p = node.portal_block.trim();
        if p.is_empty() {
            "بدون بلوک پورتال".to_string()
        } else {
            format!("بلوک پورتال: {p}")
        }
    };
    let warnings_fa = dimension_issues(project, node)
        .into_iter()
        .filter(|i| i.severity == "warning")
        .map(|i| i.message_fa)
        .collect();
    let advanced_note_fa = "این بعد فقط با فایل‌های دیتاپک ثبت می‌شه؛ بازی اجازه نمی‌ده تله‌پورت، قانون خواب یا ساخت پورتال رو مستقیم از JSON بسازی. بلوک پورتال فقط ثبت می‌شه.".to_string();
    DimensionPreview {
        dimension_id: dimension_path(node),
        type_id: dimension_type_id(node),
        sky_color: node.sky_color.trim().to_string(),
        fog_color: node.fog_color.trim().to_string(),
        ambient_color: node.ambient_color.trim().to_string(),
        flags_label_fa,
        time_label_fa,
        portal_label_fa,
        generator_label_fa: generator_label_fa(node.generator).to_string(),
        advanced_note_fa,
        warnings_fa,
        summary: dimension_summary(node),
        dimension_json_preview: pretty_string(&dimension_json_value(node)),
        type_json_preview: pretty_string(&dimension_type_json_value(node)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dimension_fixture_is_clean_with_honest_portal_warning() {
        let project = crate::fixture::dimension_project();
        let dim = project.dimension_by_id("firecraft:ember_realm").unwrap();
        let issues = dimension_issues(&project, dim);
        assert!(
            issues.iter().all(|i| i.severity == "warning"),
            "unexpected hard errors: {issues:?}"
        );
        assert!(
            issues
                .iter()
                .any(|i| i.code == "dimension.portal_data_only")
        );
        let preview = dimension_preview(&project, dim);
        assert_eq!(preview.dimension_id, "firecraft:ember_realm");
        assert_eq!(preview.type_id, "firecraft:ember_realm_type");
        assert!(preview.portal_label_fa.contains("firecraft:ember_block"));
        assert!(
            preview
                .dimension_json_preview
                .contains("\"type\": \"firecraft:ember_realm_type\"")
        );
        assert!(
            preview
                .dimension_json_preview
                .contains("\"type\": \"minecraft:flat\"")
        );
        assert!(preview.type_json_preview.contains("\"has_skylight\": true"));
        assert!(
            preview
                .type_json_preview
                .contains("\"minecraft:visual/sky_color\": \"#6a8cff\"")
        );
        assert!(preview.advanced_note_fa.contains("تله‌پورت"));
        assert!(preview.warnings_fa.iter().any(|w| w.contains("تله‌پورت")));
        assert_eq!(
            dimension_summary(dim),
            "firecraft:ember_realm|type:firecraft:ember_realm_type|skylight:true|ceiling:false|fixedtime:false|scale:1|minY:0|height:256|logical:256|sky:#6a8cff|fog:#b0c8ff|ambient:#101018|ambientLight:0.20|gen:flat|top:minecraft:grass_block|portal:firecraft:ember_block"
        );
    }

    #[test]
    fn dimension_issues_catch_ranges_refs_and_warnings() {
        let project = crate::fixture::dimension_project();
        let mut dim = project
            .dimension_by_id("firecraft:ember_realm")
            .unwrap()
            .clone();
        dim.sky_color = "blue".to_string();
        dim.fog_color = "#xyzxyz".to_string();
        dim.ambient_color = "#12".to_string();
        dim.ambient_light = 1.5;
        dim.coordinate_scale = 0.0;
        dim.min_y = -100;
        dim.height = 250;
        dim.logical_height = 300;
        dim.top_block = "firecraft:nope".to_string();
        dim.portal_block = "firecraft:nope".to_string();
        dim.generator = DimensionGenerator::Noise;
        let issues = dimension_issues(&project, &dim);
        let has = |code: &str| issues.iter().any(|i| i.code == code);
        assert!(has("numeric.dimension_sky_color"));
        assert!(has("numeric.dimension_fog_color"));
        assert!(has("numeric.dimension_ambient_color"));
        assert!(has("numeric.dimension_ambient_light"));
        assert!(has("numeric.dimension_coordinate_scale"));
        assert!(has("numeric.dimension_min_y"));
        assert!(has("numeric.dimension_height"));
        assert!(has("numeric.dimension_logical_height"));
        assert!(has("reference.dimension_top_block"));
        assert!(has("reference.dimension_portal"));
        assert!(has("dimension.noise_heavy"));
        dim.portal_block = String::new();
        let issues = dimension_issues(&project, &dim);
        assert!(
            issues
                .iter()
                .any(|i| i.code == "dimension.portal_not_linked")
        );
        assert!(
            !issues
                .iter()
                .any(|i| i.code == "reference.dimension_portal")
        );
    }
}
