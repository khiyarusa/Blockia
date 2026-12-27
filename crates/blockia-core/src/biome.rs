//! Stage 25 biomes: shared validation, deterministic 26.4.1 biome JSON and
//! placement summary helpers used by the Command Bus, validation engine and
//! codegen.

use serde_json::json;

use crate::ir::{
    BiomeFeature, BiomeNode, BiomeSpawnEntry, ModProject, SpawnDimension, SpawnGroup,
    registry_namespace, validate_registry_id,
};

pub const OVERWORLD_LIMIT_FA: &str = "بایوم سفارشی توی داده‌ها ثبت می‌شه، ولی Fabric API برای اضافه‌کردن بایوم تازه به نقشهٔ دنیای معمولی API پایدار نداره؛ برای همین فعلاً فقط در فهرست بایوم‌های بازی هست و خودکار توی نقشه نمیاد. برای دوزخ و پایان جای‌گذاری خودکار انجام می‌شه.";

pub struct BiomeIssue {
    pub code: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

fn issue(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> BiomeIssue {
    BiomeIssue {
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

pub fn valid_sound_id(value: &str) -> bool {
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
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '.' | '/'))
}

pub fn default_biome(
    uuid: String,
    id: String,
    name_fa: String,
    name_en: String,
    dimension: SpawnDimension,
) -> BiomeNode {
    BiomeNode {
        uuid,
        id,
        name_fa,
        name_en,
        dimension,
        temperature: 0.8,
        downfall: 0.4,
        has_precipitation: true,
        sky_color: "#78a7ff".to_string(),
        fog_color: "#c0d8ff".to_string(),
        water_color: "#3f76e4".to_string(),
        grass_color: "#79c05a".to_string(),
        foliage_color: "#59ae30".to_string(),
        music_sound: String::new(),
        music_min_delay: 12000,
        music_max_delay: 24000,
        ambient_sound: String::new(),
        placement_weight: 1.0,
        spawns: Vec::new(),
        features: Vec::new(),
    }
}

pub fn biome_issues(project: &ModProject, biome: &BiomeNode) -> Vec<BiomeIssue> {
    let mut out = Vec::new();
    if biome.name_fa.trim().is_empty() && biome.name_en.trim().is_empty() {
        out.push(issue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای بایوم بنویس.",
            "biome name fa/en both empty",
        ));
    }
    if !biome.temperature.is_finite() || !(-2.0..=2.0).contains(&biome.temperature) {
        out.push(issue(
            "numeric.biome_temperature",
            "temperature",
            "دمای بایوم باید بین ۲- تا ۲ باشه (مثل ۰٫۸).",
            format!("biome temperature {} outside -2..=2", biome.temperature),
        ));
    }
    if !biome.downfall.is_finite() || !(0.0..=1.0).contains(&biome.downfall) {
        out.push(issue(
            "numeric.biome_downfall",
            "downfall",
            "میزان بارش باید بین ۰ تا ۱ باشه (۰٪ تا ۱۰۰٪).",
            format!("biome downfall {} outside 0..=1", biome.downfall),
        ));
    }
    for (field, label, value) in [
        ("skyColor", "رنگ آسمان", &biome.sky_color),
        ("fogColor", "رنگ مه", &biome.fog_color),
        ("waterColor", "رنگ آب", &biome.water_color),
        ("grassColor", "رنگ چمن", &biome.grass_color),
        ("foliageColor", "رنگ برگ", &biome.foliage_color),
    ] {
        if !valid_hex_color(value) {
            out.push(issue(
                "numeric.biome_color",
                field,
                format!("{label} باید شبیه #78a7ff باشه (هفت رقم: # و شش رقم hex)."),
                format!("invalid biome color {value:?} for {field}"),
            ));
        }
    }
    if !biome.music_sound.trim().is_empty() && !valid_sound_id(biome.music_sound.trim()) {
        out.push(issue(
            "biome.sound_invalid",
            "musicSound",
            "صدای موسیقی بایوم باید شبیه minecraft:music.overworld.grove باشه.",
            format!("invalid biome music sound {:?}", biome.music_sound),
        ));
    }
    if !biome.ambient_sound.trim().is_empty() && !valid_sound_id(biome.ambient_sound.trim()) {
        out.push(issue(
            "biome.sound_invalid",
            "ambientSound",
            "صدای محیطی بایوم باید شبیه minecraft:ambient.cave باشه.",
            format!("invalid biome ambient sound {:?}", biome.ambient_sound),
        ));
    }
    if biome.music_min_delay < 20 || biome.music_min_delay > 72000 {
        out.push(issue(
            "numeric.biome_music_delay",
            "musicMinDelay",
            "کمترین فاصلهٔ موسیقی بین ۲۰ تا ۷۲۰۰۰ تیک باشه (۱۲۰۰۰ یعنی حدود ۱۰ دقیقه).",
            format!(
                "biome music_min_delay {} outside 20..=72000",
                biome.music_min_delay
            ),
        ));
    }
    if biome.music_max_delay < biome.music_min_delay || biome.music_max_delay > 72000 {
        out.push(issue(
            "numeric.biome_music_delay",
            "musicMaxDelay",
            "بیشترین فاصلهٔ موسیقی باید از کمترین کمتر نباشه و حداکثر ۷۲۰۰۰ تیک باشه.",
            format!("biome music_max_delay {} invalid", biome.music_max_delay),
        ));
    }
    if !biome.placement_weight.is_finite() || !(0.01..=100.0).contains(&biome.placement_weight) {
        out.push(issue(
            "numeric.biome_placement_weight",
            "placementWeight",
            "وزن جای‌گذاری باید بین ۰٫۰۱ تا ۱۰۰ باشه؛ عدد بیشتر یعنی این بایوم بیشتر توی نقشه میاد.",
            format!(
                "biome placement_weight {} outside 0.01..=100",
                biome.placement_weight
            ),
        ));
    }
    for (i, spawn) in biome.spawns.iter().enumerate() {
        if validate_registry_id(spawn.mob.trim()).is_err() {
            out.push(issue(
                "reference.biome_spawn_mob",
                format!("spawns[{i}].mob"),
                format!(
                    "شناسهٔ موجود «{}» درست نیست؛ شبیه firecraft:ember_golem یا minecraft:bat بنویس.",
                    spawn.mob
                ),
                format!("invalid biome spawn mob id {:?}", spawn.mob),
            ));
        } else if registry_namespace(spawn.mob.trim()) == Some(project.meta.mod_id.as_str())
            && project.mob_by_id(spawn.mob.trim()).is_none()
        {
            out.push(issue(
                "reference.biome_spawn_mob",
                format!("spawns[{i}].mob"),
                format!(
                    "موجود «{}» توی پروژه پیدا نشد؛ اول از «موجودها» بسازش یا از موجود خود بازی مثل minecraft:bat استفاده کن.",
                    spawn.mob
                ),
                format!("biome spawn mob {:?} missing in project", spawn.mob),
            ));
        }
        if spawn.weight < 1 || spawn.weight > 1000 {
            out.push(issue(
                "numeric.biome_spawn_weight",
                format!("spawns[{i}].weight"),
                "وزن اسپاون توی بایوم باید بین ۱ تا ۱۰۰۰ باشه.",
                format!("biome spawn weight {} outside 1..=1000", spawn.weight),
            ));
        }
        if spawn.min_count < 1 || spawn.min_count > 64 {
            out.push(issue(
                "numeric.biome_spawn_count",
                format!("spawns[{i}].minCount"),
                "حداقل تعداد گروه اسپاون باید بین ۱ تا ۶۴ باشه.",
                format!("biome spawn min_count {} outside 1..=64", spawn.min_count),
            ));
        }
        if spawn.max_count < spawn.min_count || spawn.max_count > 64 {
            out.push(issue(
                "numeric.biome_spawn_count",
                format!("spawns[{i}].maxCount"),
                "حداکثر تعداد گروه اسپاون باید از حداقل بیشتر یا مساوی و حداکثر ۶۴ باشه.",
                format!("biome spawn max_count {} invalid", spawn.max_count),
            ));
        }
    }
    for (i, feature) in biome.features.iter().enumerate() {
        if validate_registry_id(feature.id.trim()).is_err() {
            out.push(issue(
                "reference.biome_feature",
                format!("features[{i}].id"),
                format!(
                    "شناسهٔ فیچر «{}» درست نیست؛ شبیه minecraft:patch_grass_plain بنویس.",
                    feature.id
                ),
                format!("invalid biome feature id {:?}", feature.id),
            ));
        }
    }
    out
}

pub fn spawn_category_key(group: SpawnGroup) -> &'static str {
    match group {
        SpawnGroup::Monster => "monster",
        SpawnGroup::Creature => "creature",
        SpawnGroup::Ambient => "ambient",
    }
}

