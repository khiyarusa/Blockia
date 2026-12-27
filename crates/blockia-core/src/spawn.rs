//! Stage 24 spawn rules view: dimension/biome compatibility, relative weight
//! explanation and the derived spawn preview table shown in the UI.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::{MobNode, MobSpawn, ModProject, SpawnDimension, SpawnGroup, SpawnLight, SpawnTime};

pub const WEIGHT_EXPLANATION_FA: &str = "وزن یعنی شانس نسبی، نه تعداد: بین موجودهایی که هم‌گروه‌اند و توی یک بُعد اسپاون می‌شن، وزن بالاتر یعنی بیشتر پیداش می‌شه. مثلاً وزن ۸ در برابر ۴ یعنی دو برابر شانس.";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct SpawnPreviewRow {
    pub mob_uuid: String,
    pub mob_id: String,
    pub name_fa: String,
    pub name_en: String,
    pub dimension: SpawnDimension,
    pub dimension_label_fa: String,
    pub dimension_selector_java: String,
    pub group: SpawnGroup,
    pub group_label_fa: String,
    pub biomes: Vec<String>,
    pub effective_biomes: Vec<String>,
    pub ignored_biomes: Vec<String>,
    pub weight: u32,
    pub bucket_weight: u32,
    pub relative_percent: f32,
    pub min_group: u32,
    pub max_group: u32,
    pub time: SpawnTime,
    pub time_label_fa: String,
    pub light: SpawnLight,
    pub light_label_fa: String,
    pub active: bool,
    pub note_fa: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct SpawnPreview {
    pub rows: Vec<SpawnPreviewRow>,
    pub explanation_fa: String,
    pub total_entries: usize,
    pub active_entries: usize,
}

/// Classify a vanilla biome id/tag into its dimension. Unknown or custom
/// biomes return `None` so the tool never guesses about user data.
pub fn biome_dimension(biome: &str) -> Option<SpawnDimension> {
    let trimmed = biome.trim();
    let body = trimmed.strip_prefix('#').unwrap_or(trimmed);
    let (ns, path) = body.split_once(':')?;
    if ns != "minecraft" {
        return None;
    }
    let path = path.to_ascii_lowercase();
    if trimmed.starts_with('#') {
        return match path.as_str() {
            "is_nether" => Some(SpawnDimension::Nether),
            "is_end" => Some(SpawnDimension::End),
            "is_overworld" | "is_forest" | "is_taiga" | "is_jungle" | "is_savanna"
            | "is_badlands" | "is_beach" | "is_river" | "is_swamp" | "is_hill" | "is_mountain" => {
                Some(SpawnDimension::Overworld)
            }
            _ => None,
        };
    }
    match path.as_str() {
        "the_nether" | "crimson_forest" | "warped_forest" | "soulsand_valley" | "basalt_deltas" => {
            Some(SpawnDimension::Nether)
        }
        "the_end" | "end_highlands" | "end_midlands" | "end_barrens" | "small_end_islands"
        | "the_void" => Some(SpawnDimension::End),
        "plains" | "sunflower_plains" | "forest" | "flower_forest" | "birch_forest"
        | "dark_forest" | "taiga" | "desert" | "jungle" | "savanna" | "swamp"
        | "mangrove_swamp" | "beach" | "meadow" | "cherry_grove" | "snowy_plains"
        | "snowy_taiga" | "snowy_beach" | "ice_spikes" | "badlands" | "windswept_hills"
        | "stony_shore" | "river" | "frozen_river" | "ocean" | "warm_ocean" | "lukewarm_ocean"
        | "cold_ocean" | "frozen_ocean" | "deep_ocean" => Some(SpawnDimension::Overworld),
        _ => None,
    }
}

pub fn dimension_mismatch_label(biome: &str, dimension: SpawnDimension) -> Option<SpawnDimension> {
    let found = biome_dimension(biome)?;
    if found == dimension {
        None
    } else {
        Some(found)
    }
}

pub fn split_biomes_for_dimension(
    biomes: &[String],
    dimension: SpawnDimension,
) -> (Vec<String>, Vec<String>) {
    let mut effective = Vec::new();
    let mut ignored = Vec::new();
    for biome in biomes {
        let trimmed = biome.trim().to_string();
        if trimmed.is_empty() {
            continue;
        }
        match dimension_mismatch_label(&trimmed, dimension) {
            Some(_) => ignored.push(trimmed),
            None => effective.push(trimmed),
        }
    }
    (effective, ignored)
}

pub fn split_effective_biomes(spawn: &MobSpawn) -> (Vec<String>, Vec<String>) {
    split_biomes_for_dimension(&spawn.biomes, spawn.dimension)
}

pub fn mismatch_note_fa(
    spawn: &MobSpawn,
    ignored: &[String],
    effective: &[String],
) -> Option<String> {
    if ignored.is_empty() {
        return None;
    }
    let ignored_list = ignored.join("، ");
    if effective.is_empty() {
        Some(format!(
            "همهٔ بایوم‌ها ({ignored_list}) مال بُعد دیگه‌ان؛ با انتخاب «{}» پیش‌فرض توی بُعد اشتباه اسپاون نمی‌شه. بُعد اسپاون رو عوض کن تا بیاد.",
            spawn.dimension.label_fa()
        ))
    } else {
        Some(format!(
            "بایوم‌های {ignored_list} مال بُعد دیگه‌ان و توی «{}» نادیده گرفته می‌شن؛ برای اسپاون توی بُعد اشتباه پیش‌فرض بسته‌ست.",
            spawn.dimension.label_fa()
        ))
    }
}

fn bucket_key(row: &SpawnPreviewRow) -> (String, String) {
    (format!("{:?}", row.dimension), format!("{:?}", row.group))
}

pub fn spawn_preview(project: &ModProject) -> SpawnPreview {
    let mobs = project.mobs();
    let mut rows: Vec<SpawnPreviewRow> = Vec::new();
    for mob in &mobs {
        let spawn = &mob.spawn;
        let (effective, ignored) = split_effective_biomes(spawn);
        let active = !effective.is_empty();
        let note_fa = if spawn.biomes.is_empty() {
            Some("بایومی انتخاب نشده؛ فقط با تخم اسپاون یا دستور میاد.".to_string())
        } else {
            mismatch_note_fa(spawn, &ignored, &effective)
        };
        rows.push(SpawnPreviewRow {
            mob_uuid: mob.uuid.clone(),
            mob_id: mob.id.clone(),
            name_fa: mob.display_name(),
            name_en: mob.name_en.clone(),
            dimension: spawn.dimension,
            dimension_label_fa: spawn.dimension.label_fa().to_string(),
            dimension_selector_java: spawn.dimension.selector_java().to_string(),
            group: spawn.group,
            group_label_fa: spawn.group.label_fa().to_string(),
            biomes: spawn.biomes.clone(),
            effective_biomes: effective,
            ignored_biomes: ignored,
            weight: spawn.weight,
            bucket_weight: 0,
            relative_percent: 0.0,
            min_group: spawn.min_group,
            max_group: spawn.max_group,
            time: spawn.time,
            time_label_fa: spawn.time.label_fa().to_string(),
            light: spawn.light,
            light_label_fa: spawn.light.label_fa().to_string(),
            active,
            note_fa,
        });
    }
    let mut bucket_totals: BTreeMap<(String, String), u32> = BTreeMap::new();
    for row in &rows {
        if row.active {
            *bucket_totals.entry(bucket_key(row)).or_insert(0) += row.weight;
        }
    }
    for row in &mut rows {
        let total = *bucket_totals.get(&bucket_key(row)).unwrap_or(&0);
        row.bucket_weight = total;
        row.relative_percent = if row.active && total > 0 {
            (row.weight as f32 / total as f32) * 100.0
        } else {
            0.0
        };
    }
    let total_entries = rows.len();
    let active_entries = rows.iter().filter(|row| row.active).count();
    SpawnPreview {
        rows,
        explanation_fa: WEIGHT_EXPLANATION_FA.to_string(),
        total_entries,
        active_entries,
    }
}

/// Compact deterministic summary line compiled into the generated mod initializer
/// and asserted by the real headless boot test.
pub fn spawn_entry_summary(mob: &MobNode) -> String {
    let spawn = &mob.spawn;
    let (effective, _) = split_effective_biomes(spawn);
    let dimension = match spawn.dimension {
        SpawnDimension::Overworld => "overworld",
        SpawnDimension::Nether => "nether",
        SpawnDimension::End => "end",
    };
    let group = match spawn.group {
        SpawnGroup::Monster => "monster",
        SpawnGroup::Creature => "creature",
        SpawnGroup::Ambient => "ambient",
    };
    let time = match spawn.time {
        SpawnTime::Any => "any",
        SpawnTime::Day => "day",
        SpawnTime::Night => "night",
    };
    let light = match spawn.light {
        SpawnLight::Any => "any",
        SpawnLight::Bright => "bright",
        SpawnLight::Dark => "dark",
    };
    format!(
        "{}|{}|{}|{}|{}|{}-{}|{}|{}",
        mob.id,
        dimension,
        group,
        effective.join("+"),
        spawn.weight,
        spawn.min_group,
        spawn.max_group,
        time,
        light
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn biome_dimension_classification_is_conservative() {
        assert_eq!(
            biome_dimension("minecraft:the_nether"),
            Some(SpawnDimension::Nether)
        );
        assert_eq!(
            biome_dimension("#minecraft:is_nether"),
            Some(SpawnDimension::Nether)
        );
        assert_eq!(
            biome_dimension("minecraft:plains"),
            Some(SpawnDimension::Overworld)
        );
        assert_eq!(
            biome_dimension("#minecraft:is_forest"),
            Some(SpawnDimension::Overworld)
        );
        assert_eq!(
            biome_dimension("minecraft:the_end"),
            Some(SpawnDimension::End)
        );
        assert_eq!(biome_dimension("mymod:weird_biome"), None);
        assert_eq!(
            dimension_mismatch_label("minecraft:the_nether", SpawnDimension::Overworld),
            Some(SpawnDimension::Nether)
        );
        assert_eq!(
            dimension_mismatch_label("minecraft:plains", SpawnDimension::Overworld),
            None
        );
    }

    #[test]
    fn spawn_preview_computes_relative_weight_chances_and_notes() {
        let project = crate::fixture::spawn_project();
        let preview = spawn_preview(&project);
        assert_eq!(preview.total_entries, 4);
        assert_eq!(preview.active_entries, 4);
        assert!(preview.explanation_fa.contains("شانس نسبی"));
        let golem = preview
            .rows
            .iter()
            .find(|r| r.mob_id == "firecraft:ember_golem")
            .unwrap();
        let sheep = preview
            .rows
            .iter()
            .find(|r| r.mob_id == "firecraft:ember_sheep")
            .unwrap();
        let hound = preview
            .rows
            .iter()
            .find(|r| r.mob_id == "firecraft:ember_hound")
            .unwrap();
        let wraith = preview
            .rows
            .iter()
            .find(|r| r.mob_id == "firecraft:ember_wraith")
            .unwrap();
        assert_eq!(golem.bucket_weight, 8);
        assert!((golem.relative_percent - 100.0).abs() < 0.01);
        assert_eq!(sheep.bucket_weight, 10);
        assert!((sheep.relative_percent - 60.0).abs() < 0.01);
        assert_eq!(hound.bucket_weight, 10);
        assert!((hound.relative_percent - 40.0).abs() < 0.01);
        assert_eq!(wraith.bucket_weight, 10);
        assert!((wraith.relative_percent - 100.0).abs() < 0.01);
        assert!(golem.note_fa.is_none());
        assert_eq!(
            spawn_entry_summary(project.mob(&crate::fixture::fixed_mob_uuid()).unwrap()),
            "firecraft:ember_golem|overworld|monster|minecraft:plains+#minecraft:is_forest|8|1-2|night|dark"
        );
        assert_eq!(
            spawn_entry_summary(
                project
                    .mob(&crate::fixture::fixed_spawn_wraith_uuid())
                    .unwrap()
            ),
            "firecraft:ember_wraith|nether|monster|#minecraft:is_nether|10|1-2|any|dark"
        );
        // A cross-dimension biome in a mixed list is ignored by default and noted.
        let behavior = crate::fixture::behavior_project();
        let golem_behavior = spawn_preview(&behavior)
            .rows
            .into_iter()
            .find(|r| r.mob_id == "firecraft:ember_golem")
            .unwrap();
        assert_eq!(
            golem_behavior.effective_biomes,
            vec!["minecraft:plains".to_string()]
        );
        assert_eq!(
            golem_behavior.ignored_biomes,
            vec!["minecraft:the_nether".to_string()]
        );
        assert!(
            golem_behavior
                .note_fa
                .as_deref()
                .unwrap()
                .contains("نادیده")
        );
    }
}
