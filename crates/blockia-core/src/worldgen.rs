//! Stage 26 worldgen: features (ore/tree/flower) and structures (template
//! editor, jigsaw placement, chest loot) shared validation, pinned 26.4.1 JSON
//! and gzip NBT template writer.

use std::collections::BTreeMap;

use serde_json::json;

use crate::ir::{
    FeatureKind, FeatureNode, ModProject, SpawnDimension, StructureNode, registry_namespace,
    validate_registry_id,
};

pub const DATA_VERSION: i32 = 5141;

pub struct WorldgenIssue {
    pub code: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

fn wissue(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> WorldgenIssue {
    WorldgenIssue {
        code,
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

pub fn default_feature(
    uuid: String,
    id: String,
    name_fa: String,
    name_en: String,
    kind: FeatureKind,
) -> FeatureNode {
    let (block, replace, leaf_block, veins, size) = match kind {
        FeatureKind::Ore => (
            "minecraft:iron_ore".to_string(),
            "minecraft:stone".to_string(),
            String::new(),
            3,
            5,
        ),
        FeatureKind::Tree => (
            "minecraft:oak_log".to_string(),
            String::new(),
            "minecraft:oak_leaves".to_string(),
            1,
            5,
        ),
        FeatureKind::Flower => (
            "minecraft:poppy".to_string(),
            String::new(),
            String::new(),
            8,
            1,
        ),
    };
    FeatureNode {
        uuid,
        id,
        name_fa,
        name_en,
        feature_kind: kind,
        block,
        replace,
        leaf_block,
        min_y: 0,
        max_y: 48,
        veins_per_chunk: veins,
        vein_size: size,
        discard_chance: 0.0,
        tree_height: 4,
        target_biomes: vec!["#minecraft:is_overworld".to_string()],
        dimension: SpawnDimension::Overworld,
    }
}

pub fn default_structure(
    uuid: String,
    id: String,
    name_fa: String,
    name_en: String,
    dimension: SpawnDimension,
) -> StructureNode {
    StructureNode {
        uuid,
        id,
        name_fa,
        name_en,
        dimension,
        biomes: vec!["#minecraft:is_overworld".to_string()],
        spacing: 32,
        separation: 8,
        salt: 1234567,
        size: 1,
        loot_table: String::new(),
        blocks: vec![crate::ir::StructureBlock {
            block: "minecraft:stone_bricks".to_string(),
            x: 0,
            y: 0,
            z: 0,
        }],
    }
}

fn valid_biome_id(value: &str) -> bool {
    let v = value.trim();
    if v.is_empty() {
        return false;
    }
    let body = v.strip_prefix('#').unwrap_or(v);
    match body.split_once(':') {
        Some((ns, path)) => {
            !ns.is_empty()
                && !path.is_empty()
                && ns
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                && path
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '/')
        }
        None => false,
    }
}

fn block_ref_ok(value: &str) -> bool {
    validate_registry_id(value.trim()).is_ok()
}

fn custom_block_missing(project: &ModProject, id: &str) -> bool {
    registry_namespace(id.trim()) == Some(project.meta.mod_id.as_str())
        && project.block_by_id(id.trim()).is_none()
}

fn block_has_props(project: &ModProject, id: &str) -> bool {
    project
        .block_by_id(id.trim())
        .map(|b| !b.blockstate_props.is_empty())
        .unwrap_or(false)
}

pub fn feature_issues(project: &ModProject, feature: &FeatureNode) -> Vec<WorldgenIssue> {
    let mut out = Vec::new();
    if feature.name_fa.trim().is_empty() && feature.name_en.trim().is_empty() {
        out.push(wissue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای فیچر بنویس.",
            "feature name fa/en both empty",
        ));
    }
    if !block_ref_ok(&feature.block) {
        out.push(wissue(
            "reference.feature_block",
            "block",
            "شناسهٔ بلوک هدف درست نیست؛ شبیه firecraft:ember_block یا minecraft:oak_log بنویس.",
            format!("invalid feature block {:?}", feature.block),
        ));
    } else if custom_block_missing(project, &feature.block) {
        out.push(wissue(
            "reference.feature_block",
            "block",
            format!(
                "بلوک «{}» توی پروژه پیدا نشد؛ اول از «شیءها» بسازش یا از بلوک خود بازی استفاده کن.",
                feature.block
            ),
            format!("feature block {:?} missing in project", feature.block),
        ));
    }
    match feature.feature_kind {
        FeatureKind::Ore => {
            if !block_ref_ok(&feature.replace) {
                out.push(wissue(
                    "reference.feature_replace",
                    "replace",
                    "بلوکی که سنگ معدن جاش رو می‌گیره درست نیست؛ شبیه minecraft:stone یا minecraft:deepslate بنویس.",
                    format!("invalid feature replace {:?}", feature.replace),
                ));
            } else if !feature.block.trim().is_empty()
                && feature.replace.trim() == feature.block.trim()
            {
                out.push(wissue(
                    "feature.replace_same",
                    "replace",
                    "بلوک سنگ معدن با بلوکی که قراره جاش رو بگیره یکی‌ست؛ بلوک سنگ معدن باید با سنگ میزبان فرق کنه.",
                    "feature block equals replace host",
                ));
            }
            if !(-64..=320).contains(&feature.min_y) || !(-64..=320).contains(&feature.max_y) {
                out.push(wissue(
                    "numeric.feature_depth",
                    if !(-64..=320).contains(&feature.min_y) {
                        "minY"
                    } else {
                        "maxY"
                    },
                    "عمق اسپاون باید بین ۶۴- تا ۳۲۰ باشه (ارتفاع‌های دنیای ماینکرفت).",
                    format!(
                        "feature depth {}..{} outside -64..=320",
                        feature.min_y, feature.max_y
                    ),
                ));
            } else if feature.max_y < feature.min_y {
                out.push(wissue(
                    "numeric.feature_depth",
                    "maxY",
                    "بیشترین عمق باید از کمترین عمق کمتر نباشه.",
                    format!("feature max_y {} < min_y {}", feature.max_y, feature.min_y),
                ));
            }
            if feature.veins_per_chunk < 1 || feature.veins_per_chunk > 64 {
                out.push(wissue(
                    "numeric.feature_veins",
                    "veinsPerChunk",
                    "تعداد رگه در هر چانک باید بین ۱ تا ۶۴ باشه؛ عدد زیاد باعث سیل سنگ معدن می‌شه.",
                    format!(
                        "ore veins_per_chunk {} outside 1..=64",
                        feature.veins_per_chunk
                    ),
                ));
            }
            if feature.vein_size < 1 || feature.vein_size > 64 {
                out.push(wissue(
                    "numeric.feature_size",
                    "veinSize",
                    "اندازهٔ هر رگه باید بین ۱ تا ۶۴ بلوک باشه.",
                    format!("ore vein_size {} outside 1..=64", feature.vein_size),
                ));
            }
            if !feature.discard_chance.is_finite() || !(0.0..=1.0).contains(&feature.discard_chance)
            {
                out.push(wissue(
                    "numeric.feature_discard",
                    "discardChance",
                    "احتمال حذف رگهٔ در معرض هوا باید بین ۰ تا ۱ باشه (۰٪ تا ۱۰۰٪).",
                    format!(
                        "ore discard_chance {} outside 0..=1",
                        feature.discard_chance
                    ),
                ));
            }
        }
        FeatureKind::Tree => {
            if !block_ref_ok(&feature.leaf_block) {
                out.push(wissue(
                    "reference.feature_block",
                    "leafBlock",
                    "شناسهٔ بلوک برگ درست نیست؛ شبیه firecraft:ember_leaves یا minecraft:oak_leaves بنویس.",
                    format!("invalid feature leaf_block {:?}", feature.leaf_block),
                ));
            } else if custom_block_missing(project, &feature.leaf_block) {
                out.push(wissue(
                    "reference.feature_block",
                    "leafBlock",
                    format!(
                        "بلوک برگ «{}» توی پروژه پیدا نشد؛ اول بسازش یا از بلوک خود بازی استفاده کن.",
                        feature.leaf_block
                    ),
                    format!("feature leaf_block {:?} missing in project", feature.leaf_block),
                ));
            }
            if block_has_props(project, &feature.block) {
                out.push(wissue(
                    "feature.block_props",
                    "block",
                    "بلوک تنهٔ درخت نباید حالت خاص (مثل محور یا جهت) داشته باشه؛ یه مکعب ساده انتخاب کن.",
                    "tree trunk block has blockstate properties",
                ));
            }
            if block_has_props(project, &feature.leaf_block) {
                out.push(wissue(
                    "feature.block_props",
                    "leafBlock",
                    "بلوک برگ نباید حالت خاص (مثل فاصله یا آب‌گرفتگی) داشته باشه؛ یه مکعب ساده انتخاب کن.",
                    "tree leaf block has blockstate properties",
                ));
            }
            if feature.tree_height < 2 || feature.tree_height > 16 {
                out.push(wissue(
                    "numeric.feature_tree_height",
                    "treeHeight",
                    "ارتفاع تنهٔ درخت باید بین ۲ تا ۱۶ بلوک باشه.",
                    format!("tree_height {} outside 2..=16", feature.tree_height),
                ));
            }
            if feature.veins_per_chunk < 1 || feature.veins_per_chunk > 16 {
                out.push(wissue(
                    "numeric.feature_veins",
                    "veinsPerChunk",
                    "تعداد درخت در هر چانک باید بین ۱ تا ۱۶ باشه تا جنگل بیش از حد شلوغ نشه.",
                    format!("tree count {} outside 1..=16", feature.veins_per_chunk),
                ));
            }
        }
        FeatureKind::Flower => {
            if feature.veins_per_chunk < 1 || feature.veins_per_chunk > 64 {
                out.push(wissue(
                    "numeric.feature_veins",
                    "veinsPerChunk",
                    "تعداد گل در هر چانک باید بین ۱ تا ۶۴ باشه.",
                    format!("flower count {} outside 1..=64", feature.veins_per_chunk),
                ));
            }
        }
    }
    if feature.target_biomes.is_empty() {
        out.push(wissue(
            "feature.target_biomes_empty",
            "targetBiomes",
            "حداقل یه بایوم انتخاب کن تا فیچر توی دنیا پیدا بشه (مثل #minecraft:is_overworld).",
            "feature target biome list empty",
        ));
    }
    for (i, biome) in feature.target_biomes.iter().enumerate() {
        if !valid_biome_id(biome) {
            out.push(wissue(
                "reference.target_biome",
                format!("targetBiomes[{i}]"),
                format!("بایوم «{biome}» درست نیست؛ شبیه minecraft:plains یا #minecraft:is_overworld بنویس."),
                format!("invalid feature target biome {biome:?}"),
            ));
        }
    }
    out
}

pub fn structure_issues(project: &ModProject, structure: &StructureNode) -> Vec<WorldgenIssue> {
    let mut out = Vec::new();
    if structure.name_fa.trim().is_empty() && structure.name_en.trim().is_empty() {
        out.push(wissue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای سازه بنویس.",
            "structure name fa/en both empty",
        ));
    }
    if structure.biomes.is_empty() {
        out.push(wissue(
            "structure.biomes_empty",
            "biomes",
            "حداقل یه بایوم برای ظاهر شدن سازه انتخاب کن (مثل #minecraft:is_overworld).",
            "structure biome list empty",
        ));
    }
    for (i, biome) in structure.biomes.iter().enumerate() {
        if !valid_biome_id(biome) {
            out.push(wissue(
                "reference.structure_biome",
                format!("biomes[{i}]"),
                format!("بایوم «{biome}» درست نیست؛ شبیه minecraft:plains یا #minecraft:is_overworld بنویس."),
                format!("invalid structure biome {biome:?}"),
            ));
        }
    }
    if structure.spacing < 1 || structure.spacing > 4096 {
        out.push(wissue(
            "numeric.structure_spacing",
            "spacing",
            "فاصلهٔ بین سازه‌ها (به چانک) باید بین ۱ تا ۴۰۹۶ باشه؛ ۳۲ یعنی حدود هر ۵۱۲ بلوک.",
            format!("structure spacing {} outside 1..=4096", structure.spacing),
        ));
    }
    if structure.separation >= structure.spacing {
        out.push(wissue(
            "numeric.structure_separation",
            "separation",
            "فاصلهٔ جداکننده باید کمتر از فاصلهٔ اصلی باشه (مثلاً ۸ برای فاصلهٔ ۳۲).",
            format!(
                "structure separation {} >= spacing {}",
                structure.separation, structure.spacing
            ),
        ));
    }
    if structure.salt > i32::MAX as u32 {
        out.push(wissue(
            "numeric.structure_salt",
            "salt",
            "عدد تصادفی نمک باید بین ۰ تا ۲۱۴۷۴۸۳۶۴۷ باشه.",
            format!("structure salt {} outside i32::MAX", structure.salt),
        ));
    }
    if structure.size < 1 || structure.size > 7 {
        out.push(wissue(
            "numeric.structure_size",
            "size",
            "عمق جیگسا (اندازهٔ سازه) باید بین ۱ تا ۷ باشه؛ برای یه سازهٔ ساده ۱ کافیه.",
            format!("structure jigsaw size {} outside 1..=7", structure.size),
        ));
    }
    if !structure.loot_table.trim().is_empty() && !block_ref_ok(&structure.loot_table) {
        out.push(wissue(
            "reference.structure_loot",
            "lootTable",
            "شناسهٔ جدول لوت صندوق درست نیست؛ شبیه minecraft:chests/simple_dungeon یا firecraft:ember_ruin_chest بنویس.",
            format!("invalid structure loot table {:?}", structure.loot_table),
        ));
    }
    if structure.blocks.is_empty() {
        out.push(wissue(
            "structure.blocks_empty",
            "blocks",
            "قالب سازه خالیه؛ حداقل یه بلوک اضافه کن تا سازه ساخته بشه.",
            "structure template blocks empty",
        ));
    }
    if structure.blocks.len() > 256 {
        out.push(wissue(
            "structure.blocks_many",
            "blocks",
            "قالب سازه حداکثر ۲۵۶ بلوک می‌تونه داشته باشه؛ برای سازه‌های بزرگ‌تر فعلاً چند سازهٔ کوچک بساز.",
            format!("structure has {} blocks (>256)", structure.blocks.len()),
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    for (i, block) in structure.blocks.iter().enumerate() {
        if !block_ref_ok(&block.block) {
            out.push(wissue(
                "reference.structure_block",
                format!("blocks[{i}].block"),
                format!(
                    "بلوک «{}» توی قالب سازه شناسهٔ درستی نداره؛ شبیه firecraft:ember_block بنویس.",
                    block.block
                ),
                format!("invalid structure block {:?}", block.block),
            ));
        } else if custom_block_missing(project, &block.block) {
            out.push(wissue(
                "reference.structure_block",
                format!("blocks[{i}].block"),
                format!(
                    "بلوک «{}» توی پروژه پیدا نشد؛ اول از «شیءها» بسازش.",
                    block.block
                ),
                format!("structure block {:?} missing in project", block.block),
            ));
        }
        for (axis, value) in [("x", block.x), ("y", block.y), ("z", block.z)] {
            if value > 15 {
                out.push(wissue(
                    "numeric.structure_coord",
                    format!("blocks[{i}].{axis}"),
                    "مختصات بلوک توی قالب سازه باید بین ۰ تا ۱۵ باشه (قالب ۱۶×۱۶×۱۶).",
                    format!("structure block {axis}={value} > 15"),
                ));
            }
        }
        if !seen.insert((block.x, block.y, block.z)) {
            out.push(wissue(
                "structure.block_duplicate",
                format!("blocks[{i}].pos"),
                "این مختصات قبلاً توی قالب سازه استفاده شده؛ دو بلوک نمی‌تونن سر یه جا باشن.",
                format!(
                    "duplicate structure block at ({},{},{})",
                    block.x, block.y, block.z
                ),
            ));
        }
    }
    out
}

fn tree_state_provider(block: &str) -> serde_json::Value {
    let id = block.trim();
    if id.starts_with("minecraft:")
        && (id.ends_with("_log")
            || id.ends_with("_wood")
            || id.ends_with("_stem")
            || id.ends_with("_hyphae"))
    {
        json!({ "id": id, "properties": { "axis": "y" } })
    } else if id.starts_with("minecraft:") && id.ends_with("_leaves") {
        json!({ "id": id, "properties": { "distance": "7", "persistent": "false", "waterlogged": "false" } })
    } else {
        json!({ "id": id })
    }
}

pub fn feature_configured_json(feature: &FeatureNode) -> serde_json::Value {
    match feature.feature_kind {
        FeatureKind::Ore => json!({
            "type": "minecraft:ore",
            "discard_chance_on_air_exposure": feature.discard_chance,
            "size": feature.vein_size,
            "targets": [{
                "state": feature.block.trim(),
                "target": {
                    "block": feature.replace.trim(),
                    "predicate_type": "minecraft:block_match"
                }
            }]
        }),
        FeatureKind::Tree => json!({
            "type": "minecraft:tree",
            "below_trunk_provider": "minecraft:soil_beneath_tree",
            "decorators": [],
            "foliage_placer": {
                "type": "minecraft:blob_foliage_placer",
                "height": 3,
                "offset": 0,
                "radius": 2
            },
            "foliage_provider": tree_state_provider(&feature.leaf_block),
            "ignore_vines": true,
            "minimum_size": { "type": "minecraft:two_layers_feature_size" },
            "trunk_placer": {
                "type": "minecraft:straight_trunk_placer",
                "base_height": feature.tree_height,
                "height_rand_a": 1,
                "height_rand_b": 0
            },
            "trunk_provider": tree_state_provider(&feature.block)
        }),
        FeatureKind::Flower => json!({
            "type": "minecraft:simple_block",
            "to_place": { "id": feature.block.trim() }
        }),
    }
}

pub fn feature_placed_json(feature: &FeatureNode, mod_id: &str) -> serde_json::Value {
    let path = crate::ir::registry_path(&feature.id).unwrap_or(&feature.id);
    let placement = match feature.feature_kind {
        FeatureKind::Ore => json!([
            { "type": "minecraft:count", "count": feature.veins_per_chunk },
            { "type": "minecraft:in_square" },
            {
                "type": "minecraft:height_range",
                "height": {
                    "type": "minecraft:uniform",
                    "min_inclusive": { "absolute": feature.min_y },
                    "max_inclusive": { "absolute": feature.max_y }
                }
            },
            { "type": "minecraft:biome" }
        ]),
        FeatureKind::Tree | FeatureKind::Flower => json!([
            { "type": "minecraft:count", "count": feature.veins_per_chunk },
            { "type": "minecraft:in_square" },
            { "type": "minecraft:heightmap", "heightmap": "MOTION_BLOCKING" },
            { "type": "minecraft:biome" }
        ]),
    };
    json!({
        "feature": format!("{mod_id}:{path}"),
        "placement": placement
    })
}

pub fn feature_summary(feature: &FeatureNode) -> String {
    let (effective, _) =
        crate::spawn::split_biomes_for_dimension(&feature.target_biomes, feature.dimension);
    let kind = match feature.feature_kind {
        FeatureKind::Ore => "ore",
        FeatureKind::Tree => "tree",
        FeatureKind::Flower => "flower",
    };
    let dimension = crate::biome::biome_dimension_key(feature.dimension);
    match feature.feature_kind {
        FeatureKind::Ore => format!(
            "{}|{}|block:{}|replace:{}|y:{}..{}|veins:{}|size:{}|discard:{:.2}|biomes:{}|{}",
            feature.id,
            kind,
            feature.block.trim(),
            feature.replace.trim(),
            feature.min_y,
            feature.max_y,
            feature.veins_per_chunk,
            feature.vein_size,
            feature.discard_chance,
            effective.join("+"),
            dimension
        ),
        FeatureKind::Tree => format!(
            "{}|{}|block:{}|leaves:{}|height:{}|count:{}|biomes:{}|{}",
            feature.id,
            kind,
            feature.block.trim(),
            feature.leaf_block.trim(),
            feature.tree_height,
            feature.veins_per_chunk,
            effective.join("+"),
            dimension
        ),
        FeatureKind::Flower => format!(
            "{}|{}|block:{}|count:{}|biomes:{}|{}",
            feature.id,
            kind,
            feature.block.trim(),
            feature.veins_per_chunk,
            effective.join("+"),
            dimension
        ),
    }
}

pub fn structure_summary(structure: &StructureNode) -> String {
    let (effective, _) =
        crate::spawn::split_biomes_for_dimension(&structure.biomes, structure.dimension);
    let size = structure.template_size();
    format!(
        "{}|structure|spacing:{}|separation:{}|salt:{}|size:{}|template:{}x{}x{}|blocks:{}|loot:{}|biomes:{}|{}",
        structure.id,
        structure.spacing,
        structure.separation,
        structure.salt,
        structure.size,
        size[0],
        size[1],
        size[2],
        structure.blocks.len(),
        if structure.loot_table.trim().is_empty() {
            "none"
        } else {
            structure.loot_table.trim()
        },
        effective.join("+"),
        crate::biome::biome_dimension_key(structure.dimension)
    )
}

pub fn structure_json_files(structure: &StructureNode, mod_id: &str) -> BTreeMap<String, Vec<u8>> {
    let path = crate::ir::registry_path(&structure.id).unwrap_or(&structure.id);
    let mut files = BTreeMap::new();
    let structure_json = json!({
        "type": "minecraft:jigsaw",
        "biomes": format!("#{mod_id}:has_structure/{path}"),
        "max_distance_from_center": 80,
        "project_start_to_heightmap": "WORLD_SURFACE_WG",
        "size": structure.size,
        "spawn_overrides": {},
        "start_height": { "absolute": 0 },
        "start_pool": format!("{mod_id}:{path}/start"),
        "step": "surface_structures",
        "terrain_adaptation": "beard_thin",
        "use_expansion_hack": false
    });
    files.insert(
        format!("data/{mod_id}/worldgen/structure/{path}.json"),
        pretty(&structure_json),
    );
    let set_json = json!({
        "placement": {
            "type": "minecraft:random_spread",
            "salt": structure.salt,
            "separation": structure.separation,
            "spacing": structure.spacing
        },
        "structures": [{
            "structure": format!("{mod_id}:{path}"),
            "weight": 1
        }]
    });
    files.insert(
        format!("data/{mod_id}/worldgen/structure_set/{path}.json"),
        pretty(&set_json),
    );
    let pool_json = json!({
        "elements": [{
            "weight": 1,
            "element": {
                "element_type": "minecraft:single_pool_element",
                "location": format!("{mod_id}:{path}"),
                "processors": "minecraft:empty",
                "projection": "rigid"
            }
        }],
        "fallback": "minecraft:empty"
    });
    files.insert(
        format!("data/{mod_id}/worldgen/template_pool/{path}/start.json"),
        pretty(&pool_json),
    );
    let tag_json = json!({
        "replace": false,
        "values": structure.biomes
    });
    files.insert(
        format!("data/{mod_id}/tags/worldgen/biome/has_structure/{path}.json"),
        pretty(&tag_json),
    );
    files.insert(
        format!("data/{mod_id}/structure/{path}.nbt"),
        structure_nbt_gzip(structure),
    );
    files
}

fn pretty(value: &serde_json::Value) -> Vec<u8> {
    let mut s = serde_json::to_string_pretty(value).unwrap_or_default();
    s.push('\n');
    s.into_bytes()
}

// --- Minimal NBT + gzip (stored deflate blocks) writer -------------------

struct Nbt {
    out: Vec<u8>,
}

impl Nbt {
    fn new() -> Self {
        Self { out: Vec::new() }
    }
    fn u8(&mut self, v: u8) {
        self.out.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.out.extend_from_slice(&v.to_be_bytes());
    }
    fn i32(&mut self, v: i32) {
        self.out.extend_from_slice(&v.to_be_bytes());
    }
    fn str(&mut self, s: &str) {
        self.u16(s.len() as u16);
        self.out.extend_from_slice(s.as_bytes());
    }
    fn tag(&mut self, tag: u8, name: &str) {
        self.u8(tag);
        self.str(name);
    }
    fn int_tag(&mut self, name: &str, v: i32) {
        self.tag(3, name);
        self.i32(v);
    }
    fn string_tag(&mut self, name: &str, v: &str) {
        self.tag(8, name);
        self.str(v);
    }
    fn int_list(&mut self, name: &str, values: &[i32]) {
        self.tag(11, name);
        self.i32(values.len() as i32);
        for v in values {
            self.i32(*v);
        }
    }
}

pub fn structure_nbt_gzip(structure: &StructureNode) -> Vec<u8> {
    let size = structure.template_size();
    let mut palette: Vec<String> = structure
        .blocks
        .iter()
        .map(|b| b.block.trim().to_string())
        .collect();
    palette.sort();
    palette.dedup();
    let index_of = |block: &str| palette.iter().position(|p| p == block).unwrap_or(0) as i32;
    let mut sorted_blocks = structure.blocks.clone();
    sorted_blocks.sort_by(|a, b| (a.x, a.y, a.z, &a.block).cmp(&(b.x, b.y, b.z, &b.block)));

    let mut nbt = Nbt::new();
    nbt.u8(10);
    nbt.str("");
    nbt.int_tag("DataVersion", DATA_VERSION);
    nbt.int_list("size", &[size[0] as i32, size[1] as i32, size[2] as i32]);
    // entities: empty list of compounds
    nbt.tag(9, "entities");
    nbt.u8(10);
    nbt.i32(0);
    // blocks
    nbt.tag(9, "blocks");
    nbt.u8(10);
    nbt.i32(sorted_blocks.len() as i32);
    for block in &sorted_blocks {
        nbt.int_list("pos", &[block.x as i32, block.y as i32, block.z as i32]);
        nbt.int_tag("state", index_of(block.block.trim()));
        let is_chest = block.block.trim() == "minecraft:chest";
        if is_chest && !structure.loot_table.trim().is_empty() {
            nbt.tag(10, "nbt");
            nbt.string_tag("id", "minecraft:chest");
            nbt.string_tag("LootTable", structure.loot_table.trim());
            nbt.u8(0);
        }
        nbt.u8(0);
    }
    // palette
    nbt.tag(9, "palette");
    nbt.u8(10);
    nbt.i32(palette.len() as i32);
    for id in &palette {
        nbt.string_tag("id", id);
        nbt.u8(0);
    }
    nbt.u8(0);

    gzip_store(&nbt.out)
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

fn gzip_store(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x1f, 0x8b, 0x08, 0, 0, 0, 0, 0, 0, 0xff];
    let mut offset = 0usize;
    loop {
        let remaining = data.len() - offset;
        let chunk = remaining.min(65535);
        let final_block = offset + chunk >= data.len();
        out.push(if final_block { 0x01 } else { 0x00 });
        let len = chunk as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(&data[offset..offset + chunk]);
        offset += chunk;
        if final_block {
            break;
        }
    }
    out.extend_from_slice(&crc32(data).to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feature_and_structure_json_and_nbt_are_deterministic() {
        let project = crate::fixture::feature_project();
        let ore = project.feature_by_id("firecraft:ember_ore").unwrap();
        let configured = feature_configured_json(ore);
        assert_eq!(configured["type"], "minecraft:ore");
        assert_eq!(configured["size"], ore.vein_size);
        assert_eq!(
            configured["targets"][0]["state"],
            "firecraft:ember_ore_block"
        );
        assert_eq!(
            configured["targets"][0]["target"]["block"],
            "minecraft:stone"
        );
        let placed = feature_placed_json(ore, "firecraft");
        let height = &placed["placement"][2]["height"];
        assert_eq!(height["min_inclusive"]["absolute"], ore.min_y);
        assert_eq!(height["max_inclusive"]["absolute"], ore.max_y);
        assert_eq!(placed["placement"][0]["count"], ore.veins_per_chunk);
        let summary = feature_summary(ore);
        assert!(summary.contains(
            "firecraft:ember_ore|ore|block:firecraft:ember_ore_block|replace:minecraft:stone"
        ));
        assert!(summary.contains(&format!(
            "y:{}..{}|veins:{}|size:{}",
            ore.min_y, ore.max_y, ore.veins_per_chunk, ore.vein_size
        )));
        let structure = project.structure_by_id("firecraft:ember_ruin").unwrap();
        let files = structure_json_files(structure, "firecraft");
        assert!(files.contains_key("data/firecraft/worldgen/structure/ember_ruin.json"));
        assert!(files.contains_key("data/firecraft/worldgen/structure_set/ember_ruin.json"));
        assert!(files.contains_key("data/firecraft/worldgen/template_pool/ember_ruin/start.json"));
        assert!(
            files.contains_key("data/firecraft/tags/worldgen/biome/has_structure/ember_ruin.json")
        );
        let nbt = files
            .get("data/firecraft/structure/ember_ruin.nbt")
            .unwrap();
        assert_eq!(&nbt[..2], &[0x1f, 0x8b]);
        assert_eq!(files, structure_json_files(structure, "firecraft"));
        assert!(structure_summary(structure).contains("blocks:4"));
    }

    #[test]
    fn worldgen_issues_report_exact_persian_fields() {
        let project = crate::fixture::feature_project();
        let mut ore = project
            .feature_by_id("firecraft:ember_ore")
            .unwrap()
            .clone();
        ore.min_y = 80;
        ore.max_y = 10;
        ore.veins_per_chunk = 0;
        ore.vein_size = 0;
        ore.discard_chance = 2.0;
        ore.target_biomes = vec!["BAD BIOME".to_string()];
        let issues = feature_issues(&project, &ore);
        let has =
            |code: &str, field: &str| issues.iter().any(|i| i.code == code && i.field == field);
        assert!(has("numeric.feature_depth", "maxY"));
        assert!(has("numeric.feature_veins", "veinsPerChunk"));
        assert!(has("numeric.feature_size", "veinSize"));
        assert!(has("numeric.feature_discard", "discardChance"));
        assert!(has("reference.target_biome", "targetBiomes[0]"));

        let mut st = project
            .structure_by_id("firecraft:ember_ruin")
            .unwrap()
            .clone();
        st.spacing = 4;
        st.separation = 8;
        st.size = 9;
        st.blocks.push(crate::ir::StructureBlock {
            block: "firecraft:ember_block".to_string(),
            x: 0,
            y: 0,
            z: 0,
        });
        let issues = structure_issues(&project, &st);
        let has =
            |code: &str, field: &str| issues.iter().any(|i| i.code == code && i.field == field);
        assert!(has("numeric.structure_separation", "separation"));
        assert!(has("numeric.structure_size", "size"));
        assert!(has("structure.block_duplicate", "blocks[4].pos"));
    }
}