pub fn biome_dimension_key(dimension: SpawnDimension) -> &'static str {
    match dimension {
        SpawnDimension::Overworld => "overworld",
        SpawnDimension::Nether => "nether",
        SpawnDimension::End => "end",
    }
}

pub fn biome_placement_key(biome: &BiomeNode) -> String {
    match biome.dimension {
        SpawnDimension::End => format!("end_highlands:{:.2}", biome.placement_weight),
        SpawnDimension::Nether => "nether_climate".to_string(),
        SpawnDimension::Overworld => "registry_only".to_string(),
    }
}

pub fn biome_placement_summary(biome: &BiomeNode) -> String {
    format!(
        "{}|{}|{}|spawns:{}|features:{}",
        biome.id,
        biome_dimension_key(biome.dimension),
        biome_placement_key(biome),
        biome.spawns.len(),
        biome.features.len()
    )
}

fn spawn_entry_json(entry: &BiomeSpawnEntry) -> serde_json::Value {
    let count = if entry.min_count == entry.max_count {
        json!(entry.min_count)
    } else {
        json!({
            "type": "minecraft:uniform",
            "min_inclusive": entry.min_count,
            "max_inclusive": entry.max_count
        })
    };
    json!({
        "type": entry.mob.trim(),
        "count": count,
        "weight": entry.weight
    })
}

fn feature_slots_json(features: &[BiomeFeature]) -> Vec<serde_json::Value> {
    let mut slots: Vec<Vec<String>> = vec![Vec::new(); 11];
    for feature in features {
        slots[feature.step.index()].push(feature.id.trim().to_string());
    }
    slots.into_iter().map(|ids| json!(ids)).collect()
}

/// Deterministic pinned 26.4.1 biome JSON (top-level attributes/effects/features
/// schema verified against vanilla data formats; no Mojang data bundled).
pub fn biome_json(biome: &BiomeNode) -> serde_json::Value {
    let mut categories: std::collections::BTreeMap<&'static str, Vec<serde_json::Value>> =
        std::collections::BTreeMap::new();
    for entry in &biome.spawns {
        categories
            .entry(spawn_category_key(entry.group))
            .or_default()
            .push(spawn_entry_json(entry));
    }
    let mut spawns_by_category = serde_json::Map::new();
    for (key, list) in categories {
        spawns_by_category.insert(key.to_string(), json!(list));
    }
    let mut attributes = serde_json::Map::new();
    attributes.insert(
        "minecraft:gameplay/natural_mob_spawns".to_string(),
        json!({
            "modifier": "overlay",
            "argument": {
                "spawn_costs": {},
                "spawns_by_category": spawns_by_category
            }
        }),
    );
    attributes.insert(
        "minecraft:visual/sky_color".to_string(),
        json!(biome.sky_color.trim()),
    );
    attributes.insert(
        "minecraft:visual/fog_color".to_string(),
        json!(biome.fog_color.trim()),
    );
    if !biome.music_sound.trim().is_empty() {
        attributes.insert(
            "minecraft:audio/background_music".to_string(),
            json!({
                "default": {
                    "sound": biome.music_sound.trim(),
                    "min_delay": biome.music_min_delay,
                    "max_delay": biome.music_max_delay
                }
            }),
        );
    }
    if !biome.ambient_sound.trim().is_empty() {
        attributes.insert(
            "minecraft:audio/ambient_sounds".to_string(),
            json!({ "loop": biome.ambient_sound.trim() }),
        );
    }
    json!({
        "attributes": attributes,
        "carvers": [],
        "downfall": biome.downfall,
        "effects": {
            "water_color": biome.water_color.trim(),
            "grass_color": biome.grass_color.trim(),
            "foliage_color": biome.foliage_color.trim()
        },
        "features": feature_slots_json(&biome.features),
        "has_precipitation": biome.has_precipitation,
        "temperature": biome.temperature
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn biome_json_has_pinned_schema_and_is_deterministic() {
        let project = crate::fixture::biome_project();
        let biome = project.biomes()[0].clone();
        let a = biome_json(&biome);
        let b = biome_json(&biome);
        assert_eq!(a, b);
        assert_eq!(a["has_precipitation"], json!(true));
        assert!(a["attributes"]["minecraft:visual/sky_color"].is_string());
        assert!(
            a["attributes"]["minecraft:audio/background_music"]["default"]["sound"].is_string()
        );
        assert_eq!(a["features"].as_array().unwrap().len(), 11);
        assert!(a["effects"]["water_color"].is_string());
        let summary = biome_placement_summary(&biome);
        assert!(
            summary.contains("firecraft:ember_grove|end|end_highlands:4.00|spawns:1|features:1")
        );
        assert!(valid_hex_color("#ffb36b"));
        assert!(!valid_hex_color("#ffb36"));
        assert!(!valid_hex_color("red"));
    }

    #[test]
    fn biome_issues_report_exact_fields_in_persian() {
        let mut project = crate::fixture::biome_project();
        let uuid = project.biomes()[0].uuid.clone();
        let mut biome = project.biome(&uuid).unwrap().clone();
        biome.temperature = 9.0;
        biome.downfall = 2.0;
        biome.sky_color = "blue".to_string();
        biome.music_sound = "bad".to_string();
        biome.music_min_delay = 10;
        biome.music_max_delay = 0;
        biome.placement_weight = 0.0;
        biome.spawns = vec![BiomeSpawnEntry {
            mob: "firecraft:missing_mob".to_string(),
            group: SpawnGroup::Monster,
            weight: 0,
            min_count: 0,
            max_count: 99,
        }];
        biome.features = vec![BiomeFeature {
            step: crate::ir::BiomeFeatureStep::VegetalDecoration,
            id: "BAD FEATURE".to_string(),
        }];
        let issues = biome_issues(&project, &biome);
        let has = |code: &str, field: &str| {
            issues
                .iter()
                .any(|i| i.code == code && i.field == field && i.message_fa.contains(' '))
        };
        assert!(has("numeric.biome_temperature", "temperature"));
        assert!(has("numeric.biome_downfall", "downfall"));
        assert!(has("numeric.biome_color", "skyColor"));
        assert!(has("biome.sound_invalid", "musicSound"));
        assert!(has("numeric.biome_music_delay", "musicMinDelay"));
        assert!(has("numeric.biome_music_delay", "musicMaxDelay"));
        assert!(has("numeric.biome_placement_weight", "placementWeight"));
        assert!(has("reference.biome_spawn_mob", "spawns[0].mob"));
        assert!(has("numeric.biome_spawn_weight", "spawns[0].weight"));
        assert!(has("numeric.biome_spawn_count", "spawns[0].minCount"));
        assert!(has("numeric.biome_spawn_count", "spawns[0].maxCount"));
        assert!(has("reference.biome_feature", "features[0].id"));
        project.nodes.remove(&uuid);
    }
}
