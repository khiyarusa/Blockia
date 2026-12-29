//! Deterministic Fabric 26.4.1 data/asset code generation (stages 07–08).
//! All JSON is built from typed IR structs with sorted keys; no timestamps.

use std::collections::{BTreeMap, BTreeSet};

use crate::ir::{
    ArmorPiece, ArmorSetNode, BlockNode, BlockShape, BlockTool, ItemNode, MobNode, ModProject,
    ModelNode, Node, RecipeNode, RecipeType, ToolTier, registry_path,
};

/// Effective block tags: custom tags + `mineable/<tool>` + tier need tag.
pub fn effective_block_tags(block: &BlockNode) -> Vec<String> {
    let mut tags: BTreeSet<String> = block
        .tags
        .iter()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty() && !t.starts_with("mineable/") && !t.starts_with("needs_"))
        .collect();
    if block.tool != BlockTool::None {
        let tool = match block.tool {
            BlockTool::Pickaxe => "pickaxe",
            BlockTool::Axe => "axe",
            BlockTool::Shovel => "shovel",
            BlockTool::Hoe => "hoe",
            BlockTool::None => unreachable!(),
        };
        tags.insert(format!("mineable/{tool}"));
        if let Some(need) = tier_need_tag(block.tool_tier) {
            tags.insert(need.to_string());
        }
    }
    tags.into_iter().collect()
}

fn tier_need_tag(tier: ToolTier) -> Option<&'static str> {
    match tier {
        ToolTier::Wood => None,
        ToolTier::Stone => Some("needs_stone_tool"),
        ToolTier::Iron => Some("needs_iron_tool"),
        ToolTier::Diamond | ToolTier::Netherite => Some("needs_diamond_tool"),
    }
}

pub fn block_path(block: &BlockNode) -> String {
    registry_path(&block.id).unwrap_or(&block.id).to_string()
}

pub fn item_path(item: &ItemNode) -> String {
    registry_path(&item.id).unwrap_or(&item.id).to_string()
}

fn texture_asset_path(
    project: &ModProject,
    texture_ref: &Option<String>,
    fallback: &str,
) -> String {
    let Some(uuid) = texture_ref else {
        return format!("{fallback}/missingno");
    };
    let Some(node) = project.nodes.get(uuid) else {
        return format!("{fallback}/missingno");
    };
    let Node::Texture(tex) = node else {
        return format!("{fallback}/missingno");
    };
    let path = registry_path(&tex.id).unwrap_or(&tex.id);
    if path.starts_with("block/") || path.starts_with("item/") {
        path.to_string()
    } else {
        format!("{fallback}/{path}")
    }
}

pub(crate) fn pretty_json(value: &serde_json::Value) -> Vec<u8> {
    let mut s = serde_json::to_string_pretty(value).unwrap_or_default();
    s.push('\n');
    s.into_bytes()
}

fn block_model_json(project: &ModProject, block: &BlockNode) -> serde_json::Value {
    let mod_id = &project.meta.mod_id;
    let tex = texture_asset_path(project, &block.texture_ref, "block");
    serde_json::json!({
        "parent": "minecraft:block/cube_all",
        "textures": {
            "all": format!("{mod_id}:{tex}")
        }
    })
}

fn textured_model(parent: &str, keys: &[&str], texture: &str) -> serde_json::Value {
    let mut textures = serde_json::Map::new();
    for key in keys {
        textures.insert((*key).to_string(), serde_json::json!(texture));
    }
    serde_json::json!({
        "parent": parent,
        "textures": serde_json::Value::Object(textures)
    })
}

fn blockstate_json(project: &ModProject, block: &BlockNode) -> serde_json::Value {
    let mod_id = &project.meta.mod_id;
    let path = block_path(block);
    let model = |suffix: &str| format!("{mod_id}:block/{path}{suffix}");
    match block.shape {
        BlockShape::Cube | BlockShape::Pane | BlockShape::Custom => serde_json::json!({
            "variants": {
                "": {
                    "model": model("")
                }
            }
        }),
        BlockShape::Slab => serde_json::json!({
            "variants": {
                "type=bottom": { "model": model("") },
                "type=top": { "model": model("_top") },
                "type=double": { "model": model("_double") }
            }
        }),
        BlockShape::Stair => {
            let mut variants = serde_json::Map::new();
            for facing in ["north", "east", "south", "west"] {
                for half in ["bottom", "top"] {
                    for shape in [
                        "straight",
                        "inner_left",
                        "inner_right",
                        "outer_left",
                        "outer_right",
                    ] {
                        let suffix = if shape.starts_with("inner") {
                            "_inner"
                        } else if shape.starts_with("outer") {
                            "_outer"
                        } else {
                            ""
                        };
                        variants.insert(
                            format!("facing={facing},half={half},shape={shape}"),
                            serde_json::json!({ "model": model(suffix) }),
                        );
                    }
                }
            }
            serde_json::json!({ "variants": serde_json::Value::Object(variants) })
        }
        BlockShape::Wall => {
            let mut parts = vec![serde_json::json!({
                "when": { "up": "true" },
                "apply": { "model": model("_post") }
            })];
            for dir in ["north", "east", "south", "west"] {
                parts.push(serde_json::json!({
                    "when": { dir: "low" },
                    "apply": { "model": model("_side") }
                }));
                parts.push(serde_json::json!({
                    "when": { dir: "tall" },
                    "apply": { "model": model("_side_tall") }
                }));
            }
            serde_json::json!({ "multipart": parts })
        }
        BlockShape::Fence => {
            let mut parts = vec![serde_json::json!({
                "apply": { "model": model("_post") }
            })];
            for dir in ["north", "east", "south", "west"] {
                parts.push(serde_json::json!({
                    "when": { dir: "true" },
                    "apply": { "model": model("_side") }
                }));
            }
            serde_json::json!({ "multipart": parts })
        }
        BlockShape::FenceGate => {
            let mut variants = serde_json::Map::new();
            for facing in ["north", "east", "south", "west"] {
                for in_wall in ["false", "true"] {
                    for open in ["false", "true"] {
                        let suffix = match (in_wall, open) {
                            ("false", "false") => "",
                            ("false", "true") => "_open",
                            ("true", "false") => "_wall",
                            _ => "_wall_open",
                        };
                        variants.insert(
                            format!("facing={facing},in_wall={in_wall},open={open}"),
                            serde_json::json!({ "model": model(suffix) }),
                        );
                    }
                }
            }
            serde_json::json!({ "variants": serde_json::Value::Object(variants) })
        }
        BlockShape::Door => {
            let mut variants = serde_json::Map::new();
            for facing in ["north", "east", "south", "west"] {
                for half in ["lower", "upper"] {
                    for hinge in ["left", "right"] {
                        for open in ["false", "true"] {
                            for powered in ["false", "true"] {
                                let suffix = if half == "lower" { "_bottom" } else { "_top" };
                                variants.insert(
                                    format!("facing={facing},half={half},hinge={hinge},open={open},powered={powered}"),
                                    serde_json::json!({ "model": model(suffix) }),
                                );
                            }
                        }
                    }
                }
            }
            serde_json::json!({ "variants": serde_json::Value::Object(variants) })
        }
        BlockShape::Trapdoor => {
            let mut variants = serde_json::Map::new();
            for facing in ["north", "east", "south", "west"] {
                for half in ["bottom", "top"] {
                    for open in ["false", "true"] {
                        for powered in ["false", "true"] {
                            for waterlogged in ["false", "true"] {
                                let suffix = if half == "top" {
                                    "_top"
                                } else if open == "true" {
                                    "_open"
                                } else {
                                    ""
                                };
                                variants.insert(
                                    format!("facing={facing},half={half},open={open},powered={powered},waterlogged={waterlogged}"),
                                    serde_json::json!({ "model": model(suffix) }),
                                );
                            }
                        }
                    }
                }
            }
            serde_json::json!({ "variants": serde_json::Value::Object(variants) })
        }
        BlockShape::Button => {
            let mut variants = serde_json::Map::new();
            for face in ["floor", "ceiling", "wall"] {
                for facing in ["north", "east", "south", "west"] {
                    for powered in ["false", "true"] {
                        let suffix = if powered == "true" { "_pressed" } else { "" };
                        variants.insert(
                            format!("face={face},facing={facing},powered={powered}"),
                            serde_json::json!({ "model": model(suffix) }),
                        );
                    }
                }
            }
            serde_json::json!({ "variants": serde_json::Value::Object(variants) })
        }
        BlockShape::PressurePlate => serde_json::json!({
            "variants": {
                "powered=false": { "model": model("") },
                "powered=true": { "model": model("_down") }
            }
        }),
    }
}

fn block_models(project: &ModProject, block: &BlockNode) -> BTreeMap<String, Vec<u8>> {
    let mod_id = &project.meta.mod_id;
    let path = block_path(block);
    let tex = format!(
        "{mod_id}:{}",
        texture_asset_path(project, &block.texture_ref, "block")
    );
    let mut models: Vec<(&str, serde_json::Value)> = Vec::new();
    match block.shape {
        BlockShape::Cube | BlockShape::Pane | BlockShape::Custom => {
            if let Some(model) = block
                .model_ref
                .as_deref()
                .and_then(|u| project.model_node(u))
            {
                models.push(("", model_json(project, model)));
            } else {
                models.push(("", block_model_json(project, block)));
            }
        }
        BlockShape::Slab => {
            models.push((
                "",
                textured_model("minecraft:block/slab", &["bottom", "top", "side"], &tex),
            ));
            models.push((
                "_top",
                textured_model("minecraft:block/slab_top", &["bottom", "top", "side"], &tex),
            ));
            models.push((
                "_double",
                textured_model("minecraft:block/cube_all", &["all"], &tex),
            ));
        }
        BlockShape::Stair => {
            models.push((
                "",
                textured_model("minecraft:block/stairs", &["bottom", "top", "side"], &tex),
            ));
            models.push((
                "_inner",
                textured_model(
                    "minecraft:block/inner_stairs",
                    &["bottom", "top", "side"],
                    &tex,
                ),
            ));
            models.push((
                "_outer",
                textured_model(
                    "minecraft:block/outer_stairs",
                    &["bottom", "top", "side"],
                    &tex,
                ),
            ));
        }
        BlockShape::Wall => {
            models.push((
                "_post",
                textured_model("minecraft:block/template_wall_post", &["wall"], &tex),
            ));
            models.push((
                "_side",
                textured_model("minecraft:block/template_wall_side", &["wall"], &tex),
            ));
            models.push((
                "_side_tall",
                textured_model("minecraft:block/template_wall_side_tall", &["wall"], &tex),
            ));
        }
        BlockShape::Fence => {
            models.push((
                "_post",
                textured_model("minecraft:block/fence_post", &["texture"], &tex),
            ));
            models.push((
                "_side",
                textured_model("minecraft:block/fence_side", &["texture"], &tex),
            ));
        }
        BlockShape::FenceGate => {
            models.push((
                "",
                textured_model("minecraft:block/template_fence_gate", &["texture"], &tex),
            ));
            models.push((
                "_open",
                textured_model(
                    "minecraft:block/template_fence_gate_open",
                    &["texture"],
                    &tex,
                ),
            ));
            models.push((
                "_wall",
                textured_model(
                    "minecraft:block/template_fence_gate_wall",
                    &["texture"],
                    &tex,
                ),
            ));
            models.push((
                "_wall_open",
                textured_model(
                    "minecraft:block/template_fence_gate_wall_open",
                    &["texture"],
                    &tex,
                ),
            ));
        }
        BlockShape::Door => {
            models.push((
                "_bottom",
                textured_model("minecraft:block/door_bottom_left", &["bottom", "top"], &tex),
            ));
            models.push((
                "_top",
                textured_model("minecraft:block/door_top_left", &["bottom", "top"], &tex),
            ));
        }
        BlockShape::Trapdoor => {
            models.push((
                "",
                textured_model(
                    "minecraft:block/template_trapdoor_bottom",
                    &["texture"],
                    &tex,
                ),
            ));
            models.push((
                "_open",
                textured_model("minecraft:block/template_trapdoor_open", &["texture"], &tex),
            ));
            models.push((
                "_top",
                textured_model("minecraft:block/template_trapdoor_top", &["texture"], &tex),
            ));
        }
        BlockShape::Button => {
            models.push((
                "",
                textured_model("minecraft:block/button", &["texture"], &tex),
            ));
            models.push((
                "_pressed",
                textured_model("minecraft:block/button_pressed", &["texture"], &tex),
            ));
            models.push((
                "_inventory",
                textured_model("minecraft:block/button_inventory", &["texture"], &tex),
            ));
        }
        BlockShape::PressurePlate => {
            models.push((
                "",
                textured_model("minecraft:block/pressure_plate_up", &["texture"], &tex),
            ));
            models.push((
                "_down",
                textured_model("minecraft:block/pressure_plate_down", &["texture"], &tex),
            ));
        }
    }
    let mut files = BTreeMap::new();
    for (suffix, value) in models {
        files.insert(
            format!("assets/{mod_id}/models/block/{path}{suffix}.json"),
            pretty_json(&value),
        );
    }
    files
}

fn loot_table_json(project: &ModProject, block: &BlockNode) -> serde_json::Value {
    let mod_id = &project.meta.mod_id;
    let path = block_path(block);
    serde_json::json!({
        "type": "minecraft:block",
        "random_sequence": format!("{mod_id}:blocks/{path}"),
        "pools": [
            {
                "rolls": 1,
                "bonus_rolls": 0,
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": block.id
                    }
                ]
            }
        ]
    })
}

fn block_item_model_json(project: &ModProject, block: &BlockNode) -> serde_json::Value {
    let mod_id = &project.meta.mod_id;
    let path = block_path(block);
    serde_json::json!({
        "parent": format!("{mod_id}:block/{path}")
    })
}

/// Files for one block: blockstate, shape-aware models, block item model,
/// self-drop loot table, and tag JSON files under the 26.x singular data folders.
pub fn block_files(project: &ModProject, block: &BlockNode) -> BTreeMap<String, Vec<u8>> {
    let mod_id = &project.meta.mod_id;
    let path = block_path(block);
    let mut files = BTreeMap::new();
    files.insert(
        format!("assets/{mod_id}/blockstates/{path}.json"),
        pretty_json(&blockstate_json(project, block)),
    );
    for (model_path, bytes) in block_models(project, block) {
        files.insert(model_path, bytes);
    }
    files.insert(
        format!("assets/{mod_id}/models/item/{path}.json"),
        pretty_json(&block_item_model_json(project, block)),
    );
    files.insert(
        format!("data/{mod_id}/loot_table/blocks/{path}.json"),
        pretty_json(&loot_table_json(project, block)),
    );
    for tag in effective_block_tags(block) {
        let (file_path, json) = tag_file_for(&tag, &block.id);
        files.insert(file_path, pretty_json(&json));
    }
    files
}

fn tag_file_for(tag: &str, block_id: &str) -> (String, serde_json::Value) {
    let json = serde_json::json!({
        "replace": false,
        "values": [block_id]
    });
    if let Some(tool) = tag.strip_prefix("mineable/") {
        return (
            format!("data/minecraft/tags/block/mineable/{tool}.json"),
            json,
        );
    }
    if tag.starts_with("needs_") {
        return (format!("data/minecraft/tags/block/{tag}.json"), json);
    }
    if let Some((ns, path)) = tag.split_once(':') {
        return (format!("data/{ns}/tags/block/{path}.json"), json);
    }
    (
        format!("data/{}/tags/block/{}.json", block_mod_hint(block_id), tag),
        json,
    )
}

fn block_mod_hint(block_id: &str) -> &str {
    block_id
        .split_once(':')
        .map(|(ns, _)| ns)
        .unwrap_or("minecraft")
}

/// Merge block-derived tags, tool repair tags and explicit TagSet nodes into
/// pinned 26.x singular tag files. `replace=true` is emitted faithfully; the
/// validation engine raises a Persian warning before export.
pub fn project_tag_files(project: &ModProject) -> BTreeMap<String, Vec<u8>> {
    let mut tags: BTreeMap<String, (bool, BTreeSet<String>)> = BTreeMap::new();
    for node in project.nodes.values() {
        if let Node::Block(block) = node {
            for tag in effective_block_tags(block) {
                let (path, _) = tag_file_for(&tag, &block.id);
                tags.entry(path)
                    .or_insert_with(|| (false, BTreeSet::new()))
                    .1
                    .insert(block.id.clone());
            }
        }
        if let Node::Item(item) = node {
            if let Some(tool) = project.tool_for_item(&item.uuid) {
                let path = format!(
                    "data/{}/tags/item/{}_repair.json",
                    project.meta.mod_id,
                    item_path(item)
                );
                tags.entry(path)
                    .or_insert_with(|| (false, BTreeSet::new()))
                    .1
                    .insert(tool.repair_ingredient.clone());
            }
        }
    }
    for set in project.tag_sets() {
        let Some((ns, path)) = set.id.split_once(':') else {
            continue;
        };
        let file = format!("data/{ns}/tags/{}/{path}.json", set.registry.folder());
        let entry = tags.entry(file).or_insert_with(|| (false, BTreeSet::new()));
        if set.replace {
            entry.0 = true;
        }
        for m in &set.members {
            entry.1.insert(m.clone());
        }
    }
    let mut result = BTreeMap::new();
    for (path, (replace, values)) in tags {
        let json = serde_json::json!({
            "replace": replace,
            "values": values.into_iter().collect::<Vec<_>>()
        });
        result.insert(path, pretty_json(&json));
    }
    result
}

/// All block files for the project with merged tags.
pub fn project_block_files(project: &ModProject) -> BTreeMap<String, Vec<u8>> {
    let mut result: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for node in project.nodes.values() {
        if let Node::Block(block) = node {
            for (path, bytes) in block_files(project, block) {
                if !path.contains("/tags/") {
                    result.insert(path, bytes);
                }
            }
            if let Some(loot_uuid) = &block.loot_ref {
                if let Some(Node::LootTable(table)) = project.nodes.get(loot_uuid) {
                    let mut value = crate::loot::loot_table_json(table, &project.meta.mod_id);
                    value["random_sequence"] = serde_json::json!(format!(
                        "{}:blocks/{}",
                        project.meta.mod_id,
                        block_path(block)
                    ));
                    result.insert(
                        format!(
                            "data/{}/loot_table/blocks/{}.json",
                            project.meta.mod_id,
                            block_path(block)
                        ),
                        pretty_json(&value),
                    );
                }
            }
        }
    }
    for (path, bytes) in project_tag_files(project) {
        result.insert(path, bytes);
    }
    result
}

/// Minimal schema check used by tests and pre-export validation: verifies
/// blockstate/model/loot JSON have the expected pinned-version shapes.
pub fn validate_block_files(files: &BTreeMap<String, Vec<u8>>, block: &BlockNode) -> Vec<String> {
    let mut issues = Vec::new();
    let mod_id = block.id.split_once(':').map(|(n, _)| n).unwrap_or("");
    let path = block_path(block);
    let cube = matches!(
        block.shape,
        BlockShape::Cube | BlockShape::Custom | BlockShape::Pane
    );
    let bs_path = format!("assets/{mod_id}/blockstates/{path}.json");
    match files
        .get(&bs_path)
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
    {
        Some(v) => {
            if cube {
                if v.pointer("/variants//model")
                    .and_then(|m| m.as_str())
                    .is_none()
                {
                    issues.push(format!("{bs_path}: missing variants[''].model"));
                }
            } else if v.get("variants").is_none() && v.get("multipart").is_none() {
                issues.push(format!(
                    "{bs_path}: non-cube blockstate needs variants or multipart"
                ));
            }
        }
        None => issues.push(format!("{bs_path}: missing or invalid JSON")),
    }
    let model_path = format!("assets/{mod_id}/models/block/{path}.json");
    if cube {
        match files
            .get(&model_path)
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
        {
            Some(v) => {
                if v.get("parent").and_then(|p| p.as_str()) != Some("minecraft:block/cube_all") {
                    issues.push(format!(
                        "{model_path}: parent must be minecraft:block/cube_all"
                    ));
                }
                if v.pointer("/textures/all")
                    .and_then(|t| t.as_str())
                    .is_none()
                {
                    issues.push(format!("{model_path}: missing textures.all"));
                }
            }
            None => issues.push(format!("{model_path}: missing or invalid JSON")),
        }
    } else {
        let has_any_model = files.keys().any(|k| {
            k.starts_with(&format!("assets/{mod_id}/models/block/{path}")) && k.ends_with(".json")
        });
        if !has_any_model {
            issues.push(format!(
                "assets/{mod_id}/models/block/{path}*.json: missing shape model"
            ));
        }
    }
    let loot_path = format!("data/{mod_id}/loot_table/blocks/{path}.json");
    match files
        .get(&loot_path)
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
    {
        Some(v) => {
            if v.get("type").and_then(|t| t.as_str()) != Some("minecraft:block") {
                issues.push(format!("{loot_path}: type must be minecraft:block"));
            }
            let drops_self = v
                .pointer("/pools/0/entries/0/name")
                .and_then(|n| n.as_str())
                == Some(block.id.as_str());
            if !drops_self {
                issues.push(format!(
                    "{loot_path}: first pool entry must drop {}",
                    block.id
                ));
            }
            if v.pointer("/pools/0/entries/0/type")
                .and_then(|t| t.as_str())
                != Some("minecraft:item")
            {
                issues.push(format!("{loot_path}: entry type must be minecraft:item"));
            }
        }
        None => issues.push(format!("{loot_path}: missing or invalid JSON")),
    }
    let item_model = format!("assets/{mod_id}/models/item/{path}.json");
    match files
        .get(&item_model)
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
    {
        Some(v) => {
            if v.get("parent").and_then(|p| p.as_str())
                != Some(format!("{mod_id}:block/{path}").as_str())
            {
                issues.push(format!("{item_model}: parent must point at block model"));
            }
        }
        None => issues.push(format!("{item_model}: missing or invalid JSON")),
    }
    issues
}

// ---------------------------------------------------------------------------
// Recipe JSON generation (stage 08)
// ---------------------------------------------------------------------------

fn recipe_result_id(project: &ModProject, recipe: &RecipeNode) -> Result<String, String> {
    let Some(result) = &recipe.result else {
        return Err(format!("{}: recipe has no result", recipe.id));
    };
    match project.nodes.get(result) {
        Some(Node::Item(i)) => Ok(i.id.clone()),
        Some(Node::Block(b)) => Ok(b.id.clone()),
        _ => Err(format!(
            "{}: recipe result {result} does not resolve",
            recipe.id
        )),
    }
}

fn grid_item_id(project: &ModProject, cell: &Option<String>) -> Result<Option<String>, String> {
    let Some(uuid) = cell else {
        return Ok(None);
    };
    match project.nodes.get(uuid) {
        Some(Node::Item(item)) => Ok(Some(item.id.clone())),
        _ => Err(format!("recipe grid ref {uuid} is not an item")),
    }
}

/// Recipe JSON in the pinned 26.x schema (singular data folder `recipe/`).
pub fn recipe_json(project: &ModProject, recipe: &RecipeNode) -> Result<serde_json::Value, String> {
    if recipe.grid.len() != 9 {
        return Err(format!("{}: recipe grid must have 9 cells", recipe.id));
    }
    let result_id = recipe_result_id(project, recipe)?;
    let result_obj = serde_json::json!({
        "count": recipe.result_count,
        "id": result_id
    });
    let group = recipe
        .group
        .as_ref()
        .map(|g| g.trim())
        .filter(|g| !g.is_empty());

    match recipe.recipe_type {
        RecipeType::Shaped => {
            let mut cells: Vec<Option<String>> = Vec::with_capacity(9);
            for cell in &recipe.grid {
                cells.push(grid_item_id(project, cell)?);
            }
            let mut min_x = 3usize;
            let mut min_y = 3usize;
            let mut max_x = 0usize;
            let mut max_y = 0usize;
            for (i, cell) in cells.iter().enumerate() {
                if cell.is_some() {
                    let x = i % 3;
                    let y = i / 3;
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
            if min_x == 3 {
                return Err(format!("{}: shaped recipe grid is empty", recipe.id));
            }
            let mut symbols: BTreeMap<String, char> = BTreeMap::new();
            let mut key = serde_json::Map::new();
            let mut pattern: Vec<String> = Vec::new();
            for y in min_y..=max_y {
                let mut row = String::new();
                for x in min_x..=max_x {
                    match &cells[y * 3 + x] {
                        Some(item_id) => {
                            let symbol = if let Some(s) = symbols.get(item_id) {
                                *s
                            } else {
                                let next = char::from(b'A' + symbols.len() as u8);
                                symbols.insert(item_id.clone(), next);
                                key.insert(next.to_string(), serde_json::json!(item_id));
                                next
                            };
                            row.push(symbol);
                        }
                        None => row.push(' '),
                    }
                }
                pattern.push(row);
            }
            let mut obj = serde_json::Map::new();
            obj.insert(
                "type".to_string(),
                serde_json::json!("minecraft:crafting_shaped"),
            );
            obj.insert("category".to_string(), serde_json::json!("misc"));
            if let Some(g) = group {
                obj.insert("group".to_string(), serde_json::json!(g));
            }
            obj.insert("key".to_string(), serde_json::Value::Object(key));
            obj.insert("pattern".to_string(), serde_json::json!(pattern));
            obj.insert("result".to_string(), result_obj);
            Ok(serde_json::Value::Object(obj))
        }
        RecipeType::Shapeless => {
            let mut ingredients = Vec::new();
            for cell in &recipe.grid {
                if let Some(id) = grid_item_id(project, cell)? {
                    ingredients.push(serde_json::json!(id));
                }
            }
            if ingredients.is_empty() {
                return Err(format!("{}: shapeless recipe grid is empty", recipe.id));
            }
            let mut obj = serde_json::Map::new();
            obj.insert(
                "type".to_string(),
                serde_json::json!("minecraft:crafting_shapeless"),
            );
            obj.insert("category".to_string(), serde_json::json!("misc"));
            if let Some(g) = group {
                obj.insert("group".to_string(), serde_json::json!(g));
            }
            obj.insert("ingredients".to_string(), serde_json::json!(ingredients));
            obj.insert("result".to_string(), result_obj);
            Ok(serde_json::Value::Object(obj))
        }
        RecipeType::Stonecutting => {
            let mut ingredient = None;
            for cell in &recipe.grid {
                if let Some(id) = grid_item_id(project, cell)? {
                    ingredient = Some(id);
                    break;
                }
            }
            let Some(id) = ingredient else {
                return Err(format!(
                    "{}: stonecutting recipe needs an ingredient",
                    recipe.id
                ));
            };
            let mut obj = serde_json::Map::new();
            obj.insert(
                "type".to_string(),
                serde_json::json!("minecraft:stonecutting"),
            );
            obj.insert("ingredient".to_string(), serde_json::json!(id));
            obj.insert("result".to_string(), result_obj);
            Ok(serde_json::Value::Object(obj))
        }
        kind => {
            let mut ingredient = None;
            for cell in &recipe.grid {
                if let Some(id) = grid_item_id(project, cell)? {
                    ingredient = Some(id);
                    break;
                }
            }
            let Some(id) = ingredient else {
                return Err(format!("{}: cooking recipe needs an ingredient", recipe.id));
            };
            let type_id = match kind {
                RecipeType::Smelting => "minecraft:smelting",
                RecipeType::Blasting => "minecraft:blasting",
                RecipeType::Smoking => "minecraft:smoking",
                _ => unreachable!(),
            };
            let cookingtime = match kind {
                RecipeType::Smelting => 200,
                _ => 100,
            };
            let mut obj = serde_json::Map::new();
            obj.insert("type".to_string(), serde_json::json!(type_id));
            obj.insert("category".to_string(), serde_json::json!("misc"));
            obj.insert("cookingtime".to_string(), serde_json::json!(cookingtime));
            obj.insert("experience".to_string(), serde_json::json!(0.1));
            obj.insert("ingredient".to_string(), serde_json::json!(id));
            obj.insert("result".to_string(), result_obj);
            Ok(serde_json::Value::Object(obj))
        }
    }
}

pub fn recipe_files(project: &ModProject) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for node in project.nodes.values() {
        if let Node::Recipe(recipe) = node {
            let path = registry_path(&recipe.id).unwrap_or(&recipe.id).to_string();
            let json = recipe_json(project, recipe)?;
            files.insert(
                format!("data/{mod_id}/recipe/{path}.json"),
                pretty_json(&json),
            );
        }
    }
    Ok(files)
}

/// Minimal schema check for generated recipe JSON before writing.
pub fn validate_recipe_files(
    files: &BTreeMap<String, Vec<u8>>,
    recipe: &RecipeNode,
) -> Vec<String> {
    let mut issues = Vec::new();
    let Some((ns, _)) = recipe.id.split_once(':') else {
        return vec![format!("{}: recipe id has no namespace", recipe.id)];
    };
    let path = registry_path(&recipe.id).unwrap_or(&recipe.id);
    let file_path = format!("data/{ns}/recipe/{path}.json");
    match files
        .get(&file_path)
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
    {
        Some(v) => {
            let kind = v.get("type").and_then(|t| t.as_str()).unwrap_or("");
            if !kind.starts_with("minecraft:") {
                issues.push(format!("{file_path}: type must be a minecraft namespace"));
            }
            if v.get("result")
                .and_then(|r| r.get("id"))
                .and_then(|id| id.as_str())
                .is_none()
            {
                issues.push(format!("{file_path}: missing result.id"));
            }
            if v.get("result")
                .and_then(|r| r.get("count"))
                .and_then(|c| c.as_u64())
                .is_none()
            {
                issues.push(format!("{file_path}: missing result.count"));
            }
            match recipe.recipe_type {
                RecipeType::Shaped => {
                    if v.get("pattern")
                        .and_then(|p| p.as_array())
                        .map(|a| a.is_empty())
                        .unwrap_or(true)
                    {
                        issues.push(format!("{file_path}: pattern must not be empty"));
                    }
                    if v.get("key")
                        .and_then(|k| k.as_object())
                        .map(|o| o.is_empty())
                        .unwrap_or(true)
                    {
                        issues.push(format!("{file_path}: key must not be empty"));
                    }
                }
                RecipeType::Shapeless => {
                    if v.get("ingredients")
                        .and_then(|p| p.as_array())
                        .map(|a| a.is_empty())
                        .unwrap_or(true)
                    {
                        issues.push(format!("{file_path}: ingredients must not be empty"));
                    }
                }
                _ => {
                    if v.get("ingredient").is_none() {
                        issues.push(format!("{file_path}: missing ingredient"));
                    }
                }
            }
        }
        None => issues.push(format!("{file_path}: missing or invalid JSON")),
    }
    issues
}

// ---------------------------------------------------------------------------
// Full Fabric project generation (stage 08)
// ---------------------------------------------------------------------------

const GRADLEW: &[u8] = include_bytes!("../../../tools/vendor/fabric-example-mod/gradlew");
const GRADLEW_BAT: &[u8] = include_bytes!("../../../tools/vendor/fabric-example-mod/gradlew.bat");
const GRADLE_WRAPPER_JAR: &[u8] =
    include_bytes!("../../../tools/vendor/fabric-example-mod/gradle/wrapper/gradle-wrapper.jar");

pub(crate) fn pascal_case(path: &str) -> String {
    path.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|seg| {
            let mut chars = seg.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

pub(crate) fn upper_snake(path: &str) -> String {
    path.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_uppercase())
        .collect::<Vec<_>>()
        .join("_")
}

pub fn java_package(mod_id: &str) -> String {
    format!("com.blockia.{mod_id}")
}

pub fn main_class(mod_id: &str) -> String {
    format!("{}Mod", pascal_case(mod_id))
}

pub(crate) fn map_color_const(color: &str) -> &'static str {
    match color.trim().to_ascii_lowercase().as_str() {
        "orange" => "MapColor.COLOR_ORANGE",
        "red" => "MapColor.COLOR_RED",
        "blue" => "MapColor.COLOR_BLUE",
        "green" | "grass" => "MapColor.GRASS",
        "yellow" => "MapColor.COLOR_YELLOW",
        "purple" => "MapColor.COLOR_PURPLE",
        "gray" | "stone" => "MapColor.STONE",
        "black" => "MapColor.COLOR_BLACK",
        "white" => "MapColor.SNOW",
        "sand" => "MapColor.SAND",
        "wood" => "MapColor.WOOD",
        "water" => "MapColor.WATER",
        "fire" => "MapColor.FIRE",
        _ => "MapColor.STONE",
    }
}

pub(crate) fn sound_type_const(sound: &str) -> &'static str {
    // 26.4.x replaced SoundType with data-driven BlockSoundSets keys.
    match sound.trim().to_ascii_lowercase().as_str() {
        "wood" => "BlockSoundSets.WOOD",
        "grass" => "BlockSoundSets.GRASS",
        "gravel" => "BlockSoundSets.GRAVEL",
        "sand" => "BlockSoundSets.SAND",
        "metal" => "BlockSoundSets.METAL",
        "glass" => "BlockSoundSets.GLASS",
        "wool" => "BlockSoundSets.WOOL",
        "deepslate" => "BlockSoundSets.DEEPSLATE",
        _ => "BlockSoundSets.STONE",
    }
}

pub(crate) fn rarity_const(rarity: crate::ir::Rarity) -> &'static str {
    use crate::ir::Rarity;
    match rarity {
        Rarity::Common => "Rarity.COMMON",
        Rarity::Uncommon => "Rarity.UNCOMMON",
        Rarity::Rare => "Rarity.RARE",
        Rarity::Epic => "Rarity.EPIC",
    }
}

pub(crate) fn sorted_items(project: &ModProject) -> Vec<&ItemNode> {
    let mut items: Vec<&ItemNode> = project
        .nodes
        .values()
        .filter_map(|n| match n {
            Node::Item(i) => Some(i),
            _ => None,
        })
        .collect();
    items.sort_by(|a, b| a.id.cmp(&b.id));
    items
}

pub(crate) fn sorted_blocks(project: &ModProject) -> Vec<&BlockNode> {
    let mut blocks: Vec<&BlockNode> = project
        .nodes
        .values()
        .filter_map(|n| match n {
            Node::Block(b) => Some(b),
            _ => None,
        })
        .collect();
    blocks.sort_by(|a, b| a.id.cmp(&b.id));
    blocks
}

fn sorted_mobs(project: &ModProject) -> Vec<&MobNode> {
    project.mobs()
}

fn main_mod_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let class = main_class(mod_id);
    let has_items = !sorted_items(project).is_empty() || !sorted_armor_sets(project).is_empty();
    let has_blocks = !sorted_blocks(project).is_empty();
    let mut calls = String::new();
    if has_blocks {
        calls.push_str("\t\tModBlocks.register();\n");
    }
    if has_items {
        calls.push_str("\t\tModItems.register();\n");
    }
    let has_mobs = !sorted_mobs(project).is_empty();
    if has_mobs {
        calls.insert_str(
            0,
            "\t\tModEntities.register();\n\t\tModSpawns.register();\n",
        );
    }
    let has_biomes = !project.biomes().is_empty();
    if has_biomes {
        calls.push_str("\t\tModBiomes.register();\n");
    }
    let has_worldgen = !project.features().is_empty() || !project.structures().is_empty();
    if has_worldgen {
        calls.push_str("\t\tModWorldgen.register();\n");
    }
    let has_enchantments = !project.enchantments().is_empty();
    if has_enchantments {
        calls.push_str("\t\tModEnchantments.register();\n");
    }
    let has_effects = !project.effects().is_empty();
    if has_effects {
        calls.push_str("\t\tModEffects.register();\n");
    }
    let has_particles = !project.particles().is_empty();
    if has_particles {
        calls.push_str("\t\tModParticles.register();\n");
    }
    let has_sounds = !project.sounds().is_empty();
    if has_sounds {
        calls.push_str("\t\tModSounds.register();\n");
    }
    let has_guis = !project.guis().is_empty();
    if has_guis {
        calls.push_str("\t\tModMenus.register();\n");
    }
    let has_machines = !project.machines().is_empty();
    if has_machines {
        calls.push_str("\t\tModMachineBlocks.register();\n\t\tModMachines.register();\n");
    }
    let has_professions = !project.professions().is_empty();
    if has_professions {
        calls.push_str("\t\tModProfessions.register();\n");
    }
    let has_redstone = !project.redstones().is_empty();
    if has_redstone {
        calls.push_str("\t\tModRedstoneBlocks.register();\n");
    }
    let has_crops = !project.crops().is_empty();
    if has_crops {
        calls.push_str("\t\tModCrops.register();\n");
    }
    let fluids = project.fluids();
    let has_fluids = !fluids.is_empty();
    let has_fluid_blocks = fluids.iter().any(|f| f.block_form);
    if has_fluids {
        calls.push_str("\t\tModFluids.register();\n");
    }
    if has_fluid_blocks {
        calls.push_str("\t\tModFluidBlocks.register();\n");
    }
    let has_commands = !project.commands().is_empty();
    if has_commands {
        calls.push_str("\t\tCommandRegistrationCallback.EVENT.register((dispatcher, registryAccess, environment) -> ModCommands.register(dispatcher));\n");
    }
    let has_advancements = !project.advancements().is_empty();
    if has_advancements {
        calls.push_str("\t\tModAdvancements.log();\n");
    }
    let has_dimensions = !project.dimensions().is_empty();
    if has_dimensions {
        calls.push_str("\t\tModDimensions.log();\n");
    }
    let has_config = !project.config_keys().is_empty();
    if has_config {
        calls.push_str("\t\tModConfig.load();\n");
    }
    let has_tabs = !project.creative_tabs().is_empty();
    if has_tabs {
        calls.push_str("\t\tModCreativeTabs.register();\n");
    }
    let mut imports = String::new();
    if has_items {
        imports.push_str(&format!("import {pkg}.registry.ModItems;\n"));
    }
    if has_blocks {
        imports.push_str(&format!("import {pkg}.registry.ModBlocks;\n"));
    }
    if has_mobs {
        imports.push_str(&format!("import {pkg}.registry.ModEntities;\n"));
        imports.push_str(&format!("import {pkg}.registry.ModSpawns;\n"));
    }
    if has_biomes {
        imports.push_str(&format!("import {pkg}.registry.ModBiomes;\n"));
    }
    if has_worldgen {
        imports.push_str(&format!("import {pkg}.registry.ModWorldgen;\n"));
    }
    if has_enchantments {
        imports.push_str(&format!("import {pkg}.registry.ModEnchantments;\n"));
    }
    if has_effects {
        imports.push_str(&format!("import {pkg}.registry.ModEffects;\n"));
    }
    if has_particles {
        imports.push_str(&format!("import {pkg}.registry.ModParticles;\n"));
    }
    if has_sounds {
        imports.push_str(&format!("import {pkg}.registry.ModSounds;\n"));
    }
    if has_guis {
        imports.push_str(&format!("import {pkg}.registry.ModMenus;\n"));
    }
    if has_machines {
        imports.push_str(&format!("import {pkg}.registry.ModMachineBlocks;\n"));
        imports.push_str(&format!("import {pkg}.registry.ModMachines;\n"));
    }
    if has_redstone {
        imports.push_str(&format!("import {pkg}.registry.ModRedstoneBlocks;\n"));
    }
    if has_professions {
        imports.push_str(&format!("import {pkg}.registry.ModProfessions;\n"));
    }
    if has_crops {
        imports.push_str(&format!("import {pkg}.registry.ModCrops;\n"));
    }
    if has_fluids {
        imports.push_str(&format!("import {pkg}.registry.ModFluids;\n"));
    }
    if has_fluid_blocks {
        imports.push_str(&format!("import {pkg}.registry.ModFluidBlocks;\n"));
    }
    if has_commands {
        imports
            .push_str("import net.fabricmc.fabric.api.command.v2.CommandRegistrationCallback;\n");
        imports.push_str(&format!("import {pkg}.registry.ModCommands;\n"));
    }
    if has_advancements {
        imports.push_str(&format!("import {pkg}.registry.ModAdvancements;\n"));
    }
    if has_dimensions {
        imports.push_str(&format!("import {pkg}.registry.ModDimensions;\n"));
    }
    if has_config {
        imports.push_str(&format!("import {pkg}.config.ModConfig;\n"));
    }
    if has_tabs {
        imports.push_str(&format!("import {pkg}.registry.ModCreativeTabs;\n"));
    }
    format!(
        "package {pkg};\n\n\
import net.fabricmc.api.ModInitializer;\n\
import net.minecraft.resources.Identifier;\n\
\n\
import org.slf4j.Logger;\n\
import org.slf4j.LoggerFactory;\n\
{imports}\n\
public class {class} implements ModInitializer {{\n\
\tpublic static final String MOD_ID = \"{mod_id}\";\n\
\tpublic static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);\n\
\n\
\t@Override\n\
\tpublic void onInitialize() {{\n\
{calls}\t\tLOGGER.info(\"Loaded {{}} {{}}\", \"{mod_id}\", \"1.0.0\");\n\
\t}}\n\
\n\
\tpublic static Identifier id(String path) {{\n\
\t\treturn Identifier.fromNamespaceAndPath(MOD_ID, path);\n\
\t}}\n\
}}\n",
        imports = imports,
        calls = calls
    )
}

fn client_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let class = format!("{}Client", pascal_case(mod_id));
    let mobs = sorted_mobs(project);
    let particles = project.particles();
    let guis = project.guis();
    let machines = project.machines();
    let fluids = project.fluids();
    let config_keys = project.config_keys();
    if mobs.is_empty()
        && particles.is_empty()
        && guis.is_empty()
        && machines.is_empty()
        && fluids.is_empty()
        && config_keys.is_empty()
    {
        return format!(
            "package {pkg}.client;\n\n\
import net.fabricmc.api.ClientModInitializer;\n\n\
public class {class} implements ClientModInitializer {{\n\
\t@Override\n\
\tpublic void onInitializeClient() {{\n\
\t\t// Client-only hooks (screens, renderers) go here in later stages.\n\
\t}}\n\
}}\n"
        );
    }
    let mut imports = String::from("import net.fabricmc.api.ClientModInitializer;\n");
    if !mobs.is_empty() || !particles.is_empty() || !guis.is_empty() || !machines.is_empty() {
        imports.push_str(
            "import net.minecraft.client.core.registries.BuiltInClientRegistries;\n\
import net.minecraft.client.core.registries.ClientRegistries;\n",
        );
    }
    if !mobs.is_empty() {
        imports.push_str("import net.minecraft.client.renderer.entity.EntityRendererProvider;\n");
    }
    imports.push_str(
        "import net.minecraft.core.Registry;\nimport net.minecraft.resources.ResourceKey;\n",
    );
    imports.push_str(&format!("import {pkg}.{main};\n"));
    if !guis.is_empty() || !machines.is_empty() {
        imports.push_str("import net.minecraft.client.gui.screens.MenuScreens;\n");
        imports.push_str("import net.minecraft.core.WritableRegistry;\n");
    }
    if !guis.is_empty() {
        imports.push_str(&format!("import {pkg}.registry.ModMenus;\n"));
    }
    if !machines.is_empty() {
        imports.push_str(&format!("import {pkg}.registry.ModMachines;\n"));
    }
    if !fluids.is_empty() {
        imports.push_str(&format!("import {pkg}.registry.ModFluids;\n"));
        imports.push_str("import net.minecraft.client.renderer.block.FluidModel;\nimport net.minecraft.client.resources.model.sprite.Material;\nimport net.fabricmc.fabric.api.client.render.fluid.v1.FluidRenderingRegistry;\n");
    }
    if !config_keys.is_empty() {
        imports.push_str(
            "import net.fabricmc.fabric.api.client.command.v2.ClientCommandRegistrationCallback;\n",
        );
        imports.push_str("import net.fabricmc.fabric.api.client.command.v2.ClientCommands;\n");
    }
    let mut body = String::new();
    for mob in &mobs {
        let path = registry_path(&mob.id).unwrap_or(&mob.id);
        let cls = pascal_case(path);
        imports.push_str(&format!("import {pkg}.client.{cls}Renderer;\n"));
        imports.push_str(&format!("import {pkg}.entity.{cls};\n"));
        body.push_str(&format!(
            "\t\tRegistry.register(BuiltInClientRegistries.ENTITY_RENDERER, ResourceKey.create(ClientRegistries.ENTITY_RENDERER, {main}.id(\"{path}\")), (EntityRendererProvider<{cls}>) context -> new {cls}Renderer(context));\n"
        ));
    }
    for particle in &particles {
        let path = registry_path(&particle.id).unwrap_or(&particle.id);
        let cls = format!("{}Particle", pascal_case(path));
        let field = upper_snake(path);
        imports.push_str(&format!("import {pkg}.client.{cls};\n"));
        imports.push_str("import net.minecraft.client.particle.ParticleProvider;\n");
        imports.push_str("import net.minecraft.core.particles.SimpleParticleType;\n");
        body.push_str(&format!(
            "\t\tParticleProvider<SimpleParticleType> {field}Provider = (type, level, x, y, z, xd, yd, zd, random) -> new {cls}(level, x, y, z, xd, yd, zd);\n\
\t\tRegistry.register(BuiltInClientRegistries.PARTICLE_PROVIDER, ResourceKey.create(ClientRegistries.PARTICLE_PROVIDER, {main}.id(\"{path}\")), {field}Provider);\n"
        ));
    }
    for fluid in &fluids {
        let path = registry_path(&fluid.id).unwrap_or(&fluid.id);
        let field = upper_snake(path);
        body.push_str(&format!(
            "\t\tFluidRenderingRegistry.register(ModFluids.{field}, new FluidModel.Unbaked(new Material({main}.id(\"block/{path}_still\")).withForceTranslucent(true), new Material({main}.id(\"block/{path}_flow\")).withForceTranslucent(true), null, null));\n"
        ));
    }
    if !guis.is_empty() || !machines.is_empty() {
        body.push_str("\t\tWritableRegistry<MenuScreens.ScreenConstructor<?, ?>> screenRegistry = (WritableRegistry<MenuScreens.ScreenConstructor<?, ?>>) (Object) BuiltInClientRegistries.MENU_SCREEN;\n");
        for gui in &guis {
            let path = registry_path(&gui.id).unwrap_or(&gui.id);
            let cls = pascal_case(path);
            let field = upper_snake(path);
            imports.push_str(&format!("import {pkg}.client.{cls}Screen;\n"));
            body.push_str(&format!(
                "\t\tMenuScreens.register(screenRegistry, ModMenus.{field}, {cls}Screen::new);\n"
            ));
        }
        for machine in &machines {
            let path = registry_path(&machine.id).unwrap_or(&machine.id);
            let cls = pascal_case(path);
            let field = upper_snake(path);
            imports.push_str(&format!("import {pkg}.client.{cls}Screen;\n"));
            body.push_str(&format!(
                "\t\tMenuScreens.register(screenRegistry, ModMachines.{field}_MENU, {cls}Screen::new);\n"
            ));
        }
    }
    if !config_keys.is_empty() {
        body.push_str(
            "\t\tClientCommandRegistrationCallback.EVENT.register((dispatcher, registryAccess) -> dispatcher.register(ClientCommands.literal(\"blockia_config\").executes(context -> { net.minecraft.client.Minecraft.getInstance().setScreenAndShow(new ConfigScreen()); return 1; })));\n",
        );
    }
    let annot = if guis.is_empty() && machines.is_empty() {
        ""
    } else {
        "@SuppressWarnings(\"unchecked\")\n"
    };
    format!(
        "package {pkg}.client;\n\n{imports}\n\
{annot}public class {class} implements ClientModInitializer {{\n\
\t@Override\n\
\tpublic void onInitializeClient() {{\n{body}\t}}\n\
}}\n"
    )
}

pub(crate) fn java_float(v: f32) -> String {
    format!("{v:.2}f")
}

fn food_sound_const(sound: &str) -> &'static str {
    match sound {
        "generic_drink" => "SoundEvents.GENERIC_DRINK",
        "honey_drink" => "SoundEvents.HONEY_DRINK",
        _ => "SoundEvents.GENERIC_EAT",
    }
}

fn food_effect_const(effect: &str) -> String {
    let path = crate::validate::effect_path(effect).unwrap_or("regeneration");
    format!("MobEffects.{}", path.to_ascii_uppercase())
}

fn food_container_expr(project: &ModProject, id: &str) -> Option<String> {
    match id {
        "minecraft:bowl" => Some("Items.BOWL".to_string()),
        "minecraft:glass_bottle" => Some("Items.GLASS_BOTTLE".to_string()),
        "minecraft:bucket" => Some("Items.BUCKET".to_string()),
        other => {
            let prefix = format!("{}:", project.meta.mod_id);
            other
                .strip_prefix(&prefix)
                .map(|path| format!("ModItems.{}", upper_snake(path)))
        }
    }
}

fn food_properties_java(project: &ModProject, food: &crate::ir::FoodProfileNode) -> String {
    let sat_modifier = if food.hunger > 0 {
        food.saturation / (food.hunger as f32 * 2.0)
    } else {
        0.0
    };
    let mut food_builder = format!("new FoodProperties.Builder().nutrition({})", food.hunger);
    food_builder.push_str(&format!(
        ".saturationModifier({})",
        java_float(sat_modifier)
    ));
    if food.always_edible {
        food_builder.push_str(".alwaysEdible()");
    }
    food_builder.push_str(".build()");

    let animation = match food.animation {
        crate::ir::FoodAnimation::Eat => "ItemUseAnimation.EAT",
        crate::ir::FoodAnimation::Drink => "ItemUseAnimation.DRINK",
    };
    let mut consumable = format!(
        "Consumable.builder().consumeSeconds({}).animation({})",
        java_float(food.eat_ticks as f32 / 20.0),
        animation
    );
    consumable.push_str(&format!(".sound({})", food_sound_const(&food.sound)));
    if !food.consume_particles {
        consumable.push_str(".hasConsumeParticles(false)");
    }
    for effect in &food.effects {
        consumable.push_str(&format!(
            ".onConsume(new ApplyStatusEffectsConsumeEffect(new MobEffectInstance({}, {}, {}), {}))",
            food_effect_const(&effect.effect),
            effect.duration_ticks,
            effect.amplifier,
            java_float(effect.chance)
        ));
    }
    consumable.push_str(".build()");

    let mut out = format!(".food({food_builder}, {consumable})");
    if let Some(container) = &food.container_return {
        if let Some(expr) = food_container_expr(project, container) {
            out.push_str(&format!(".usingConvertsTo({expr})"));
        }
    }
    out
}

fn tool_tier_incorrect_tag(tier: ToolTier) -> &'static str {
    match tier {
        ToolTier::Wood => "BlockTags.INCORRECT_FOR_WOODEN_TOOL",
        ToolTier::Stone => "BlockTags.INCORRECT_FOR_STONE_TOOL",
        ToolTier::Iron => "BlockTags.INCORRECT_FOR_IRON_TOOL",
        ToolTier::Diamond => "BlockTags.INCORRECT_FOR_DIAMOND_TOOL",
        ToolTier::Netherite => "BlockTags.INCORRECT_FOR_NETHERITE_TOOL",
    }
}

fn tool_kind_method(kind: crate::ir::ToolKind) -> Option<&'static str> {
    match kind {
        crate::ir::ToolKind::Pickaxe => Some("pickaxe"),
        crate::ir::ToolKind::Axe => Some("axe"),
        crate::ir::ToolKind::Shovel => Some("shovel"),
        crate::ir::ToolKind::Hoe => Some("hoe"),
        crate::ir::ToolKind::Sword => Some("sword"),
        crate::ir::ToolKind::Bow | crate::ir::ToolKind::Crossbow => None,
    }
}

fn sorted_armor_sets(project: &ModProject) -> Vec<&ArmorSetNode> {
    let mut sets: Vec<&ArmorSetNode> = project.armor_sets();
    sets.sort_by(|a, b| a.id.cmp(&b.id));
    sets
}

fn armor_equip_sound_const(sound: &str) -> &'static str {
    match sound.trim() {
        "item.armor.equip_leather" => "SoundEvents.ARMOR_EQUIP_LEATHER",
        "item.armor.equip_chain" => "SoundEvents.ARMOR_EQUIP_CHAIN",
        "item.armor.equip_gold" => "SoundEvents.ARMOR_EQUIP_GOLD",
        "item.armor.equip_diamond" => "SoundEvents.ARMOR_EQUIP_DIAMOND",
        "item.armor.equip_netherite" => "SoundEvents.ARMOR_EQUIP_NETHERITE",
        "item.armor.equip_copper" => "SoundEvents.ARMOR_EQUIP_COPPER",
        "item.armor.equip_turtle" => "SoundEvents.ARMOR_EQUIP_TURTLE",
        "item.armor.equip_generic" => "SoundEvents.ARMOR_EQUIP_GENERIC",
        _ => "SoundEvents.ARMOR_EQUIP_IRON",
    }
}

fn armor_type_const(piece: ArmorPiece) -> &'static str {
    match piece {
        ArmorPiece::Helmet => "ArmorType.HELMET",
        ArmorPiece::Chestplate => "ArmorType.CHESTPLATE",
        ArmorPiece::Leggings => "ArmorType.LEGGINGS",
        ArmorPiece::Boots => "ArmorType.BOOTS",
    }
}

/// UV guide regions of the pinned 26.4.1 humanoid armor sheets (64x32).
/// Keep this aligned with `validate::armor_uv_regions`.
pub fn armor_sheet_regions(layer: u8) -> Vec<(ArmorPiece, i32, i32, i32, i32)> {
    if layer == 2 {
        vec![(ArmorPiece::Leggings, 0, 16, 40, 16)]
    } else {
        vec![
            (ArmorPiece::Helmet, 0, 0, 32, 16),
            (ArmorPiece::Chestplate, 16, 16, 40, 16),
            (ArmorPiece::Boots, 0, 16, 16, 16),
        ]
    }
}

fn accent_fallback(project: &ModProject) -> [u8; 4] {
    let hex = project.meta.accent.trim_start_matches('#');
    if hex.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&hex[0..2], 16),
            u8::from_str_radix(&hex[2..4], 16),
            u8::from_str_radix(&hex[4..6], 16),
        ) {
            return [r, g, b, 255];
        }
    }
    [255, 180, 84, 255]
}

/// Build a deterministic 64x32 RGBA sheet for a layer. Explicit user layer
/// textures are cropped/tiled as-is; otherwise per-piece icon textures are
/// tiled into the pinned 26.4.1 UV regions so every piece keeps its own look.
pub fn compose_armor_sheet(project: &ModProject, armor: &ArmorSetNode, layer: u8) -> Vec<u8> {
    let w = 64i32;
    let h = 32i32;
    let mut out = vec![0u8; (w * h * 4) as usize];
    let explicit = if layer == 2 {
        armor.layer2_ref.as_deref()
    } else {
        armor.layer1_ref.as_deref()
    };
    if let Some(t) = explicit.and_then(|uuid| project.texture(uuid)) {
        let ts = t.size as i32;
        for y in 0..h {
            for x in 0..w {
                let sx = x % ts;
                let sy = y % ts;
                let src = ((sy * ts + sx) * 4) as usize;
                if src + 4 <= t.pixels.len() {
                    let dst = ((y * w + x) * 4) as usize;
                    out[dst..dst + 4].copy_from_slice(&t.pixels[src..src + 4]);
                }
            }
        }
        return out;
    }
    let fallback = accent_fallback(project);
    for (piece, rx, ry, rw, rh) in armor_sheet_regions(layer) {
        let tex = armor.textures[piece.index()]
            .as_deref()
            .and_then(|uuid| project.texture(uuid));
        for y in ry..ry + rh {
            for x in rx..rx + rw {
                let dst = ((y * w + x) * 4) as usize;
                if let Some(t) = tex {
                    let ts = t.size as i32;
                    let sx = (x - rx) % ts;
                    let sy = (y - ry) % ts;
                    let src = ((sy * ts + sx) * 4) as usize;
                    if src + 4 <= t.pixels.len() {
                        out[dst..dst + 4].copy_from_slice(&t.pixels[src..src + 4]);
                        continue;
                    }
                }
                out[dst..dst + 4].copy_from_slice(&fallback);
            }
        }
    }
    out
}

fn armor_asset_files(project: &ModProject) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for armor in sorted_armor_sets(project) {
        let path = registry_path(&armor.id).unwrap_or(&armor.id);
        let json = serde_json::json!({
            "layers": {
                "humanoid": [{ "texture": format!("{mod_id}:{path}") }],
                "humanoid_leggings": [{ "texture": format!("{mod_id}:{path}") }]
            }
        });
        files.insert(
            format!("assets/{mod_id}/equipment/{path}.json"),
            pretty_json(&json),
        );
        let sheet1 = compose_armor_sheet(project, armor, 1);
        let sheet2 = compose_armor_sheet(project, armor, 2);
        files.insert(
            format!("assets/{mod_id}/textures/entity/equipment/humanoid/{path}.png"),
            crate::texture::encode_png_rgba(64, 32, &sheet1)?,
        );
        files.insert(
            format!("assets/{mod_id}/textures/entity/equipment/humanoid_leggings/{path}.png"),
            crate::texture::encode_png_rgba(64, 32, &sheet2)?,
        );
    }
    Ok(files)
}

fn items_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let items = sorted_items(project);
    let blocks = sorted_blocks(project);
    let mut material_defs = String::new();
    let mut body = String::new();
    for item in &items {
        let path = item_path(item);
        let field = upper_snake(&path);
        let tool = project.tool_for_item(&item.uuid);
        let material_field = format!("{field}_MATERIAL");
        if let Some(tool) = tool {
            if !tool.tool_kind.is_projectile() {
                let bonus = crate::ir::tool_tier_preset(tool.tier).attack_bonus;
                material_defs.push_str(&format!(
                    "\tprivate static final ToolMaterial {material_field} = new ToolMaterial({}, {}, {}, {}, {}, TagKey.create(Registries.ITEM, {main}.id(\"{path}_repair\")));\n",
                    tool_tier_incorrect_tag(tool.tier),
                    tool.durability,
                    java_float(tool.mining_speed),
                    java_float(bonus),
                    tool.enchantability
                ));
            }
        }
        // Item.Properties is a builder passed to the Item constructor.
        let props_expr = {
            let mut p = format!("new Item.Properties().stacksTo({})", item.max_stack);
            if item.rarity != crate::ir::Rarity::Common {
                p.push_str(&format!(".rarity({})", rarity_const(item.rarity)));
            }
            if item.fire_resistant {
                p.push_str(".fireResistant()");
            }
            if let Some(food) = project.food_for_item(&item.uuid) {
                p.push_str(&food_properties_java(project, food));
            }
            if let Some(tool) = tool {
                let repair_tag =
                    format!("TagKey.create(Registries.ITEM, {main}.id(\"{path}_repair\"))");
                if let Some(method) = tool_kind_method(tool.tool_kind) {
                    p.push_str(&format!(
                        ".{method}({material_field}, {}, {})",
                        java_float(tool.attack_damage),
                        java_float(tool.attack_speed)
                    ));
                } else {
                    p.push_str(&format!(
                        ".durability({}).repairable({repair_tag}).enchantable({})",
                        tool.durability, tool.enchantability
                    ));
                }
            }
            p.push_str(&format!(
                ".setId(ResourceKey.create(Registries.ITEM, {main}.id(\"{path}\")))"
            ));
            p
        };
        let ctor = match tool.map(|t| t.tool_kind) {
            Some(crate::ir::ToolKind::Bow) => "BowItem",
            Some(crate::ir::ToolKind::Crossbow) => "CrossbowItem",
            _ => "Item",
        };
        body.push_str(&format!(
            "\tpublic static final Item {field} = register(\"{path}\", new {ctor}({props_expr}));\n"
        ));
    }
    for block in &blocks {
        let path = block_path(block);
        let field = upper_snake(&path);
        body.push_str(&format!(
            "\tpublic static final Item {field} = register(\"{path}\", new BlockItem(ModBlocks.{field}, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, {main}.id(\"{path}\")))));\n"
        ));
    }
    let redstone_nodes = project.redstones();
    for node in &redstone_nodes {
        let path = registry_path(&node.id).unwrap_or(&node.id);
        let field = upper_snake(path);
        body.push_str(&format!(
            "\tpublic static final Item {field} = register(\"{path}\", new BlockItem(ModRedstoneBlocks.{field}, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, {main}.id(\"{path}\")))));\n"
        ));
    }
    let armor_sets = sorted_armor_sets(project);
    for armor in &armor_sets {
        let path = registry_path(&armor.id).unwrap_or(&armor.id);
        let base_field = upper_snake(path);
        let material_field = format!("{base_field}_MATERIAL");
        material_defs.push_str(&format!(
            "\tprivate static final ArmorMaterial {material_field} = new ArmorMaterial(15, Map.of(ArmorType.HELMET, {}, ArmorType.CHESTPLATE, {}, ArmorType.LEGGINGS, {}, ArmorType.BOOTS, {}), 12, {}, {}, {}, TagKey.create(Registries.ITEM, {main}.id(\"{path}_repair\")), ResourceKey.create(EquipmentAssets.ROOT_ID, {main}.id(\"{path}\")));\n",
            armor.defense[0],
            armor.defense[1],
            armor.defense[2],
            armor.defense[3],
            armor_equip_sound_const(&armor.equip_sound),
            java_float(armor.toughness),
            java_float(armor.knockback_resistance)
        ));
        for (piece, id) in armor.piece_ids() {
            let piece_path = registry_path(&id).unwrap_or(&id);
            let field = upper_snake(piece_path);
            body.push_str(&format!(
                "\tpublic static final Item {field} = register(\"{piece_path}\", new Item(new Item.Properties().humanoidArmor({material_field}, {}).setId(ResourceKey.create(Registries.ITEM, {main}.id(\"{piece_path}\")))));\n",
                armor_type_const(piece)
            ));
        }
    }
    let mobs = sorted_mobs(project);
    for mob in &mobs {
        let path = registry_path(&mob.id).unwrap_or(&mob.id);
        let mob_field = upper_snake(path);
        let egg_id = mob.spawn_egg_id();
        let egg_path = registry_path(&egg_id).unwrap_or(&egg_id).to_string();
        let egg_field = upper_snake(&egg_path);
        body.push_str(&format!(
            "\tpublic static final Item {egg_field} = register(\"{egg_path}\", new SpawnEggItem(new Item.Properties().spawns(ModEntities.{mob_field}).setId(ResourceKey.create(Registries.ITEM, {main}.id(\"{egg_path}\")))));\n"
        ));
    }
    for sound in project.sounds() {
        if !sound.music_disc {
            continue;
        }
        let path = crate::sound::sound_path(sound);
        let disc_path = format!("music_disc_{path}");
        let field = upper_snake(&disc_path);
        body.push_str(&format!(
            "\tpublic static final Item {field} = register(\"{disc_path}\", new Item(new Item.Properties().stacksTo(1).jukeboxPlayable(ResourceKey.create(Registries.JUKEBOX_SONG, {main}.id(\"{path}\"))).setId(ResourceKey.create(Registries.ITEM, {main}.id(\"{disc_path}\")))));\n"
        ));
    }
    let machines = project.machines();
    for machine in &machines {
        let path = registry_path(&machine.id).unwrap_or(&machine.id);
        let field = upper_snake(path);
        body.push_str(&format!(
            "\tpublic static final Item {field} = register(\"{path}\", new BlockItem(ModMachineBlocks.{field}, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, {main}.id(\"{path}\")))));\n"
        ));
    }
    let crops = project.crops();
    for crop in &crops {
        let seed_path = registry_path(&crop.seed_item).unwrap_or(&crop.seed_item);
        let seed_field = upper_snake(seed_path);
        let crop_path = registry_path(&crop.id).unwrap_or(&crop.id);
        let crop_field = upper_snake(crop_path);
        body.push_str(&format!(
            "\tpublic static final Item {seed_field} = register(\"{seed_path}\", new BlockItem(ModCrops.{crop_field}, new Item.Properties().setId(ResourceKey.create(Registries.ITEM, {main}.id(\"{seed_path}\")))));\n"
        ));
    }
    let fluids = project.fluids();
    for fluid in &fluids {
        let bucket_path = crate::fluid::bucket_item_path(fluid);
        let bucket_field = upper_snake(&bucket_path);
        let fluid_path = registry_path(&fluid.id).unwrap_or(&fluid.id);
        let fluid_field = upper_snake(fluid_path);
        body.push_str(&format!(
            "\tpublic static final Item {bucket_field} = register(\"{bucket_path}\", new BucketItem(ModFluids.{fluid_field}, new Item.Properties().stacksTo(1).dispensed(DispenseBehaviorIds.FILLED_BUCKET).setId(ResourceKey.create(Registries.ITEM, {main}.id(\"{bucket_path}\")))));\n"
        ));
    }
    let full_body = if material_defs.is_empty() {
        body
    } else {
        format!("{material_defs}\n{body}")
    };
    let mut extra_imports = String::new();
    if !blocks.is_empty() {
        extra_imports.push_str("import net.minecraft.world.item.BlockItem;\n");
        extra_imports.push_str(&format!("import {pkg}.registry.ModBlocks;\n"));
    }
    if !machines.is_empty() {
        extra_imports.push_str("import net.minecraft.world.item.BlockItem;\n");
        extra_imports.push_str(&format!("import {pkg}.registry.ModMachineBlocks;\n"));
    }
    if !project.redstones().is_empty() {
        extra_imports.push_str("import net.minecraft.world.item.BlockItem;\n");
        extra_imports.push_str(&format!("import {pkg}.registry.ModRedstoneBlocks;\n"));
    }
    if !crops.is_empty() {
        extra_imports.push_str("import net.minecraft.world.item.BlockItem;\n");
        extra_imports.push_str(&format!("import {pkg}.registry.ModCrops;\n"));
    }
    if !fluids.is_empty() {
        extra_imports.push_str("import net.minecraft.core.dispenser.DispenseBehaviorIds;\n");
        extra_imports.push_str("import net.minecraft.world.item.BucketItem;\n");
        extra_imports.push_str(&format!("import {pkg}.registry.ModFluids;\n"));
    }
    if !mobs.is_empty() {
        extra_imports.push_str("import net.minecraft.world.item.SpawnEggItem;\n");
        extra_imports.push_str(&format!("import {pkg}.registry.ModEntities;\n"));
    }
    if items.iter().any(|i| i.rarity != crate::ir::Rarity::Common) {
        extra_imports.push_str("import net.minecraft.world.item.Rarity;\n");
    }
    let tool_profiles: Vec<&crate::ir::ToolProfileNode> = items
        .iter()
        .filter_map(|i| project.tool_for_item(&i.uuid))
        .collect();
    if !tool_profiles.is_empty() || !armor_sets.is_empty() {
        extra_imports.push_str("import net.minecraft.tags.TagKey;\n");
    }
    if !armor_sets.is_empty() {
        extra_imports.push_str("import java.util.Map;\n");
        extra_imports.push_str("import net.minecraft.world.item.equipment.ArmorMaterial;\n");
        extra_imports.push_str("import net.minecraft.world.item.equipment.ArmorType;\n");
        extra_imports.push_str("import net.minecraft.world.item.equipment.EquipmentAssets;\n");
    }
    if !tool_profiles.is_empty() {
        if tool_profiles.iter().any(|t| t.tool_kind.is_projectile()) {
            if tool_profiles
                .iter()
                .any(|t| matches!(t.tool_kind, crate::ir::ToolKind::Bow))
            {
                extra_imports.push_str("import net.minecraft.world.item.BowItem;\n");
            }
            if tool_profiles
                .iter()
                .any(|t| matches!(t.tool_kind, crate::ir::ToolKind::Crossbow))
            {
                extra_imports.push_str("import net.minecraft.world.item.CrossbowItem;\n");
            }
        }
        if tool_profiles.iter().any(|t| !t.tool_kind.is_projectile()) {
            extra_imports.push_str("import net.minecraft.tags.BlockTags;\n");
            extra_imports.push_str("import net.minecraft.world.item.ToolMaterial;\n");
        }
    }
    let food_profiles: Vec<&crate::ir::FoodProfileNode> = items
        .iter()
        .filter_map(|i| project.food_for_item(&i.uuid))
        .collect();
    if !armor_sets.is_empty() && food_profiles.is_empty() {
        extra_imports.push_str("import net.minecraft.sounds.SoundEvents;\n");
    }
    if !food_profiles.is_empty() {
        extra_imports.push_str("import net.minecraft.sounds.SoundEvents;\n");
        extra_imports.push_str("import net.minecraft.world.food.FoodProperties;\n");
        extra_imports.push_str("import net.minecraft.world.item.ItemUseAnimation;\n");
        extra_imports.push_str("import net.minecraft.world.item.component.Consumable;\n");
        if food_profiles.iter().any(|f| !f.effects.is_empty()) {
            extra_imports.push_str("import net.minecraft.world.effect.MobEffectInstance;\n");
            extra_imports.push_str("import net.minecraft.world.effect.MobEffects;\n");
            extra_imports
                .push_str("import net.minecraft.world.item.consume_effects.ApplyStatusEffectsConsumeEffect;\n");
        }
        if food_profiles.iter().any(|f| {
            f.container_return
                .as_deref()
                .map(|id| id.starts_with("minecraft:"))
                .unwrap_or(false)
        }) {
            extra_imports.push_str("import net.minecraft.world.item.Items;\n");
        }
    }
    format!(
        "package {pkg}.registry;\n\n\
import net.minecraft.core.Registry;\n\
import net.minecraft.core.registries.BuiltInRegistries;\n\
import net.minecraft.core.registries.Registries;\n\
import net.minecraft.resources.ResourceKey;\n\
import net.minecraft.world.item.Item;\n\
{extra_imports}import {pkg}.{main};\n\n\
public final class ModItems {{\n\
\tprivate ModItems() {{}}\n\
\n\
{full_body}\n\
\tprivate static Item register(String name, Item item) {{\n\
\t\treturn Registry.register(BuiltInRegistries.ITEM, {main}.id(name), item);\n\
\t}}\n\
\n\
\tpublic static void register() {{\n\
\t\t// Registration happens at class-load time; this forces initialization.\n\
\t}}\n\
}}\n",
        extra_imports = extra_imports,
        full_body = full_body
    )
}

fn block_class_java(project: &ModProject, block: &BlockNode) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let path = block_path(block);
    let class = pascal_case(&path);
    let main = main_class(mod_id);
    let sound_expr = match project.block_sound_wiring(&block.uuid) {
        Some(sound) => format!(
            "ResourceKey.create(Registries.BLOCK_SOUND_SET, {main}.id(\"{}\"))",
            crate::sound::sound_path(sound)
        ),
        None => sound_type_const(&block.sound_group).to_string(),
    };
    let mut props = format!(
        "BlockBehaviour.Properties.of().strength({}f, {}f).sound({}).mapColor({})",
        block.hardness,
        block.resistance,
        sound_expr,
        map_color_const(&block.map_color)
    );
    if block.light > 0 {
        props.push_str(&format!(".lightLevel(state -> {})", block.light));
    }
    props.push_str(&format!(
        ".setId(ResourceKey.create(Registries.BLOCK, {main}.id(\"{path}\")))"
    ));
    let shape = match block.shape {
        BlockShape::Cube => "cube",
        BlockShape::Slab => "slab",
        BlockShape::Stair => "stair",
        BlockShape::Fence => "fence",
        BlockShape::Pane => "pane",
        BlockShape::Wall => "wall",
        BlockShape::FenceGate => "fence_gate",
        BlockShape::Door => "door",
        BlockShape::Trapdoor => "trapdoor",
        BlockShape::Button => "button",
        BlockShape::PressurePlate => "pressure_plate",
        BlockShape::Custom => "custom",
    };
    let (extends, imports, super_call) = match block.shape {
        BlockShape::Slab => (
            "SlabBlock",
            "import net.minecraft.world.level.block.SlabBlock;\n".to_string(),
            format!("super({props});"),
        ),
        BlockShape::Stair => {
            let base_field = crate::family::FAMILY_VARIANTS.iter().find_map(|spec| {
                block
                    .id
                    .strip_suffix(&format!("_{}", spec.suffix))
                    .and_then(|base_id| project.block_by_id(base_id))
                    .map(|b| upper_snake(&block_path(b)))
            });
            let (state_expr, import_line) = match base_field {
                Some(field) => (
                    format!("ModBlocks.{field}.defaultBlockState()"),
                    format!("import {pkg}.registry.ModBlocks;\n"),
                ),
                None => (
                    "net.minecraft.world.level.block.Blocks.STONE.defaultBlockState()"
                        .to_string(),
                    String::new(),
                ),
            };
            (
                "StairBlock",
                format!("import net.minecraft.world.level.block.StairBlock;\n{import_line}"),
                format!("super({state_expr}, {props});"),
            )
        }
        BlockShape::Wall => (
            "WallBlock",
            "import net.minecraft.world.level.block.WallBlock;\n".to_string(),
            format!("super({props});"),
        ),
        BlockShape::Fence => (
            "FenceBlock",
            "import net.minecraft.world.level.block.FenceBlock;\n".to_string(),
            format!("super({props});"),
        ),
        BlockShape::FenceGate => (
            "FenceGateBlock",
            "import net.minecraft.world.level.block.FenceGateBlock;\nimport net.minecraft.world.level.block.state.properties.WoodType;\n".to_string(),
            format!("super(WoodType.OAK, {props});"),
        ),
        BlockShape::Door => (
            "DoorBlock",
            "import net.minecraft.world.level.block.DoorBlock;\nimport net.minecraft.world.level.block.state.properties.BlockSetType;\n".to_string(),
            format!("super(BlockSetType.DEFAULT_WOOD, {props});"),
        ),
        BlockShape::Trapdoor => (
            "TrapDoorBlock",
            "import net.minecraft.world.level.block.TrapDoorBlock;\nimport net.minecraft.world.level.block.state.properties.BlockSetType;\n".to_string(),
            format!("super(BlockSetType.DEFAULT_WOOD, {props});"),
        ),
        BlockShape::Button => (
            "ButtonBlock",
            "import net.minecraft.world.level.block.ButtonBlock;\nimport net.minecraft.world.level.block.state.properties.BlockSetType;\n".to_string(),
            format!("super(BlockSetType.DEFAULT_WOOD, 20, {props});"),
        ),
        BlockShape::PressurePlate => (
            "PressurePlateBlock",
            "import net.minecraft.world.level.block.PressurePlateBlock;\nimport net.minecraft.world.level.block.state.properties.BlockSetType;\n".to_string(),
            format!("super(BlockSetType.DEFAULT_WOOD, {props});"),
        ),
        _ => (
            "Block",
            String::new(),
            format!("super({props});"),
        ),
    };
    format!(
        "package {pkg}.block;\n\nimport net.minecraft.core.registries.Registries;\nimport net.minecraft.resources.ResourceKey;\nimport net.minecraft.world.level.block.Block;\n{imports}import net.minecraft.world.level.block.sounds.BlockSoundSets;\nimport net.minecraft.world.level.block.state.BlockBehaviour;\nimport net.minecraft.world.level.material.MapColor;\nimport {pkg}.{main};\n\n/**\n* Registered block `{id}` (shape: {shape}).\n*/\npublic class {class} extends {extends} {{\n\tpublic {class}() {{\n\t\t{super_call}\n\t}}\n}}\n",
        id = block.id
    )
}

fn blocks_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let blocks = sorted_blocks(project);
    let mut body = String::new();
    let mut imports = String::new();
    for block in &blocks {
        let path = block_path(block);
        let field = upper_snake(&path);
        let class = pascal_case(&path);
        imports.push_str(&format!("import {pkg}.block.{class};\n"));
        body.push_str(&format!(
            "\tpublic static final Block {field} = register(\"{path}\", new {class}());\n"
        ));
    }
    format!(
        "package {pkg}.registry;\n\n\
import net.minecraft.core.Registry;\n\
import net.minecraft.core.registries.BuiltInRegistries;\n\
import net.minecraft.world.level.block.Block;\n\
{imports}import {pkg}.{main};\n\n\
public final class ModBlocks {{\n\
\tprivate ModBlocks() {{}}\n\
\n\
{body}\n\
\tprivate static Block register(String name, Block block) {{\n\
\t\treturn Registry.register(BuiltInRegistries.BLOCK, {main}.id(name), block);\n\
\t}}\n\
\n\
\tpublic static void register() {{\n\
\t\t// Registration happens at class-load time; this forces initialization.\n\
\t}}\n\
}}\n"
    )
}

fn display_json(t: &crate::ir::DisplayTransform) -> serde_json::Value {
    serde_json::json!({
        "rotation": t.rotation,
        "translation": t.translation,
        "scale": t.scale
    })
}

fn model_texture_key(model: &ModelNode) -> &'static str {
    if model.parent.contains("item/") {
        "layer0"
    } else if model.parent.contains("cross") {
        "cross"
    } else if model.parent.contains("pane") {
        "pane"
    } else {
        "all"
    }
}

/// Deterministic Java model JSON for a Model node (stage 15).
pub fn model_json(project: &ModProject, model: &ModelNode) -> serde_json::Value {
    let mod_id = &project.meta.mod_id;
    let key = model_texture_key(model);
    let tex = texture_asset_path(project, &model.texture_ref, "block");
    let mut elements = Vec::new();
    for el in &model.elements {
        let faces: serde_json::Map<String, serde_json::Value> = el
            .faces
            .iter()
            .map(|(face, uv)| {
                (
                    face.clone(),
                    serde_json::json!({ "uv": uv, "texture": format!("#{key}") }),
                )
            })
            .collect();
        let mut obj = serde_json::json!({
            "name": el.name,
            "from": el.from,
            "to": el.to,
            "faces": serde_json::Value::Object(faces)
        });
        if let Some(rot) = el.rotation {
            let (axis, angle) = if rot[0].abs() > 0.001 {
                ("x", rot[0])
            } else if rot[1].abs() > 0.001 {
                ("y", rot[1])
            } else if rot[2].abs() > 0.001 {
                ("z", rot[2])
            } else {
                ("y", 0.0)
            };
            let origin = el.origin.unwrap_or([8.0, 8.0, 8.0]);
            obj["rotation"] = serde_json::json!({
                "origin": origin,
                "axis": axis,
                "angle": angle
            });
        }
        elements.push(obj);
    }
    let mut display = serde_json::Map::new();
    display.insert("gui".to_string(), display_json(&model.display.gui));
    display.insert(
        "firstperson_righthand".to_string(),
        display_json(&model.display.hand),
    );
    display.insert("ground".to_string(), display_json(&model.display.ground));
    let mut textures = serde_json::Map::new();
    textures.insert(
        key.to_string(),
        serde_json::json!(format!("{mod_id}:{tex}")),
    );
    if key == "pane" {
        textures.insert(
            "edge".to_string(),
            serde_json::json!(format!("{mod_id}:{tex}")),
        );
    }
    serde_json::json!({
        "parent": model.parent,
        "textures": serde_json::Value::Object(textures),
        "display": serde_json::Value::Object(display),
        "elements": elements
    })
}

fn model_asset_files(project: &ModProject) -> BTreeMap<String, Vec<u8>> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for node in project.nodes.values() {
        if let Node::Model(model) = node {
            if model.entity {
                continue;
            }
            let path = registry_path(&model.id).unwrap_or(&model.id);
            files.insert(
                format!("assets/{mod_id}/models/custom/{path}.json"),
                pretty_json(&model_json(project, model)),
            );
        }
    }
    files
}

fn item_model_files(project: &ModProject) -> BTreeMap<String, Vec<u8>> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for item in sorted_items(project) {
        let path = item_path(item);
        if let Some(model) = item
            .model_ref
            .as_deref()
            .and_then(|u| project.model_node(u))
        {
            files.insert(
                format!("assets/{mod_id}/models/item/{path}.json"),
                pretty_json(&model_json(project, model)),
            );
            continue;
        }
        let tex = texture_asset_path(project, &item.texture_ref, "item");
        let json = serde_json::json!({
            "parent": "minecraft:item/generated",
            "textures": {
                "layer0": format!("{mod_id}:{tex}")
            }
        });
        files.insert(
            format!("assets/{mod_id}/models/item/{path}.json"),
            pretty_json(&json),
        );
    }
    for armor in sorted_armor_sets(project) {
        for (piece, id) in armor.piece_ids() {
            let path = registry_path(&id).unwrap_or(&id);
            let tex = texture_asset_path(project, &armor.textures[piece.index()], "item");
            let json = serde_json::json!({
                "parent": "minecraft:item/generated",
                "textures": {
                    "layer0": format!("{mod_id}:{tex}")
                }
            });
            files.insert(
                format!("assets/{mod_id}/models/item/{path}.json"),
                pretty_json(&json),
            );
        }
    }
    for sound in project.sounds() {
        if !sound.music_disc {
            continue;
        }
        let disc_path = format!("music_disc_{}", crate::sound::sound_path(sound));
        let json = serde_json::json!({
            "parent": "minecraft:item/generated",
            "textures": {
                "layer0": format!("{mod_id}:item/{disc_path}")
            }
        });
        files.insert(
            format!("assets/{mod_id}/models/item/{disc_path}.json"),
            pretty_json(&json),
        );
    }
    files
}

fn texture_files(project: &ModProject) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for node in project.nodes.values() {
        if let Node::Texture(tex) = node {
            let path = registry_path(&tex.id).unwrap_or(&tex.id);
            let png = crate::texture::encode_png(tex)?;
            files.insert(format!("assets/{mod_id}/textures/{path}.png"), png);
        }
    }
    Ok(files)
}

fn lang_files(project: &ModProject) -> BTreeMap<String, Vec<u8>> {
    let mod_id = &project.meta.mod_id;
    let lang = project.derived_lang();
    let mut en = serde_json::Map::new();
    let mut fa = serde_json::Map::new();
    for (key, (fa_text, en_text)) in lang {
        en.insert(key.clone(), serde_json::Value::String(en_text));
        fa.insert(key, serde_json::Value::String(fa_text));
    }
    for advancement in project.advancements() {
        for (key, fa_text, en_text) in
            crate::advancement::advancement_lang_entries(project, advancement)
        {
            en.insert(key.clone(), serde_json::Value::String(en_text));
            fa.insert(key, serde_json::Value::String(fa_text));
        }
    }
    for config_key in project.config_keys() {
        for (key, fa_text, en_text) in crate::config::config_lang_entries(project, config_key) {
            en.insert(key.clone(), serde_json::Value::String(en_text));
            fa.insert(key, serde_json::Value::String(fa_text));
        }
    }
    if !project.config_keys().is_empty() {
        en.insert(
            format!("config.{}.title", project.meta.mod_id),
            serde_json::Value::String("Config".to_string()),
        );
        fa.insert(
            format!("config.{}.title", project.meta.mod_id),
            serde_json::Value::String("تنظیمات".to_string()),
        );
    }
    let mut files = BTreeMap::new();
    files.insert(
        format!("assets/{mod_id}/lang/en_us.json"),
        pretty_json(&serde_json::Value::Object(en)),
    );
    files.insert(
        format!("assets/{mod_id}/lang/fa_ir.json"),
        pretty_json(&serde_json::Value::Object(fa)),
    );
    files
}

fn fabric_mod_json(project: &ModProject) -> Vec<u8> {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let mut obj = serde_json::Map::new();
    obj.insert("schemaVersion".into(), serde_json::json!(1));
    obj.insert("id".into(), serde_json::json!(mod_id));
    obj.insert("version".into(), serde_json::json!("${version}"));
    obj.insert(
        "name".into(),
        serde_json::json!(if project.meta.name_en.trim().is_empty() {
            mod_id.clone()
        } else {
            project.meta.name_en.clone()
        }),
    );
    obj.insert(
        "description".into(),
        serde_json::json!(project.meta.description_en),
    );
    obj.insert("authors".into(), serde_json::json!(project.meta.authors));
    obj.insert("license".into(), serde_json::json!(project.meta.license));
    if let Some(icon) = &project.meta.icon {
        if !icon.trim().is_empty() {
            obj.insert("icon".into(), serde_json::json!(icon));
        }
    }
    obj.insert("environment".into(), serde_json::json!("*"));
    let mut main_entrypoints = vec![format!("{pkg}.{main}")];
    if !project.advancements().is_empty() {
        main_entrypoints.push(format!("{pkg}.boot.BlockiaBootProbe"));
    }
    if !project.config_keys().is_empty() {
        main_entrypoints.push(format!("{pkg}.config.BlockiaConfigProbe"));
    }
    obj.insert(
        "entrypoints".into(),
        serde_json::json!({
            "main": main_entrypoints,
            "client": [format!("{pkg}.client.{}Client", pascal_case(mod_id))]
        }),
    );
    obj.insert(
        "depends".into(),
        serde_json::json!({
            "fabricloader": format!(">={}", crate::TARGET_LOADER),
            "minecraft": format!("~{}", crate::TARGET_MINECRAFT),
            "java": format!(">={}", crate::TARGET_JAVA),
            "fabric-api": "*"
        }),
    );
    pretty_json(&serde_json::Value::Object(obj))
}

fn build_gradle(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    format!(
        "plugins {{\n\
\tid 'net.fabricmc.fabric-loom' version \"${{loom_version}}\"\n\
}}\n\
\n\
repositories {{\n\
\t// Loom adds the essential Fabric/Mojang repositories automatically.\n\
}}\n\
\n\
loom {{\n\
\tsplitEnvironmentSourceSets()\n\
\n\
\tmods {{\n\
\t\t\"{mod_id}\" {{\n\
\t\t\tsourceSet sourceSets.main\n\
\t\t\tsourceSet sourceSets.client\n\
\t\t}}\n\
\t}}\n\
}}\n\
\n\
dependencies {{\n\
\tminecraft \"com.mojang:minecraft:${{project.minecraft_version}}\"\n\
\timplementation \"net.fabricmc:fabric-loader:${{project.loader_version}}\"\n\
\timplementation \"net.fabricmc.fabric-api:fabric-api:${{project.fabric_api_version}}\"\n\
}}\n\
\n\
processResources {{\n\
\tdef version = project.version\n\
\tinputs.property \"version\", version\n\
\n\
\tfilesMatching(\"fabric.mod.json\") {{\n\
\t\texpand \"version\": version\n\
\t}}\n\
}}\n\
\n\
tasks.withType(JavaCompile).configureEach {{\n\
\tit.options.release = {java}\n\
}}\n\
\n\
java {{\n\
\twithSourcesJar()\n\
\tsourceCompatibility = JavaVersion.VERSION_{java}\n\
\ttargetCompatibility = JavaVersion.VERSION_{java}\n\
}}\n\
\n\
jar {{\n\
\tdef projectName = project.name\n\
\tinputs.property \"projectName\", projectName\n\
\tfrom(\"LICENSE\") {{\n\
\t\trename {{ \"${{it}}_$projectName\" }}\n\
\t}}\n\
}}\n",
        java = crate::TARGET_JAVA
    )
}

fn settings_gradle(project: &ModProject) -> String {
    format!(
        "pluginManagement {{\n\
\trepositories {{\n\
\t\tmaven {{\n\
\t\t\tname = 'Fabric'\n\
\t\t\turl = 'https://maven.fabricmc.net/'\n\
\t\t}}\n\
\t\tmavenCentral()\n\
\t\tgradlePluginPortal()\n\
\t}}\n\
}}\n\
\n\
rootProject.name = '{}'\n",
        project.meta.mod_id
    )
}

fn gradle_properties(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    format!(
        "# Done to increase the memory available to gradle.\n\
org.gradle.jvmargs=-Xmx1G\n\
org.gradle.parallel=true\n\
org.gradle.configuration-cache=true\n\
\n\
# Fabric Properties (pinned by Blockia)\n\
minecraft_version={mc}\n\
loader_version={loader}\n\
loom_version={loom}\n\
\n\
# Mod Properties\n\
version={version}\n\
group={pkg}\n\
\n\
# Dependencies\n\
fabric_api_version={api}\n",
        mc = project.meta.target.minecraft,
        loader = project.meta.target.loader,
        loom = project.meta.target.loom,
        version = project.meta.version,
        pkg = java_package(mod_id),
        api = project.meta.target.fabric_api,
    )
}

fn wrapper_properties() -> String {
    "distributionBase=GRADLE_USER_HOME\n\
distributionPath=wrapper/dists\n\
distributionUrl=https\\://services.gradle.org/distributions/gradle-9.9.4-bin.zip\n\
networkTimeout=10000\n\
retries=0\n\
retryBackOffMs=500\n\
validateDistributionUrl=true\n\
zipStoreBase=GRADLE_USER_HOME\n\
zipStorePath=wrapper/dists\n"
        .to_string()
}

fn readme_md(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    format!(
        "# {name}\n\n\
{desc_fa}\n\n\
{desc_en}\n\n\
Generated by Blockia for Fabric on Minecraft {mc} (Loader {loader}, Fabric API {api}).\n\n\
## Build\n\n\
1. Install JDK {java}.\n\
2. Run `./gradlew build` (first run needs internet for Minecraft/Fabric artifacts).\n\
3. The jar appears in `build/libs/`; copy it into your Minecraft `mods/` folder with Fabric API.\n\n\
The Blockia credit in this README can be removed freely.\n",
        name = if project.meta.name_en.trim().is_empty() {
            mod_id.clone()
        } else {
            project.meta.name_en.clone()
        },
        desc_fa = project.meta.description_fa,
        desc_en = project.meta.description_en,
        mc = project.meta.target.minecraft,
        loader = project.meta.target.loader,
        api = project.meta.target.fabric_api,
        java = project.meta.target.java,
    )
}

fn license_text(project: &ModProject) -> String {
    format!(
        "{} ({})\n\nThis mod's code and original assets are released under the license above.\nNo Mojang assets are included.\n",
        project.meta.license, project.meta.name_en
    )
}

fn api_notes(project: &ModProject) -> String {
    let mut apis: Vec<String> = [
        "`net.fabricmc.api.ModInitializer` — mod entrypoint (common source set)",
        "`net.fabricmc.api.ClientModInitializer` — client-only entrypoint (client source set)",
        "`net.minecraft.core.Registry` + `BuiltInRegistries` — item/block registration",
        "`net.minecraft.resources.Identifier` — mod namespaced ids",
        "`net.minecraft.world.item.Item`, `Item.Properties`, `BlockItem` — item behavior",
        "`net.minecraft.world.level.block.Block`, `BlockBehaviour.Properties` — block behavior",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    let has_food = project.nodes.values().any(|n| match n {
        Node::Item(item) => project.food_for_item(&item.uuid).is_some(),
        _ => false,
    });
    let has_tool = project.nodes.values().any(|n| match n {
        Node::Item(item) => project.tool_for_item(&item.uuid).is_some(),
        _ => false,
    });
    let has_armor = !project.armor_sets().is_empty();
    let has_model = project.nodes.values().any(|n| matches!(n, Node::Model(_)));
    let has_loot = !project.loot_tables().is_empty();
    if has_tool {
        for api in [
            "`net.minecraft.world.item.ToolMaterial` — custom tier durability, speed, enchantability, repair tag",
            "`net.minecraft.tags.TagKey` — generated repair item tag and material tags",
            "`net.minecraft.tags.BlockTags` — incorrect-blocks-for-drops material tags",
            "`net.minecraft.world.item.BowItem` — bow behavior preset",
            "`net.minecraft.world.item.CrossbowItem` — crossbow behavior preset",
        ] {
            apis.push(api.to_string());
        }
    }
    if has_loot {
        apis.push(
            "`data/<mod>/loot_table/<context>/<id>.json` — pinned 26.4.1 loot pools, weighted item entries, condition/ modifier fields"
                .to_string(),
        );
    }
    if has_model {
        apis.push(
            "`assets/<mod>/models/` JSON — custom box elements, per-face UV, rotation and display transforms"
                .to_string(),
        );
    }
    if !project.professions().is_empty() {
        for api in [
            "`net.minecraft.world.entity.npc.villager.VillagerProfession` + `BuiltInRegistries.VILLAGER_PROFESSION` — custom data-driven profession registered at mod init",
            "`net.minecraft.world.entity.ai.village.poi.PoiType` + `BuiltInRegistries.POINT_OF_INTEREST_TYPE` — workstation job-site POI matching the linked block states",
            "`net.minecraft.world.item.trading.VillagerTrade`, `TradeSet` + `Registries.VILLAGER_TRADE` / `Registries.TRADE_SET` — 26.4.1 data-driven trade offers and level pools",
            "`data/<mod>/villager_trade/`, `trade_set/`, `tags/` + `data/minecraft/tags/point_of_interest_type/acquirable_job_site.json` — trade tables, level sets and job-site tag",
            "`net.minecraft.sounds.SoundEvents` — vanilla villager work sound holder",
        ] {
            apis.push(api.to_string());
        }
    }
    if !project.crops().is_empty() {
        for api in [
            "`net.minecraft.world.level.block.CropBlock` — age property/random tick/bonemeal/farmland base",
            "`net.minecraft.world.level.block.BonemealableBlock` + `BonemealSource` — 26.4.1 bonemeal target/success/perform",
            "`net.minecraft.world.level.block.state.properties.IntegerProperty` — per-crop age 0..stages-1 property matching blockstate models",
            "`net.minecraft.world.item.BlockItem` — seed item placing the crop block on farmland",
            "`data/<mod>/loot_table/blocks/<id>.json` + `minecraft:match_block` age condition — per-stage drops",
        ] {
            apis.push(api.to_string());
        }
    }
    if !project.direct_javas().is_empty() {
        for api in [
            "`custom/` package boundary — user Java is stored verbatim and never overwritten by codegen",
            "`net.minecraft.client.*` imports are rejected in common direct Java files to keep dedicated servers crash-free",
            "direct Java diagnostics are line-mapped before writing (missing semicolon/brace/package/class checks)",
        ] {
            apis.push(api.to_string());
        }
    }
    if !project.config_keys().is_empty() {
        for api in [
            "`com.google.gson` — read/write the runtime `config/<mod>.json` file with typed defaults and clamped values",
            "`net.fabricmc.loader.api.FabricLoader` — locate the game config directory for the generated config file",
            "`net.minecraft.client.gui.screens.Screen`, `net.minecraft.client.Minecraft.setScreenAndShow` + `ClientCommandRegistrationCallback` — in-game `/blockia_config` screen",
        ] {
            apis.push(api.to_string());
        }
    }
    if !project.dimensions().is_empty() {
        for api in [
            "`data/<mod>/dimension/<id>.json` — 26.4.1 LevelStem (dimension type link + flat/noise chunk generator)",
            "`data/<mod>/dimension_type/<id>_type.json` — 26.4.1 DimensionType with sky/fog colors, skylight, ceiling, time, height and coordinate scale",
            "`data/<mod>/dimension_portal/<id>.json` — portal block link is generated as data-only metadata; automatic portal teleport or custom portal logic is not promised",
        ] {
            apis.push(api.to_string());
        }
    }
    if !project.advancements().is_empty() {
        for api in [
            "`data/<mod>/advancement/<id>.json` — 26.4.1 data-driven advancement (parent, display icon/title/description, criteria triggers, requirements, rewards)",
            "`minecraft:inventory_changed` / `minecraft:player_killed_entity` / `minecraft:location` / `minecraft:recipe_unlocked` — trigger criteria with item/entity/biome/recipe conditions",
            "`advancements.<mod>.<path>.title` / `.description` — advancement lang keys in both languages",
        ] {
            apis.push(api.to_string());
        }
    }
    if !project.commands().is_empty() {
        for api in [
            "`net.fabricmc.fabric.api.command.v2.CommandRegistrationCallback` — register custom commands on server start",
            "`com.mojang.brigadier` — literal/argument builders, executes handlers, suggestions providers",
            "`net.minecraft.commands.Commands.hasPermission` + `CommandPermissionLevels` — 26.4.1 permission checks (safe gamemaster default)",
            "`net.minecraft.commands.arguments.StringArgument`, `EntityArgument`, `ItemArgument`, `BlockPosArgument` — 26.4.1 serializable argument types",
        ] {
            apis.push(api.to_string());
        }
    }
    if !project.fluids().is_empty() {
        for api in [
            "`net.minecraft.world.level.material.FlowingFluid` / `Fluid.Properties` — custom source+flowing fluid, drag, fog, bucket key",
            "`net.minecraft.world.level.block.LiquidBlock` + `BuiltInRegistries.FLUID` — registered fluid and placeable liquid block",
            "`net.minecraft.world.item.BucketItem` — bucket item bound to the custom fluid for pickup and placement",
            "`net.fabricmc.fabric.api.client.render.fluid.v1.FluidRenderingRegistry` + `FluidModel.Unbaked` — client still/flow sprites, translucent render layer and animation",
            "`assets/<mod>/textures/block/<id>_still.png.mcmeta` — animated still/flow sprite frame timing (frametime)",
        ] {
            apis.push(api.to_string());
        }
    }
    if !project.machines().is_empty() {
        for api in [
            "`net.minecraft.world.level.block.entity.BlockEntity`, `BlockEntityType` — registered machine block entity + ticker",
            "`net.minecraft.world.level.block.BaseEntityBlock` — machine block with `newBlockEntity`, `getTicker`, right-click menu and `getAnalogOutputSignal`",
            "`net.minecraft.world.level.storage.ValueInput` / `ValueOutput` + `ContainerHelper.saveAllItems/loadAllItems` — 26.4.1 block entity persistence",
            "`net.minecraft.world.Container`, `WorldlyContainer` — inventory slots for hopper sided insertion/extraction",
            "`net.minecraft.world.MenuProvider`, `SimpleMenuProvider` — right-click opens the machine menu",
            "`net.minecraft.world.inventory.ContainerData` / `Slot` — machine menu slots tied to block entity container",
        ] {
            apis.push(api.to_string());
        }
    }
    if !project.guis().is_empty() {
        for api in [
            "`net.minecraft.world.inventory.AbstractContainerMenu` — server-side slot list, `addSlot(Slot)`, `addStandardInventorySlots`, `quickMoveStack`",
            "`net.minecraft.world.inventory.Slot`, `Slot.Section` — pinned 26.4.1 slot definition with section enum",
            "`net.minecraft.world.inventory.MenuType` + `BuiltInRegistries.MENU` — menu type registration (`FeatureFlags.VANILLA_SET`)",
            "`net.minecraft.world.SimpleContainer` / `Container` — container backing slots",
            "`net.minecraft.client.gui.screens.inventory.AbstractContainerScreen` — client screen (`extractBackground` / `extractLabels` with `GuiGraphicsExtractor`)",
            "`net.minecraft.client.gui.screens.MenuScreens.register` + `BuiltInClientRegistries.MENU_SCREEN` — client-only screen registration",
        ] {
            apis.push(api.to_string());
        }
    }
    if !project.sounds().is_empty() {
        for api in [
            "`assets/<mod>/sounds.json` + `assets/<mod>/sounds/<id>.ogg` — client sound events, subtitles, default volume/pitch",
            "`net.minecraft.world.item.Item.Properties.jukeboxPlayable` — music disc item component bound to a data-driven jukebox song",
            "`data/<mod>/jukebox_song/<id>.json` — 26.4.1 jukebox song metadata (sound_event, length_in_seconds, comparator_output)",
            "`data/<mod>/block_sound_set/<id>.json` — 26.4.1 data-driven block break/place/step/hit/fall sound set",
            "`net.minecraft.sounds.SoundEvent.createVariableRangeEvent` — custom sound events for mob ambient/hurt/death sounds",
        ] {
            apis.push(api.to_string());
        }
    }
    if has_armor {
        for api in [
            "`net.minecraft.world.item.equipment.ArmorMaterial` — defense/toughness/knockback/equip-sound material",
            "`net.minecraft.world.item.equipment.ArmorType` — helmet/chestplate/leggings/boots slots",
            "`net.minecraft.world.item.equipment.EquipmentAssets` — equipment asset registry key for layered armor textures",
            "`net.minecraft.world.item.Item.Properties.humanoidArmor` — armor durability/attributes/equippable wiring",
            "`net.minecraft.sounds.SoundEvents` — armor equip sound holder",
        ] {
            apis.push(api.to_string());
        }
    }
    if has_food {
        for api in [
            "`net.minecraft.world.food.FoodProperties` — nutrition/saturation/can-eat component",
            "`net.minecraft.world.item.component.Consumable`, `Consumable.Builder` — consume time, animation, sound, particles",
            "`net.minecraft.world.item.ItemUseAnimation` — eat/drink use animation",
            "`net.minecraft.world.item.consume_effects.ApplyStatusEffectsConsumeEffect` — effects on eat",
            "`net.minecraft.world.effect.MobEffectInstance`, `MobEffects` — food effect ids and strength",
            "`net.minecraft.sounds.SoundEvents` — eat/drink/honey sounds",
            "`net.minecraft.world.item.Items` — vanilla container return items",
        ] {
            apis.push(api.to_string());
        }
    }
    apis.sort();
    format!(
        "# Fabric APIs used by {mod_id}\n\n\
Every Fabric/Minecraft API used in this generated mod is listed here so a\nhuman can audit dependencies before shipping:\n\n{list}\n\n\
Mixins: none.\n",
        mod_id = project.meta.mod_id,
        list = apis
            .iter()
            .map(|a| format!("- {a}"))
            .collect::<Vec<_>>()
            .join("\n")
    )
}

fn loot_table_files(project: &ModProject) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for table in project.loot_tables() {
        crate::loot::validate_pools(&table.pools)
            .map_err(|(msg, _, _, detail)| format!("{}: {msg} ({detail})", table.id))?;
        let path = registry_path(&table.id).unwrap_or(&table.id);
        let value = crate::loot::loot_table_json(table, mod_id);
        files.insert(
            format!(
                "data/{mod_id}/loot_table/{}/{path}.json",
                table.context.folder()
            ),
            pretty_json(&value),
        );
    }
    Ok(files)
}

fn java_double(v: f32) -> String {
    let mut s = format!("{v:.4}");
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.push('0');
    }
    s
}

fn java_sound_expr(project: &ModProject, sound: &str) -> String {
    let (ns, path) = sound.split_once(':').unwrap_or(("minecraft", sound));
    if project.sound_by_id(sound).is_some() {
        format!(
            "SoundEvent.createVariableRangeEvent(Identifier.fromNamespaceAndPath(\"{ns}\", \"{path}\"))"
        )
    } else {
        format!(
            "BuiltInRegistries.SOUND_EVENT.getValue(Identifier.fromNamespaceAndPath(\"{ns}\", \"{path}\"))"
        )
    }
}

fn mob_entity_java(project: &ModProject, mob: &MobNode) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let path = registry_path(&mob.id).unwrap_or(&mob.id);
    let class = pascal_case(path);
    let mut goal_method = String::new();
    let mut goals = String::new();
    if !mob.sentences.is_empty() {
        for (prio, sentence) in mob.sentences.iter().enumerate() {
            let p = prio + 1;
            match sentence.action {
                crate::ir::SentenceAction::Attack | crate::ir::SentenceAction::MoveToward => {
                    goals.push_str(&format!(
                        "\t\tthis.goalSelector.addGoal({p}, new MeleeAttackGoal(this, 1.0, true)); // {}\n",
                        sentence.trigger.label_fa()
                    ));
                }
                crate::ir::SentenceAction::Flee | crate::ir::SentenceAction::Retreat => {
                    goals.push_str(&format!(
                        "\t\tthis.goalSelector.addGoal({p}, new PanicGoal(this, 1.25)); // {}\n",
                        sentence.trigger.label_fa()
                    ));
                }
                crate::ir::SentenceAction::WakeAndWander => {
                    goals.push_str(&format!(
                        "\t\tthis.goalSelector.addGoal({p}, new RandomStrollGoal(this, 1.0)); // {}\n",
                        sentence.trigger.label_fa()
                    ));
                }
                crate::ir::SentenceAction::Swim | crate::ir::SentenceAction::JumpOut => {
                    goals.push_str(&format!(
                        "\t\tthis.goalSelector.addGoal({p}, new FloatGoal(this)); // {}\n",
                        sentence.trigger.label_fa()
                    ));
                }
                other => {
                    goals.push_str(&format!(
                        "\t\t// priority {p}: {} -> {} (see {class}Behavior)\n",
                        sentence.trigger.label_fa(),
                        other.goal_selector()
                    ));
                }
            }
        }
        goal_method = format!("\n\t@Override\n\tprotected void registerGoals() {{\n{goals}\t}}\n");
        goal_method.push_str(&format!(
            "\n\tpublic static String[] behaviorGoalSelectors() {{\n\t\treturn {class}Behavior.GOAL_SELECTORS;\n\t}}\n"
        ));
    }
    if mob.tameable || mob.breedable || mob.rideable {
        goal_method.push_str(&format!(
            "\n\tpublic boolean blockiaTameable() {{ return {}; }}\n\tpublic boolean blockiaBreedable() {{ return {}; }}\n\tpublic boolean blockiaRideable() {{ return {}; }}\n",
            mob.tameable, mob.breedable, mob.rideable
        ));
    }
    let goal_imports = if !mob.sentences.is_empty() {
        "import net.minecraft.world.entity.ai.goal.FloatGoal;\nimport net.minecraft.world.entity.ai.goal.MeleeAttackGoal;\nimport net.minecraft.world.entity.ai.goal.PanicGoal;\nimport net.minecraft.world.entity.ai.goal.RandomStrollGoal;\n"
    } else {
        ""
    };
    format!(
        "package {pkg}.entity;\n\n\
import net.minecraft.core.registries.BuiltInRegistries;\n\
import net.minecraft.resources.Identifier;\n\
import net.minecraft.sounds.SoundEvent;\n\
import net.minecraft.world.entity.EntityType;\n\
import net.minecraft.world.entity.Mob;\n\
import net.minecraft.world.entity.PathfinderMob;\n\
import net.minecraft.world.entity.ai.attributes.AttributeSupplier;\n\
import net.minecraft.world.entity.ai.attributes.Attributes;\n\
{goal_imports}import net.minecraft.world.level.Level;\n\n\
/**\n* Registered mob `{id}`. Behavior: {behavior:?}.\n*/\n\
public class {class} extends PathfinderMob {{\n\
\tpublic {class}(EntityType<? extends {class}> type, Level level) {{\n\
\t\tsuper(type, level);\n\
\t}}\n\n\
\tpublic static AttributeSupplier.Builder createAttributes() {{\n\
\t\treturn Mob.createMobAttributes()\n\
\t\t\t.add(Attributes.MAX_HEALTH, {health})\n\
\t\t\t.add(Attributes.ATTACK_DAMAGE, {damage})\n\
\t\t\t.add(Attributes.MOVEMENT_SPEED, {speed})\n\
\t\t\t.add(Attributes.ARMOR, {armor})\n\
\t\t\t.add(Attributes.KNOCKBACK_RESISTANCE, {knockback});\n\
\t}}\n\n\
\t@Override\n\
\tprotected SoundEvent getAmbientSound() {{\n\
\t\treturn {ambient};\n\
\t}}\n\n\
\t@Override\n\
\tprotected SoundEvent getHurtSound(net.minecraft.world.damagesource.DamageSource source) {{\n\
\t\treturn {hurt};\n\
\t}}\n\n\
\t@Override\n\
\tprotected SoundEvent getDeathSound() {{\n\
\t\treturn {death};\n\
\t}}\n{goal_method}}}\n",
        pkg = pkg,
        id = mob.id,
        behavior = mob.behavior,
        class = class,
        health = java_double(mob.max_health),
        damage = java_double(mob.attack_damage),
        speed = java_double(mob.movement_speed),
        armor = java_double(mob.armor),
        knockback = java_double(mob.knockback_resistance),
        ambient = java_sound_expr(project, &mob.ambient_sound),
        hurt = java_sound_expr(project, &mob.hurt_sound),
        death = java_sound_expr(project, &mob.death_sound),
        goal_method = goal_method,
        goal_imports = goal_imports,
    )
}

fn mob_behavior_java(project: &ModProject, mob: &MobNode) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let path = registry_path(&mob.id).unwrap_or(&mob.id);
    let class = pascal_case(path);
    let mut sentences = String::new();
    for (i, sentence) in mob.sentences.iter().enumerate() {
        sentences.push_str(&format!(
            "\"{}|{:?}|{:?}|r={:.1}|cd={:.1}\", ",
            i + 1,
            sentence.trigger,
            sentence.action,
            sentence.radius,
            sentence.cooldown_secs
        ));
    }
    let mut selectors = String::new();
    for sentence in &mob.sentences {
        selectors.push_str(&format!("\"{}\", ", sentence.action.goal_selector()));
    }
    format!(
        "package {pkg}.entity;\n\n/**\n* Ordered behavior sentences («اول این، بعد این») and presets for `{id}`.\n* Priority 1 is evaluated before priority 2; each sentence maps to a goal selector.\n*/\npublic final class {class}Behavior {{\n\tprivate {class}Behavior() {{}}\n\tpublic static final String[] SENTENCES = {{{sentences}}};\n\tpublic static final String[] GOAL_SELECTORS = {{{selectors}}};\n\tpublic static final boolean TAMEABLE = {tameable};\n\tpublic static final boolean BREEDABLE = {breedable};\n\tpublic static final boolean RIDEABLE = {rideable};\n\tpublic static final String TAME_ITEM = \"{tame_item}\";\n\tpublic static final String BREED_ITEM = \"{breed_item}\";\n}}\n",
        pkg = pkg,
        id = mob.id,
        class = class,
        sentences = sentences,
        selectors = selectors,
        tameable = mob.tameable,
        breedable = mob.breedable,
        rideable = mob.rideable,
        tame_item = mob.tame_item.replace('"', ""),
        breed_item = mob.breed_item.replace('"', ""),
    )
}

fn mob_renderer_java(project: &ModProject, mob: &MobNode) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let path = registry_path(&mob.id).unwrap_or(&mob.id);
    let class = pascal_case(path);
    format!(
        "package {pkg}.client;\n\n\
import net.minecraft.client.renderer.entity.EntityRenderer;\n\
import net.minecraft.client.renderer.entity.EntityRendererProvider;\n\
import net.minecraft.client.renderer.entity.state.EntityRenderState;\n\
import net.minecraft.resources.Identifier;\n\
import {pkg}.entity.{class};\n\n\
/**\n* Renderer for `{id}` using the project texture `{tex}` when provided.\n*/\n\
public class {class}Renderer extends EntityRenderer<{class}, EntityRenderState> {{\n\
\tpublic static final Identifier TEXTURE = Identifier.fromNamespaceAndPath(\"{mod_id}\", \"textures/entity/{path}.png\");\n\n\
\tpublic {class}Renderer(EntityRendererProvider.Context context) {{\n\
\t\tsuper(context);\n\
\t\tthis.shadowRadius = 0.5f;\n\
\t}}\n\n\
\t@Override\n\
\tpublic EntityRenderState createRenderState() {{\n\
\t\treturn new EntityRenderState();\n\
\t}}\n\
}}\n",
        pkg = pkg,
        class = class,
        id = mob.id,
        mod_id = mod_id,
        path = path,
        tex = if mob.texture_ref.is_some() {
            "user texture"
        } else {
            "generated fallback"
        },
    )
}

fn mob_animations_java(
    project: &ModProject,
    mob: &MobNode,
    model: &crate::ir::ModelNode,
) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let path = registry_path(&mob.id).unwrap_or(&mob.id);
    let class = pascal_case(path);
    let mut clips = String::new();
    let mut fields = String::new();
    for anim in &model.animations {
        let up = upper_snake(&anim.name);
        clips.push_str(&format!("\"{}\", ", anim.name));
        fields.push_str(&format!(
            "\tpublic static final float {up}_LENGTH = {};\n\tpublic static final boolean {up}_LOOPED = {};\n",
            java_float(anim.length),
            anim.looped
        ));
        for track in &anim.tracks {
            let bone = upper_snake(&track.bone);
            let mut rows = String::new();
            for kf in &track.keyframes {
                let ease = match kf.easing {
                    crate::ir::AnimationEasing::Linear => 0,
                    crate::ir::AnimationEasing::EaseIn => 1,
                    crate::ir::AnimationEasing::EaseOut => 2,
                    crate::ir::AnimationEasing::EaseInOut => 3,
                };
                rows.push_str(&format!(
                    "{{{}f, {}f, {}f, {}f, {}f, {}f, {}f, {}f}}, ",
                    kf.time,
                    kf.rotation[0],
                    kf.rotation[1],
                    kf.rotation[2],
                    kf.position[0],
                    kf.position[1],
                    kf.position[2],
                    ease
                ));
            }
            fields.push_str(&format!(
                "\tpublic static final String {up}_{bone}_BONE = \"{}\";\n\tpublic static final float[][] {up}_{bone}_KEYFRAMES = {{{rows}}};\n",
                track.bone
            ));
        }
    }
    format!(
        "package {pkg}.client;\n\n/**\n* Deterministic keyframe animation data for `{id}` generated by Blockia.\n* Columns: time, rotX, rotY, rotZ, posX, posY, posZ, easing(0=linear,1=in,2=out,3=inout).\n*/\npublic final class {class}Animations {{\n\tprivate {class}Animations() {{}}\n\tpublic static final String[] CLIPS = {{{clips}}};\n{fields}}}\n",
        pkg = pkg,
        id = mob.id,
        class = class,
        clips = clips,
        fields = fields
    )
}

fn mod_entities_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let mobs = sorted_mobs(project);
    let mut fields = String::new();
    let mut regs = String::new();
    for mob in &mobs {
        let path = registry_path(&mob.id).unwrap_or(&mob.id);
        let field = upper_snake(path);
        let class = pascal_case(path);
        fields.push_str(&format!(
            "\tpublic static final EntityType<{class}> {field} = Registry.register(BuiltInRegistries.ENTITY_TYPE, {main}.id(\"{path}\"), EntityType.Builder.of({class}::new, {}).sized({}, {}).eyeHeight({}).clientTrackingRange(8).build(ResourceKey.create(Registries.ENTITY_TYPE, {main}.id(\"{path}\"))));\n",
            mob.spawn.group.mc_const(),
            java_float(mob.width),
            java_float(mob.height),
            java_float(mob.eye_height),
        ));
        regs.push_str(&format!(
            "\t\tFabricDefaultAttributeRegistry.register({field}, {class}.createAttributes());\n"
        ));
    }
    let mut entity_imports = String::new();
    for mob in &mobs {
        let path = registry_path(&mob.id).unwrap_or(&mob.id);
        entity_imports.push_str(&format!("import {pkg}.entity.{};\n", pascal_case(path)));
    }
    format!(
        "package {pkg}.registry;\n\n\
import net.fabricmc.fabric.api.object.builder.v1.entity.FabricDefaultAttributeRegistry;\n\
import net.minecraft.core.Registry;\n\
import net.minecraft.core.registries.BuiltInRegistries;\n\
import net.minecraft.core.registries.Registries;\n\
import net.minecraft.resources.ResourceKey;\n\
import net.minecraft.world.entity.EntityType;\n\
import net.minecraft.world.entity.MobCategory;\n\
import {pkg}.{main};\n{entity_imports}\n\
public final class ModEntities {{\n\
\tprivate ModEntities() {{}}\n\n\
{fields}\n\
\tpublic static void register() {{\n{regs}\t}}\n\
}}\n",
        pkg = pkg,
        main = main,
        entity_imports = entity_imports,
        fields = fields,
        regs = regs
    )
}

fn biome_java_ref(biome: &str) -> (String, String) {
    let body = biome.trim().strip_prefix('#').unwrap_or(biome.trim());
    let (ns, path) = body.split_once(':').unwrap_or(("minecraft", body));
    (ns.to_string(), path.to_string())
}

fn biome_selector_java(biomes: &[String]) -> String {
    let mut expr = String::new();
    for (i, biome) in biomes.iter().enumerate() {
        let (ns, path) = biome_java_ref(biome);
        let part = if biome.trim().starts_with('#') {
            format!(
                "BiomeSelectors.tag(TagKey.create(Registries.BIOME, Identifier.fromNamespaceAndPath(\"{ns}\", \"{path}\")))"
            )
        } else {
            format!(
                "BiomeSelectors.includeByKey(ResourceKey.create(Registries.BIOME, Identifier.fromNamespaceAndPath(\"{ns}\", \"{path}\")))"
            )
        };
        if i == 0 {
            expr = part;
        } else {
            expr.push_str(&format!(".or({part})"));
        }
    }
    expr
}

pub fn biome_files(project: &ModProject) -> BTreeMap<String, Vec<u8>> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for biome in project.biomes() {
        let path = registry_path(&biome.id).unwrap_or(&biome.id);
        files.insert(
            format!("data/{mod_id}/worldgen/biome/{path}.json"),
            pretty_json(&crate::biome::biome_json(biome)),
        );
    }
    files
}

fn mod_biomes_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let biomes = project.biomes();
    let mut fields = String::new();
    let mut placements = String::new();
    let mut entries = Vec::new();
    let mut has_end = false;
    let mut has_nether = false;
    for biome in &biomes {
        let path = registry_path(&biome.id).unwrap_or(&biome.id);
        let field = upper_snake(path);
        fields.push_str(&format!(
            "\tpublic static final ResourceKey<Biome> {field} = ResourceKey.create(Registries.BIOME, {main}.id(\"{path}\"));\n"
        ));
        match biome.dimension {
            crate::ir::SpawnDimension::End => {
                has_end = true;
                placements.push_str(&format!(
                    "\t\tTheEndBiomes.addHighlandsBiome({field}, {:.2});\n",
                    biome.placement_weight
                ));
            }
            crate::ir::SpawnDimension::Nether => {
                has_nether = true;
                let temp = (biome.temperature / 2.0).clamp(-1.0, 1.0);
                let humidity = biome.downfall.clamp(0.0, 1.0);
                placements.push_str(&format!(
                    "\t\tNetherBiomes.addNetherBiome({field}, Climate.target({:.2}f, {:.2}f, 0.50f, 0.50f, 0.00f, 0.00f));\n",
                    temp, humidity
                ));
            }
            crate::ir::SpawnDimension::Overworld => {
                placements.push_str(&format!(
                    "\t\t// {} stays registry-only: Fabric has no stable overworld biome insertion API.\n",
                    biome.id
                ));
            }
        }
        entries.push(format!(
            "\"{}\"",
            crate::biome::biome_placement_summary(biome)
        ));
    }
    let mut imports = String::from(
        "import net.minecraft.core.registries.Registries;\n\
import net.minecraft.resources.ResourceKey;\n\
import net.minecraft.world.level.biome.Biome;\n",
    );
    if has_end {
        imports.push_str("import net.fabricmc.fabric.api.biome.v1.TheEndBiomes;\n");
    }
    if has_nether {
        imports.push_str("import net.fabricmc.fabric.api.biome.v1.NetherBiomes;\n");
        imports.push_str("import net.minecraft.world.level.biome.Climate;\n");
    }
    imports.push_str(&format!("import {pkg}.{main};\n"));
    format!(
        "package {pkg}.registry;\n\n{imports}\n\
/**\n\
* Biome placement hooks generated by Blockia.\n\
* End and Nether biomes use Fabric's stable biome placement APIs;\n\
* Overworld custom biomes are registry-only and explained in the UI.\n\
*/\n\
public final class ModBiomes {{\n\
\tprivate ModBiomes() {{}}\n\
\tpublic static final String[] PLACED = {{{entries}}};\n\
{fields}\n\
\tpublic static void register() {{\n{placements}\t\t{main}.LOGGER.info(\"Blockia biomes: {{}}\", PLACED.length == 0 ? \"(none)\" : String.join(\";\", PLACED));\n\
\t}}\n\
}}\n",
        pkg = pkg,
        imports = imports,
        entries = entries.join(", "),
        fields = fields,
        placements = placements,
        main = main
    )
}

pub fn particle_files(project: &ModProject) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for particle in project.particles() {
        let path = registry_path(&particle.id).unwrap_or(&particle.id);
        files.insert(
            format!("assets/{mod_id}/particles/{path}.json"),
            pretty_json(&crate::particle::particle_asset_json(particle, mod_id)),
        );
        for frame in 0..particle.frame_count.max(1) {
            let pixels = crate::particle::particle_frame_pixels(particle, frame);
            files.insert(
                format!("assets/{mod_id}/textures/particle/{path}_{frame}.png"),
                crate::texture::encode_png_rgba(16, 16, &pixels)?,
            );
        }
    }
    Ok(files)
}

fn particle_class_java(project: &ModProject, particle: &crate::ir::ParticleNode) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let path = registry_path(&particle.id).unwrap_or(&particle.id);
    let class = format!("{}Particle", pascal_case(path));
    let motion = particle.motion.mc_const();
    let speed = format!("{:.4}", particle.speed);
    let frame_count = particle.frame_count.max(1);
    let frame_ticks = particle.frame_ticks.max(1);
    let total = particle.total_ticks();
    let motion_setup = match particle.motion {
        crate::ir::ParticleMotion::Rise => {
            format!("\t\tthis.setParticleSpeed(0.0, {speed}, 0.0);\n")
        }
        crate::ir::ParticleMotion::Fall => {
            format!("\t\tthis.setParticleSpeed(0.0, -{speed}, 0.0);\n")
        }
        crate::ir::ParticleMotion::Spiral | crate::ir::ParticleMotion::Burst => String::new(),
    };
    let spiral_tick = match particle.motion {
        crate::ir::ParticleMotion::Spiral => "\t\tif (MOTION == 2) {\n\t\t\tdouble angle = this.age * 0.4;\n\t\t\tthis.setParticleSpeed(Math.cos(angle) * SPEED, 0.015, Math.sin(angle) * SPEED);\n\t\t}\n".to_string(),
        crate::ir::ParticleMotion::Burst => "\t\tif (MOTION == 3 && this.age == 0) {\n\t\t\tdouble a = this.random.nextDouble() * Math.PI * 2.0;\n\t\t\tthis.setParticleSpeed(Math.cos(a) * SPEED * 2.0, (this.random.nextDouble() - 0.2) * SPEED * 2.0, Math.sin(a) * SPEED * 2.0);\n\t\t}\n".to_string(),
        _ => String::new(),
    };
    format!(
        "package {pkg}.client;\n\n\
import com.blockia.firecraft.{main};\n\
import net.minecraft.client.Minecraft;\n\
import net.minecraft.client.multiplayer.ClientLevel;\n\
import net.minecraft.client.particle.SingleQuadParticle;\n\
import net.minecraft.client.renderer.texture.TextureAtlasSprite;\n\
import net.minecraft.data.AtlasIds;\n\n\
/**\n\
* Animated particle `{id}` generated by Blockia.\n\
* Frames advance every FRAME_TICKS ticks; total lifetime = FRAME_COUNT * FRAME_TICKS.\n\
*/\n\
public class {class} extends SingleQuadParticle {{\n\
\tprivate static final int FRAME_COUNT = {frame_count};\n\
\tprivate static final int FRAME_TICKS = {frame_ticks};\n\
\tprivate static final int TOTAL_TICKS = {total};\n\
\tprivate static final int MOTION = {motion};\n\
\tprivate static final double SPEED = {speed};\n\n\
\tpublic {class}(ClientLevel level, double x, double y, double z, double xd, double yd, double zd) {{\n\
\t\tsuper(level, x, y, z, xd, yd, zd, sprite(0));\n\
\t\tthis.setLifetime(TOTAL_TICKS);\n\
\t\tthis.setSize(0.12F, 0.12F);\n\
{motion_setup}\t}}\n\n\
\tprivate static TextureAtlasSprite sprite(int frame) {{\n\
\t\treturn Minecraft.getInstance().getAtlasManager().getAtlasOrThrow(AtlasIds.PARTICLES)\n\
\t\t\t.getSprite({main}.id(\"{path}_\" + frame));\n\
\t}}\n\n\
\t@Override\n\
\tpublic void tick() {{\n\
\t\tint frame = Math.min(FRAME_COUNT - 1, (this.age / FRAME_TICKS) % FRAME_COUNT);\n\
\t\tthis.setSprite(sprite(frame));\n\
{spiral_tick}\t\tsuper.tick();\n\
\t}}\n\n\
\t@Override\n\
\tpublic SingleQuadParticle.Layer getLayer() {{\n\
\t\treturn SingleQuadParticle.Layer.TRANSLUCENT;\n\
\t}}\n\
}}\n",
        pkg = pkg,
        main = main,
        id = particle.id,
        class = class,
        frame_count = frame_count,
        frame_ticks = frame_ticks,
        total = total,
        motion = motion,
        speed = speed,
        motion_setup = motion_setup,
        spiral_tick = spiral_tick,
        path = path
    )
}

fn mod_particles_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let particles = project.particles();
    let mut fields = String::new();
    let mut entries = Vec::new();
    for particle in &particles {
        let path = registry_path(&particle.id).unwrap_or(&particle.id);
        let field = upper_snake(path);
        fields.push_str(&format!(
            "\tpublic static final SimpleParticleType {field} = Registry.register(BuiltInRegistries.PARTICLE_TYPE, {main}.id(\"{path}\"), new ModParticleType(false));\n"
        ));
        entries.push(format!(
            "\"{}\"",
            crate::particle::particle_summary(project, particle)
        ));
    }
    format!(
        "package {pkg}.registry;\n\n\
import net.minecraft.core.Registry;\n\
import net.minecraft.core.particles.SimpleParticleType;\n\
import net.minecraft.core.registries.BuiltInRegistries;\n\
import {pkg}.{main};\n\n\
/**\n\
* Particle types generated by Blockia. Client providers live in the client source set.\n\
*/\n\
public final class ModParticles {{\n\
\tprivate ModParticles() {{}}\n\
\tpublic static final class ModParticleType extends SimpleParticleType {{\n\
\t\tpublic ModParticleType(boolean overrideLimiter) {{ super(overrideLimiter); }}\n\
\t}}\n\
\tpublic static final String[] ENTRIES = {{{entries}}};\n\
{fields}\n\
\tpublic static void register() {{\n\
\t\t{main}.LOGGER.info(\"Blockia particles: {{}}\", ENTRIES.length == 0 ? \"(none)\" : String.join(\";\", ENTRIES));\n\
\t}}\n\
}}\n",
        pkg = pkg,
        main = main,
        entries = entries.join(", "),
        fields = fields
    )
}

pub fn crop_files(project: &ModProject) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for crop in project.crops() {
        let path = registry_path(&crop.id).unwrap_or(&crop.id);
        files.insert(
            format!("assets/{mod_id}/blockstates/{path}.json"),
            pretty_json(&crate::crop::crop_blockstate_json(crop)),
        );
        for age in 0..crop.stages {
            files.insert(
                format!("assets/{mod_id}/models/block/{path}_stage{age}.json"),
                pretty_json(&crate::crop::crop_stage_model_json(crop, age)),
            );
            files.insert(
                format!("assets/{mod_id}/textures/block/{path}_stage{age}.png"),
                crate::texture::encode_png_rgba(
                    16,
                    16,
                    &crate::crop::crop_stage_pixels(crop, age),
                )?,
            );
        }
        let seed_path = registry_path(&crop.seed_item).unwrap_or(&crop.seed_item);
        files.insert(
            format!("assets/{mod_id}/models/item/{seed_path}.json"),
            pretty_json(&serde_json::json!({
                "parent": "minecraft:item/generated",
                "textures": { "layer0": format!("{mod_id}:item/{seed_path}") }
            })),
        );
        files.insert(
            format!("assets/{mod_id}/textures/item/{seed_path}.png"),
            crate::texture::encode_png_rgba(16, 16, &crate::crop::seed_texture_pixels(crop))?,
        );
        files.insert(
            format!("data/{mod_id}/loot_table/blocks/{path}.json"),
            pretty_json(&crate::crop::crop_loot_json(crop)),
        );
    }
    Ok(files)
}

fn mod_crops_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let crops = project.crops();
    let entries: Vec<String> = crops
        .iter()
        .map(|c| format!("\"{}\"", crate::crop::crop_summary(c)))
        .collect();
    let mut imports = String::new();
    let mut fields = String::new();
    for crop in &crops {
        let path = registry_path(&crop.id).unwrap_or(&crop.id);
        let cls = pascal_case(path);
        let field = upper_snake(path);
        imports.push_str(&format!("import {pkg}.block.{cls}Block;\n"));
        fields.push_str(&format!(
            "\tpublic static final {cls}Block {field} = Registry.register(BuiltInRegistries.BLOCK, {main}.id(\"{path}\"), new {cls}Block(BlockBehaviour.Properties.of().mapColor(MapColor.PLANT).noCollision().randomTicks().instabreak().sound(BlockSoundSets.CROP).setId(ResourceKey.create(Registries.BLOCK, {main}.id(\"{path}\")))));\n"
        ));
    }
    r#"package __PKG__.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.level.block.sounds.BlockSoundSets;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.material.MapColor;
__IMPORTS__import __PKG__.__MAIN__;

/**
* Crop blocks generated by Blockia. Seed items are registered in ModItems.
*/
public final class ModCrops {
	private ModCrops() {}
	public static final String[] ENTRIES = {__ENTRIES__};
__FIELDS__
	public static void register() {
		__MAIN__.LOGGER.info("Blockia crops: {}", ENTRIES.length == 0 ? "(none)" : String.join(";", ENTRIES));
	}
}
"#
        .replace("__PKG__", &pkg)
        .replace("__MAIN__", &main)
        .replace("__IMPORTS__", &imports)
        .replace("__ENTRIES__", &entries.join(", "))
        .replace("__FIELDS__", &fields)
}

fn crop_block_java(project: &ModProject, crop: &crate::ir::CropNode) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let path = registry_path(&crop.id).unwrap_or(&crop.id);
    let cls = pascal_case(path);
    let seed_path = registry_path(&crop.seed_item).unwrap_or(&crop.seed_item);
    let seed_field = upper_snake(seed_path);
    let farm_ns = crop
        .farmland_block
        .split_once(':')
        .map(|(n, _)| n)
        .unwrap_or("minecraft");
    let farm_path = crop
        .farmland_block
        .split_once(':')
        .map(|(_, p)| p)
        .unwrap_or(&crop.farmland_block);
    let template = r#"package __PKG__.block;

import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.ItemLike;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.LevelReader;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.BonemealSource;
import net.minecraft.world.level.block.CropBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.StateDefinition;
import net.minecraft.world.level.block.state.properties.IntegerProperty;
import __PKG__.registry.ModItems;

/**
* Crop `__ID__` generated by Blockia: __STAGES__ stages (age 0..__MAX_AGE__),
* configurable growth speed/light/farmland/bonemeal, shared seed item and
* per-stage loot tables.
*/
public class __CLASS__Block extends CropBlock {
	public static final IntegerProperty AGE = IntegerProperty.create("age", 0, __MAX_AGE__);
	private static final int GROWTH_SPEED = __GROWTH__;
	private static final int LIGHT_NEED = __LIGHT__;
	private static final boolean FARMLAND_REQUIRED = __FARM__;
	private static final Identifier FARMLAND_ID = Identifier.fromNamespaceAndPath("__FARM_NS__", "__FARM_PATH__");
	private static final boolean BONEMEAL_ENABLED = __BONE__;
	private static final int BONEMEAL_STAGES = __BONE_STAGES__;

	public __CLASS__Block(Properties properties) {
		super(properties);
		this.registerDefaultState(this.stateDefinition.any().setValue(AGE, 0));
	}

	@Override
	protected IntegerProperty getAgeProperty() {
		return AGE;
	}

	@Override
	public int getMaxAge() {
		return __MAX_AGE__;
	}

	@Override
	protected void createBlockStateDefinition(StateDefinition.Builder<Block, BlockState> builder) {
		builder.add(AGE);
	}

	@Override
	protected ItemLike getBaseSeedId() {
		return ModItems.__SEED_FIELD__;
	}

	@Override
	protected boolean mayPlaceOn(BlockState state, BlockGetter level, BlockPos pos) {
		if (!FARMLAND_REQUIRED) {
			return true;
		}
		Block farmland = BuiltInRegistries.BLOCK.getValue(FARMLAND_ID);
		return farmland != null && state.is(farmland);
	}

	@Override
	protected void randomTick(BlockState state, ServerLevel level, BlockPos pos, RandomSource random) {
		if (level.getRawBrightness(pos, 0) < LIGHT_NEED) {
			return;
		}
		int age = this.getAge(state);
		if (age >= this.getMaxAge()) {
			return;
		}
		int modulus = Math.max(1, (int) (25.0F / GROWTH_SPEED) + 1);
		if (random.nextInt(modulus) == 0) {
			level.setBlock(pos, state.setValue(AGE, Math.min(this.getMaxAge(), age + 1)), 2);
		}
	}

	@Override
	public boolean isValidBonemealTarget(LevelReader level, BlockPos pos, BlockState state, BonemealSource source) {
		return BONEMEAL_ENABLED && !this.isMaxAge(state);
	}

	@Override
	public boolean isBonemealSuccess(Level level, RandomSource random, BlockPos pos, BlockState state, BonemealSource source) {
		return BONEMEAL_ENABLED;
	}

	@Override
	public void performBonemeal(ServerLevel level, RandomSource random, BlockPos pos, BlockState state, BonemealSource source) {
		if (!BONEMEAL_ENABLED) {
			return;
		}
		int next = Math.min(this.getMaxAge(), this.getAge(state) + BONEMEAL_STAGES);
		level.setBlock(pos, state.setValue(AGE, next), 2);
	}

	@Override
	protected int getBonemealAgeIncrease(Level level) {
		return BONEMEAL_STAGES;
	}
}
"#;
    template
        .replace("__PKG__", &pkg)
        .replace("__CLASS__", &cls)
        .replace("__ID__", &crop.id)
        .replace("__STAGES__", &crop.stages.to_string())
        .replace("__MAX_AGE__", &crate::crop::max_age(crop).to_string())
        .replace("__GROWTH__", &crop.growth_speed.to_string())
        .replace("__LIGHT__", &crop.light_need.to_string())
        .replace(
            "__FARM__",
            if crop.farmland_required {
                "true"
            } else {
                "false"
            },
        )
        .replace("__FARM_NS__", farm_ns)
        .replace("__FARM_PATH__", farm_path)
        .replace("__BONE__", if crop.bonemeal { "true" } else { "false" })
        .replace("__BONE_STAGES__", &crop.bonemeal_stages.to_string())
        .replace("__SEED_FIELD__", &seed_field)
}

pub fn machine_files(project: &ModProject) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for machine in project.machines() {
        let path = registry_path(&machine.id).unwrap_or(&machine.id);
        let pixels = crate::machine::machine_texture_pixels(machine);
        files.insert(
            format!("assets/{mod_id}/textures/block/{path}.png"),
            crate::texture::encode_png_rgba(16, 16, &pixels)?,
        );
        let block_model = serde_json::json!({
            "parent": "minecraft:block/cube_all",
            "textures": { "all": format!("{mod_id}:block/{path}") }
        });
        files.insert(
            format!("assets/{mod_id}/models/block/{path}.json"),
            pretty_json(&block_model),
        );
        let blockstate = serde_json::json!({
            "variants": {
                "": { "model": format!("{mod_id}:block/{path}") }
            }
        });
        files.insert(
            format!("assets/{mod_id}/blockstates/{path}.json"),
            pretty_json(&blockstate),
        );
        let item_model = serde_json::json!({
            "parent": format!("{mod_id}:block/{path}")
        });
        files.insert(
            format!("assets/{mod_id}/models/item/{path}.json"),
            pretty_json(&item_model),
        );
        let loot = serde_json::json!({
            "pools": [{
                "bonus_rolls": 0,
                "entries": [{ "name": machine.id, "type": "minecraft:item" }],
                "rolls": 1
            }],
            "random_sequence": format!("{mod_id}:blocks/{path}"),
            "type": "minecraft:block"
        });
        files.insert(
            format!("data/{mod_id}/loot_table/blocks/{path}.json"),
            pretty_json(&loot),
        );
        let screen = crate::machine::machine_screen_model(project, machine);
        if let Some(synthetic) = screen.synthetic_gui.as_ref() {
            let width = crate::gui::GUI_WIDTH;
            let height = crate::gui::gui_height(synthetic);
            let bg = crate::gui::gui_background_pixels(project, synthetic);
            files.insert(
                format!(
                    "assets/{mod_id}/textures/gui/{}.png",
                    screen.background_path
                ),
                crate::texture::encode_png_rgba(width, height, &bg)?,
            );
        }
    }
    Ok(files)
}

fn mod_machine_blocks_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let machines = project.machines();
    let mut imports = String::new();
    let mut fields = String::new();
    for machine in &machines {
        let path = registry_path(&machine.id).unwrap_or(&machine.id);
        let cls = pascal_case(path);
        let field = upper_snake(path);
        imports.push_str(&format!("import {pkg}.block.{cls}Block;\n"));
        let (sound, map, strength) = match machine.preset {
            crate::ir::MachinePreset::Furnace | crate::ir::MachinePreset::Crusher => {
                ("METAL", "METAL", "3.5f")
            }
            crate::ir::MachinePreset::Chest => ("WOOD", "WOOD", "2.5f"),
            crate::ir::MachinePreset::Tank => ("GLASS", "WATER", "3.0f"),
        };
        fields.push_str(&format!(
            "\tpublic static final {cls}Block {field} = Registry.register(BuiltInRegistries.BLOCK, {main}.id(\"{path}\"), new {cls}Block(BlockBehaviour.Properties.of().strength({strength}, {strength}).sound(BlockSoundSets.{sound}).mapColor(MapColor.{map}).setId(ResourceKey.create(Registries.BLOCK, {main}.id(\"{path}\")))));\n"
        ));
    }
    r#"package __PKG__.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.level.block.sounds.BlockSoundSets;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.material.MapColor;
__IMPORTS__import __PKG__.__MAIN__;

/**
* Machine blocks generated by Blockia. Block items are registered in ModItems.
*/
public final class ModMachineBlocks {
	private ModMachineBlocks() {}
__FIELDS__
	public static void register() {
		// Registration happens at class-load time; this forces initialization.
	}
}
"#
    .replace("__PKG__", &pkg)
    .replace("__MAIN__", &main)
    .replace("__IMPORTS__", &imports)
    .replace("__FIELDS__", &fields)
}

fn mod_machines_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let machines = project.machines();
    let entries: Vec<String> = machines
        .iter()
        .map(|m| format!("\"{}\"", crate::machine::machine_summary(project, m)))
        .collect();
    let mut imports = String::new();
    let mut fields = String::new();
    for machine in &machines {
        let path = registry_path(&machine.id).unwrap_or(&machine.id);
        let cls = pascal_case(path);
        let field = upper_snake(path);
        imports.push_str(&format!("import {pkg}.blockentity.{cls}BlockEntity;\n"));
        imports.push_str(&format!("import {pkg}.menu.{cls}Menu;\n"));
        fields.push_str(&format!(
            "\tpublic static final BlockEntityType<{cls}BlockEntity> {field}_BE = Registry.register(BuiltInRegistries.BLOCK_ENTITY_TYPE, {main}.id(\"{path}\"), new BlockEntityType<>({cls}BlockEntity::new, Set.of(ModMachineBlocks.{field})));\n\
\tpublic static final MenuType<{cls}Menu> {field}_MENU = Registry.register(BuiltInRegistries.MENU, {main}.id(\"{path}\"), new MenuType<>({cls}Menu::new, FeatureFlags.VANILLA_SET));\n"
        ));
    }
    r#"package __PKG__.registry;

import java.util.Set;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.flag.FeatureFlags;
import net.minecraft.world.inventory.MenuType;
import net.minecraft.world.level.block.entity.BlockEntityType;
__IMPORTS__import __PKG__.__MAIN__;

/**
* Machine block entities and menu types generated by Blockia.
*/
public final class ModMachines {
	private ModMachines() {}
	public static final String[] ENTRIES = {__ENTRIES__};
__FIELDS__
	public static void register() {
		__MAIN__.LOGGER.info("Blockia machines: {}", ENTRIES.length == 0 ? "(none)" : String.join(";", ENTRIES));
	}
}
"#
        .replace("__PKG__", &pkg)
        .replace("__MAIN__", &main)
        .replace("__IMPORTS__", &imports)
        .replace("__ENTRIES__", &entries.join(", "))
        .replace("__FIELDS__", &fields)
}

fn machine_arrays(machine: &crate::ir::MachineNode) -> String {
    let inputs: Vec<String> = machine
        .processes
        .iter()
        .map(|p| format!("\"{}\"", p.input_item.trim()))
        .collect();
    let outputs: Vec<String> = machine
        .processes
        .iter()
        .map(|p| format!("\"{}\"", p.output_item.trim()))
        .collect();
    let in_counts: Vec<String> = machine
        .processes
        .iter()
        .map(|p| p.input_count.to_string())
        .collect();
    let out_counts: Vec<String> = machine
        .processes
        .iter()
        .map(|p| p.output_count.to_string())
        .collect();
    let ticks: Vec<String> = machine
        .processes
        .iter()
        .map(|p| p.process_ticks.to_string())
        .collect();
    "private static final int NUMBER_OF_PROCESSES = __N__;\n\tprivate static final String[] PROCESS_INPUT = new String[]{__IN__};\n\tprivate static final String[] PROCESS_OUTPUT = new String[]{__OUT__};\n\tprivate static final int[] PROCESS_INPUT_COUNT = new int[]{__IC__};\n\tprivate static final int[] PROCESS_OUTPUT_COUNT = new int[]{__OC__};\n\tprivate static final int[] PROCESS_TICKS = new int[]{__T__};"
        .replace("__N__", &machine.processes.len().to_string())
        .replace("__IN__", &inputs.join(", "))
        .replace("__OUT__", &outputs.join(", "))
        .replace("__IC__", &in_counts.join(", "))
        .replace("__OC__", &out_counts.join(", "))
        .replace("__T__", &ticks.join(", "))
}

fn machine_block_entity_java(project: &ModProject, machine: &crate::ir::MachineNode) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let path = registry_path(&machine.id).unwrap_or(&machine.id);
    let cls = pascal_case(path);
    let fuel_slot = machine.fuel_slot.map(|s| s as i32).unwrap_or(-1);
    let redstone = match machine.redstone_mode {
        crate::ir::MachineRedstoneMode::Ignored => 0,
        crate::ir::MachineRedstoneMode::RequiresSignal => 1,
        crate::ir::MachineRedstoneMode::Inverted => 2,
    };
    let is_chest = machine.preset == crate::ir::MachinePreset::Chest;
    let get_slots = if is_chest {
        "\t\tint[] all = new int[SLOT_COUNT];\n\t\tfor (int i = 0; i < SLOT_COUNT; i++) {\n\t\t\tall[i] = i;\n\t\t}\n\t\treturn all;"
    } else if fuel_slot >= 0 {
        "\t\tif (side == Direction.DOWN) {\n\t\t\treturn new int[]{OUTPUT_SLOT};\n\t\t}\n\t\treturn new int[]{INPUT_SLOT, FUEL_SLOT};"
    } else {
        "\t\tif (side == Direction.DOWN) {\n\t\t\treturn new int[]{OUTPUT_SLOT};\n\t\t}\n\t\treturn new int[]{INPUT_SLOT};"
    };
    let can_place_face = if is_chest {
        "\t\treturn true;"
    } else if fuel_slot >= 0 {
        "\t\treturn slot == INPUT_SLOT || slot == FUEL_SLOT;"
    } else {
        "\t\treturn slot == INPUT_SLOT;"
    };
    let can_take_face = if is_chest {
        "\t\treturn true;"
    } else {
        "\t\treturn slot == OUTPUT_SLOT;"
    };
    let template = r#"package __PKG__.blockentity;

import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.NonNullList;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.Container;
import net.minecraft.world.ContainerHelper;
import net.minecraft.world.WorldlyContainer;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.storage.ValueInput;
import net.minecraft.world.level.storage.ValueOutput;
import net.minecraft.world.MenuProvider;
import __PKG__.menu.__CLASS__Menu;
import __PKG__.registry.ModMachines;

/**
* Server-side block entity for `__ID__` (__PRESET__ preset) generated by Blockia:
* slots, processing tick with fuel/redstone modes, comparator signal, hopper
* sides and persistence.
*/
public class __CLASS__BlockEntity extends BlockEntity implements Container, WorldlyContainer, MenuProvider {
	public static final int SLOT_COUNT = __SLOT_COUNT__;
	public static final int INPUT_SLOT = __INPUT_SLOT__;
	public static final int FUEL_SLOT = __FUEL_SLOT__;
	public static final int OUTPUT_SLOT = __OUTPUT_SLOT__;
	public static final int FUEL_BURN_TICKS = __FUEL_BURN_TICKS__;
	public static final int REDSTONE_MODE = __REDSTONE_MODE__;
	public static final boolean COMPARATOR_ENABLED = __COMPARATOR__;
	public static final boolean PERSISTENCE = __PERSISTENCE__;
	public static final String FUEL_ITEM = "__FUEL_ITEM__";
	__ARRAYS__
	private final NonNullList<ItemStack> items = NonNullList.withSize(SLOT_COUNT, ItemStack.EMPTY);
	private int progress = 0;
	private int burnTime = 0;

	public __CLASS__BlockEntity(BlockPos pos, BlockState state) {
		super(ModMachines.__FIELD___BE, pos, state);
	}

	public static void serverTick(ServerLevel level, BlockPos pos, BlockState state, __CLASS__BlockEntity machine) {
		machine.tick(level, pos, state);
	}

	private void tick(ServerLevel level, BlockPos pos, BlockState state) {
		if (NUMBER_OF_PROCESSES == 0) {
			return;
		}
		boolean powered = level.hasNeighborSignal(pos);
		if (REDSTONE_MODE == 1 && !powered) {
			return;
		}
		if (REDSTONE_MODE == 2 && powered) {
			return;
		}
		boolean changed = false;
		int process = this.findProcess(this.items.get(INPUT_SLOT));
		boolean canProcess = process >= 0 && this.canProduce(process);
		if (FUEL_SLOT >= 0) {
			if (this.burnTime <= 0 && canProcess) {
				ItemStack fuel = this.items.get(FUEL_SLOT);
				if (!fuel.isEmpty() && this.fuelMatches(fuel)) {
					fuel.shrink(1);
					if (fuel.isEmpty()) {
						this.items.set(FUEL_SLOT, ItemStack.EMPTY);
					}
					this.burnTime = FUEL_BURN_TICKS;
					changed = true;
				}
			}
			if (this.burnTime > 0) {
				this.burnTime -= 1;
				changed = true;
				if (canProcess) {
					this.progress += 1;
					if (this.progress >= PROCESS_TICKS[process]) {
						this.finishProcess(process);
					}
				} else if (this.progress > 0) {
					this.progress = 0;
				}
			}
		} else {
			if (canProcess) {
				this.progress += 1;
				if (this.progress >= PROCESS_TICKS[process]) {
					this.finishProcess(process);
				}
				changed = true;
			} else if (this.progress > 0) {
				this.progress = 0;
				changed = true;
			}
		}
		if (changed) {
			this.setChanged();
			level.updateNeighbourForOutputSignal(pos, state.getBlock());
		}
	}

	private int findProcess(ItemStack input) {
		if (input.isEmpty()) {
			return -1;
		}
		Identifier id = BuiltInRegistries.ITEM.getKey(input.getItem());
		if (id == null) {
			return -1;
		}
		String name = id.toString();
		for (int i = 0; i < NUMBER_OF_PROCESSES; i++) {
			if (PROCESS_INPUT[i].equals(name) && input.getCount() >= PROCESS_INPUT_COUNT[i]) {
				return i;
			}
		}
		return -1;
	}

	private boolean fuelMatches(ItemStack stack) {
		if (FUEL_ITEM.isEmpty()) {
			return false;
		}
		Identifier id = BuiltInRegistries.ITEM.getKey(stack.getItem());
		return id != null && FUEL_ITEM.equals(id.toString());
	}

	private ItemStack outputFor(int process) {
		Identifier id = Identifier.tryParse(PROCESS_OUTPUT[process]);
		if (id == null) {
			return ItemStack.EMPTY;
		}
		Item item = BuiltInRegistries.ITEM.getValue(id);
		if (item == null) {
			return ItemStack.EMPTY;
		}
		ItemStack stack = new ItemStack(item);
		stack.setCount(PROCESS_OUTPUT_COUNT[process]);
		return stack;
	}

	private boolean canProduce(int process) {
		ItemStack out = this.outputFor(process);
		if (out.isEmpty()) {
			return false;
		}
		ItemStack existing = this.items.get(OUTPUT_SLOT);
		if (existing.isEmpty()) {
			return true;
		}
		return ItemStack.isSameItemSameComponents(existing, out) && existing.getCount() + out.getCount() <= 64;
	}

	private void finishProcess(int process) {
		ItemStack input = this.items.get(INPUT_SLOT);
		input.shrink(PROCESS_INPUT_COUNT[process]);
		if (input.isEmpty()) {
			this.items.set(INPUT_SLOT, ItemStack.EMPTY);
		}
		ItemStack out = this.outputFor(process);
		ItemStack existing = this.items.get(OUTPUT_SLOT);
		if (existing.isEmpty()) {
			this.items.set(OUTPUT_SLOT, out);
		} else {
			existing.grow(out.getCount());
		}
		this.progress = 0;
	}

	public int getComparatorOutput() {
		if (!COMPARATOR_ENABLED) {
			return 0;
		}
		int base = AbstractContainerMenu.getRedstoneSignalFromContainer(this);
		if (base == 0 && (this.progress > 0 || this.burnTime > 0)) {
			base = 1;
		}
		return base;
	}

	@Override
	public void loadAdditional(ValueInput input) {
		super.loadAdditional(input);
		if (PERSISTENCE) {
			ContainerHelper.loadAllItems(input, this.items);
			this.progress = input.getIntOr("BlockiaProgress", 0);
			this.burnTime = input.getIntOr("BlockiaBurnTime", 0);
		}
	}

	@Override
	public void saveAdditional(ValueOutput output) {
		super.saveAdditional(output);
		if (PERSISTENCE) {
			ContainerHelper.saveAllItems(output, this.items);
			output.putInt("BlockiaProgress", this.progress);
			output.putInt("BlockiaBurnTime", this.burnTime);
		}
	}

	@Override
	public Component getDisplayName() {
		return Component.translatable("container.__MOD__.__DOT_PATH__");
	}

	@Override
	public AbstractContainerMenu createMenu(int containerId, Inventory playerInventory, Player player) {
		return new __CLASS__Menu(containerId, playerInventory, this);
	}

	@Override
	public int getContainerSize() {
		return SLOT_COUNT;
	}

	@Override
	public boolean isEmpty() {
		for (ItemStack stack : this.items) {
			if (!stack.isEmpty()) {
				return false;
			}
		}
		return true;
	}

	@Override
	public ItemStack getItem(int slot) {
		return this.items.get(slot);
	}

	@Override
	public ItemStack removeItem(int slot, int amount) {
		ItemStack stack = ContainerHelper.removeItem(this.items, slot, amount);
		if (!stack.isEmpty()) {
			this.setChanged();
		}
		return stack;
	}

	@Override
	public ItemStack removeItemNoUpdate(int slot) {
		return ContainerHelper.takeItem(this.items, slot);
	}

	@Override
	public void setItem(int slot, ItemStack stack) {
		this.items.set(slot, stack);
		if (stack.getCount() > 64) {
			stack.setCount(64);
		}
		this.setChanged();
	}

	@Override
	public boolean stillValid(Player player) {
		return Container.stillValidBlockEntity(this, player);
	}

	@Override
	public void clearContent() {
		for (int i = 0; i < this.items.size(); i++) {
			this.items.set(i, ItemStack.EMPTY);
		}
		this.setChanged();
	}

	@Override
	public void setChanged() {
		super.setChanged();
		Level lvl = this.getLevel();
		if (lvl != null) {
			lvl.updateNeighbourForOutputSignal(this.getBlockPos(), this.getBlockState().getBlock());
		}
	}

	@Override
	public int[] getSlotsForFace(Direction side) {
__GET_SLOTS__
	}

	@Override
	public boolean canPlaceItemThroughFace(int slot, ItemStack stack, Direction side) {
__CAN_PLACE__
	}

	@Override
	public boolean canTakeItemThroughFace(int slot, ItemStack stack, Direction side) {
__CAN_TAKE__
	}
}
"#;
    template
        .replace("__PKG__", &pkg)
        .replace("__CLASS__", &cls)
        .replace("__ID__", &machine.id)
        .replace("__PRESET__", machine.preset.mc_name())
        .replace("__DOT_PATH__", &path.replace('/', "."))
        .replace("__MOD__", mod_id)
        .replace("__SLOT_COUNT__", &machine.slot_count.to_string())
        .replace("__INPUT_SLOT__", &machine.input_slot.to_string())
        .replace("__FUEL_SLOT__", &fuel_slot.to_string())
        .replace("__OUTPUT_SLOT__", &machine.output_slot.to_string())
        .replace("__FUEL_BURN_TICKS__", &machine.fuel_burn_ticks.to_string())
        .replace("__REDSTONE_MODE__", &redstone.to_string())
        .replace(
            "__COMPARATOR__",
            if machine.comparator { "true" } else { "false" },
        )
        .replace(
            "__PERSISTENCE__",
            if machine.persistence { "true" } else { "false" },
        )
        .replace("__FUEL_ITEM__", machine.fuel_item.trim())
        .replace("__ARRAYS__", &machine_arrays(machine))
        .replace("__GET_SLOTS__", get_slots)
        .replace("__CAN_PLACE__", can_place_face)
        .replace("__CAN_TAKE__", can_take_face)
        .replace("__FIELD__", &upper_snake(path))
}

fn machine_block_java(project: &ModProject, machine: &crate::ir::MachineNode) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let path = registry_path(&machine.id).unwrap_or(&machine.id);
    let cls = pascal_case(path);
    let template = r#"package __PKG__.block;

import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.BaseEntityBlock;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.BlockEntityTicker;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.BlockHitResult;
import __PKG__.blockentity.__CLASS__BlockEntity;

/**
* Machine block `__ID__` generated by Blockia: opens its menu on right-click,
* ticks the block entity on the server and exposes a comparator signal.
*/
public class __CLASS__Block extends BaseEntityBlock {
	public __CLASS__Block(BlockBehaviour.Properties properties) {
		super(properties);
	}

	@Override
	public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
		return new __CLASS__BlockEntity(pos, state);
	}

	@Override
	public <T extends BlockEntity> BlockEntityTicker<T> getTicker(Level level, BlockState state, BlockEntityType<T> type) {
		if (level.isClientSide()) {
			return null;
		}
		return (lvl, pos, st, be) -> {
			if (be instanceof __CLASS__BlockEntity machine) {
				__CLASS__BlockEntity.serverTick((ServerLevel) lvl, pos, st, machine);
			}
		};
	}

	@Override
	protected InteractionResult useWithoutItem(BlockState state, Level level, BlockPos pos, Player player, BlockHitResult hit) {
		if (level.isClientSide()) {
			return InteractionResult.SUCCESS;
		}
		if (level.getBlockEntity(pos) instanceof __CLASS__BlockEntity machine) {
			player.openMenu(machine);
			return InteractionResult.CONSUME;
		}
		return InteractionResult.PASS;
	}

	@Override
	protected boolean hasAnalogOutputSignal(BlockState state) {
				return __COMPARATOR__;
	}

	@Override
	protected int getAnalogOutputSignal(BlockState state, Level level, BlockPos pos, Direction direction) {
		if (level.getBlockEntity(pos) instanceof __CLASS__BlockEntity machine) {
			return machine.getComparatorOutput();
		}
		return 0;
	}
}
"#;
    template
        .replace("__PKG__", &pkg)
        .replace("__CLASS__", &cls)
        .replace("__ID__", &machine.id)
        .replace(
            "__COMPARATOR__",
            if machine.comparator { "true" } else { "false" },
        )
}

fn machine_menu_java(project: &ModProject, machine: &crate::ir::MachineNode) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let path = registry_path(&machine.id).unwrap_or(&machine.id);
    let cls = pascal_case(path);
    let screen = crate::machine::machine_screen_model(project, machine);
    let mut slots_code = String::new();
    for (idx, x, y) in &screen.slots {
        slots_code.push_str(&format!(
            "\t\tthis.addSlot(new Slot(container, {idx}, {x}, {y}, Slot.Section.CONTAINER));\n"
        ));
    }
    let player_line = if screen.player_inventory {
        format!(
            "\t\tthis.addStandardInventorySlots(playerInventory, 8, {});\n",
            screen.player_inv_y
        )
    } else {
        String::new()
    };
    let mut moves = String::new();
    for rule in &screen.rules {
        let reverse = rule.to_start > rule.from_start;
        let branch = if moves.is_empty() { "if" } else { "else if" };
        moves.push_str(&format!(
            "\t\t{branch} (index >= {} && index <= {}) {{\n\t\t\tmoved = this.moveItemStackTo(stack, {}, {}, {reverse});\n\t\t}} ",
            rule.from_start,
            rule.from_end,
            rule.to_start,
            rule.to_end + 1
        ));
    }
    let template = r#"package __PKG__.menu;

import net.minecraft.world.Container;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.Slot;
import net.minecraft.world.item.ItemStack;
import __PKG__.registry.ModMachines;

/**
* Menu for machine `__ID__` generated by Blockia: __SLOTS__ container slots
* plus bound GUI shift-click rules.
*/
public class __CLASS__Menu extends AbstractContainerMenu {
	public static final int CONTAINER_SLOTS = __SLOTS__;
	public static final int TOTAL_SLOTS = __TOTAL__;
	private final Container container;

	public __CLASS__Menu(int containerId, Inventory playerInventory) {
		this(containerId, playerInventory, new SimpleContainer(CONTAINER_SLOTS));
	}

	public __CLASS__Menu(int containerId, Inventory playerInventory, Container container) {
		super(ModMachines.__FIELD___MENU, containerId);
		checkContainerSize(container, CONTAINER_SLOTS);
		this.container = container;
__SLOTS_CODE____PLAYER_LINE__	}

	@Override
	public boolean stillValid(Player player) {
		return this.container.stillValid(player);
	}

	@Override
	public ItemStack quickMoveStack(Player player, int index) {
		if (index < 0 || index >= this.slots.size()) {
			return ItemStack.EMPTY;
		}
		Slot slot = this.getSlot(index);
		if (!slot.hasItem()) {
			return ItemStack.EMPTY;
		}
		ItemStack stack = slot.getItem();
		ItemStack copy = stack.copy();
		boolean moved = false;
__MOVES__
		if (!moved) {
			return ItemStack.EMPTY;
		}
		if (stack.isEmpty()) {
			slot.setByPlayer(ItemStack.EMPTY);
		} else {
			slot.setChanged();
		}
		return copy;
	}
}
"#;
    template
        .replace("__PKG__", &pkg)
        .replace("__CLASS__", &cls)
        .replace("__ID__", &machine.id)
        .replace("__SLOTS__", &machine.slot_count.to_string())
        .replace("__TOTAL__", &screen.total_slots.to_string())
        .replace("__FIELD__", &upper_snake(path))
        .replace("__SLOTS_CODE__", &slots_code)
        .replace("__PLAYER_LINE__", &player_line)
        .replace("__MOVES__", moves.trim_end())
}

fn machine_screen_java(project: &ModProject, machine: &crate::ir::MachineNode) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let path = registry_path(&machine.id).unwrap_or(&machine.id);
    let cls = pascal_case(path);
    let screen = crate::machine::machine_screen_model(project, machine);
    let player_label = if screen.player_inventory {
        "\t\tgraphics.text(this.font, this.playerInventoryTitle, this.inventoryLabelX, this.inventoryLabelY, 0x404040, false);\n"
    } else {
        ""
    };
    let template = r#"package __PKG__.client;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.GuiPipeline;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.world.entity.player.Inventory;
import __PKG__.menu.__CLASS__Menu;

/**
* Client screen for machine `__ID__`; reuses the bound GUI background.
*/
public class __CLASS__Screen extends AbstractContainerScreen<__CLASS__Menu> {
	private static final Identifier BACKGROUND = Identifier.fromNamespaceAndPath("__MOD__", "textures/gui/__BG__.png");

	public __CLASS__Screen(__CLASS__Menu menu, Inventory inventory, Component title) {
		super(menu, inventory, title, __WIDTH__, __HEIGHT__);
		this.titleLabelX = 8;
		this.titleLabelY = 6;
		this.inventoryLabelX = 8;
		this.inventoryLabelY = __LABEL_Y__;
	}

	@Override
	public void extractBackground(GuiGraphicsExtractor graphics) {
		graphics.blit(GuiPipeline.TEXTURED, BACKGROUND, this.leftPos, this.topPos, 0.0F, 0.0F, this.imageWidth, this.imageHeight, this.imageWidth, this.imageHeight);
	}

	@Override
	protected void extractLabels(GuiGraphicsExtractor graphics) {
		graphics.text(this.font, this.title, this.titleLabelX, this.titleLabelY, 0x404040, false);
__PLAYER_LABEL__	}
}
"#;
    template
        .replace("__PKG__", &pkg)
        .replace("__CLASS__", &cls)
        .replace("__ID__", &machine.id)
        .replace("__MOD__", mod_id)
        .replace("__BG__", &screen.background_path)
        .replace("__WIDTH__", &screen.width.to_string())
        .replace("__HEIGHT__", &screen.height.to_string())
        .replace("__LABEL_Y__", &screen.player_label_y.to_string())
        .replace("__PLAYER_LABEL__", player_label)
}

pub fn gui_files(project: &ModProject) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for gui in project.guis() {
        let path = registry_path(&gui.id).unwrap_or(&gui.id);
        let width = crate::gui::GUI_WIDTH;
        let height = crate::gui::gui_height(gui);
        let pixels = crate::gui::gui_background_pixels(project, gui);
        files.insert(
            format!("assets/{mod_id}/textures/gui/{path}.png"),
            crate::texture::encode_png_rgba(width, height, &pixels)?,
        );
    }
    Ok(files)
}

fn mod_menus_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let guis = project.guis();
    let entries: Vec<String> = guis
        .iter()
        .map(|g| format!("\"{}\"", crate::gui::gui_summary(project, g)))
        .collect();
    let mut imports = String::new();
    let mut fields = String::new();
    for gui in &guis {
        let path = registry_path(&gui.id).unwrap_or(&gui.id);
        let cls = pascal_case(path);
        let field = upper_snake(path);
        imports.push_str(&format!("import {pkg}.menu.{cls}Menu;\n"));
        fields.push_str(&format!(
            "\tpublic static final MenuType<{cls}Menu> {field} = Registry.register(BuiltInRegistries.MENU, {main}.id(\"{path}\"), new MenuType<>({cls}Menu::new, FeatureFlags.VANILLA_SET));\n"
        ));
    }
    format!(
        "package {pkg}.registry;\n\n\
import net.minecraft.core.Registry;\n\
import net.minecraft.core.registries.BuiltInRegistries;\n\
import net.minecraft.world.flag.FeatureFlags;\n\
import net.minecraft.world.inventory.MenuType;\n\
{imports}import {pkg}.{main};\n\n\
/**\n\
* Menu types generated by Blockia. Client screens are registered in the client source set.\n\
*/\n\
public final class ModMenus {{\n\
\tprivate ModMenus() {{}}\n\
\tpublic static final String[] ENTRIES = {{{entries}}};\n\
{fields}\n\
\tpublic static void register() {{\n\
\t\t{main}.LOGGER.info(\"Blockia guis: {{}}\", ENTRIES.length == 0 ? \"(none)\" : String.join(\";\", ENTRIES));\n\
\t}}\n\
}}\n",
        pkg = pkg,
        main = main,
        imports = imports,
        entries = entries.join(", "),
        fields = fields,
    )
}

fn gui_menu_java(project: &ModProject, gui: &crate::ir::GuiScreenNode) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let path = registry_path(&gui.id).unwrap_or(&gui.id);
    let cls = pascal_case(path);
    let container_slots = crate::gui::container_slots(gui);
    let total_slots = crate::gui::total_slots(gui);
    let player_y = crate::gui::player_inventory_y(gui.rows);
    let mut slots_code = String::new();
    let mut ordered: Vec<&crate::ir::GuiSlot> = gui.slots.iter().collect();
    ordered.sort_by_key(|s| s.index);
    for slot in ordered {
        let (x, y) = crate::gui::container_slot_pos(slot);
        slots_code.push_str(&format!(
            "\t\tthis.addSlot(new Slot(container, {}, {x}, {y}, Slot.Section.CONTAINER));\n",
            slot.index
        ));
    }
    let player_line = if gui.player_inventory {
        format!("\t\tthis.addStandardInventorySlots(playerInventory, 8, {player_y});\n")
    } else {
        String::new()
    };
    let mut moves = String::new();
    for rule in &gui.shift_click_rules {
        let reverse = rule.to_start > rule.from_start;
        let branch = if moves.is_empty() { "if" } else { "else if" };
        moves.push_str(&format!(
            "\t\t{branch} (index >= {} && index <= {}) {{\n\t\t\tmoved = this.moveItemStackTo(stack, {}, {}, {reverse});\n\t\t}} ",
            rule.from_start,
            rule.from_end,
            rule.to_start,
            rule.to_end + 1
        ));
    }
    format!(
        "package {pkg}.menu;\n\n\
import net.minecraft.world.Container;\n\
import net.minecraft.world.SimpleContainer;\n\
import net.minecraft.world.entity.player.Inventory;\n\
import net.minecraft.world.entity.player.Player;\n\
import net.minecraft.world.inventory.AbstractContainerMenu;\n\
import net.minecraft.world.inventory.Slot;\n\
import net.minecraft.world.item.ItemStack;\n\
import {pkg}.registry.ModMenus;\n\n\
/**\n\
* Server-side menu generated by Blockia: {cols}x{rows} container slots\n\
* (indexes 0..{last}) + shift-click rules. Client rendering lives in the client source set.\n\
*/\n\
public class {cls}Menu extends AbstractContainerMenu {{\n\
\tpublic static final int CONTAINER_SLOTS = {container_slots};\n\
\tpublic static final int TOTAL_SLOTS = {total_slots};\n\
\tprivate final Container container;\n\n\
\tpublic {cls}Menu(int containerId, Inventory playerInventory) {{\n\
\t\tthis(containerId, playerInventory, new SimpleContainer(CONTAINER_SLOTS));\n\
\t}}\n\n\
\tpublic {cls}Menu(int containerId, Inventory playerInventory, Container container) {{\n\
\t\tsuper(ModMenus.{field}, containerId);\n\
\t\tcheckContainerSize(container, CONTAINER_SLOTS);\n\
\t\tthis.container = container;\n\
\t\tcontainer.startOpen(playerInventory.player);\n\
{slots_code}{player_line}\t}}\n\n\
\t@Override\n\
\tpublic boolean stillValid(Player player) {{\n\
\t\treturn this.container.stillValid(player);\n\
\t}}\n\n\
\t@Override\n\
\tpublic ItemStack quickMoveStack(Player player, int index) {{\n\
\t\tif (index < 0 || index >= this.slots.size()) {{\n\
\t\t\treturn ItemStack.EMPTY;\n\
\t\t}}\n\
\t\tSlot slot = this.getSlot(index);\n\
\t\tif (!slot.hasItem()) {{\n\
\t\t\treturn ItemStack.EMPTY;\n\
\t\t}}\n\
\t\tItemStack stack = slot.getItem();\n\
\t\tItemStack copy = stack.copy();\n\
\t\tboolean moved = false;\n\
{moves}\n\
\t\tif (!moved) {{\n\
\t\t\treturn ItemStack.EMPTY;\n\
\t\t}}\n\
\t\tif (stack.isEmpty()) {{\n\
\t\t\tslot.setByPlayer(ItemStack.EMPTY);\n\
\t\t}} else {{\n\
\t\t\tslot.setChanged();\n\
\t\t}}\n\
\t\treturn copy;\n\
\t}}\n\n\
\t@Override\n\
\tpublic void removed(Player player) {{\n\
\t\tsuper.removed(player);\n\
\t\tthis.container.stopOpen(player);\n\
\t}}\n\
}}\n",
        pkg = pkg,
        cols = gui.cols,
        rows = gui.rows,
        last = container_slots.saturating_sub(1),
        container_slots = container_slots,
        total_slots = total_slots,
        cls = cls,
        field = upper_snake(path),
        slots_code = slots_code,
        player_line = player_line,
        moves = moves.trim_end(),
    )
}

fn gui_screen_java(project: &ModProject, gui: &crate::ir::GuiScreenNode) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let path = registry_path(&gui.id).unwrap_or(&gui.id);
    let cls = pascal_case(path);
    let height = crate::gui::gui_height(gui);
    let label_y = crate::gui::player_inventory_label_y(gui.rows);
    let player_label = if gui.player_inventory {
        "\t\tgraphics.text(this.font, this.playerInventoryTitle, this.inventoryLabelX, this.inventoryLabelY, 0x404040, false);\n"
    } else {
        ""
    };
    format!(
        "package {pkg}.client;\n\n\
import net.minecraft.client.gui.GuiGraphicsExtractor;\n\
import net.minecraft.client.gui.GuiPipeline;\n\
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;\n\
import net.minecraft.network.chat.Component;\n\
import net.minecraft.resources.Identifier;\n\
import net.minecraft.world.entity.player.Inventory;\n\
import {pkg}.menu.{cls}Menu;\n\n\
/**\n\
* Client screen for `{id}` ({cols}x{rows} slots, original background texture).\n\
*/\n\
public class {cls}Screen extends AbstractContainerScreen<{cls}Menu> {{\n\
\tprivate static final Identifier BACKGROUND = Identifier.fromNamespaceAndPath(\"{mod_id}\", \"textures/gui/{path}.png\");\n\n\
\tpublic {cls}Screen({cls}Menu menu, Inventory inventory, Component title) {{\n\
\t\tsuper(menu, inventory, title, {width}, {height});\n\
\t\tthis.titleLabelX = 8;\n\
\t\tthis.titleLabelY = 6;\n\
\t\tthis.inventoryLabelX = 8;\n\
\t\tthis.inventoryLabelY = {label_y};\n\
\t}}\n\n\
\t@Override\n\
\tpublic void extractBackground(GuiGraphicsExtractor graphics) {{\n\
\t\tgraphics.blit(GuiPipeline.TEXTURED, BACKGROUND, this.leftPos, this.topPos, 0.0F, 0.0F, this.imageWidth, this.imageHeight, this.imageWidth, this.imageHeight);\n\
\t}}\n\n\
\t@Override\n\
\tprotected void extractLabels(GuiGraphicsExtractor graphics) {{\n\
\t\tgraphics.text(this.font, this.title, this.titleLabelX, this.titleLabelY, 0x404040, false);\n\
{player_label}\t}}\n\
}}\n",
        pkg = pkg,
        id = gui.id,
        cols = gui.cols,
        rows = gui.rows,
        mod_id = mod_id,
        path = path,
        cls = cls,
        width = crate::gui::GUI_WIDTH,
        height = height,
        label_y = label_y,
        player_label = player_label,
    )
}

pub fn sound_files(project: &ModProject) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for sound in project.sounds() {
        let path = crate::sound::sound_path(sound);
        let bytes = crate::sound::sound_bytes(sound)?;
        files.insert(format!("assets/{mod_id}/sounds/{path}.ogg"), bytes);
        if sound.music_disc {
            files.insert(
                format!("data/{mod_id}/jukebox_song/{path}.json"),
                pretty_json(&crate::sound::jukebox_song_json(sound)),
            );
            let disc_path = format!("music_disc_{path}");
            files.insert(
                format!("assets/{mod_id}/textures/item/{disc_path}.png"),
                crate::texture::encode_png_rgba(16, 16, &crate::sound::disc_icon_pixels(sound))?,
            );
        }
        if sound
            .wire_block_uuid
            .as_deref()
            .is_some_and(|u| matches!(project.nodes.get(u), Some(Node::Block(_))))
        {
            files.insert(
                format!("data/{mod_id}/block_sound_set/{path}.json"),
                pretty_json(&crate::sound::block_sound_set_json(sound)),
            );
        }
    }
    if !project.sounds().is_empty() {
        files.insert(
            format!("assets/{mod_id}/sounds.json"),
            pretty_json(&crate::sound::sounds_json(project)),
        );
    }
    Ok(files)
}

fn mod_sounds_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let sounds = project.sounds();
    let entries: Vec<String> = sounds
        .iter()
        .map(|s| format!("\"{}\"", crate::sound::sound_summary(project, s)))
        .collect();
    let mut fields = String::new();
    for sound in &sounds {
        let path = crate::sound::sound_path(sound);
        let field = upper_snake(&path);
        fields.push_str(&format!(
            "\tpublic static final SoundEvent {field} = Registry.register(BuiltInRegistries.SOUND_EVENT, {main}.id(\"{path}\"), SoundEvent.createVariableRangeEvent({main}.id(\"{path}\")));\n"
        ));
    }
    format!(
        "package {pkg}.registry;\n\n\
import net.minecraft.core.Registry;\n\
import net.minecraft.core.registries.BuiltInRegistries;\n\
import net.minecraft.sounds.SoundEvent;\n\
import {pkg}.{main};\n\n\
/**\n\
* Sound events generated by Blockia. Each event is registered in the\n\
* sound_event registry so data-driven jukebox_song / block_sound_set files\n\
* resolve it, while sounds.json supplies the client audio + subtitle.\n\
*/\n\
public final class ModSounds {{\n\
\tprivate ModSounds() {{}}\n\
\tpublic static final String[] ENTRIES = {{{entries}}};\n\
{fields}\n\
\tpublic static void register() {{\n\
\t\t{main}.LOGGER.info(\"Blockia sounds: {{}}\", ENTRIES.length == 0 ? \"(none)\" : String.join(\";\", ENTRIES));\n\
\t}}\n\
}}\n",
        pkg = pkg,
        main = main,
        entries = entries.join(", "),
        fields = fields,
    )
}

pub fn effect_files(project: &ModProject) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for effect in project.effects() {
        let path = registry_path(&effect.id).unwrap_or(&effect.id);
        let icon_png = if let Some(tex) = effect
            .icon_texture_ref
            .as_deref()
            .and_then(|u| project.texture(u))
        {
            crate::texture::encode_png(tex)?
        } else {
            crate::texture::encode_png_rgba(16, 16, &crate::effect::effect_icon_pixels(effect))?
        };
        files.insert(
            format!("assets/{mod_id}/textures/mob_effect/{path}.png"),
            icon_png,
        );
        if let Some((recipe_path, bytes)) = crate::effect::brewing_recipe_json(effect, mod_id) {
            files.insert(recipe_path, bytes);
        }
    }
    Ok(files)
}

fn effect_class_java(project: &ModProject, effect: &crate::ir::EffectNode) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let path = registry_path(&effect.id).unwrap_or(&effect.id);
    let class = format!("{}Effect", pascal_case(path));
    let mut imports = String::from(
        "import net.minecraft.world.effect.MobEffect;\n\
import net.minecraft.world.effect.MobEffectCategory;\n\
import net.minecraft.world.entity.ai.attributes.AttributeModifier;\n\
import net.minecraft.world.entity.ai.attributes.Attributes;\n",
    );
    let mut tick_override = String::new();
    match effect.tick_action {
        crate::ir::EffectTickAction::None => {}
        crate::ir::EffectTickAction::Heal => {
            imports.push_str(
                "import net.minecraft.server.level.ServerLevel;\n\
import net.minecraft.world.entity.LivingEntity;\n",
            );
            let amount = java_float(effect.tick_amount);
            tick_override = format!(
                "\n\t@Override\n\
\tpublic boolean shouldApplyEffectTickThisTick(int duration, int amplifier) {{\n\
\t\treturn duration % {} == 0;\n\
\t}}\n\n\
\t@Override\n\
\tpublic boolean applyEffectTick(ServerLevel level, LivingEntity entity, int amplifier) {{\n\
\t\tentity.heal({amount});\n\
\t\treturn true;\n\
\t}}\n",
                effect.tick_interval_ticks
            );
        }
        crate::ir::EffectTickAction::Harm => {
            imports.push_str(
                "import net.minecraft.server.level.ServerLevel;\n\
import net.minecraft.world.entity.LivingEntity;\n",
            );
            let amount = java_float(effect.tick_amount);
            tick_override = format!(
                "\n\t@Override\n\
\tpublic boolean shouldApplyEffectTickThisTick(int duration, int amplifier) {{\n\
\t\treturn duration % {} == 0;\n\
\t}}\n\n\
\t@Override\n\
\tpublic boolean applyEffectTick(ServerLevel level, LivingEntity entity, int amplifier) {{\n\
\t\tentity.hurtServer(level, level.damageSources().magic(), {amount});\n\
\t\treturn true;\n\
\t}}\n",
                effect.tick_interval_ticks
            );
        }
    }
    imports.push_str(&format!("import {pkg}.{main};\n"));
    let amount_literal = format!("{:.4}", effect.modifier_amount);
    format!(
        "package {pkg}.effect;\n\n{imports}\n\
/**\n\
* Registered mob effect `{id}` generated by Blockia.\n\
*/\n\
public class {class} extends MobEffect {{\n\
\tpublic {class}() {{\n\
\t\tsuper({category}, {color});\n\
\t\tthis.addAttributeModifier({attribute}, {main}.id(\"effect/{path}\"), {amount}, {operation});\n\
\t}}\n{tick_override}}}\n",
        pkg = pkg,
        imports = imports,
        id = effect.id,
        class = class,
        category = effect.category.mc_const(),
        color = crate::effect::effect_java_color(&effect.color),
        attribute = effect.attribute.mc_const(),
        main = main,
        path = path,
        amount = amount_literal,
        operation = effect.modifier_operation.mc_const(),
        tick_override = tick_override
    )
}

fn mod_effects_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let effects = project.effects();
    let mut effect_imports = String::new();
    let mut effect_fields = String::new();
    for effect in &effects {
        let path = registry_path(&effect.id).unwrap_or(&effect.id);
        let field = upper_snake(path);
        let class = format!("{}Effect", pascal_case(path));
        effect_imports.push_str(&format!("import {pkg}.effect.{class};\n"));
        let duration_ticks = effect.duration_seconds.saturating_mul(20);
        effect_fields.push_str(&format!(
            "\tpublic static final Holder<MobEffect> {field} = Registry.registerForHolder(BuiltInRegistries.MOB_EFFECT, {main}.id(\"{path}\"), new {class}());\n\
\tpublic static final Potion {field}_POTION = Registry.register(BuiltInRegistries.POTION, {main}.id(\"{path}\"), new Potion(\"{path}\", new MobEffectInstance({field}, {duration_ticks}, 0)));\n"
        ));
    }
    let entries: Vec<String> = effects
        .iter()
        .map(|e| format!("\"{}\"", crate::effect::effect_summary(e)))
        .collect();
    format!(
        "package {pkg}.registry;\n\n\
import net.minecraft.core.Holder;\n\
import net.minecraft.core.Registry;\n\
import net.minecraft.core.registries.BuiltInRegistries;\n\
import net.minecraft.world.effect.MobEffect;\n\
import net.minecraft.world.effect.MobEffectInstance;\n\
import net.minecraft.world.item.alchemy.Potion;\n\
import {pkg}.{main};\n{effect_imports}\n\
/**\n\
* Custom mob effects and their potions generated by Blockia.\n\
*/\n\
public final class ModEffects {{\n\
\tprivate ModEffects() {{}}\n\
\tpublic static final String[] ENTRIES = {{{entries}}};\n\
{effect_fields}\n\
\tpublic static void register() {{\n\
\t\t{main}.LOGGER.info(\"Blockia effects: {{}}\", ENTRIES.length == 0 ? \"(none)\" : String.join(\";\", ENTRIES));\n\
\t}}\n\
}}\n",
        pkg = pkg,
        main = main,
        effect_imports = effect_imports,
        entries = entries.join(", "),
        effect_fields = effect_fields
    )
}

pub fn enchantment_files(project: &ModProject) -> BTreeMap<String, Vec<u8>> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for enchantment in project.enchantments() {
        let path = registry_path(&enchantment.id).unwrap_or(&enchantment.id);
        files.insert(
            format!("data/{mod_id}/enchantment/{path}.json"),
            pretty_json(&crate::enchant::enchantment_json(enchantment)),
        );
        for (tag_path, bytes) in crate::enchant::exclusive_tag_files(enchantment) {
            files.insert(tag_path, bytes);
        }
    }
    files
}

fn mod_enchantments_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let entries: Vec<String> = project
        .enchantments()
        .iter()
        .map(|e| format!("\"{}\"", crate::enchant::enchantment_summary(e)))
        .collect();
    format!(
        "package {pkg}.registry;\n\n\
import {pkg}.{main};\n\n\
/**\n\
* Enchantments in Minecraft 26.4.1 are data-driven JSON loaded from\n\
* data/<mod>/enchantment/; no pre-26.x Java registry call is generated.\n\
*/\n\
public final class ModEnchantments {{\n\
\tprivate ModEnchantments() {{}}\n\
\tpublic static final String[] ENTRIES = {{{entries}}};\n\n\
\tpublic static void register() {{\n\
\t\t{main}.LOGGER.info(\"Blockia enchantments: {{}}\", ENTRIES.length == 0 ? \"(none)\" : String.join(\";\", ENTRIES));\n\
\t}}\n\
}}\n",
        pkg = pkg,
        main = main,
        entries = entries.join(", ")
    )
}

pub fn feature_files(project: &ModProject) -> BTreeMap<String, Vec<u8>> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for feature in project.features() {
        let path = registry_path(&feature.id).unwrap_or(&feature.id);
        files.insert(
            format!("data/{mod_id}/worldgen/feature/{path}.json"),
            pretty_json(&crate::worldgen::feature_configured_json(feature)),
        );
        files.insert(
            format!("data/{mod_id}/worldgen/placed_feature/{path}.json"),
            pretty_json(&crate::worldgen::feature_placed_json(feature, mod_id)),
        );
    }
    files
}

pub fn structure_files(project: &ModProject) -> BTreeMap<String, Vec<u8>> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for structure in project.structures() {
        for (path, bytes) in crate::worldgen::structure_json_files(structure, mod_id) {
            files.insert(path, bytes);
        }
    }
    files
}

fn mod_worldgen_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let features = project.features();
    let structures = project.structures();
    let mut feature_fields = String::new();
    let mut feature_calls = String::new();
    let mut feature_helpers = String::new();
    let mut feature_entries = Vec::new();
    for feature in &features {
        let path = registry_path(&feature.id).unwrap_or(&feature.id);
        let field = upper_snake(path);
        let class = pascal_case(path);
        feature_fields.push_str(&format!(
            "\tpublic static final ResourceKey<PlacedFeature> {field} = ResourceKey.create(Registries.PLACED_FEATURE, {main}.id(\"{path}\"));\n"
        ));
        let (effective, _) =
            crate::spawn::split_biomes_for_dimension(&feature.target_biomes, feature.dimension);
        feature_entries.push(format!("\"{}\"", crate::worldgen::feature_summary(feature)));
        if effective.is_empty() {
            feature_calls.push_str(&format!(
                "\t\t// {} skipped: no target biome in the selected dimension.\n",
                feature.id
            ));
            continue;
        }
        let selector = format!(
            "BiomeSelectors.{}.and({})",
            feature.dimension.selector_java(),
            biome_selector_java(&effective)
        );
        let step = match feature.feature_kind {
            crate::ir::FeatureKind::Ore => "GenerationStep.Decoration.UNDERGROUND_ORES",
            crate::ir::FeatureKind::Tree | crate::ir::FeatureKind::Flower => {
                "GenerationStep.Decoration.VEGETAL_DECORATION"
            }
        };
        feature_calls.push_str(&format!("\t\tregisterFeature{class}();\n"));
        feature_helpers.push_str(&format!(
            "\n\tprivate static void registerFeature{class}() {{\n\
\t\tPredicate<BiomeSelectionContext> selector = {selector};\n\
\t\tBiomeModifications.addFeature(selector, {step}, {field});\n\
\t}}\n",
            class = class,
            selector = selector,
            step = step,
            field = field
        ));
    }
    let structure_entries: Vec<String> = structures
        .iter()
        .map(|s| format!("\"{}\"", crate::worldgen::structure_summary(s)))
        .collect();
    format!(
        "package {pkg}.registry;\n\n\
import java.util.function.Predicate;\n\
import net.fabricmc.fabric.api.biome.v1.BiomeModifications;\n\
import net.fabricmc.fabric.api.biome.v1.BiomeSelectionContext;\n\
import net.fabricmc.fabric.api.biome.v1.BiomeSelectors;\n\
import net.minecraft.core.registries.Registries;\n\
import net.minecraft.resources.Identifier;\n\
import net.minecraft.resources.ResourceKey;\n\
import net.minecraft.tags.TagKey;\n\
import net.minecraft.world.level.levelgen.GenerationStep;\n\
import net.minecraft.world.level.levelgen.placement.PlacedFeature;\n\
import {pkg}.{main};\n\n\
/**\n\
* Worldgen features and structures generated by Blockia.\n\
* Placement hooks use Fabric's stable biome modification API; structures are data-driven.\n\
*/\n\
public final class ModWorldgen {{\n\
\tprivate ModWorldgen() {{}}\n\
\tpublic static final String[] FEATURES = {{{feature_entries}}};\n\
\tpublic static final String[] STRUCTURES = {{{structure_entries}}};\n\
{feature_fields}\n\
\tpublic static void register() {{\n{feature_calls}\
\t\t{main}.LOGGER.info(\"Blockia features: {{}}\", FEATURES.length == 0 ? \"(none)\" : String.join(\";\", FEATURES));\n\
\t\t{main}.LOGGER.info(\"Blockia structures: {{}}\", STRUCTURES.length == 0 ? \"(none)\" : String.join(\";\", STRUCTURES));\n\
\t}}\n\
{feature_helpers}}}\n",
        pkg = pkg,
        main = main,
        feature_entries = feature_entries.join(", "),
        structure_entries = structure_entries.join(", "),
        feature_fields = feature_fields,
        feature_calls = feature_calls,
        feature_helpers = feature_helpers
    )
}

fn mod_spawns_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let mobs = sorted_mobs(project);
    let mut summary_entries = Vec::new();
    let mut calls = String::new();
    let mut helpers = String::new();
    for mob in &mobs {
        let path = registry_path(&mob.id).unwrap_or(&mob.id);
        let class = pascal_case(path);
        let field = upper_snake(path);
        let (effective, _) = crate::spawn::split_effective_biomes(&mob.spawn);
        if effective.is_empty() {
            calls.push_str(&format!(
                "\t\t// {} skipped: no biome in the selected dimension.\n",
                mob.id
            ));
            continue;
        }
        let selector = format!("BiomeSelectors.{}", mob.spawn.dimension.selector_java());
        let biome_clause = biome_selector_java(&effective);
        let combined = format!("{selector}\n\t\t\t.and({biome_clause})");
        let mut checks = String::new();
        match mob.spawn.time {
            crate::ir::SpawnTime::Any => {}
            crate::ir::SpawnTime::Day => {
                checks.push_str(
                    "\t\tif (!level.getLevel().isBrightOutside()) {\n\t\t\treturn false;\n\t\t}\n",
                );
            }
            crate::ir::SpawnTime::Night => {
                checks.push_str(
                    "\t\tif (!level.getLevel().isDarkOutside()) {\n\t\t\treturn false;\n\t\t}\n",
                );
            }
        }
        match mob.spawn.light {
            crate::ir::SpawnLight::Any => {}
            crate::ir::SpawnLight::Bright => {
                checks.push_str("\t\tif (level.getMaxLocalRawBrightness(pos) < 8) {\n\t\t\treturn false;\n\t\t}\n");
            }
            crate::ir::SpawnLight::Dark => {
                checks.push_str("\t\tif (level.getMaxLocalRawBrightness(pos) >= 8) {\n\t\t\treturn false;\n\t\t}\n");
            }
        }
        calls.push_str(&format!("\t\tregister{class}();\n"));
        helpers.push_str(&format!(
            "\n\tprivate static void register{class}() {{\n\
\t\tPredicate<BiomeSelectionContext> selector = {combined};\n\
\t\tBiomeModifications.addSpawn(selector, {category}, ModEntities.{field}, {weight}, {min}, {max});\n\
\t\tSpawnPlacements.register(ModEntities.{field}, SpawnPlacementTypes.ON_GROUND, Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, ModSpawns::canSpawn{class});\n\
\t}}\n\n\
\tprivate static boolean canSpawn{class}(EntityType<?> type, ServerLevelAccessor level, EntitySpawnReason reason, BlockPos pos, RandomSource random) {{\n\
\t\tif (EntitySpawnReason.ignoresLightRequirements(reason)) {{\n\t\t\treturn true;\n\t\t}}\n\
{checks}\t\treturn true;\n\
\t}}\n",
            combined = combined,
            category = mob.spawn.group.mc_const(),
            field = field,
            weight = mob.spawn.weight,
            min = mob.spawn.min_group,
            max = mob.spawn.max_group,
            checks = checks
        ));
        summary_entries.push(format!("\"{}\"", crate::spawn::spawn_entry_summary(mob)));
    }
    let entries = summary_entries.join(", ");
    format!(
        "package {pkg}.registry;\n\n\
import java.util.function.Predicate;\n\
import net.fabricmc.fabric.api.biome.v1.BiomeModifications;\n\
import net.fabricmc.fabric.api.biome.v1.BiomeSelectionContext;\n\
import net.fabricmc.fabric.api.biome.v1.BiomeSelectors;\n\
import net.minecraft.core.BlockPos;\n\
import net.minecraft.core.registries.Registries;\n\
import net.minecraft.resources.Identifier;\n\
import net.minecraft.resources.ResourceKey;\n\
import net.minecraft.tags.TagKey;\n\
import net.minecraft.util.RandomSource;\n\
import net.minecraft.world.entity.EntitySpawnReason;\n\
import net.minecraft.world.entity.EntityType;\n\
import net.minecraft.world.entity.MobCategory;\n\
import net.minecraft.world.entity.SpawnPlacementTypes;\n\
import net.minecraft.world.entity.SpawnPlacements;\n\
import net.minecraft.world.level.ServerLevelAccessor;\n\
import net.minecraft.world.level.levelgen.Heightmap;\n\
import {pkg}.{main};\n\n\
/**\n\
* Spawn rules generated by Blockia.\n\
* Weight is relative chance inside the same spawn group in a dimension.\n\
* Dimension selectors keep each mob inside its chosen dimension by default.\n\
*/\n\
public final class ModSpawns {{\n\
\tprivate ModSpawns() {{}}\n\
\tpublic static final int ENTRY_COUNT = {count};\n\
\tpublic static final String[] ENTRIES = {{{entries}}};\n\n\
\tpublic static void register() {{\n{calls}\
\t\t{main}.LOGGER.info(\"Blockia spawns: {{}}\", ENTRIES.length == 0 ? \"(none)\" : String.join(\";\", ENTRIES));\n\
\t}}\n\
{helpers}}}\n",
        pkg = pkg,
        main = main,
        count = summary_entries.len(),
        entries = entries,
        calls = calls,
        helpers = helpers
    )
}

fn mob_loot_files(project: &ModProject) -> BTreeMap<String, Vec<u8>> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for mob in sorted_mobs(project) {
        if mob.drops.is_empty() {
            continue;
        }
        let path = registry_path(&mob.id).unwrap_or(&mob.id);
        let mut pools = Vec::new();
        for drop in &mob.drops {
            let mut entry = serde_json::json!({
                "type": "minecraft:item",
                "name": drop.item,
                "weight": 1,
                "functions": [{
                    "function": "minecraft:set_count",
                    "count": { "type": "minecraft:uniform", "min": drop.min, "max": drop.max }
                }]
            });
            let pool = if drop.chance < 1.0 {
                serde_json::json!({
                    "rolls": 1,
                    "conditions": [{ "condition": "minecraft:random_chance", "chance": drop.chance }],
                    "entries": [entry]
                })
            } else {
                let _ = &mut entry;
                serde_json::json!({
                    "rolls": 1,
                    "entries": [entry]
                })
            };
            pools.push(pool);
        }
        let json = serde_json::json!({ "type": "minecraft:entity", "pools": pools });
        files.insert(
            format!("data/{mod_id}/loot_table/entities/{path}.json"),
            pretty_json(&json),
        );
    }
    files
}

fn spawn_egg_pixels(id: &str) -> Vec<u8> {
    let seed = id
        .bytes()
        .fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let base = [46u8, 30, 26, 255];
    let spot = [255u8, 138, 60, 255];
    let shine = [255u8, 224, 170, 255];
    let dark = [24u8, 15, 13, 255];
    let mut out = Vec::with_capacity(16 * 16 * 4);
    for y in 0..16u32 {
        for x in 0..16u32 {
            let dx = x as i32 - 8;
            let dy = y as i32 - 8;
            let inside = dx * dx * 5 + dy * dy * 7 <= 380;
            let c = if !inside {
                [0u8, 0, 0, 0]
            } else if (x * 7 + y * 11 + seed) % 9 < 2 {
                spot
            } else if x + y < 8 || (x < 3 && y < 8) {
                shine
            } else if x > 12 || y > 13 {
                dark
            } else {
                base
            };
            out.extend_from_slice(&c);
        }
    }
    out
}

fn mob_asset_files(project: &ModProject) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for mob in sorted_mobs(project) {
        let path = registry_path(&mob.id).unwrap_or(&mob.id);
        let egg_path = format!("{path}_spawn_egg");
        let model = serde_json::json!({
            "parent": "minecraft:item/generated",
            "textures": { "layer0": format!("{mod_id}:item/{egg_path}") }
        });
        files.insert(
            format!("assets/{mod_id}/models/item/{egg_path}.json"),
            pretty_json(&model),
        );
        files.insert(
            format!("assets/{mod_id}/textures/item/{egg_path}.png"),
            crate::texture::encode_png_rgba(16, 16, &spawn_egg_pixels(&mob.id))?,
        );
        let entity_png =
            if let Some(tex) = mob.texture_ref.as_deref().and_then(|u| project.texture(u)) {
                crate::texture::encode_png(tex)?
            } else {
                let palette = crate::texture::default_palette();
                let seed = mob
                    .id
                    .bytes()
                    .fold(7u64, |a, b| a.wrapping_mul(131).wrapping_add(b as u64));
                let (pixels, _, _) = crate::texture::generate_texture(16, "metal", seed, &palette)?;
                crate::texture::encode_png_rgba(16, 16, &pixels)?
            };
        files.insert(
            format!("assets/{mod_id}/textures/entity/{path}.png"),
            entity_png,
        );
    }
    Ok(files)
}

fn creative_tabs_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let tabs = project.creative_tabs();
    let mut fields = String::new();
    for tab in &tabs {
        let path = registry_path(&tab.id).unwrap_or(&tab.id);
        let field = upper_snake(path);
        let title_key = format!("itemGroup.{mod_id}.{}", path.replace('/', "."));
        let icon = tab
            .icon_id()
            .and_then(registry_path)
            .map(upper_snake)
            .unwrap_or_default();
        let mut display = String::new();
        for item in &tab.items {
            if let Some(ip) = registry_path(item) {
                display.push_str(&format!(
                    "\t\t\t\toutput.accept(ModItems.{});\n",
                    upper_snake(ip)
                ));
            }
        }
        fields.push_str(&format!(
            "\tpublic static final CreativeModeTab {field} = Registry.register(BuiltInRegistries.CREATIVE_MODE_TAB, {main}.id(\"{path}\"), FabricCreativeModeTab.builder()\n\t\t.title(Component.translatable(\"{title_key}\"))\n\t\t.icon(() -> new ItemStack(ModItems.{icon}))\n\t\t.displayItems((params, output) -> {{\n{display}\t\t}})\n\t\t.build());\n\n"
        ));
    }
    format!(
        "package {pkg}.registry;\n\n\
import net.fabricmc.fabric.api.creativetab.v1.FabricCreativeModeTab;\n\
import net.minecraft.core.Registry;\n\
import net.minecraft.core.registries.BuiltInRegistries;\n\
import net.minecraft.network.chat.Component;\n\
import net.minecraft.world.item.CreativeModeTab;\n\
import net.minecraft.world.item.ItemStack;\n\
import {pkg}.registry.ModItems;\n\
import {pkg}.{main};\n\n\
public final class ModCreativeTabs {{\n\
\tprivate ModCreativeTabs() {{}}\n\n\
{fields}\
\tpublic static void register() {{\n\
\t\t// Registration happens at class-load time; this forces initialization.\n\
\t}}\n\
}}\n",
        pkg = pkg,
        main = main,
        fields = fields
    )
}

/// Complete deterministic Fabric mod project (all files, relative paths).
/// Same IR + same pins always yields byte-identical output.
fn redstone_block_java(project: &ModProject, node: &crate::ir::RedstoneNode) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let path = registry_path(&node.id).unwrap_or(&node.id);
    let cls = pascal_case(path);
    match node.preset {
        crate::ir::RedstonePreset::Lever => r#"package __PKG__.block;

import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.block.LeverBlock;
import net.minecraft.world.level.block.state.BlockState;

/**
* Redstone lever `__ID__` generated by Blockia with configurable signal __POWER__.
*/
public class __CLASS__Block extends LeverBlock {
	public static final int SIGNAL_STRENGTH = __POWER__;

	public __CLASS__Block(Properties properties) {
		super(properties);
	}

	@Override
	protected int ownSignal(BlockState state, BlockGetter level, BlockPos pos) {
		return state.getValue(LeverBlock.POWERED) ? SIGNAL_STRENGTH : 0;
	}

	@Override
	protected int getSignal(BlockState state, BlockGetter level, BlockPos pos, Direction direction) {
		return state.getValue(LeverBlock.POWERED) ? SIGNAL_STRENGTH : 0;
	}

	@Override
	protected int getDirectSignal(BlockState state, BlockGetter level, BlockPos pos, Direction direction) {
		return direction == Direction.UP && state.getValue(LeverBlock.POWERED) ? SIGNAL_STRENGTH : 0;
	}
}
"#
        .replace("__PKG__", &pkg)
        .replace("__CLASS__", &cls)
        .replace("__ID__", &node.id)
        .replace("__POWER__", &node.power.to_string()),
        crate::ir::RedstonePreset::Button => r#"package __PKG__.block;

import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.block.ButtonBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.BlockSetType;

/**
* Redstone button `__ID__` generated by Blockia: __TICKS__-tick pulse, signal strength __POWER__.
*/
public class __CLASS__Block extends ButtonBlock {
	public static final int SIGNAL_STRENGTH = __POWER__;

	public __CLASS__Block(Properties properties) {
		super(BlockSetType.DEFAULT_WOOD, __TICKS__, properties);
	}

	@Override
	protected int ownSignal(BlockState state, BlockGetter level, BlockPos pos) {
		return state.getValue(ButtonBlock.POWERED) ? SIGNAL_STRENGTH : 0;
	}

	@Override
	protected int getSignal(BlockState state, BlockGetter level, BlockPos pos, Direction direction) {
		return state.getValue(ButtonBlock.POWERED) ? SIGNAL_STRENGTH : 0;
	}

	@Override
	protected int getDirectSignal(BlockState state, BlockGetter level, BlockPos pos, Direction direction) {
		return direction == Direction.UP && state.getValue(ButtonBlock.POWERED) ? SIGNAL_STRENGTH : 0;
	}
}
"#
        .replace("__PKG__", &pkg)
        .replace("__CLASS__", &cls)
        .replace("__ID__", &node.id)
        .replace("__POWER__", &node.power.to_string())
        .replace("__TICKS__", &node.pulse_ticks.to_string()),
        crate::ir::RedstonePreset::Lamp => r#"package __PKG__.block;

import net.minecraft.core.BlockPos;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.util.RandomSource;
import net.minecraft.world.item.context.BlockPlaceContext;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.StateDefinition;
import net.minecraft.world.level.block.state.properties.BooleanProperty;
import net.minecraft.world.level.redstone.Orientation;

/**
* Redstone lamp `__ID__` generated by Blockia: lights when the best neighbor signal
* reaches __THRESHOLD__ (0..=15) and turns off with a 4-tick delay.
*/
public class __CLASS__Block extends Block {
	public static final BooleanProperty LIT = BooleanProperty.create("lit");
	public static final int THRESHOLD = __THRESHOLD__;

	public __CLASS__Block(Properties properties) {
		super(properties);
		this.registerDefaultState(this.stateDefinition.any().setValue(LIT, false));
	}

	@Override
	protected void createBlockStateDefinition(StateDefinition.Builder<Block, BlockState> builder) {
		builder.add(LIT);
	}

	private boolean shouldLight(Level level, BlockPos pos) {
		return THRESHOLD <= 0 || level.getBestNeighborSignal(pos) >= THRESHOLD;
	}

	@Override
	public BlockState getStateForPlacement(BlockPlaceContext context) {
		boolean lit = THRESHOLD <= 0 || context.getLevel().getBestNeighborSignal(context.getClickedPos()) >= THRESHOLD;
		return this.defaultBlockState().setValue(LIT, lit);
	}

	@Override
	protected void neighborChanged(BlockState state, Level level, BlockPos pos, Block neighborBlock, Orientation orientation, boolean movedByPiston) {
		boolean lit = this.shouldLight(level, pos);
		if (lit != state.getValue(LIT)) {
			if (lit) {
				level.setBlock(pos, state.setValue(LIT, true), 2);
			} else {
				level.scheduleTick(pos, this, 4);
			}
		}
	}

	@Override
	protected void tick(BlockState state, ServerLevel level, BlockPos pos, RandomSource random) {
		boolean lit = this.shouldLight(level, pos);
		if (state.getValue(LIT) && !lit) {
			level.setBlock(pos, state.setValue(LIT, false), 2);
		}
	}
}
"#
        .replace("__PKG__", &pkg)
        .replace("__CLASS__", &cls)
        .replace("__ID__", &node.id)
        .replace("__THRESHOLD__", &node.threshold.to_string()),
        crate::ir::RedstonePreset::Observer => r#"package __PKG__.block;

import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.block.DirectionalBlock;
import net.minecraft.world.level.block.ObserverBlock;
import net.minecraft.world.level.block.state.BlockState;

/**
* Observer-like block `__ID__` generated by Blockia: sends a pulse to its back
* when the block in front changes, with configured signal strength __POWER__.
*/
public class __CLASS__Block extends ObserverBlock {
	public static final int SIGNAL_STRENGTH = __POWER__;

	public __CLASS__Block(Properties properties) {
		super(properties);
	}

	@Override
	protected int ownSignal(BlockState state, BlockGetter level, BlockPos pos) {
		return state.getValue(ObserverBlock.POWERED) ? SIGNAL_STRENGTH : 0;
	}

	@Override
	protected int getSignal(BlockState state, BlockGetter level, BlockPos pos, Direction direction) {
		Direction facing = state.getValue(DirectionalBlock.FACING);
		return direction == facing.getOpposite() && state.getValue(ObserverBlock.POWERED) ? SIGNAL_STRENGTH : 0;
	}

	@Override
	protected int getDirectSignal(BlockState state, BlockGetter level, BlockPos pos, Direction direction) {
		return this.getSignal(state, level, pos, direction);
	}
}
"#
        .replace("__PKG__", &pkg)
        .replace("__CLASS__", &cls)
        .replace("__ID__", &node.id)
        .replace("__POWER__", &node.power.to_string()),
    }
}

fn mod_redstone_blocks_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let redstones = project.redstones();
    let mut imports = String::new();
    let mut fields = String::new();
    let entries: Vec<String> = redstones
        .iter()
        .map(|r| format!("\"{}\"", crate::redstone::redstone_summary(r)))
        .collect();
    for node in &redstones {
        let path = registry_path(&node.id).unwrap_or(&node.id);
        let cls = pascal_case(path);
        let field = upper_snake(path);
        imports.push_str(&format!("import {pkg}.block.{cls}Block;\n"));
        let mut props = format!(
            "BlockBehaviour.Properties.of().strength(1.5f, 3.0f).sound(BlockSoundSets.STONE).mapColor(MapColor.STONE).pushReaction(PushReaction.{})",
            if node.piston_movable {
                "PUSH_PULL"
            } else {
                "IMMOVEABLE"
            }
        );
        if node.preset == crate::ir::RedstonePreset::Lamp {
            props.push_str(&format!(
                ".lightLevel(state -> state.getValue({cls}Block.LIT) ? 15 : 0)"
            ));
        }
        props.push_str(&format!(
            ".setId(ResourceKey.create(Registries.BLOCK, {main}.id(\"{path}\")))"
        ));
        fields.push_str(&format!(
            "\tpublic static final {cls}Block {field} = Registry.register(BuiltInRegistries.BLOCK, {main}.id(\"{path}\"), new {cls}Block({props}));\n"
        ));
    }
    r#"package __PKG__.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.sounds.BlockSoundSets;
import net.minecraft.world.level.material.MapColor;
import net.minecraft.world.level.material.PushReaction;
__IMPORTS__import __PKG__.__MAIN__;

/**
* Redstone components generated by Blockia (lever/button/lamp/observer presets).
*/
public final class ModRedstoneBlocks {
	private ModRedstoneBlocks() {}
	public static final String[] ENTRIES = {__ENTRIES__};
__FIELDS__
	public static void register() {
		__MAIN__.LOGGER.info("Blockia redstone: {}", ENTRIES.length == 0 ? "(none)" : String.join(";", ENTRIES));
	}
}
"#
    .replace("__PKG__", &pkg)
    .replace("__MAIN__", &main)
    .replace("__IMPORTS__", &imports)
    .replace("__ENTRIES__", &entries.join(", "))
    .replace("__FIELDS__", &fields)
}

fn redstone_blockstate_json(node: &crate::ir::RedstoneNode) -> serde_json::Value {
    let mod_id = &node.id.split(':').next().unwrap_or("mod").to_string();
    let path = registry_path(&node.id).unwrap_or(&node.id);
    let model = format!("{mod_id}:block/{path}");
    let mut variants = serde_json::Map::new();
    match node.preset {
        crate::ir::RedstonePreset::Lever | crate::ir::RedstonePreset::Button => {
            for face in ["floor", "wall", "ceiling"] {
                for facing in ["north", "south", "west", "east"] {
                    for powered in ["false", "true"] {
                        variants.insert(
                            format!("face={face},facing={facing},powered={powered}"),
                            serde_json::json!({ "model": model }),
                        );
                    }
                }
            }
        }
        crate::ir::RedstonePreset::Lamp => {
            for lit in ["false", "true"] {
                variants.insert(format!("lit={lit}"), serde_json::json!({ "model": model }));
            }
        }
        crate::ir::RedstonePreset::Observer => {
            for facing in ["north", "south", "west", "east", "up", "down"] {
                for powered in ["false", "true"] {
                    variants.insert(
                        format!("facing={facing},powered={powered}"),
                        serde_json::json!({ "model": model }),
                    );
                }
            }
        }
    }
    serde_json::json!({ "variants": variants })
}

pub fn redstone_files(project: &ModProject) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for node in project.redstones() {
        let path = registry_path(&node.id).unwrap_or(&node.id);
        let pixels = crate::redstone::redstone_texture_pixels(node);
        files.insert(
            format!("assets/{mod_id}/textures/block/{path}.png"),
            crate::texture::encode_png_rgba(16, 16, &pixels)?,
        );
        let block_model = serde_json::json!({
            "parent": "minecraft:block/cube_all",
            "textures": { "all": format!("{mod_id}:block/{path}") }
        });
        files.insert(
            format!("assets/{mod_id}/models/block/{path}.json"),
            pretty_json(&block_model),
        );
        files.insert(
            format!("assets/{mod_id}/blockstates/{path}.json"),
            pretty_json(&redstone_blockstate_json(node)),
        );
        let item_model = serde_json::json!({
            "parent": format!("{mod_id}:block/{path}")
        });
        files.insert(
            format!("assets/{mod_id}/models/item/{path}.json"),
            pretty_json(&item_model),
        );
        let loot = serde_json::json!({
            "type": "minecraft:block",
            "pools": [{
                "bonus_rolls": 0,
                "rolls": 1,
                "entries": [{ "type": "minecraft:item", "name": node.id }]
            }],
            "random_sequence": format!("{mod_id}:blocks/{path}")
        });
        files.insert(
            format!("data/{mod_id}/loot_table/blocks/{path}.json"),
            pretty_json(&loot),
        );
    }
    Ok(files)
}

fn trade_cost_json(item: &str, count: u8) -> serde_json::Value {
    let mut obj = serde_json::Map::new();
    obj.insert("id".to_string(), serde_json::json!(item.trim()));
    if count != 1 {
        obj.insert("count".to_string(), serde_json::json!(count));
    }
    serde_json::Value::Object(obj)
}

fn profession_trade_json(trade: &crate::ir::VillagerTradeOffer) -> serde_json::Value {
    let mut obj = serde_json::Map::new();
    obj.insert(
        "wants".to_string(),
        trade_cost_json(&trade.wants_item, trade.wants_count),
    );
    if !trade.additional_wants_item.trim().is_empty() {
        obj.insert(
            "additional_wants".to_string(),
            trade_cost_json(&trade.additional_wants_item, trade.additional_wants_count),
        );
    }
    obj.insert(
        "gives".to_string(),
        trade_cost_json(&trade.gives_item, trade.gives_count),
    );
    obj.insert("max_uses".to_string(), serde_json::json!(trade.max_uses));
    if trade.xp > 0 {
        obj.insert("xp".to_string(), serde_json::json!(trade.xp));
    }
    let discount = ((trade.reputation_discount as f64) * 1000.0).round() / 1000.0;
    obj.insert(
        "reputation_discount".to_string(),
        serde_json::json!(discount),
    );
    serde_json::Value::Object(obj)
}

pub fn profession_files(project: &ModProject) -> BTreeMap<String, Vec<u8>> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    let mut poi_values: Vec<String> = Vec::new();
    let mut wandering_tags: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for node in project.professions() {
        let prof_path = registry_path(&node.id).unwrap_or(&node.id);
        match node.profession_kind {
            crate::ir::ProfessionKind::Villager => {
                let mut by_level: BTreeMap<u8, Vec<String>> = BTreeMap::new();
                for trade in &node.trades {
                    let Some(level) = trade.pool.level() else {
                        continue;
                    };
                    let id = format!("{mod_id}:{prof_path}/{level}/{}", trade.id.trim());
                    by_level.entry(level).or_default().push(id);
                    files.insert(
                        format!(
                            "data/{mod_id}/villager_trade/{prof_path}/{level}/{}.json",
                            trade.id.trim()
                        ),
                        pretty_json(&profession_trade_json(trade)),
                    );
                }
                for (level, trade_ids) in &by_level {
                    let mut sorted = trade_ids.clone();
                    sorted.sort();
                    files.insert(
                        format!("data/{mod_id}/tags/villager_trade/{prof_path}/level_{level}.json"),
                        pretty_json(&serde_json::json!({
                            "replace": false,
                            "values": sorted
                        })),
                    );
                    let amount = node.trade_set_amount.min(sorted.len() as u8).max(1);
                    files.insert(
                        format!("data/{mod_id}/trade_set/{prof_path}/level_{level}.json"),
                        pretty_json(&serde_json::json!({
                            "amount": amount,
                            "random_sequence": format!("{mod_id}:trade_set/{prof_path}/level_{level}"),
                            "trades": format!("#{mod_id}:{prof_path}/level_{level}")
                        })),
                    );
                }
                poi_values.push(format!("{mod_id}:{prof_path}_workstation"));
            }
            crate::ir::ProfessionKind::WanderingTrader => {
                for trade in &node.trades {
                    if !trade.pool.is_wandering() {
                        continue;
                    }
                    let id = format!("{mod_id}:wandering_trader/{}", trade.id.trim());
                    wandering_tags
                        .entry(trade.pool.wandering_tag().to_string())
                        .or_default()
                        .push(id);
                    files.insert(
                        format!(
                            "data/{mod_id}/villager_trade/wandering_trader/{}.json",
                            trade.id.trim()
                        ),
                        pretty_json(&profession_trade_json(trade)),
                    );
                }
            }
        }
    }
    if !poi_values.is_empty() {
        poi_values.sort();
        poi_values.dedup();
        files.insert(
            "data/minecraft/tags/point_of_interest_type/acquirable_job_site.json".to_string(),
            pretty_json(&serde_json::json!({
                "replace": false,
                "values": poi_values
            })),
        );
    }
    for (tag, mut ids) in wandering_tags {
        ids.sort();
        ids.dedup();
        files.insert(
            format!("data/minecraft/tags/villager_trade/wandering_trader/{tag}.json"),
            pretty_json(&serde_json::json!({
                "replace": false,
                "values": ids
            })),
        );
    }
    files
}

fn mod_professions_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let nodes = project.professions();
    let mut fields = String::new();
    let mut profession_keys: Vec<String> = Vec::new();
    let mut trade_set_keys: Vec<String> = Vec::new();
    let mut trade_keys: Vec<String> = Vec::new();
    let mut poi_keys: Vec<String> = Vec::new();
    // Static registration order matters: POI/trade sets/professions are all
    // class-load registered while the mod initializer calls register().
    for node in &nodes {
        let prof_path = registry_path(&node.id).unwrap_or(&node.id);
        let field = upper_snake(prof_path);
        match node.profession_kind {
            crate::ir::ProfessionKind::Villager => {
                let block_field = project
                    .block_by_id(node.workstation_block.trim())
                    .map(|b| upper_snake(&block_path(b)))
                    .unwrap_or_else(|| "EMBER_BLOCK".to_string());
                let poi_path = format!("{prof_path}_workstation");
                poi_keys.push(format!(
                    "ResourceKey.create(Registries.POINT_OF_INTEREST_TYPE, {main}.id(\"{poi_path}\"))"
                ));
                fields.push_str(&format!(
                    "\tpublic static final ResourceKey<PoiType> {field}_POI_KEY = ResourceKey.create(Registries.POINT_OF_INTEREST_TYPE, {main}.id(\"{poi_path}\"));\n\
\tpublic static final PoiType {field}_POI = Registry.register(BuiltInRegistries.POINT_OF_INTEREST_TYPE, {field}_POI_KEY, new PoiType(Set.copyOf(ModBlocks.{block_field}.getStateDefinition().getPossibleStates()), 1, 1));\n"
                ));
                let mut levels: Vec<u8> =
                    node.trades.iter().filter_map(|t| t.pool.level()).collect();
                levels.sort();
                levels.dedup();
                let mut puts = String::new();
                for level in &levels {
                    let set_path = format!("{prof_path}/level_{level}");
                    trade_set_keys.push(format!(
                        "ResourceKey.create(Registries.TRADE_SET, {main}.id(\"{set_path}\"))"
                    ));
                    puts.push_str(&format!("\t\tmap.put({level}, {field}_LEVEL_{level});\n"));
                    let trade_ids: Vec<String> = node
                        .trades
                        .iter()
                        .filter(|t| t.pool.level() == Some(*level))
                        .map(|t| {
                            format!(
                                "ResourceKey.create(Registries.VILLAGER_TRADE, {main}.id(\"{prof_path}/{level}/{}\"))",
                                t.id.trim()
                            )
                        })
                        .collect();
                    for id in &trade_ids {
                        trade_keys.push(id.clone());
                    }
                    fields.push_str(&format!(
                        "\tpublic static final ResourceKey<TradeSet> {field}_LEVEL_{level} = ResourceKey.create(Registries.TRADE_SET, {main}.id(\"{set_path}\"));\n"
                    ));
                }
                let sound_const = crate::profession::work_sound_const(&node.work_sound)
                    .unwrap_or("VILLAGER_WORK_TOOLSMITH");
                let lang_key = format!("entity.{mod_id}.villager.{}", prof_path.replace('/', "."));
                profession_keys.push(format!(
                    "ResourceKey.create(Registries.VILLAGER_PROFESSION, {main}.id(\"{prof_path}\"))"
                ));
                // The trade map must be declared before the profession field:
                // Java static initializers run in textual order.
                fields.push_str(&format!(
                    "\tprivate static final Int2ObjectMap<ResourceKey<TradeSet>> {field}_TRADES = build_{field}_Trades();\n\
\tprivate static Int2ObjectMap<ResourceKey<TradeSet>> build_{field}_Trades() {{\n\
\t\tInt2ObjectMap<ResourceKey<TradeSet>> map = new Int2ObjectOpenHashMap<>();\n\
{puts}\t\treturn map;\n\t}}\n"
                ));
                fields.push_str(&format!(
                    "\tpublic static final VillagerProfession {field}_PROFESSION = Registry.register(BuiltInRegistries.VILLAGER_PROFESSION, {main}.id(\"{prof_path}\"), new VillagerProfession(Component.translatable(\"{lang_key}\"), holder -> holder.is({field}_POI_KEY), holder -> holder.is({field}_POI_KEY), ImmutableSet.of(), ImmutableSet.of(), SoundEvents.{sound_const}, {field}_TRADES));\n"
                ));
            }
            crate::ir::ProfessionKind::WanderingTrader => {
                for trade in &node.trades {
                    if !trade.pool.is_wandering() {
                        continue;
                    }
                    let id_path = format!("wandering_trader/{}", trade.id.trim());
                    trade_keys.push(format!(
                        "ResourceKey.create(Registries.VILLAGER_TRADE, {main}.id(\"{id_path}\"))"
                    ));
                }
            }
        }
    }
    let entries: Vec<String> = nodes
        .iter()
        .map(|n| {
            format!(
                "\"{}\"",
                escape_java_string(&crate::profession::profession_summary(n))
            )
        })
        .collect();
    let expected = profession_keys.len() + trade_set_keys.len() + trade_keys.len() + poi_keys.len();
    let template = r#"package __PKG__.registry;

import com.google.common.collect.ImmutableSet;
import it.unimi.dsi.fastutil.ints.Int2ObjectMap;
import it.unimi.dsi.fastutil.ints.Int2ObjectOpenHashMap;
import java.util.Set;
import net.fabricmc.fabric.api.command.v2.CommandRegistrationCallback;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceKey;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.world.entity.ai.village.poi.PoiType;
import net.minecraft.world.entity.npc.villager.VillagerProfession;
import net.minecraft.world.item.trading.TradeSet;
import net.minecraft.world.item.trading.VillagerTrade;
import __PKG__.registry.ModBlocks;
import __PKG__.__MAIN__;

/**
* Data-driven villager trades and custom professions generated by Blockia.
*/
public final class ModProfessions {
	private ModProfessions() {}
	public static final String[] ENTRIES = {__ENTRIES__};
	private static final int EXPECTED_PROBE_KEYS = __EXPECTED__;
	private static final ResourceKey<PoiType>[] POI_KEYS = new ResourceKey[]{__POI_KEYS__};
	private static final ResourceKey<TradeSet>[] TRADE_SET_KEYS = new ResourceKey[]{__SET_KEYS__};
	private static final ResourceKey<VillagerTrade>[] TRADE_KEYS = new ResourceKey[]{__TRADE_KEYS__};
	private static final ResourceKey<VillagerProfession>[] PROFESSION_KEYS = new ResourceKey[]{__PROF_KEYS__};
__FIELDS__
	public static void register() {
		CommandRegistrationCallback.EVENT.register((dispatcher, registryAccess, environment) ->
			dispatcher.register(Commands.literal("blockia_profession_probe").executes(context -> {
				CommandSourceStack source = context.getSource();
				var access = source.getServer().registryAccess();
				int found = 0;
				for (ResourceKey<VillagerTrade> key : TRADE_KEYS) {
					if (access.lookupOrThrow(Registries.VILLAGER_TRADE).getValue(key) != null) found++;
				}
				for (ResourceKey<TradeSet> key : TRADE_SET_KEYS) {
					if (access.lookupOrThrow(Registries.TRADE_SET).getValue(key) != null) found++;
				}
				for (ResourceKey<VillagerProfession> key : PROFESSION_KEYS) {
					if (access.lookupOrThrow(Registries.VILLAGER_PROFESSION).getValue(key) != null) found++;
				}
				for (ResourceKey<PoiType> key : POI_KEYS) {
					if (BuiltInRegistries.POINT_OF_INTEREST_TYPE.getValue(key) != null) found++;
				}
				source.sendSystemMessage(Component.literal("Blockia professions probe: " + found + "/" + EXPECTED_PROBE_KEYS));
				return found;
			})));
		__MAIN__.LOGGER.info("Blockia professions: {}", ENTRIES.length == 0 ? "(none)" : String.join(";", ENTRIES));
	}
}
"#;
    template
        .replace("__PKG__", &pkg)
        .replace("__MAIN__", &main)
        .replace("__ENTRIES__", &entries.join(", "))
        .replace("__EXPECTED__", &expected.to_string())
        .replace("__POI_KEYS__", &poi_keys.join(", "))
        .replace("__SET_KEYS__", &trade_set_keys.join(", "))
        .replace("__TRADE_KEYS__", &trade_keys.join(", "))
        .replace("__PROF_KEYS__", &profession_keys.join(", "))
        .replace("__FIELDS__", &fields)
}

pub fn project_files(project: &ModProject) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let pkg_path = pkg.replace('.', "/");
    let mod_path = format!("src/main/java/{pkg_path}");
    let client_path = format!("src/client/java/{pkg_path}/client");
    let mut files = BTreeMap::new();

    files.insert("build.gradle".into(), build_gradle(project).into_bytes());
    files.insert(
        "settings.gradle".into(),
        settings_gradle(project).into_bytes(),
    );
    files.insert(
        "gradle.properties".into(),
        gradle_properties(project).into_bytes(),
    );
    files.insert("gradlew".into(), GRADLEW.to_vec());
    files.insert("gradlew.bat".into(), GRADLEW_BAT.to_vec());
    files.insert(
        "gradle/wrapper/gradle-wrapper.jar".into(),
        GRADLE_WRAPPER_JAR.to_vec(),
    );
    files.insert(
        "gradle/wrapper/gradle-wrapper.properties".into(),
        wrapper_properties().into_bytes(),
    );
    files.insert("README.md".into(), readme_md(project).into_bytes());
    files.insert("LICENSE".into(), license_text(project).into_bytes());
    files.insert("BLOCKIA-APIS.md".into(), api_notes(project).into_bytes());

    files.insert(
        format!("{mod_path}/{}.java", main_class(mod_id)),
        main_mod_java(project).into_bytes(),
    );
    files.insert(
        format!("{client_path}/{}Client.java", pascal_case(mod_id)),
        client_java(project).into_bytes(),
    );
    files.insert(
        format!("{mod_path}/registry/ModItems.java"),
        items_java(project).into_bytes(),
    );
    files.insert(
        format!("{mod_path}/registry/ModBlocks.java"),
        blocks_java(project).into_bytes(),
    );
    if !sorted_mobs(project).is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModEntities.java"),
            mod_entities_java(project).into_bytes(),
        );
        files.insert(
            format!("{mod_path}/registry/ModSpawns.java"),
            mod_spawns_java(project).into_bytes(),
        );
        for mob in sorted_mobs(project) {
            let path = registry_path(&mob.id).unwrap_or(&mob.id);
            let cls = pascal_case(path);
            files.insert(
                format!("{mod_path}/entity/{cls}.java"),
                mob_entity_java(project, mob).into_bytes(),
            );
            files.insert(
                format!("{client_path}/{cls}Renderer.java"),
                mob_renderer_java(project, mob).into_bytes(),
            );
            if !mob.sentences.is_empty() || mob.tameable || mob.breedable || mob.rideable {
                files.insert(
                    format!("{mod_path}/entity/{cls}Behavior.java"),
                    mob_behavior_java(project, mob).into_bytes(),
                );
            }
            if let Some(model) = mob.model_ref.as_deref().and_then(|u| project.model_node(u)) {
                if !model.animations.is_empty() {
                    files.insert(
                        format!("{client_path}/{cls}Animations.java"),
                        mob_animations_java(project, mob, model).into_bytes(),
                    );
                }
            }
        }
    }
    if !project.creative_tabs().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModCreativeTabs.java"),
            creative_tabs_java(project).into_bytes(),
        );
    }
    if !project.biomes().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModBiomes.java"),
            mod_biomes_java(project).into_bytes(),
        );
        for (path, bytes) in biome_files(project) {
            files.insert(format!("src/main/resources/{path}"), bytes);
        }
    }
    if !project.features().is_empty() || !project.structures().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModWorldgen.java"),
            mod_worldgen_java(project).into_bytes(),
        );
        for (path, bytes) in feature_files(project) {
            files.insert(format!("src/main/resources/{path}"), bytes);
        }
        for (path, bytes) in structure_files(project) {
            files.insert(format!("src/main/resources/{path}"), bytes);
        }
    }
    if !project.enchantments().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModEnchantments.java"),
            mod_enchantments_java(project).into_bytes(),
        );
        for (path, bytes) in enchantment_files(project) {
            files.insert(format!("src/main/resources/{path}"), bytes);
        }
    }
    if !project.effects().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModEffects.java"),
            mod_effects_java(project).into_bytes(),
        );
        for effect in project.effects() {
            let path = registry_path(&effect.id).unwrap_or(&effect.id);
            let class = format!("{}Effect", pascal_case(path));
            files.insert(
                format!("{mod_path}/effect/{class}.java"),
                effect_class_java(project, effect).into_bytes(),
            );
        }
        for (path, bytes) in effect_files(project)? {
            files.insert(format!("src/main/resources/{path}"), bytes);
        }
    }
    if !project.particles().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModParticles.java"),
            mod_particles_java(project).into_bytes(),
        );
        for particle in project.particles() {
            let path = registry_path(&particle.id).unwrap_or(&particle.id);
            let class = format!("{}Particle", pascal_case(path));
            files.insert(
                format!("{client_path}/{class}.java"),
                particle_class_java(project, particle).into_bytes(),
            );
        }
        for (path, bytes) in particle_files(project)? {
            files.insert(format!("src/main/resources/{path}"), bytes);
        }
    }
    if !project.sounds().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModSounds.java"),
            mod_sounds_java(project).into_bytes(),
        );
        for (path, bytes) in sound_files(project)? {
            files.insert(format!("src/main/resources/{path}"), bytes);
        }
    }
    if !project.guis().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModMenus.java"),
            mod_menus_java(project).into_bytes(),
        );
        for gui in project.guis() {
            let path = registry_path(&gui.id).unwrap_or(&gui.id);
            let cls = pascal_case(path);
            files.insert(
                format!("{mod_path}/menu/{cls}Menu.java"),
                gui_menu_java(project, gui).into_bytes(),
            );
            files.insert(
                format!("{client_path}/{cls}Screen.java"),
                gui_screen_java(project, gui).into_bytes(),
            );
        }
        for (path, bytes) in gui_files(project)? {
            files.insert(format!("src/main/resources/{path}"), bytes);
        }
    }
    if !project.machines().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModMachineBlocks.java"),
            mod_machine_blocks_java(project).into_bytes(),
        );
        files.insert(
            format!("{mod_path}/registry/ModMachines.java"),
            mod_machines_java(project).into_bytes(),
        );
        for machine in project.machines() {
            let path = registry_path(&machine.id).unwrap_or(&machine.id);
            let cls = pascal_case(path);
            files.insert(
                format!("{mod_path}/block/{cls}Block.java"),
                machine_block_java(project, machine).into_bytes(),
            );
            files.insert(
                format!("{mod_path}/blockentity/{cls}BlockEntity.java"),
                machine_block_entity_java(project, machine).into_bytes(),
            );
            files.insert(
                format!("{mod_path}/menu/{cls}Menu.java"),
                machine_menu_java(project, machine).into_bytes(),
            );
            files.insert(
                format!("{client_path}/{cls}Screen.java"),
                machine_screen_java(project, machine).into_bytes(),
            );
        }
        for (path, bytes) in machine_files(project)? {
            files.insert(format!("src/main/resources/{path}"), bytes);
        }
    }
    if !project.professions().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModProfessions.java"),
            mod_professions_java(project).into_bytes(),
        );
        for (path, bytes) in profession_files(project) {
            files.insert(format!("src/main/resources/{path}"), bytes);
        }
    }
    if !project.redstones().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModRedstoneBlocks.java"),
            mod_redstone_blocks_java(project).into_bytes(),
        );
        for node in project.redstones() {
            let path = registry_path(&node.id).unwrap_or(&node.id);
            let cls = pascal_case(path);
            files.insert(
                format!("{mod_path}/block/{cls}Block.java"),
                redstone_block_java(project, node).into_bytes(),
            );
        }
    }
    if !project.crops().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModCrops.java"),
            mod_crops_java(project).into_bytes(),
        );
        for crop in project.crops() {
            let path = registry_path(&crop.id).unwrap_or(&crop.id);
            let cls = pascal_case(path);
            files.insert(
                format!("{mod_path}/block/{cls}Block.java"),
                crop_block_java(project, crop).into_bytes(),
            );
        }
        for (path, bytes) in crop_files(project)? {
            files.insert(format!("src/main/resources/{path}"), bytes);
        }
    }
    if !project.fluids().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModFluids.java"),
            mod_fluids_java(project).into_bytes(),
        );
        if project.fluids().iter().any(|f| f.block_form) {
            files.insert(
                format!("{mod_path}/registry/ModFluidBlocks.java"),
                mod_fluid_blocks_java(project).into_bytes(),
            );
        }
        for fluid in project.fluids() {
            let path = registry_path(&fluid.id).unwrap_or(&fluid.id);
            let cls = fluid_class_name(path);
            files.insert(
                format!("{mod_path}/block/{cls}.java"),
                fluid_class_java(project, fluid).into_bytes(),
            );
            if fluid.block_form {
                files.insert(
                    format!("{mod_path}/block/{cls}Block.java"),
                    fluid_block_java(project, fluid).into_bytes(),
                );
            }
        }
        for (path, bytes) in fluid_files(project)? {
            files.insert(format!("src/main/resources/{path}"), bytes);
        }
    }
    if !project.commands().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModCommands.java"),
            mod_commands_java(project).into_bytes(),
        );
        files.insert(
            format!("{mod_path}/command/BlockiaCommandSupport.java"),
            command_support_java(project).into_bytes(),
        );
    }
    if !project.advancements().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModAdvancements.java"),
            mod_advancements_java(project).into_bytes(),
        );
        files.insert(
            format!("{mod_path}/boot/BlockiaBootProbe.java"),
            boot_probe_java(project).into_bytes(),
        );
        for advancement in project.advancements() {
            let path = registry_path(&advancement.id).unwrap_or(advancement.id.as_str());
            files.insert(
                format!("src/main/resources/data/{mod_id}/advancement/{path}.json"),
                crate::advancement::advancement_json_pretty(project, advancement).into_bytes(),
            );
        }
    }
    if !project.config_keys().is_empty() {
        files.insert(
            format!("{mod_path}/config/ModConfig.java"),
            mod_config_java(project).into_bytes(),
        );
        files.insert(
            format!("{mod_path}/config/BlockiaConfigProbe.java"),
            config_probe_java(project).into_bytes(),
        );
        files.insert(
            format!("{client_path}/ConfigScreen.java"),
            config_screen_java(project).into_bytes(),
        );
    }
    for file in project.direct_javas() {
        files.insert(
            crate::direct_java::export_path(project, file),
            file.source.clone().into_bytes(),
        );
    }
    for block in sorted_blocks(project) {
        let path = block_path(block);
        let class = pascal_case(&path);
        files.insert(
            format!("{mod_path}/block/{class}.java"),
            block_class_java(project, block).into_bytes(),
        );
    }
    if !project.dimensions().is_empty() {
        files.insert(
            format!("{mod_path}/registry/ModDimensions.java"),
            mod_dimensions_java(project).into_bytes(),
        );
        for dimension in project.dimensions() {
            let path = registry_path(&dimension.id).unwrap_or(dimension.id.as_str());
            let ns = crate::ir::registry_namespace(&dimension.id).unwrap_or(mod_id.as_str());
            let mut dimension_json =
                serde_json::to_string_pretty(&crate::dimension::dimension_json_value(dimension))
                    .unwrap_or_else(|_| "{}".to_string());
            dimension_json.push('\n');
            files.insert(
                format!("src/main/resources/data/{ns}/dimension/{path}.json"),
                dimension_json.into_bytes(),
            );
            let mut type_json = serde_json::to_string_pretty(
                &crate::dimension::dimension_type_json_value(dimension),
            )
            .unwrap_or_else(|_| "{}".to_string());
            type_json.push('\n');
            files.insert(
                format!("src/main/resources/data/{ns}/dimension_type/{path}_type.json"),
                type_json.into_bytes(),
            );
            let mut link_json = serde_json::to_string_pretty(
                &crate::dimension::dimension_portal_link_value(dimension),
            )
            .unwrap_or_else(|_| "{}".to_string());
            link_json.push('\n');
            files.insert(
                format!("src/main/resources/data/{ns}/dimension_portal/{path}.json"),
                link_json.into_bytes(),
            );
        }
    }
    let resource = |path: String| format!("src/main/resources/{path}");
    files.insert(
        "src/main/resources/fabric.mod.json".into(),
        fabric_mod_json(project),
    );
    for (path, bytes) in project_block_files(project) {
        files.insert(resource(path), bytes);
    }
    for (path, bytes) in item_model_files(project) {
        files.insert(resource(path), bytes);
    }
    for (path, bytes) in redstone_files(project)? {
        files.insert(resource(path), bytes);
    }
    for (path, bytes) in texture_files(project)? {
        files.insert(resource(path), bytes);
    }
    for (path, bytes) in armor_asset_files(project)? {
        files.insert(resource(path), bytes);
    }
    for (path, bytes) in mob_asset_files(project)? {
        files.insert(resource(path), bytes);
    }
    for (path, bytes) in mob_loot_files(project) {
        files.insert(resource(path), bytes);
    }
    for (path, bytes) in model_asset_files(project) {
        files.insert(resource(path), bytes);
    }
    for armor in sorted_armor_sets(project) {
        let path = registry_path(&armor.id).unwrap_or(&armor.id);
        let json = serde_json::json!({
            "replace": false,
            "values": ["minecraft:iron_ingot"]
        });
        files.insert(
            resource(format!("data/{mod_id}/tags/item/{path}_repair.json")),
            pretty_json(&json),
        );
    }
    for (path, bytes) in recipe_files(project)? {
        files.insert(resource(path), bytes);
    }
    for (path, bytes) in loot_table_files(project)? {
        files.insert(resource(path), bytes);
    }

    for (path, bytes) in lang_files(project) {
        files.insert(resource(path), bytes);
    }
    Ok(files)
}

fn mod_advancements_java(project: &ModProject) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let main = main_class(&project.meta.mod_id);
    let entries: Vec<String> = project
        .advancements()
        .iter()
        .map(|a| {
            format!(
                "\"{}\"",
                escape_java_string(&crate::advancement::advancement_summary(a))
            )
        })
        .collect();
    format!(
        "package {pkg}.registry;\n\n\
import {pkg}.{main};\n\n\
public final class ModAdvancements {{\n\
\tprivate ModAdvancements() {{}}\n\n\
\tpublic static final String[] ENTRIES = {{ {} }};\n\n\
\tpublic static void log() {{\n\
\t\t{main}.LOGGER.info(\"Blockia advancements: {{}}\", ENTRIES.length == 0 ? \"(none)\" : String.join(\";\", ENTRIES));\n\
\t}}\n\
}}\n",
        entries.join(", ")
    )
}

fn boot_probe_java(project: &ModProject) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let template = r#"package __PKG__.boot;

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
"#;
    template.replace("__PKG__", &pkg)
}

fn mod_dimensions_java(project: &ModProject) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let main = main_class(&project.meta.mod_id);
    let entries: Vec<String> = project
        .dimensions()
        .iter()
        .map(|d| {
            format!(
                "\"{}\"",
                escape_java_string(&crate::dimension::dimension_summary(d))
            )
        })
        .collect();
    format!(
        "package {pkg}.registry;\n\n\
import {pkg}.{main};\n\n\
public final class ModDimensions {{\n\
\tprivate ModDimensions() {{}}\n\n\
\tpublic static final String[] ENTRIES = {{ {} }};\n\n\
\tpublic static void log() {{\n\
\t\t{main}.LOGGER.info(\"Blockia dimensions: {{}}\", ENTRIES.length == 0 ? \"(none)\" : String.join(\";\", ENTRIES));\n\
\t}}\n\
}}\n",
        entries.join(", ")
    )
}

fn mod_config_java(project: &ModProject) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let main = main_class(&project.meta.mod_id);
    let mod_id = &project.meta.mod_id;
    let keys: Vec<&crate::ir::ConfigKeyNode> = project.config_keys();
    let str_array = |vals: Vec<String>| -> String {
        vals.iter()
            .map(|v| format!("\"{}\"", escape_java_string(v)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let key_list = str_array(keys.iter().map(|k| k.key.trim().to_string()).collect());
    let type_list = str_array(
        keys.iter()
            .map(|k| k.value_type.as_str().to_string())
            .collect(),
    );
    let default_list = str_array(
        keys.iter()
            .map(|k| crate::config::config_default_normalized(k))
            .collect(),
    );
    let min_list = keys
        .iter()
        .map(|k| format!("{}", k.min_value))
        .collect::<Vec<_>>()
        .join(", ");
    let max_list = keys
        .iter()
        .map(|k| format!("{}", k.max_value))
        .collect::<Vec<_>>()
        .join(", ");
    let summary_list = str_array(
        keys.iter()
            .map(|k| crate::config::config_summary(k))
            .collect(),
    );
    let template = r#"package __PKG__.config;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import net.fabricmc.loader.api.FabricLoader;
import __PKG__.__MAIN__;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.LinkedHashMap;
import java.util.Locale;
import java.util.Map;

/** Generated config file manager: typed defaults, ranges and clamp logging. */
public final class ModConfig {
	private ModConfig() {}

	public static final String[] KEYS = { __KEYS__ };
	public static final String[] TYPES = { __TYPES__ };
	public static final String[] DEFAULTS = { __DEFAULTS__ };
	public static final double[] MINS = { __MINS__ };
	public static final double[] MAXS = { __MAXS__ };
	public static final String[] SUMMARY = { __SUMMARY__ };
	private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
	private static final Map<String, String> VALUES = new LinkedHashMap<>();

	public static Path configPath() {
		return FabricLoader.getInstance().getConfigDir().resolve("__MODID__.json");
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
		__MAIN__.LOGGER.warn("Blockia config clamped {} from {} to {}", KEYS[index], from, to);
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
			__MAIN__.LOGGER.warn("Blockia config save failed: {}", e.getMessage());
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
				__MAIN__.LOGGER.info("Blockia config wrote defaults: {}", path.getFileName());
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
			__MAIN__.LOGGER.warn("Blockia config load failed, using defaults: {}", e.getMessage());
		}
		__MAIN__.LOGGER.info("Blockia config: {}", SUMMARY.length == 0 ? "(none)" : String.join(";", SUMMARY));
		__MAIN__.LOGGER.info("Blockia config loaded {} keys", KEYS.length);
	}
}
"#;
    template
        .replace("__PKG__", &pkg)
        .replace("__MAIN__", &main)
        .replace("__MODID__", mod_id)
        .replace("__KEYS__", &key_list)
        .replace("__TYPES__", &type_list)
        .replace("__DEFAULTS__", &default_list)
        .replace("__MINS__", &min_list)
        .replace("__MAXS__", &max_list)
        .replace("__SUMMARY__", &summary_list)
}

fn config_probe_java(project: &ModProject) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let keys: Vec<&crate::ir::ConfigKeyNode> = project.config_keys();
    let mut writes = String::new();
    for key in &keys {
        let k = escape_java_string(key.key.trim());
        match key.value_type {
            crate::ir::ConfigValueType::Bool => {
                writes.push_str(&format!("\t\tobj.addProperty(\"{k}\", \"notabool\");\n"));
            }
            crate::ir::ConfigValueType::Int => {
                let bad = key.max_value.round() as i64 + 1000;
                writes.push_str(&format!("\t\tobj.addProperty(\"{k}\", {bad}L);\n"));
            }
            crate::ir::ConfigValueType::Float => {
                let bad = key.max_value + 100.0;
                writes.push_str(&format!("\t\tobj.addProperty(\"{k}\", {bad}D);\n"));
            }
            crate::ir::ConfigValueType::String => {
                writes.push_str(&format!("\t\tobj.addProperty(\"{k}\", 12345);\n"));
            }
        }
    }
    let template = r#"package __PKG__.config;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonObject;
import net.fabricmc.api.ModInitializer;
import net.fabricmc.fabric.api.command.v2.CommandRegistrationCallback;
import net.minecraft.commands.Commands;
import net.minecraft.commands.arguments.StringArgument;
import net.minecraft.network.chat.Component;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;

/** Boot-test probe (active only with -Dblockia.bootProbe=true) for config defaults and clamping. */
public final class BlockiaConfigProbe implements ModInitializer {
	@Override
	public void onInitialize() {
		if (!Boolean.getBoolean("blockia.bootProbe")) {
			return;
		}
		CommandRegistrationCallback.EVENT.register((dispatcher, registryAccess, environment) ->
			dispatcher.register(Commands.literal("blockia_config_probe")
				.then(Commands.argument("action", StringArgument.word())
					.executes(ctx -> {
						String action = StringArgument.getString(ctx, "action");
						boolean clamp = "clamp".equals(action);
						if (clamp) {
							writeInvalid();
							ModConfig.load();
						}
						StringBuilder sb = new StringBuilder("Blockia config ");
						sb.append(clamp ? "clamped values " : "values ");
						String[] keys = ModConfig.keys();
						for (int i = 0; i < keys.length; i++) {
							if (i > 0) {
								sb.append(';');
							}
							sb.append(keys[i]).append('=').append(ModConfig.get(keys[i]));
						}
						ctx.getSource().sendSystemMessage(Component.literal(sb.toString()));
						return 1;
					}))));
	}

	private static void writeInvalid() {
		JsonObject obj = new JsonObject();
__WRITES__
		try {
			Path path = ModConfig.configPath();
			if (path.getParent() != null) {
				Files.createDirectories(path.getParent());
			}
			Files.writeString(path, new GsonBuilder().setPrettyPrinting().create().toJson(obj), StandardCharsets.UTF_8);
		} catch (Exception e) {
			// Ignore, ModConfig.load will fall back to defaults if the file cannot be written.
		}
	}
}
"#;
    template
        .replace("__PKG__", &pkg)
        .replace("__WRITES__", writes.trim_end_matches('\n'))
}

fn config_screen_java(project: &ModProject) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let mod_id = &project.meta.mod_id;
    let template = r#"package __PKG__.client;

import __PKG__.config.ModConfig;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

/** Generated in-game config screen, opened with the client command /blockia_config. */
public class ConfigScreen extends Screen {
	public ConfigScreen() {
		super(Component.translatable("config.__MODID__.title"));
	}

	@Override
	public void extractRenderState(GuiGraphicsExtractor graphics) {
		super.extractRenderState(graphics);
		graphics.text(this.font, this.title, 16, 16, 0xffffff, false);
		graphics.text(this.font, Component.literal("/blockia_config"), 16, 28, 0x9c7bff, false);
		int y = 44;
		for (String key : ModConfig.keys()) {
			Component label = Component.translatable("config.__MODID__." + key + ".label");
			String line = label.getString() + " : " + ModConfig.get(key) + (ModConfig.requiresRestart(key) ? " (restart)" : "");
			graphics.text(this.font, Component.literal(line), 16, y, 0xdddddd, false);
			y += 14;
		}
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}
}
"#;
    template
        .replace("__PKG__", &pkg)
        .replace("__MODID__", mod_id)
}

fn fluid_class_name(path: &str) -> String {
    let pascal = pascal_case(path);
    if pascal.ends_with("Fluid") {
        pascal
    } else {
        format!("{pascal}Fluid")
    }
}

fn mod_fluids_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let fluids = project.fluids();
    let entries: Vec<String> = fluids
        .iter()
        .map(|f| format!("\"{}\"", crate::fluid::fluid_summary(f)))
        .collect();
    let mut imports = String::new();
    let mut fields = String::new();
    for fluid in &fluids {
        let path = registry_path(&fluid.id).unwrap_or(&fluid.id);
        let cls = fluid_class_name(path);
        let field = upper_snake(path);
        let bucket_path = crate::fluid::bucket_item_path(fluid);
        let delay = crate::fluid::flow_delay_ticks(fluid.viscosity);
        let dropoff = crate::fluid::flow_drop_off(fluid.viscosity);
        let slope = crate::fluid::flow_slope_find_distance(fluid.viscosity);
        let drag = crate::fluid::fluid_drag(fluid.viscosity);
        imports.push_str(&format!("import {pkg}.block.{cls};\n"));
        fields.push_str(&format!(
            "\tpublic static final {cls} {field} = Registry.register(BuiltInRegistries.FLUID, {main}.id(\"{path}\"), new {cls}(Fluid.Properties.of().bucketItem(ResourceKey.create(Registries.ITEM, {main}.id(\"{bucket_path}\"))).soundEvent(SoundEvents.BUCKET_FILL).dripParticle(ParticleTypes.DRIPPING_WATER).explosionResistance(100.0F).drag({drag:.2}F).fogType(FogType.WATER).useCameraPositionForFogDetection().fallDistanceMultiplier(0.0F).pathfindable()));\n"
        ));
        let _ = (delay, dropoff, slope);
    }
    r#"package __PKG__.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.resources.ResourceKey;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.world.level.material.Fluid;
import net.minecraft.world.level.material.FogType;
__IMPORTS__import __PKG__.__MAIN__;

/**
* Fluid registrations generated by Blockia.
*/
public final class ModFluids {
	private ModFluids() {}
	public static final String[] ENTRIES = {__ENTRIES__};
__FIELDS__
	public static void register() {
		__MAIN__.LOGGER.info("Blockia fluids: {}", ENTRIES.length == 0 ? "(none)" : String.join(";", ENTRIES));
	}
}
"#
        .replace("__PKG__", &pkg)
        .replace("__MAIN__", &main)
        .replace("__IMPORTS__", &imports)
        .replace("__ENTRIES__", &entries.join(", "))
        .replace("__FIELDS__", &fields)
}

fn mod_fluid_blocks_java(project: &ModProject) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let main = main_class(&project.meta.mod_id);
    let mut imports = String::new();
    let mut fields = String::new();
    for fluid in project.fluids().into_iter().filter(|f| f.block_form) {
        let path = registry_path(&fluid.id).unwrap_or(&fluid.id);
        let cls = format!("{}Block", fluid_class_name(path));
        let field = format!("{}_BLOCK", upper_snake(path));
        let fluid_field = upper_snake(path);
        imports.push_str(&format!("import {pkg}.block.{cls};\n"));
        fields.push_str(&format!(
            "\tpublic static final {cls} {field} = Registry.register(BuiltInRegistries.BLOCK, {main}.id(\"{path}\"), new {cls}(ModFluids.{fluid_field}, BlockBehaviour.Properties.of().mapColor(MapColor.WATER).replaceable().noCollision().strength(100.0F).pushReaction(PushReaction.IGNORE_ENTITY).noLootTable().liquid().sound(BlockSoundSets.STONE).setId(ResourceKey.create(Registries.BLOCK, {main}.id(\"{path}\")))));\n"
        ));
    }
    r#"package __PKG__.registry;

import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.sounds.BlockSoundSets;
import net.minecraft.world.level.material.MapColor;
import net.minecraft.world.level.material.PushReaction;
__IMPORTS__import __PKG__.__MAIN__;

/**
* Fluid LiquidBlock registrations generated by Blockia.
*/
public final class ModFluidBlocks {
	private ModFluidBlocks() {}
__FIELDS__
	public static void register() {
	}
}
"#
    .replace("__PKG__", &pkg)
    .replace("__MAIN__", &main)
    .replace("__IMPORTS__", &imports)
    .replace("__FIELDS__", &fields)
}

fn fluid_block_java(project: &ModProject, fluid: &crate::ir::FluidNode) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let path = registry_path(&fluid.id).unwrap_or(&fluid.id);
    let cls = format!("{}Block", fluid_class_name(path));
    r#"package __PKG__.block;

import net.minecraft.world.level.block.LiquidBlock;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.material.FlowingFluid;

/**
* Placeable liquid block generated by Blockia for `__ID__`.
*/
public class __CLASS__ extends LiquidBlock {
	public __CLASS__(FlowingFluid fluid, BlockBehaviour.Properties properties) {
		super(fluid, properties);
	}
}
"#
    .replace("__PKG__", &pkg)
    .replace("__CLASS__", &cls)
    .replace("__ID__", &fluid.id)
}

fn fluid_class_java(project: &ModProject, fluid: &crate::ir::FluidNode) -> String {
    let pkg = java_package(&project.meta.mod_id);
    let path = registry_path(&fluid.id).unwrap_or(&fluid.id);
    let cls = fluid_class_name(path);
    let delay = crate::fluid::flow_delay_ticks(fluid.viscosity);
    let dropoff = crate::fluid::flow_drop_off(fluid.viscosity);
    let slope = crate::fluid::flow_slope_find_distance(fluid.viscosity);
    let block_imports = if fluid.block_form {
        "import net.minecraft.world.level.block.LiquidBlock;\nimport ".to_string()
            + &pkg
            + ".registry.ModFluidBlocks;\n"
    } else {
        "import net.minecraft.world.level.block.Blocks;\n".to_string()
    };
    let legacy_body = if fluid.block_form {
        format!(
            "\t\treturn ModFluidBlocks.{}_BLOCK.defaultBlockState().setValue(LiquidBlock.LEVEL, getLegacyLevel(state));",
            upper_snake(path)
        )
    } else {
        "\t\treturn Blocks.AIR.defaultBlockState();".to_string()
    };
    r#"package __PKG__.block;

import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.tags.FluidTags;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.LevelReader;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.material.FlowingFluid;
import net.minecraft.world.level.material.Fluid;
import net.minecraft.world.level.material.FluidState;
__BLOCK_IMPORTS__
/**
* Fluid `__ID__` generated by Blockia: source + flowing via FlowingFluid,
* viscosity mapped to delay/drop-off/slope-search, no infinite source.
*/
public class __CLASS__ extends FlowingFluid {
	public static final int FLOW_DELAY = __DELAY__;
	public static final int DROP_OFF = __DROPOFF__;
	public static final int SLOPE_FIND_DISTANCE = __SLOPE__;
	public static final boolean HAS_BLOCK_FORM = __HAS_BLOCK__;

	public __CLASS__(Fluid.Properties properties) {
		super(properties);
	}

	@Override
	protected boolean canConvertToSource(ServerLevel level) {
		return false;
	}

	@Override
	protected int getSlopeFindDistance(LevelReader level) {
		return SLOPE_FIND_DISTANCE;
	}

	@Override
	protected int getDropOff(LevelReader level) {
		return DROP_OFF;
	}

	@Override
	public int getTickDelay(LevelReader level) {
		return FLOW_DELAY;
	}

	@Override
	protected boolean canBeReplacedWith(FluidState state, BlockGetter level, BlockPos pos, FluidState other, Direction direction) {
		return direction == Direction.DOWN && !other.is(FluidTags.WATER);
	}

	@Override
	protected BlockState createLegacyBlock(FluidState state) {
__LEGACY_BODY__
	}
}
"#
    .replace("__PKG__", &pkg)
    .replace("__CLASS__", &cls)
    .replace("__ID__", &fluid.id)
    .replace("__BLOCK_IMPORTS__", &block_imports)
    .replace("__LEGACY_BODY__", &legacy_body)
    .replace("__DELAY__", &delay.to_string())
    .replace("__DROPOFF__", &dropoff.to_string())
    .replace("__SLOPE__", &slope.to_string())
    .replace("__HAS_BLOCK__", if fluid.block_form { "true" } else { "false" })
}

pub fn fluid_files(project: &ModProject) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    for fluid in project.fluids() {
        let path = registry_path(&fluid.id).unwrap_or(&fluid.id);
        let frames = fluid.frames.max(1) as u32;
        let mut still = Vec::with_capacity((16 * 16 * frames * 4) as usize);
        for frame in 0..frames as u8 {
            still.extend_from_slice(&crate::fluid::fluid_still_frame(fluid, frame));
        }
        files.insert(
            format!("assets/{mod_id}/textures/block/{path}_still.png"),
            crate::texture::encode_png_rgba(16, 16 * frames, &still)?,
        );
        files.insert(
            format!("assets/{mod_id}/textures/block/{path}_still.png.mcmeta"),
            pretty_json(&crate::fluid::fluid_mcmeta_json(fluid)),
        );
        let mut flow = Vec::with_capacity((32 * 32 * frames * 4) as usize);
        for frame in 0..frames as u8 {
            flow.extend_from_slice(&crate::fluid::fluid_flow_frame(fluid, frame));
        }
        files.insert(
            format!("assets/{mod_id}/textures/block/{path}_flow.png"),
            crate::texture::encode_png_rgba(32, 32 * frames, &flow)?,
        );
        files.insert(
            format!("assets/{mod_id}/textures/block/{path}_flow.png.mcmeta"),
            pretty_json(&crate::fluid::fluid_mcmeta_json(fluid)),
        );
        let bucket_path = crate::fluid::bucket_item_path(fluid);
        files.insert(
            format!("assets/{mod_id}/models/item/{bucket_path}.json"),
            pretty_json(&crate::fluid::bucket_model_json(fluid)),
        );
        files.insert(
            format!("assets/{mod_id}/textures/item/{bucket_path}.png"),
            crate::texture::encode_png_rgba(16, 16, &crate::fluid::bucket_texture_pixels(fluid))?,
        );
        if fluid.block_form {
            files.insert(
                format!("assets/{mod_id}/blockstates/{path}.json"),
                pretty_json(&crate::fluid::fluid_blockstate_json(fluid)),
            );
            files.insert(
                format!("assets/{mod_id}/models/block/{path}.json"),
                pretty_json(&crate::fluid::fluid_block_model_json(fluid)),
            );
        }
    }
    Ok(files)
}

fn escape_java_string(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn command_arg_type_expr(arg: &crate::ir::CommandArgument) -> String {
    match arg.kind {
        crate::ir::CommandArgKind::Integer | crate::ir::CommandArgKind::String => {
            "StringArgument.word()".to_string()
        }
        crate::ir::CommandArgKind::Player => "EntityArgument.player()".to_string(),
        crate::ir::CommandArgKind::Item => "ItemArgument.item()".to_string(),
        crate::ir::CommandArgKind::BlockPos => "BlockPosArgument.blockPos()".to_string(),
    }
}

fn command_arg_suggest_expr(arg: &crate::ir::CommandArgument) -> String {
    if arg.choices.is_empty() {
        return String::new();
    }
    let choices = arg
        .choices
        .iter()
        .map(|choice| format!("\"{}\"", escape_java_string(choice)))
        .collect::<Vec<_>>()
        .join(", ");
    format!(".suggests(SuggestLiteralString.suggestLiteral({choices}))")
}

fn command_handler_java(
    command: &crate::ir::CommandNode,
    bi: usize,
    branch: &crate::ir::CommandBranch,
) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut replacements: Vec<(String, String)> = Vec::new();
    for arg in &branch.arguments {
        let var = format!("arg_{}", arg.name);
        match arg.kind {
            crate::ir::CommandArgKind::Integer => {
                lines.push(format!(
                    "\t\tint {var} = BlockiaCommandSupport.integer(ctx, \"{}\", {}, {});",
                    escape_java_string(&arg.name),
                    arg.min,
                    arg.max
                ));
                replacements.push((
                    format!("{{{}}}", arg.name),
                    format!("String.valueOf({var})"),
                ));
            }
            crate::ir::CommandArgKind::String => {
                if arg.choices.is_empty() {
                    lines.push(format!(
                        "\t\tString {var} = StringArgument.getString(ctx, \"{}\");",
                        escape_java_string(&arg.name)
                    ));
                    replacements.push((format!("{{{}}}", arg.name), var.clone()));
                } else {
                    let choices = arg
                        .choices
                        .iter()
                        .map(|c| format!("\"{}\"", escape_java_string(c)))
                        .collect::<Vec<_>>()
                        .join(", ");
                    lines.push(format!(
                        "\t\tString {var} = BlockiaCommandSupport.choice(ctx, \"{}\", new String[]{{{choices}}});",
                        escape_java_string(&arg.name)
                    ));
                    replacements.push((format!("{{{}}}", arg.name), var.clone()));
                }
            }
            crate::ir::CommandArgKind::Player => {
                lines.push(format!(
                    "\t\tServerPlayer {var} = BlockiaCommandSupport.player(ctx, \"{}\");",
                    escape_java_string(&arg.name)
                ));
                replacements.push((
                    format!("{{{}}}", arg.name),
                    format!("{var}.getScoreboardName()"),
                ));
            }
            crate::ir::CommandArgKind::Item => {
                lines.push(format!(
                    "\t\tItemInput {var} = ItemArgument.getItem(ctx, \"{}\");",
                    escape_java_string(&arg.name)
                ));
                replacements.push((format!("{{{}}}", arg.name), format!("{var}.toString()")));
            }
            crate::ir::CommandArgKind::BlockPos => {
                lines.push(format!(
                    "\t\tBlockPos {var} = BlockPosArgument.getBlockPos(ctx, \"{}\");",
                    escape_java_string(&arg.name)
                ));
                replacements.push((
                    format!("{{{}}}", arg.name),
                    format!("{var}.getX() + \" \" + {var}.getY() + \" \" + {var}.getZ()"),
                ));
            }
        }
    }
    match branch.action {
        crate::ir::CommandActionKind::Message => {
            lines.push(format!(
                "\t\tString message = \"{}\";",
                escape_java_string(&branch.text)
            ));
            for (key, expr) in replacements {
                lines.push(format!(
                    "\t\tmessage = message.replace(\"{}\", {expr});",
                    escape_java_string(&key)
                ));
            }
            lines.push("\t\tfinal String output = message;".to_string());
            lines.push(
                "\t\tctx.getSource().sendSuccess(() -> Component.literal(output), false);"
                    .to_string(),
            );
            lines.push("\t\treturn 1;".to_string());
        }
        crate::ir::CommandActionKind::Sum => {
            let int_vars: Vec<String> = branch
                .arguments
                .iter()
                .filter(|a| a.kind == crate::ir::CommandArgKind::Integer)
                .map(|a| format!("arg_{}", a.name))
                .collect();
            if int_vars.is_empty() {
                lines.push("\t\treturn 0;".to_string());
            } else {
                lines.push(format!("\t\tfinal int result = {};", int_vars.join(" + ")));
                lines.push(
                    "\t\tctx.getSource().sendSuccess(() -> Component.literal(\"جمع: \" + result), false);"
                        .to_string(),
                );
                lines.push("\t\treturn 1;".to_string());
            }
        }
        crate::ir::CommandActionKind::HealPlayer => {
            let target = branch
                .arguments
                .iter()
                .find(|a| a.kind == crate::ir::CommandArgKind::Player)
                .map(|a| format!("arg_{}", a.name))
                .unwrap_or_else(|| "null".to_string());
            if target != "null" {
                lines.push(format!("\t\t{target}.setHealth({target}.getMaxHealth());"));
                lines.push(format!("\t\tfinal ServerPlayer healed = {target};"));
                lines.push(
                    "\t\tctx.getSource().sendSuccess(() -> Component.literal(\"سلامتی \" + healed.getScoreboardName() + \" پر شد\"), false);"
                        .to_string(),
                );
                lines.push("\t\treturn 1;".to_string());
            } else {
                lines.push("\t\treturn 0;".to_string());
            }
        }
        crate::ir::CommandActionKind::GiveItem => {
            let target = branch
                .arguments
                .iter()
                .find(|a| a.kind == crate::ir::CommandArgKind::Player)
                .map(|a| format!("arg_{}", a.name))
                .unwrap_or_else(|| "null".to_string());
            let item = branch.text.trim();
            let (ns, path) = item.split_once(':').unwrap_or(("minecraft", item));
            if target != "null" {
                lines.push(format!(
                    "\t\tItem item = BuiltInRegistries.ITEM.getValue(Identifier.fromNamespaceAndPath(\"{}\", \"{}\"));",
                    escape_java_string(ns),
                    escape_java_string(path)
                ));
                lines.push(format!(
                    "\t\t{target}.getInventory().add(new ItemStack(item));"
                ));
                lines.push(format!("\t\tfinal ServerPlayer receiver = {target};"));
                lines.push(
                    "\t\tctx.getSource().sendSuccess(() -> Component.literal(\"آیتم به \" + receiver.getScoreboardName() + \" داده شد\"), false);"
                        .to_string(),
                );
                lines.push("\t\treturn 1;".to_string());
            } else {
                lines.push("\t\treturn 0;".to_string());
            }
        }
    }
    let _ = (bi, command);
    lines.join("\n")
}

fn mod_commands_java(project: &ModProject) -> String {
    let mod_id = &project.meta.mod_id;
    let pkg = java_package(mod_id);
    let main = main_class(mod_id);
    let commands = project.commands();
    let entries: Vec<String> = commands
        .iter()
        .map(|c| format!("\"{}\"", crate::command_tree::command_summary(c)))
        .collect();
    let mut root_chains = String::new();
    let mut handlers = String::new();
    let mut uses_item = false;
    let mut uses_player = false;
    let mut uses_blockpos = false;
    for (ci, command) in commands.iter().enumerate() {
        let mut branch_chains = String::new();
        for (bi, branch) in command.branches.iter().enumerate() {
            let method = format!("branch_{ci}_{bi}");
            for arg in &branch.arguments {
                match arg.kind {
                    crate::ir::CommandArgKind::Item => uses_item = true,
                    crate::ir::CommandArgKind::Player => uses_player = true,
                    crate::ir::CommandArgKind::BlockPos => uses_blockpos = true,
                    _ => {}
                }
            }
            if branch.action == crate::ir::CommandActionKind::GiveItem {
                uses_player = true;
            }
            if branch.action == crate::ir::CommandActionKind::HealPlayer {
                uses_player = true;
            }
            let mut chain = String::new();
            if branch.arguments.is_empty() {
                chain.push_str(&format!(
                    "Commands.literal(\"{}\").executes(ModCommands::{method})",
                    escape_java_string(&branch.literal)
                ));
            } else {
                let mut inner = String::new();
                for (ai, arg) in branch.arguments.iter().enumerate().rev() {
                    let type_expr = command_arg_type_expr(arg);
                    let suggest = command_arg_suggest_expr(arg);
                    let arg_head = format!(
                        "Commands.argument(\"{}\", {type_expr}){suggest}",
                        escape_java_string(&arg.name)
                    );
                    if ai == branch.arguments.len() - 1 {
                        inner = format!("{arg_head}.executes(ModCommands::{method})");
                    } else {
                        inner = format!("{arg_head}.then({inner})");
                    }
                }
                chain.push_str(&format!(
                    "Commands.literal(\"{}\").then({inner})",
                    escape_java_string(&branch.literal)
                ));
            }
            branch_chains.push_str(&format!("\t\t\t.then({chain})\n"));
            let handler = command_handler_java(command, bi, branch);
            handlers.push_str(&format!(
                "\tprivate static int {method}(CommandContext<CommandSourceStack> ctx) throws CommandSyntaxException {{\n{handler}\n\t}}\n\n"
            ));
        }
        root_chains.push_str(&format!(
            "\t\tdispatcher.register(Commands.literal(\"{}\")\n\t\t\t.requires(Commands.hasPermission(CommandPermissionLevels.{}))\n{}\t\t);\n",
            escape_java_string(&command.literal),
            crate::command_tree::permission_java_const(command.permission),
            branch_chains
        ));
    }
    let mut extra_imports = String::new();
    if uses_item {
        extra_imports.push_str("import net.minecraft.commands.arguments.item.ItemArgument;\nimport net.minecraft.commands.arguments.item.ItemInput;\n");
    }
    if uses_blockpos {
        extra_imports.push_str("import net.minecraft.commands.arguments.coordinates.BlockPosArgument;\nimport net.minecraft.core.BlockPos;\n");
    }
    if commands.iter().any(|c| {
        c.branches
            .iter()
            .any(|b| b.arguments.iter().any(|a| !a.choices.is_empty()))
    }) {
        extra_imports.push_str("import net.minecraft.commands.suggestions.SuggestLiteralString;\n");
    }
    if uses_player {
        extra_imports.push_str("import net.minecraft.server.level.ServerPlayer;\n");
    }
    if commands.iter().any(|c| {
        c.branches
            .iter()
            .any(|b| b.action == crate::ir::CommandActionKind::GiveItem)
    }) {
        extra_imports.push_str("import net.minecraft.core.registries.BuiltInRegistries;\nimport net.minecraft.resources.Identifier;\nimport net.minecraft.world.item.Item;\nimport net.minecraft.world.item.ItemStack;\n");
    }
    if commands.iter().any(|c| {
        c.branches.iter().any(|b| {
            b.arguments
                .iter()
                .any(|a| a.kind == crate::ir::CommandArgKind::Player)
                || b.action == crate::ir::CommandActionKind::HealPlayer
                || b.action == crate::ir::CommandActionKind::GiveItem
        })
    }) {
        extra_imports.push_str("import net.minecraft.commands.arguments.EntityArgument;\n");
    }
    let _ = (uses_blockpos, uses_item);
    format!(
        "package {pkg}.registry;\n\n\
import com.mojang.brigadier.CommandDispatcher;\n\
import com.mojang.brigadier.context.CommandContext;\n\
import com.mojang.brigadier.exceptions.CommandSyntaxException;\n\
import net.minecraft.commands.CommandPermissionLevels;\n\
import net.minecraft.commands.CommandSourceStack;\n\
import net.minecraft.commands.Commands;\n\
import net.minecraft.commands.arguments.StringArgument;\n\
import net.minecraft.network.chat.Component;\n\
{extra_imports}import {pkg}.{main};\n\
import {pkg}.command.BlockiaCommandSupport;\n\n\
/**\n* Sentence-built Brigadier commands generated by Blockia.\n*/\n\
public final class ModCommands {{\n\
\tprivate ModCommands() {{}}\n\
\tpublic static final String[] ENTRIES = {{{entries}}};\n\n\
\tpublic static void register(CommandDispatcher<CommandSourceStack> dispatcher) {{\n\
{root_chains}\t\t{main}.LOGGER.info(\"Blockia commands: {{}}\", ENTRIES.length == 0 ? \"(none)\" : String.join(\";\", ENTRIES));\n\
\t}}\n\n\
{handlers}}}\n",
        entries = entries.join(", "),
        root_chains = root_chains,
        handlers = handlers
    )
}

fn command_support_java(project: &ModProject) -> String {
    let pkg = java_package(&project.meta.mod_id);
    r#"package __PKG__.command;

import com.mojang.brigadier.context.CommandContext;
import com.mojang.brigadier.exceptions.CommandSyntaxException;
import com.mojang.brigadier.exceptions.SimpleCommandExceptionType;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.arguments.EntityArgument;
import net.minecraft.commands.arguments.StringArgument;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerPlayer;

import java.util.Arrays;

/**
* Persian argument checks shared by generated Blockia commands.
*/
public final class BlockiaCommandSupport {
	private BlockiaCommandSupport() {}

	public static int integer(CommandContext<CommandSourceStack> ctx, String name, int min, int max) throws CommandSyntaxException {
		String raw = StringArgument.getString(ctx, name);
		try {
			int value = Integer.parseInt(raw);
			if (value >= min && value <= max) {
				return value;
			}
		} catch (NumberFormatException ignored) {
		}
		throw new SimpleCommandExceptionType(Component.literal("عدد «" + name + "» باید بین " + min + " تا " + max + " باشه.")).create();
	}

	public static String choice(CommandContext<CommandSourceStack> ctx, String name, String... choices) throws CommandSyntaxException {
		String raw = StringArgument.getString(ctx, name);
		if (Arrays.asList(choices).contains(raw)) {
			return raw;
		}
		throw new SimpleCommandExceptionType(Component.literal("برای «" + name + "» یکی از این‌ها رو بنویس: " + String.join("، ", choices))).create();
	}

	public static ServerPlayer player(CommandContext<CommandSourceStack> ctx, String name) throws CommandSyntaxException {
		try {
			return EntityArgument.getPlayer(ctx, name);
		} catch (CommandSyntaxException err) {
			throw new SimpleCommandExceptionType(Component.literal("بازیکن «" + name + "» پیدا نشد یا آنلاین نیست.")).create();
		}
	}
}
"#
            .replace("__PKG__", &pkg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::{fixed_block_uuid, slice_project};

    fn base_block(project: &ModProject) -> BlockNode {
        match project.nodes.get(&fixed_block_uuid()).unwrap() {
            Node::Block(b) => b.clone(),
            _ => unreachable!(),
        }
    }

    #[test]
    fn effective_tags_follow_tool_and_tier() {
        let project = slice_project();
        let mut block = base_block(&project);
        block.tags = vec![];
        block.tool = BlockTool::Pickaxe;
        block.tool_tier = ToolTier::Iron;
        assert_eq!(
            effective_block_tags(&block),
            vec![
                "mineable/pickaxe".to_string(),
                "needs_iron_tool".to_string()
            ]
        );
        block.tool = BlockTool::Axe;
        block.tool_tier = ToolTier::Wood;
        assert_eq!(
            effective_block_tags(&block),
            vec!["mineable/axe".to_string()]
        );
        block.tool = BlockTool::Shovel;
        block.tool_tier = ToolTier::Stone;
        assert!(effective_block_tags(&block).contains(&"needs_stone_tool".to_string()));
        block.tool = BlockTool::None;
        block.tool_tier = ToolTier::Diamond;
        assert!(effective_block_tags(&block).is_empty());
        block.tags = vec!["logs".to_string()];
        block.tool = BlockTool::Hoe;
        block.tool_tier = ToolTier::Diamond;
        let tags = effective_block_tags(&block);
        assert_eq!(
            tags,
            vec![
                "logs".to_string(),
                "mineable/hoe".to_string(),
                "needs_diamond_tool".to_string()
            ]
        );
    }

    #[test]
    fn block_files_are_schema_valid_and_deterministic() {
        let project = slice_project();
        let block = base_block(&project);
        let files = block_files(&project, &block);
        assert_eq!(validate_block_files(&files, &block), Vec::<String>::new());
        assert_eq!(files, block_files(&project, &block));
        let mod_id = &project.meta.mod_id;
        assert!(files.contains_key(&format!("assets/{mod_id}/blockstates/ember_block.json")));
        assert!(files.contains_key(&format!("assets/{mod_id}/models/block/ember_block.json")));
        assert!(files.contains_key(&format!("assets/{mod_id}/models/item/ember_block.json")));
        assert!(files.contains_key(&format!("data/{mod_id}/loot_table/blocks/ember_block.json")));
        assert!(files.contains_key("data/minecraft/tags/block/mineable/pickaxe.json"));
        let tag_json: serde_json::Value = serde_json::from_slice(
            files
                .get("data/minecraft/tags/block/mineable/pickaxe.json")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            tag_json["values"],
            serde_json::json!(["firecraft:ember_block"])
        );
    }

    #[test]
    fn recipe_json_round_trips_shape_and_is_deterministic() {
        let project = slice_project();
        let files = recipe_files(&project).unwrap();
        let recipe = match project
            .nodes
            .get(&crate::fixture::fixed_recipe_uuid())
            .unwrap()
        {
            Node::Recipe(r) => r.clone(),
            _ => unreachable!(),
        };
        assert_eq!(validate_recipe_files(&files, &recipe), Vec::<String>::new());
        assert_eq!(files, recipe_files(&project).unwrap());
        let path = "data/firecraft/recipe/ember_block_from_shards.json";
        let json: serde_json::Value = serde_json::from_slice(files.get(path).unwrap()).unwrap();
        assert_eq!(json["type"], "minecraft:crafting_shaped");
        assert_eq!(json["pattern"], serde_json::json!(["AA", "AA"]));
        assert_eq!(json["key"]["A"], "firecraft:ember_shard");
        assert_eq!(json["result"]["id"], "firecraft:ember_block");
        assert_eq!(json["result"]["count"], 1);
        assert_eq!(json["group"], "ember");
    }

    #[test]
    fn shapeless_recipe_ignores_empty_cells() {
        let mut project = slice_project();
        let recipe_uuid = crate::fixture::fixed_recipe_uuid();
        let mut recipe = match project.nodes.get(&recipe_uuid).unwrap() {
            Node::Recipe(r) => r.clone(),
            _ => unreachable!(),
        };
        recipe.recipe_type = RecipeType::Shapeless;
        recipe.grid = RecipeNode::empty_grid();
        recipe.grid[2] = Some(crate::fixture::fixed_item_uuid());
        recipe.grid[4] = Some(crate::fixture::fixed_item_uuid());
        recipe.group = None;
        project.nodes.insert(recipe_uuid, Node::Recipe(recipe));
        let files = recipe_files(&project).unwrap();
        let json: serde_json::Value = serde_json::from_slice(
            files
                .get("data/firecraft/recipe/ember_block_from_shards.json")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(json["type"], "minecraft:crafting_shapeless");
        assert_eq!(json["ingredients"].as_array().unwrap().len(), 2);
        assert!(json.get("pattern").is_none());
    }

    #[test]
    fn slice_project_matches_committed_golden_sources() {
        let project = slice_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/slice-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing golden file {path}"));
            assert_eq!(
                &actual, bytes,
                "golden drift in {path}: re-run with UPDATE_GOLDEN=1 and review the diff"
            );
        }
    }

    #[test]
    fn tools_project_matches_committed_golden_sources() {
        let project = crate::fixture::tools_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/tools-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing gold file {path}"));
            assert_eq!(&actual, bytes, "tools golden drift in {path}");
        }
    }

    #[test]
    fn tag_project_matches_committed_golden_sources() {
        let project = crate::fixture::tag_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/tags-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing golden file {path}"));
            assert_eq!(&actual, bytes, "tags golden drift in {path}");
        }
    }

    #[test]
    fn tag_files_merge_vanilla_and_custom_and_guard_replace() {
        let project = crate::fixture::tag_project();
        let files = project_files(&project).unwrap();
        let pickaxe: serde_json::Value = serde_json::from_slice(
            files
                .get("src/main/resources/data/minecraft/tags/block/mineable/pickaxe.json")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(pickaxe["replace"], false);
        let values = pickaxe["values"].as_array().unwrap();
        assert_eq!(values, &vec![serde_json::json!("firecraft:ember_block")]);
        assert!(
            !files
                .get("src/main/resources/data/minecraft/tags/block/needs_iron_tool.json")
                .unwrap()
                .is_empty()
        );
        let item_tag: serde_json::Value = serde_json::from_slice(
            files
                .get("src/main/resources/data/firecraft/tags/item/ember_supplies.json")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(item_tag["replace"], false);
        assert_eq!(
            item_tag["values"],
            serde_json::json!(["firecraft:ember_shard"])
        );
        // replace=true is emitted faithfully (and validation warns separately).
        let mut project = crate::fixture::tag_project();
        let uuid = crate::fixture::fixed_tag_item_uuid();
        if let Some(Node::TagSet(tag)) = project.nodes.get_mut(&uuid) {
            tag.replace = true;
            tag.members.push("minecraft:diamond".to_string());
        }
        let files = project_files(&project).unwrap();
        let replaced: serde_json::Value = serde_json::from_slice(
            files
                .get("src/main/resources/data/firecraft/tags/item/ember_supplies.json")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(replaced["replace"], true);
        assert_eq!(
            replaced["values"],
            serde_json::json!(["firecraft:ember_shard", "minecraft:diamond"])
        );
    }

    #[test]
    fn loot_project_matches_committed_golden_sources() {
        let project = crate::fixture::loot_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/loot-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing golden file {path}"));
            assert_eq!(&actual, bytes, "loot golden drift in {path}");
        }
    }

    #[test]
    fn loot_table_generation_overrides_block_loot_with_weighted_schema() {
        let project = crate::fixture::loot_project();
        let files = project_files(&project).unwrap();
        let block_loot: serde_json::Value = serde_json::from_slice(
            files
                .get("src/main/resources/data/firecraft/loot_table/blocks/ember_block.json")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(block_loot["type"], "minecraft:block");
        assert_eq!(
            block_loot["random_sequence"],
            "firecraft:blocks/ember_block"
        );
        let entries = block_loot["pools"][0]["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0]["name"], "firecraft:ember_shard");
        assert_eq!(entries[0]["weight"], 3);
        assert_eq!(entries[1]["name"], "minecraft:coal");
        assert_eq!(
            entries[1]["condition"]["type"],
            "minecraft:killed_by_player"
        );
        assert!(files.contains_key(
            "src/main/resources/data/firecraft/loot_table/blocks/ember_block_loot.json"
        ));
        let apis = String::from_utf8(files.get("BLOCKIA-APIS.md").unwrap().clone()).unwrap();
        assert!(apis.contains("loot_table"));
    }

    #[test]
    fn model_project_matches_committed_golden_sources() {
        let project = crate::fixture::model_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/model-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing golden file {path}"));
            assert_eq!(&actual, bytes, "model golden drift in {path}");
        }
    }

    #[test]
    fn custom_model_json_contains_elements_rotation_uv_and_display() {
        let project = crate::fixture::model_project();
        let files = project_files(&project).unwrap();
        let model_text = String::from_utf8(
            files
                .get("src/main/resources/assets/firecraft/models/custom/ember_lantern_model.json")
                .unwrap()
                .clone(),
        )
        .unwrap();
        let model: serde_json::Value = serde_json::from_str(&model_text).unwrap();
        assert_eq!(model["parent"], "minecraft:item/handheld");
        assert_eq!(model["textures"]["layer0"], "firecraft:block/ember_crystal");
        assert_eq!(model["elements"].as_array().unwrap().len(), 2);
        assert_eq!(
            model["elements"][0]["faces"]["north"]["uv"],
            serde_json::json!([0.0, 0.0, 8.0, 8.0])
        );
        assert_eq!(model["elements"][1]["rotation"]["axis"], "y");
        assert_eq!(model["elements"][1]["rotation"]["angle"], 45.0);
        assert_eq!(
            model["elements"][1]["rotation"]["origin"],
            serde_json::json!([8.0, 10.0, 8.0])
        );
        assert_eq!(
            model["display"]["gui"]["rotation"],
            serde_json::json!([0.0, 45.0, 0.0])
        );
        let hand_scale = model["display"]["firstperson_righthand"]["scale"]
            .as_array()
            .unwrap();
        assert!(
            hand_scale
                .iter()
                .all(|v| (v.as_f64().unwrap() - 0.85).abs() < 0.001)
        );
        assert_eq!(
            model["display"]["ground"]["scale"],
            serde_json::json!([0.5, 0.5, 0.5])
        );
        // The item model uses the custom model (no missing-model fallback).
        let item_model: serde_json::Value = serde_json::from_slice(
            files
                .get("src/main/resources/assets/firecraft/models/item/ember_shard.json")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(item_model, model);
    }

    #[test]
    fn family_project_matches_committed_golden_sources() {
        let project = crate::fixture::family_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/family-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing golden file {path}"));
            assert_eq!(&actual, bytes, "family golden drift in {path}");
        }
    }

    #[test]
    fn family_variants_generate_schema_valid_blockstates_models_loot_tags() {
        let project = crate::fixture::family_project();
        let full = project_files(&project).unwrap();
        let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        for (path, bytes) in &full {
            if let Some(rest) = path.strip_prefix("src/main/resources/") {
                files.insert(rest.to_string(), bytes.clone());
            }
        }
        let variants: Vec<&BlockNode> = project
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Block(b)
                    if b.id.contains("_stairs")
                        || b.id.contains("_slab")
                        || b.id.contains("_wall")
                        || b.id.contains("_fence")
                        || b.id.contains("_door")
                        || b.id.contains("_trapdoor")
                        || b.id.contains("_button")
                        || b.id.contains("_pressure_plate") =>
                {
                    Some(b)
                }
                _ => None,
            })
            .collect();
        assert_eq!(variants.len(), 9);
        let mut shapes = std::collections::BTreeSet::new();
        for block in &variants {
            shapes.insert(format!("{:?}", block.shape));
            let issues = validate_block_files(&files, block);
            assert!(issues.is_empty(), "{}: {:?}", block.id, issues);
            let path = block_path(block);
            let bs = format!("assets/firecraft/blockstates/{path}.json");
            let value: serde_json::Value =
                serde_json::from_slice(files.get(&bs).unwrap_or_else(|| panic!("missing {bs}")))
                    .unwrap();
            assert!(value.get("variants").is_some() || value.get("multipart").is_some());
            let loot = format!("data/firecraft/loot_table/blocks/{path}.json");
            let loot_value: serde_json::Value =
                serde_json::from_slice(files.get(&loot).unwrap()).unwrap();
            assert_eq!(loot_value["pools"][0]["entries"][0]["name"], block.id);
            let model = format!("assets/firecraft/models/item/{path}.json");
            assert!(files.contains_key(&model), "missing item model {model}");
        }
        assert_eq!(shapes.len(), 9);
        // Check blockstate property keys exist in generated JSON for each shape.
        for (path, needle) in [
            ("ember_block_stairs", "half=bottom"),
            ("ember_block_slab", "type=double"),
            ("ember_block_wall", "\"up\":\"true\""),
            ("ember_block_fence", "\"north\":\"true\""),
            ("ember_block_fence_gate", "in_wall=true"),
            ("ember_block_door", "hinge=left"),
            ("ember_block_trapdoor", "waterlogged=true"),
            ("ember_block_button", "face=wall"),
            ("ember_block_pressure_plate", "powered=true"),
        ] {
            let bs = format!("assets/firecraft/blockstates/{path}.json");
            let text = String::from_utf8(files.get(&bs).unwrap().clone()).unwrap();
            assert!(
                text.replace("\n", "")
                    .replace(" ", "")
                    .contains(needle.replace(" ", "").as_str()),
                "{path} blockstate missing {needle}"
            );
        }
        // Mineable + needs-tier tags include every family member.
        let pickaxe = String::from_utf8(
            files
                .get("data/minecraft/tags/block/mineable/pickaxe.json")
                .unwrap()
                .clone(),
        )
        .unwrap();
        let iron = String::from_utf8(
            files
                .get("data/minecraft/tags/block/needs_iron_tool.json")
                .unwrap()
                .clone(),
        )
        .unwrap();
        for suffix in [
            "stairs",
            "slab",
            "wall",
            "fence",
            "fence_gate",
            "door",
            "trapdoor",
            "button",
            "pressure_plate",
        ] {
            let id = format!("firecraft:ember_block_{suffix}");
            assert!(pickaxe.contains(&id), "pickaxe tag missing {id}");
            assert!(iron.contains(&id), "iron tag missing {id}");
        }
        // Generated Java uses the right vanilla block subclasses.
        let java = String::from_utf8(
            full.get("src/main/java/com/blockia/firecraft/block/EmberBlockStairs.java")
                .unwrap()
                .clone(),
        )
        .unwrap();
        assert!(java.contains("extends StairBlock"));
        assert!(java.contains("ModBlocks.EMBER_BLOCK.defaultBlockState()"));
        let door = String::from_utf8(
            full.get("src/main/java/com/blockia/firecraft/block/EmberBlockDoor.java")
                .unwrap()
                .clone(),
        )
        .unwrap();
        assert!(door.contains("extends DoorBlock"));
        assert!(door.contains("super(BlockSetType.DEFAULT_WOOD"));
    }

    #[test]
    fn armor_project_matches_committed_golden_sources() {
        let project = crate::fixture::armor_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/armor-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing golden file {path}"));
            assert_eq!(&actual, bytes, "armor golden drift in {path}");
        }
    }

    #[test]
    fn armor_set_generates_four_items_models_lang_and_layers() {
        let project = crate::fixture::armor_project();
        let files = project_files(&project).unwrap();
        let java = String::from_utf8(
            files
                .get("src/main/java/com/blockia/fireguard/registry/ModItems.java")
                .unwrap()
                .clone(),
        )
        .unwrap();
        assert!(java.contains("new ArmorMaterial(15, Map.of("));
        assert!(java.contains(".humanoidArmor(EMBER_ARMOR_MATERIAL, ArmorType.HELMET)"));
        assert!(java.contains(".humanoidArmor(EMBER_ARMOR_MATERIAL, ArmorType.CHESTPLATE)"));
        assert!(java.contains(".humanoidArmor(EMBER_ARMOR_MATERIAL, ArmorType.LEGGINGS)"));
        assert!(java.contains(".humanoidArmor(EMBER_ARMOR_MATERIAL, ArmorType.BOOTS)"));
        assert!(java.contains("SoundEvents.ARMOR_EQUIP_DIAMOND"));
        assert!(java.contains("2.50f, 0.10f"));
        for piece in ["helmet", "chestplate", "leggings", "boots"] {
            let path = format!("ember_armor_{piece}");
            assert!(files.contains_key(&format!(
                "src/main/resources/assets/fireguard/models/item/{path}.json"
            )));
            let model: serde_json::Value = serde_json::from_slice(
                files
                    .get(&format!(
                        "src/main/resources/assets/fireguard/models/item/{path}.json"
                    ))
                    .unwrap(),
            )
            .unwrap();
            // Distinct per-piece icon textures, never one texture forced on all.
            let expected = match piece {
                "helmet" => "fireguard:item/ember_helmet",
                "chestplate" => "fireguard:item/ember_chestplate",
                "leggings" => "fireguard:item/ember_leggings",
                _ => "fireguard:item/ember_boots",
            };
            assert_eq!(model["textures"]["layer0"], expected);
        }
        let en = String::from_utf8(
            files
                .get("src/main/resources/assets/fireguard/lang/en_us.json")
                .unwrap()
                .clone(),
        )
        .unwrap();
        for piece in ["Helmet", "Chestplate", "Leggings", "Boots"] {
            assert!(en.contains(&format!("Ember Armor {piece}")));
        }
        assert!(
            files.contains_key("src/main/resources/assets/fireguard/equipment/ember_armor.json")
        );
        let sheet1 = files
            .get("src/main/resources/assets/fireguard/textures/entity/equipment/humanoid/ember_armor.png")
            .unwrap();
        assert_eq!(&sheet1[16..20], &64u32.to_be_bytes());
        assert_eq!(&sheet1[20..24], &32u32.to_be_bytes());
        assert!(files.contains_key(
            "src/main/resources/assets/fireguard/textures/entity/equipment/humanoid_leggings/ember_armor.png"
        ));
        assert!(
            files.contains_key(
                "src/main/resources/data/fireguard/tags/item/ember_armor_repair.json"
            )
        );
    }

    #[test]
    fn tool_item_java_uses_custom_tier_and_presets() {
        let project = crate::fixture::tools_project();
        let files = project_files(&project).unwrap();
        let java = String::from_utf8(
            files
                .get("src/main/java/com/blockia/fireforge/registry/ModItems.java")
                .unwrap()
                .clone(),
        )
        .unwrap();
        assert!(java.contains(
            "new ToolMaterial(BlockTags.INCORRECT_FOR_DIAMOND_TOOL, 1800, 9.50f, 3.00f, 18,"
        ));
        assert!(java.contains(".pickaxe(EMBER_PICKAXE_MATERIAL, 1.50f, -2.60f)"));
        assert!(java.contains(".sword(EMBER_SWORD_MATERIAL, 3.00f, -2.40f)"));
        assert!(java.contains("new BowItem("));
        assert!(java.contains("new CrossbowItem("));
        assert!(java.contains("stacksTo(1)"));
        assert!(
            files.contains_key(
                "src/main/resources/data/fireforge/tags/item/ember_pickaxe_repair.json"
            )
        );
        let tag: serde_json::Value = serde_json::from_slice(
            files
                .get("src/main/resources/data/fireforge/tags/item/ember_pickaxe_repair.json")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(tag["values"], serde_json::json!(["fireforge:ember_shard"]));
        let apis = String::from_utf8(files.get("BLOCKIA-APIS.md").unwrap().clone()).unwrap();
        assert!(apis.contains("ToolMaterial") && apis.contains("BowItem"));
    }

    #[test]
    fn food_project_matches_committed_golden_sources() {
        let project = crate::fixture::food_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/food-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing gold file {path}"));
            assert_eq!(&actual, bytes, "food golden drift in {path}");
        }
    }

    #[test]
    fn food_item_java_uses_pinned_component_apis() {
        let project = crate::fixture::food_project();
        let files = project_files(&project).unwrap();
        let java = String::from_utf8(
            files
                .get("src/main/java/com/blockia/firekitchen/registry/ModItems.java")
                .unwrap()
                .clone(),
        )
        .unwrap();
        assert!(java.contains(".food(new FoodProperties.Builder().nutrition(6)"));
        assert!(java.contains(".saturationModifier(1.00f)"));
        assert!(java.contains("Consumable.builder().consumeSeconds(1.60f)"));
        assert!(java.contains("ItemUseAnimation.EAT"));
        assert!(java.contains("SoundEvents.GENERIC_EAT"));
        assert!(java.contains("ApplyStatusEffectsConsumeEffect"));
        assert!(java.contains("MobEffects.REGENERATION, 100, 0), 0.50f"));
        assert!(java.contains(".usingConvertsTo(Items.BOWL)"));
        assert!(
            files
                .contains_key("src/main/resources/assets/firekitchen/textures/item/ember_stew.png")
        );
    }

    #[test]
    fn project_generation_is_byte_identical_and_contains_pins() {
        let project = slice_project();
        let first = project_files(&project).unwrap();
        let second = project_files(&project).unwrap();
        assert_eq!(first, second);
        let props = String::from_utf8(first.get("gradle.properties").unwrap().clone()).unwrap();
        assert!(props.contains("minecraft_version=26.4.1"));
        assert!(props.contains("loader_version=0.20.1"));
        assert!(props.contains("loom_version=1.20.2"));
        assert!(props.contains("fabric_api_version=0.170.1+26.4.1"));
        let build = String::from_utf8(first.get("build.gradle").unwrap().clone()).unwrap();
        assert!(build.contains("net.fabricmc.fabric-loom"));
        assert!(!build.contains("-remap"));
        assert!(build.contains("splitEnvironmentSourceSets()"));
        let fmj: serde_json::Value =
            serde_json::from_slice(first.get("src/main/resources/fabric.mod.json").unwrap())
                .unwrap();
        assert_eq!(fmj["id"], "firecraft");
        assert!(
            fmj["depends"]["fabricloader"]
                .as_str()
                .unwrap()
                .contains("0.20.1")
        );
        assert!(first.contains_key("src/main/resources/assets/firecraft/lang/fa_ir.json"));
        assert!(first.contains_key("src/main/resources/assets/firecraft/lang/en_us.json"));
        assert!(
            first.contains_key(
                "src/main/resources/assets/firecraft/textures/block/ember_crystal.png"
            )
        );
        assert!(
            first.contains_key(
                "src/main/resources/data/firecraft/recipe/ember_block_from_shards.json"
            )
        );
        assert!(first.contains_key("src/main/java/com/blockia/firecraft/FirecraftMod.java"));
        assert!(
            first.contains_key("src/client/java/com/blockia/firecraft/client/FirecraftClient.java")
        );
        assert!(!first.contains_key("src/main/resources/firecraft.mixins.json"));
    }

    #[test]
    fn project_block_files_merge_multiple_blocks_into_one_tag() {
        let mut project = slice_project();
        let base = base_block(&project);
        let mut second = base.clone();
        second.uuid = "66666666-6666-4666-8666-666666666666".to_string();
        second.id = "firecraft:ember_brick".to_string();
        project
            .nodes
            .insert(second.uuid.clone(), Node::Block(second));
        let files = project_block_files(&project);
        let tag_json: serde_json::Value = serde_json::from_slice(
            files
                .get("data/minecraft/tags/block/mineable/pickaxe.json")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            tag_json["values"],
            serde_json::json!(["firecraft:ember_block", "firecraft:ember_brick"])
        );
        assert!(!files.contains_key("data/firecraft/tags/block/custom_tag.json"));
    }

    #[test]
    fn creative_tab_generates_java_and_lang_and_keeps_other_goldens_clean() {
        let project = crate::fixture::tab_project();
        let files = project_files(&project).expect("tab project files");
        let java = String::from_utf8(
            files
                .get("src/main/java/com/blockia/firecraft/registry/ModCreativeTabs.java")
                .expect("ModCreativeTabs.java")
                .clone(),
        )
        .unwrap();
        assert!(java.contains("FabricCreativeModeTab.builder()"));
        assert!(java.contains("BuiltInRegistries.CREATIVE_MODE_TAB"));
        assert!(java.contains("FirecraftMod.id(\"ember_tab\")"));
        assert!(java.contains("Component.translatable(\"itemGroup.firecraft.ember_tab\")"));
        assert!(java.contains("output.accept(ModItems.EMBER_SHARD);"));
        assert!(java.contains("output.accept(ModItems.EMBER_BLOCK);"));
        assert!(java.find("EMBER_SHARD").unwrap() < java.find("EMBER_BLOCK").unwrap());
        let main = String::from_utf8(
            files
                .get("src/main/java/com/blockia/firecraft/FirecraftMod.java")
                .unwrap()
                .clone(),
        )
        .unwrap();
        assert!(main.contains("ModCreativeTabs.register();"));
        let fa = files
            .get("src/main/resources/assets/firecraft/lang/fa_ir.json")
            .unwrap();
        let fa_text = String::from_utf8(fa.clone()).unwrap();
        assert!(fa_text.contains("تب اخگر"));
        assert_eq!(project_files(&project).unwrap(), files);
    }

    #[test]
    fn mob_project_matches_committed_golden_sources() {
        let project = crate::fixture::mob_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/mob-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing gold file {path}"));
            assert_eq!(&actual, bytes, "mob golden drift in {path}");
        }
    }

    #[test]
    fn mob_generates_entity_attributes_renderer_spawn_egg_and_loot() {
        let project = crate::fixture::mob_project();
        let files = project_files(&project).expect("mob files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let entity = get("src/main/java/com/blockia/firecraft/entity/EmberGolem.java");
        assert!(entity.contains("extends PathfinderMob"));
        assert!(entity.contains("Attributes.MAX_HEALTH, 30.0"));
        assert!(entity.contains("Attributes.ATTACK_DAMAGE, 4.5"));
        assert!(
            entity.contains(
                "Identifier.fromNamespaceAndPath(\"minecraft\", \"entity.zombie.ambient\")"
            )
        );
        let reg = get("src/main/java/com/blockia/firecraft/registry/ModEntities.java");
        assert!(reg.contains("MobCategory.MONSTER"));
        assert!(reg.contains(".sized(0.80f, 2.10f)"));
        assert!(reg.contains(".eyeHeight(1.80f)"));
        assert!(reg.contains(
            "FabricDefaultAttributeRegistry.register(EMBER_GOLEM, EmberGolem.createAttributes());"
        ));
        let items = get("src/main/java/com/blockia/firecraft/registry/ModItems.java");
        assert!(
            items
                .contains("new SpawnEggItem(new Item.Properties().spawns(ModEntities.EMBER_GOLEM)")
        );
        assert!(items.contains("ember_golem_spawn_egg"));
        let renderer = get("src/client/java/com/blockia/firecraft/client/EmberGolemRenderer.java");
        assert!(renderer.contains("extends EntityRenderer<EmberGolem, EntityRenderState>"));
        assert!(renderer.contains("textures/entity/ember_golem.png"));
        let client = get("src/client/java/com/blockia/firecraft/client/FirecraftClient.java");
        assert!(client.contains("BuiltInClientRegistries.ENTITY_RENDERER"));
        assert!(client.contains("EmberGolemRenderer"));
        let loot = get("src/main/resources/data/firecraft/loot_table/entities/ember_golem.json");
        assert!(loot.contains("minecraft:entity"));
        assert!(loot.contains("firecraft:ember_shard"));
        assert!(loot.contains("minecraft:random_chance"));
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        assert!(fa.contains("گولم اخگر"));
        assert!(fa.contains("تخم اسپاون"));
        assert!(
            files.contains_key(
                "src/main/resources/assets/firecraft/textures/entity/ember_golem.png"
            )
        );
        assert!(files.contains_key(
            "src/main/resources/assets/firecraft/textures/item/ember_golem_spawn_egg.png"
        ));
        assert!(files.contains_key(
            "src/main/resources/assets/firecraft/models/item/ember_golem_spawn_egg.json"
        ));
        assert_eq!(project_files(&project).unwrap(), files);
    }

    #[test]
    fn mob_model_generates_deterministic_animation_java() {
        let project = crate::fixture::mob_model_project();
        let files = project_files(&project).expect("mob model files");
        let path = "src/client/java/com/blockia/firecraft/client/EmberGolemAnimations.java";
        let java = String::from_utf8(files.get(path).expect(path).clone()).unwrap();
        assert!(java.contains("public final class EmberGolemAnimations"));
        assert!(java.contains("\"walk\", \"idle\", \"attack\", \"hurt\", \"death\""));
        assert!(java.contains("WALK_LENGTH = 1.00f;"));
        assert!(java.contains("WALK_LOOPED = true;"));
        assert!(java.contains("public static final String WALK_LEGS_BONE = \"legs\";"));
        assert!(java.contains("WALK_LEGS_KEYFRAMES"));
        assert!(java.contains("ATTACK_BODY_KEYFRAMES"));
        assert_eq!(project_files(&project).unwrap(), files);
        // Entity models are still skipped as item/block JSON assets.
        assert!(!files.contains_key(
            "src/main/resources/assets/firecraft/models/custom/ember_golem_model.json"
        ));
        // Golden mob (no bound model/animations) stays free of animation class.
        let plain = crate::fixture::mob_project();
        let plain_files = project_files(&plain).unwrap();
        assert!(!plain_files.keys().any(|k| k.ends_with("Animations.java")));
    }

    #[test]
    fn behavior_project_generates_prioritized_goals_and_presets_deterministically() {
        let project = crate::fixture::behavior_project();
        let files = project_files(&project).expect("behavior files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let golem = get("src/main/java/com/blockia/firecraft/entity/EmberGolem.java");
        assert!(golem.contains("protected void registerGoals()"));
        assert!(golem.contains("addGoal(1, new MeleeAttackGoal(this, 1.0, true))"));
        assert!(golem.contains("addGoal(2, new MeleeAttackGoal(this, 1.0, true))"));
        let hound = get("src/main/java/com/blockia/firecraft/entity/EmberHound.java");
        assert!(hound.contains("public boolean blockiaTameable() { return true; }"));
        assert!(hound.contains("public boolean blockiaBreedable() { return true; }"));
        assert!(hound.contains("public boolean blockiaRideable() { return true; }"));
        let behavior = get("src/main/java/com/blockia/firecraft/entity/EmberHoundBehavior.java");
        assert!(
            behavior
                .contains("GOAL_SELECTORS = {\"MoveTowardGoal\", \"TemptGoal\", \"SentenceGoal\"")
        );
        assert!(behavior.contains("TAMEABLE = true"));
        assert!(behavior.contains("TAME_ITEM = \"firecraft:ember_shard\""));
        let sheep_behavior =
            get("src/main/java/com/blockia/firecraft/entity/EmberSheepBehavior.java");
        assert!(sheep_behavior.contains("GOAL_SELECTORS = {\"PanicGoal\", \"PanicGoal\""));
        assert_eq!(project_files(&project).unwrap(), files);
        // Golden mob without sentences/presets stays byte-identical (no Behavior class).
        let plain = crate::fixture::mob_project();
        let plain_files = project_files(&plain).unwrap();
        assert!(!plain_files.keys().any(|k| k.ends_with("Behavior.java")));
        let plain_entity = String::from_utf8(
            plain_files
                .get("src/main/java/com/blockia/firecraft/entity/EmberGolem.java")
                .unwrap()
                .clone(),
        )
        .unwrap();
        assert!(!plain_entity.contains("registerGoals"));
    }

    #[test]
    fn spawn_project_generates_biome_modifications_and_dimension_selectors() {
        let project = crate::fixture::spawn_project();
        let files = project_files(&project).expect("spawn files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let spawns = get("src/main/java/com/blockia/firecraft/registry/ModSpawns.java");
        assert!(spawns.contains("public final class ModSpawns"));
        assert!(spawns.contains("ENTRY_COUNT = 4"));
        assert!(spawns.contains(
            "\"firecraft:ember_golem|overworld|monster|minecraft:plains+#minecraft:is_forest|8|1-2|night|dark\""
        ));
        assert!(spawns.contains(
            "\"firecraft:ember_wraith|nether|monster|#minecraft:is_nether|10|1-2|any|dark\""
        ));
        assert!(spawns.contains("BiomeModifications.addSpawn(selector, MobCategory.MONSTER, ModEntities.EMBER_GOLEM, 8, 1, 2);"));
        assert!(spawns.contains("BiomeSelectors.foundInOverworld()"));
        assert!(spawns.contains("BiomeSelectors.foundInTheNether()"));
        assert!(spawns.contains(
            "BiomeSelectors.tag(TagKey.create(Registries.BIOME, Identifier.fromNamespaceAndPath(\"minecraft\", \"is_forest\")))"
        ));
        assert!(spawns.contains(
            "BiomeSelectors.tag(TagKey.create(Registries.BIOME, Identifier.fromNamespaceAndPath(\"minecraft\", \"is_nether\")))"
        ));
        assert!(spawns.contains("SpawnPlacements.register(ModEntities.EMBER_GOLEM, SpawnPlacementTypes.ON_GROUND, Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, ModSpawns::canSpawnEmberGolem);"));
        assert!(spawns.contains("isDarkOutside()"));
        assert!(spawns.contains("getMaxLocalRawBrightness(pos) >= 8"));
        assert!(spawns.contains("isBrightOutside()"));
        assert!(spawns.contains("getMaxLocalRawBrightness(pos) < 8"));
        assert!(spawns.contains("LOGGER.info(\"Blockia spawns: {}\""));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(main.contains("ModSpawns.register();"));
        assert_eq!(project_files(&project).unwrap(), files);
    }

    #[test]
    fn biome_project_matches_committed_golden_sources() {
        let project = crate::fixture::biome_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/biome-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing biome golden {path}"));
            assert_eq!(&actual, bytes, "biome golden drift in {path}");
        }
    }

    #[test]
    fn particle_project_matches_committed_golden_sources() {
        let project = crate::fixture::particle_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/particle-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing particle golden {path}"));
            assert_eq!(&actual, bytes, "particle golden drift in {path}");
        }
    }

    #[test]
    fn particle_project_generates_frames_client_provider_and_java() {
        let project = crate::fixture::particle_project();
        let files = project_files(&project).expect("particle files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let sparkle_json = get("src/main/resources/assets/firecraft/particles/ember_sparkle.json");
        assert!(sparkle_json.contains("firecraft:ember_sparkle_0"));
        assert!(sparkle_json.contains("firecraft:ember_sparkle_3"));
        for i in 0..4 {
            let png = files
                .get(&format!(
                    "src/main/resources/assets/firecraft/textures/particle/ember_sparkle_{i}.png"
                ))
                .unwrap();
            assert_eq!(&png[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        }
        for i in 0..3 {
            assert!(files.contains_key(&format!(
                "src/main/resources/assets/firecraft/textures/particle/ember_ash_{i}.png"
            )));
        }
        let sparkle_java =
            get("src/client/java/com/blockia/firecraft/client/EmberSparkleParticle.java");
        assert!(
            sparkle_java.contains("public class EmberSparkleParticle extends SingleQuadParticle")
        );
        assert!(sparkle_java.contains("FRAME_COUNT = 4"));
        assert!(sparkle_java.contains("FRAME_TICKS = 4"));
        assert!(sparkle_java.contains("TOTAL_TICKS = 16"));
        assert!(sparkle_java.contains("MOTION = 0"));
        assert!(sparkle_java.contains("this.setLifetime(TOTAL_TICKS);"));
        assert!(sparkle_java.contains("getLayer()"));
        assert!(sparkle_java.contains("return SingleQuadParticle.Layer.TRANSLUCENT;"));
        let ash_java = get("src/client/java/com/blockia/firecraft/client/EmberAshParticle.java");
        assert!(ash_java.contains("FRAME_COUNT = 3"));
        assert!(ash_java.contains("FRAME_TICKS = 5"));
        assert!(ash_java.contains("TOTAL_TICKS = 15"));
        assert!(ash_java.contains("MOTION = 2"));
        assert!(ash_java.contains("Math.cos(angle) * SPEED"));
        let client = get("src/client/java/com/blockia/firecraft/client/FirecraftClient.java");
        assert!(client.contains("ParticleProvider<SimpleParticleType> EMBER_SPARKLEProvider"));
        assert!(client.contains("Registry.register(BuiltInClientRegistries.PARTICLE_PROVIDER, ResourceKey.create(ClientRegistries.PARTICLE_PROVIDER, FirecraftMod.id(\"ember_sparkle\")), EMBER_SPARKLEProvider);"));
        let registry = get("src/main/java/com/blockia/firecraft/registry/ModParticles.java");
        assert!(registry.contains("new ModParticleType(false)"));
        assert!(
            registry
                .contains("public static final class ModParticleType extends SimpleParticleType")
        );
        assert!(registry.contains("Blockia particles:"));
        assert!(registry.contains("firecraft:ember_sparkle|rise|color:#ff8a3c|frames:4@4=16t|speed:0.06|emitter:block:firecraft:ember_block"));
        assert!(registry.contains("firecraft:ember_ash|spiral|color:#c9a38a|frames:3@5=15t|speed:0.04|emitter:item:firecraft:ember_shard"));
        assert!(
            get("src/main/java/com/blockia/firecraft/FirecraftMod.java")
                .contains("ModParticles.register();")
        );
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        assert!(fa.contains("particle.firecraft.ember_sparkle"));
        assert!(fa.contains("جرقهٔ اخگر"));
        assert_eq!(project_files(&project).unwrap(), files);
    }

    #[test]
    fn effect_project_matches_committed_golden_sources() {
        let project = crate::fixture::effect_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/effect-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing effect golden {path}"));
            assert_eq!(&actual, bytes, "effect golden drift in {path}");
        }
    }

    #[test]
    fn effect_project_generates_classes_icons_brewing_and_java() {
        let project = crate::fixture::effect_project();
        let files = project_files(&project).expect("effect files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let warm_class = get("src/main/java/com/blockia/firecraft/effect/EmberWarmthEffect.java");
        assert!(warm_class.contains("public class EmberWarmthEffect extends MobEffect"));
        assert!(warm_class.contains("super(MobEffectCategory.BENEFICIAL, 0xFF8A3C);"));
        assert!(warm_class.contains("this.addAttributeModifier(Attributes.MAX_HEALTH, FirecraftMod.id(\"effect/ember_warmth\"), 4.0000, AttributeModifier.Operation.ADD_VALUE);"));
        assert!(warm_class.contains("return duration % 10 == 0;"));
        assert!(warm_class.contains("entity.heal(1.00f);"));
        let scorch_class = get("src/main/java/com/blockia/firecraft/effect/EmberScorchEffect.java");
        assert!(scorch_class.contains("super(MobEffectCategory.HARMFUL, 0xC22A1A);"));
        assert!(scorch_class.contains("AttributeModifier.Operation.ADD_MULTIPLIED_BASE"));
        assert!(
            scorch_class
                .contains("entity.hurtServer(level, level.damageSources().magic(), 2.00f);")
        );
        let registry = get("src/main/java/com/blockia/firecraft/registry/ModEffects.java");
        assert!(registry.contains("Registry.registerForHolder(BuiltInRegistries.MOB_EFFECT, FirecraftMod.id(\"ember_warmth\"), new EmberWarmthEffect());"));
        assert!(
            registry.contains(
                "new Potion(\"ember_warmth\", new MobEffectInstance(EMBER_WARMTH, 600, 0))"
            )
        );
        assert!(registry.contains("Blockia effects:"));
        assert!(registry.contains("firecraft:ember_warmth|beneficial|color:#ff8a3c|attr:MaxHealth|amount:4.00|op:add_value|tick:heal:1.00:10|duration:30"));
        assert!(
            get("src/main/java/com/blockia/firecraft/FirecraftMod.java")
                .contains("ModEffects.register();")
        );
        let icon_warm = files
            .get("src/main/resources/assets/firecraft/textures/mob_effect/ember_warmth.png")
            .unwrap();
        let icon_scorch = files
            .get("src/main/resources/assets/firecraft/textures/mob_effect/ember_scorch.png")
            .unwrap();
        assert_eq!(&icon_warm[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        assert_eq!(&icon_scorch[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        let brew = get("src/main/resources/data/firecraft/recipe/brewing/potion_ember_warmth.json");
        assert!(brew.contains("\"type\": \"minecraft:brewing\""));
        assert!(brew.contains("\"potion\": \"firecraft:ember_warmth\""));
        assert!(brew.contains("\"item\": \"firecraft:ember_shard\""));
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        assert!(fa.contains("effect.firecraft.ember_warmth"));
        assert!(fa.contains("potion.firecraft.ember_warmth"));
        assert!(fa.contains("گرمای اخگر"));
        assert_eq!(project_files(&project).unwrap(), files);
    }

    #[test]
    fn enchant_project_matches_committed_golden_sources() {
        let project = crate::fixture::enchant_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/enchant-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing enchant golden {path}"));
            assert_eq!(&actual, bytes, "enchant golden drift in {path}");
        }
    }

    #[test]
    fn enchant_project_generates_data_driven_json_tags_and_log_only_java() {
        let project = crate::fixture::enchant_project();
        let files = project_files(&project).expect("enchant files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let touch = get("src/main/resources/data/firecraft/enchantment/ember_touch.json");
        assert!(touch.contains("\"anvil_cost\": 2"));
        assert!(touch.contains("\"max_level\": 3"));
        assert!(touch.contains("\"translate\": \"enchantment.firecraft.ember_touch\""));
        assert!(touch.contains("\"minecraft:damage\""));
        assert!(touch.contains("\"base\": 1.0"));
        assert!(touch.contains("\"per_level_above_first\": 0.5"));
        assert!(touch.contains("\"min_cost\""));
        assert!(touch.contains("\"exclusive_set\": \"#firecraft:exclusive_set/ember_touch\""));
        assert!(touch.contains("\"supported_items\": \"#minecraft:enchantable/durability\""));
        assert!(touch.contains("\"primary_items\": \"#minecraft:enchantable/melee_weapon\""));
        let frost = get("src/main/resources/data/firecraft/enchantment/ember_frost.json");
        assert!(frost.contains("\"minecraft:damage_protection\""));
        assert!(frost.contains("\"slots\""));
        let tag = get(
            "src/main/resources/data/firecraft/tags/enchantment/exclusive_set/ember_touch.json",
        );
        assert!(tag.contains("firecraft:ember_touch"));
        assert!(tag.contains("firecraft:ember_frost"));
        let java = get("src/main/java/com/blockia/firecraft/registry/ModEnchantments.java");
        assert!(java.contains("public final class ModEnchantments"));
        assert!(java.contains("no pre-26.x Java registry call is generated"));
        assert!(java.contains("\"firecraft:ember_touch|damage|max:3"));
        assert!(java.contains("Blockia enchantments:"));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(main.contains("ModEnchantments.register();"));
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        assert!(fa.contains("enchantment.firecraft.ember_touch"));
        assert!(fa.contains("لمس اخگر"));
        assert_eq!(project_files(&project).unwrap(), files);
    }

    #[test]
    fn feature_project_matches_committed_golden_sources() {
        let project = crate::fixture::feature_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/worldgen-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing worldgen golden {path}"));
            assert_eq!(&actual, bytes, "worldgen golden drift in {path}");
        }
    }

    #[test]
    fn feature_project_generates_ore_tree_flower_and_structure_worldgen() {
        let project = crate::fixture::feature_project();
        let files = project_files(&project).expect("worldgen files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let ore_cfg = get("src/main/resources/data/firecraft/worldgen/feature/ember_ore.json");
        assert!(ore_cfg.contains("\"type\": \"minecraft:ore\""));
        assert!(ore_cfg.contains("\"size\": 5"));
        assert!(ore_cfg.contains("\"state\": \"firecraft:ember_ore_block\""));
        assert!(ore_cfg.contains("\"block\": \"minecraft:stone\""));
        let ore_placed =
            get("src/main/resources/data/firecraft/worldgen/placed_feature/ember_ore.json");
        assert!(ore_placed.contains("\"count\": 4"));
        assert!(ore_placed.contains("\"min_inclusive\": {"));
        assert!(ore_placed.contains("\"absolute\": 0"));
        assert!(ore_placed.contains("\"absolute\": 48"));
        let tree_cfg = get("src/main/resources/data/firecraft/worldgen/feature/ember_tree.json");
        assert!(tree_cfg.contains("\"type\": \"minecraft:tree\""));
        assert!(tree_cfg.contains("\"id\": \"minecraft:oak_log\""));
        assert!(tree_cfg.contains("\"id\": \"minecraft:oak_leaves\""));
        let flower_cfg =
            get("src/main/resources/data/firecraft/worldgen/feature/ember_flower.json");
        assert!(flower_cfg.contains("\"type\": \"minecraft:simple_block\""));
        assert!(flower_cfg.contains("\"id\": \"minecraft:poppy\""));
        let structure = get("src/main/resources/data/firecraft/worldgen/structure/ember_ruin.json");
        assert!(structure.contains("\"type\": \"minecraft:jigsaw\""));
        assert!(structure.contains("\"biomes\": \"#firecraft:has_structure/ember_ruin\""));
        assert!(structure.contains("\"start_pool\": \"firecraft:ember_ruin/start\""));
        assert!(files.contains_key(
            "src/main/resources/data/firecraft/worldgen/structure_set/ember_ruin.json"
        ));
        assert!(files.contains_key(
            "src/main/resources/data/firecraft/worldgen/template_pool/ember_ruin/start.json"
        ));
        assert!(files.contains_key(
            "src/main/resources/data/firecraft/tags/worldgen/biome/has_structure/ember_ruin.json"
        ));
        let nbt = files
            .get("src/main/resources/data/firecraft/structure/ember_ruin.nbt")
            .unwrap();
        assert_eq!(&nbt[..2], &[0x1f, 0x8b]);
        let nbt_text = String::from_utf8_lossy(nbt);
        assert!(nbt_text.contains("minecraft:chests/simple_dungeon"));
        assert!(nbt_text.contains("firecraft:ember_block"));
        let worldgen = get("src/main/java/com/blockia/firecraft/registry/ModWorldgen.java");
        assert!(worldgen.contains("public final class ModWorldgen"));
        assert!(worldgen.contains("BiomeModifications.addFeature(selector, GenerationStep.Decoration.UNDERGROUND_ORES, EMBER_ORE);"));
        assert!(worldgen.contains("GenerationStep.Decoration.VEGETAL_DECORATION, EMBER_TREE);"));
        assert!(worldgen.contains("GenerationStep.Decoration.VEGETAL_DECORATION, EMBER_FLOWER);"));
        assert!(worldgen.contains("\"firecraft:ember_ore|ore|block:firecraft:ember_ore_block|replace:minecraft:stone|y:0..48|veins:4|size:5|discard:0.00|biomes:#minecraft:is_overworld|overworld\""));
        assert!(worldgen.contains("Blockia features:"));
        assert!(worldgen.contains("Blockia structures:"));
        assert!(worldgen.contains("firecraft:ember_ruin|structure|spacing:32|separation:8|salt:1234567|size:1|template:2x2x2|blocks:4|loot:minecraft:chests/simple_dungeon|biomes:#minecraft:is_overworld|overworld"));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(main.contains("ModWorldgen.register();"));
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        assert!(fa.contains("feature.firecraft.ember_ore"));
        assert!(fa.contains("سنگ اخگر"));
        assert!(fa.contains("structure.firecraft.ember_ruin"));
        assert_eq!(project_files(&project).unwrap(), files);
    }

    #[test]
    fn biome_project_generates_json_placement_hooks_and_lang_deterministically() {
        let project = crate::fixture::biome_project();
        let files = project_files(&project).expect("biome files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let grove_json = get("src/main/resources/data/firecraft/worldgen/biome/ember_grove.json");
        assert!(grove_json.contains("\"has_precipitation\": true"));
        assert!(grove_json.contains("\"minecraft:visual/sky_color\": \"#ffb36b\""));
        assert!(grove_json.contains("\"sound\": \"minecraft:music.overworld.grove\""));
        assert!(grove_json.contains("\"minecraft:enderman\""));
        assert!(grove_json.contains("\"minecraft:patch_grass_plain\""));
        assert!(grove_json.contains("\"loop\": \"minecraft:ambient.cave\""));
        let wastes_json = get("src/main/resources/data/firecraft/worldgen/biome/ember_wastes.json");
        assert!(wastes_json.contains("\"has_precipitation\": false"));
        assert!(wastes_json.contains("\"minecraft:magma_cube\""));
        assert!(wastes_json.contains("\"minecraft:spring_lava\""));
        let biomes = get("src/main/java/com/blockia/firecraft/registry/ModBiomes.java");
        assert!(biomes.contains("public final class ModBiomes"));
        assert!(biomes.contains("TheEndBiomes.addHighlandsBiome(EMBER_GROVE, 4.00);"));
        assert!(biomes.contains(
            "NetherBiomes.addNetherBiome(EMBER_WASTES, Climate.target(0.60f, 0.00f, 0.50f, 0.50f, 0.00f, 0.00f));"
        ));
        assert!(
            biomes.contains("\"firecraft:ember_grove|end|end_highlands:4.00|spawns:1|features:1\"")
        );
        assert!(
            biomes.contains("\"firecraft:ember_wastes|nether|nether_climate|spawns:1|features:1\"")
        );
        assert!(biomes.contains("LOGGER.info(\"Blockia biomes: {}\""));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(main.contains("ModBiomes.register();"));
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        assert!(fa.contains("\"biome.firecraft.ember_grove\""));
        assert!(fa.contains("بیشهٔ اخگر"));
        assert_eq!(project_files(&project).unwrap(), files);
    }

    #[test]
    fn overworld_biome_stays_registry_only_with_honest_limit_warning() {
        let mut project = crate::fixture::biome_project();
        if let Some(Node::Biome(b)) = project
            .nodes
            .get_mut(&crate::fixture::fixed_biome_grove_uuid())
        {
            b.dimension = crate::ir::SpawnDimension::Overworld;
        }
        let files = project_files(&project).expect("overworld biome files");
        let biomes = String::from_utf8(
            files
                .get("src/main/java/com/blockia/firecraft/registry/ModBiomes.java")
                .unwrap()
                .clone(),
        )
        .unwrap();
        assert!(biomes.contains("stays registry-only"));
        assert!(biomes.contains("registry_only"));
        assert!(!biomes.contains("TheEndBiomes.addHighlandsBiome(EMBER_GROVE"));
        let report = crate::validate::validate_project(&project);
        let warn = report
            .warnings
            .iter()
            .find(|w| w.code == "biome.placement_overworld_limit")
            .expect("overworld limit warning");
        assert_eq!(warn.field, "dimension");
        assert!(warn.message_fa.contains("Fabric"));
        assert!(warn.message_fa.contains("پایدار"));
    }

    #[test]
    fn spawn_entries_in_wrong_dimension_are_skipped_by_default() {
        let mut project = crate::fixture::spawn_project();
        for uuid in [
            crate::fixture::fixed_mob_uuid(),
            crate::fixture::fixed_behavior_sheep_uuid(),
            crate::fixture::fixed_behavior_hound_uuid(),
            crate::fixture::fixed_spawn_wraith_uuid(),
        ] {
            if let Some(Node::Mob(mob)) = project.nodes.get_mut(&uuid) {
                mob.spawn.dimension = crate::ir::SpawnDimension::Overworld;
                mob.spawn.biomes = vec!["minecraft:the_nether".to_string()];
            }
        }
        let files = project_files(&project).expect("wrong dimension files");
        let spawns = String::from_utf8(
            files
                .get("src/main/java/com/blockia/firecraft/registry/ModSpawns.java")
                .unwrap()
                .clone(),
        )
        .unwrap();
        assert!(spawns.contains("ENTRY_COUNT = 0"));
        assert!(spawns.contains("skipped: no biome in the selected dimension."));
        assert!(!spawns.contains("BiomeModifications.addSpawn("));
    }

    #[test]
    fn sound_project_matches_committed_golden_sources() {
        let project = crate::fixture::sound_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/sound-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing sound golden {path}"));
            assert_eq!(&actual, bytes, "sound golden drift in {path}");
        }
    }

    #[test]
    fn sound_project_generates_sounds_json_disc_and_block_mob_wiring() {
        let project = crate::fixture::sound_project();
        let files = project_files(&project).expect("sound files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let sounds_json = get("src/main/resources/assets/firecraft/sounds.json");
        let parsed: serde_json::Value = serde_json::from_str(&sounds_json).unwrap();
        assert_eq!(
            parsed["ember_chime"]["subtitle"],
            "subtitles.firecraft.ember_chime"
        );
        assert_eq!(
            parsed["ember_chime"]["sounds"][0]["name"],
            "firecraft:ember_chime"
        );
        assert_eq!(parsed["ember_chime"]["sounds"][0]["stream"], true);
        assert_eq!(parsed["ember_whoosh"]["sounds"][0]["volume"], 0.85);
        assert_eq!(parsed["ember_whoosh"]["sounds"][0]["pitch"], 0.9);
        assert!(
            parsed["ember_whoosh"]["sounds"][0]
                .get("category")
                .is_none()
        );
        assert_eq!(
            files
                .get("src/main/resources/assets/firecraft/sounds/ember_chime.ogg")
                .unwrap(),
            include_bytes!("../../../fixtures/ember_chime.ogg")
        );
        assert_eq!(
            files
                .get("src/main/resources/assets/firecraft/sounds/ember_whoosh.ogg")
                .unwrap(),
            include_bytes!("../../../fixtures/ember_whoosh.ogg")
        );
        let song: serde_json::Value = serde_json::from_str(&get(
            "src/main/resources/data/firecraft/jukebox_song/ember_chime.json",
        ))
        .unwrap();
        assert_eq!(song["sound_event"], "firecraft:ember_chime");
        assert_eq!(song["comparator_output"], 11);
        assert_eq!(
            song["description"]["translate"],
            "jukebox_song.firecraft.ember_chime"
        );
        assert!(song["length_in_seconds"].as_f64().unwrap() >= 0.59);
        let bss: serde_json::Value = serde_json::from_str(&get(
            "src/main/resources/data/firecraft/block_sound_set/ember_whoosh.json",
        ))
        .unwrap();
        assert_eq!(bss["break_sound"], "firecraft:ember_whoosh");
        assert_eq!(bss["step_sound"], "firecraft:ember_whoosh");
        assert!(
            !files
                .contains_key("src/main/resources/data/firecraft/block_sound_set/ember_chime.json")
        );
        let items = get("src/main/java/com/blockia/firecraft/registry/ModItems.java");
        assert!(items.contains("public static final Item MUSIC_DISC_EMBER_CHIME"));
        assert!(items.contains(".stacksTo(1).jukeboxPlayable(ResourceKey.create(Registries.JUKEBOX_SONG, FirecraftMod.id(\"ember_chime\")))"));
        assert!(files.contains_key(
            "src/main/resources/assets/firecraft/models/item/music_disc_ember_chime.json"
        ));
        assert!(files.contains_key(
            "src/main/resources/assets/firecraft/textures/item/music_disc_ember_chime.png"
        ));
        assert!(!files.contains_key(
            "src/main/resources/assets/firecraft/models/item/music_disc_ember_whoosh.json"
        ));
        let mod_sounds = get("src/main/java/com/blockia/firecraft/registry/ModSounds.java");
        assert!(mod_sounds.contains("public final class ModSounds"));
        assert!(mod_sounds.contains("Blockia sounds:"));
        assert!(mod_sounds.contains("Registry.register(BuiltInRegistries.SOUND_EVENT, FirecraftMod.id(\"ember_chime\"), SoundEvent.createVariableRangeEvent(FirecraftMod.id(\"ember_chime\")))"));
        assert!(mod_sounds.contains("firecraft:ember_chime|category:record"));
        assert!(mod_sounds.contains("disc:firecraft:music_disc_ember_chime(cmp:11)"));
        assert!(mod_sounds.contains("block:firecraft:ember_block"));
        assert!(mod_sounds.contains("mobs:firecraft:ember_golem"));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(main.contains("ModSounds.register();"));
        let block = get("src/main/java/com/blockia/firecraft/block/EmberBlock.java");
        assert!(block.contains(
            "ResourceKey.create(Registries.BLOCK_SOUND_SET, FirecraftMod.id(\"ember_whoosh\"))"
        ));
        let mob = get("src/main/java/com/blockia/firecraft/entity/EmberGolem.java");
        assert!(mob.contains("SoundEvent.createVariableRangeEvent(Identifier.fromNamespaceAndPath(\"firecraft\", \"ember_whoosh\"))"));
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        let en = get("src/main/resources/assets/firecraft/lang/en_us.json");
        assert!(fa.contains("subtitles.firecraft.ember_chime"));
        assert!(fa.contains("صدای زنگ اخگر"));
        assert!(fa.contains("jukebox_song.firecraft.ember_chime"));
        assert!(fa.contains("دیسک موسیقی زنگ اخگر"));
        assert!(fa.contains("item.firecraft.music_disc_ember_chime"));
        assert!(en.contains("Ember chime rings"));
        assert!(en.contains("Ember Chime Disc"));
        assert_eq!(project_files(&project).unwrap(), files);
        // Other goldens stay free of sound artifacts.
        let plain = crate::fixture::mob_project();
        let plain_files = project_files(&plain).unwrap();
        assert!(
            !plain_files
                .keys()
                .any(|k| k.contains("sounds") || k.contains("jukebox_song"))
        );
    }

    #[test]
    fn gui_project_matches_committed_golden_sources() {
        let project = crate::fixture::gui_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/gui-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing gui golden {path}"));
            assert_eq!(&actual, bytes, "gui golden drift in {path}");
        }
    }

    #[test]
    fn gui_project_generates_menu_client_screen_background_and_rules() {
        let project = crate::fixture::gui_project();
        let files = project_files(&project).expect("gui files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let menus = get("src/main/java/com/blockia/firecraft/registry/ModMenus.java");
        assert!(menus.contains("public final class ModMenus"));
        assert!(menus.contains("Registry.register(BuiltInRegistries.MENU, FirecraftMod.id(\"ember_chest\"), new MenuType<>(EmberChestMenu::new, FeatureFlags.VANILLA_SET))"));
        assert!(menus.contains(
            "firecraft:ember_chest|9x3|slots:27|total:63|player:true|rules:2|bg:generated"
        ));
        assert!(menus.contains("Blockia guis:"));
        let menu = get("src/main/java/com/blockia/firecraft/menu/EmberChestMenu.java");
        assert!(menu.contains("public class EmberChestMenu extends AbstractContainerMenu"));
        assert!(menu.contains("public static final int CONTAINER_SLOTS = 27;"));
        assert!(menu.contains("public static final int TOTAL_SLOTS = 63;"));
        assert!(
            menu.contains("this.addSlot(new Slot(container, 0, 8, 18, Slot.Section.CONTAINER));")
        );
        assert!(
            menu.contains(
                "this.addSlot(new Slot(container, 26, 152, 54, Slot.Section.CONTAINER));"
            )
        );
        assert!(menu.contains("this.addStandardInventorySlots(playerInventory, 8, 84);"));
        assert!(menu.contains("if (index >= 0 && index <= 26) {"));
        assert!(menu.contains("moved = this.moveItemStackTo(stack, 27, 63, true);"));
        assert!(menu.contains("else if (index >= 27 && index <= 62) {"));
        assert!(menu.contains("moved = this.moveItemStackTo(stack, 0, 27, false);"));
        assert!(menu.contains("public ItemStack quickMoveStack(Player player, int index)"));
        let screen = get("src/client/java/com/blockia/firecraft/client/EmberChestScreen.java");
        assert!(screen.contains(
            "public class EmberChestScreen extends AbstractContainerScreen<EmberChestMenu>"
        ));
        assert!(screen.contains("super(menu, inventory, title, 176, 166);"));
        assert!(screen.contains("textures/gui/ember_chest.png"));
        assert!(screen.contains("GuiPipeline.TEXTURED"));
        assert!(screen.contains("public void extractBackground(GuiGraphicsExtractor graphics)"));
        assert!(screen.contains("protected void extractLabels(GuiGraphicsExtractor graphics)"));
        assert!(screen.contains("this.playerInventoryTitle"));
        let client = get("src/client/java/com/blockia/firecraft/client/FirecraftClient.java");
        assert!(client.contains("BuiltInClientRegistries.MENU_SCREEN"));
        assert!(client.contains(
            "MenuScreens.register(screenRegistry, ModMenus.EMBER_CHEST, EmberChestScreen::new);"
        ));
        assert!(client.contains("@SuppressWarnings(\"unchecked\")"));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(main.contains("ModMenus.register();"));
        let png = files
            .get("src/main/resources/assets/firecraft/textures/gui/ember_chest.png")
            .expect("gui background png");
        assert_eq!(&png[1..4], b"PNG");
        assert_eq!(
            u32::from_be_bytes([png[16], png[17], png[18], png[19]]),
            176
        );
        assert_eq!(
            u32::from_be_bytes([png[20], png[21], png[22], png[23]]),
            166
        );
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        let en = get("src/main/resources/assets/firecraft/lang/en_us.json");
        assert!(fa.contains("container.firecraft.ember_chest"));
        assert!(fa.contains("صندوق اخگر"));
        assert!(en.contains("Ember Chest"));
        let apis = get("BLOCKIA-APIS.md");
        assert!(apis.contains("AbstractContainerMenu"));
        assert!(apis.contains("MenuScreens.register"));
        assert_eq!(project_files(&project).unwrap(), files);
        // Other goldens stay free of GUI artifacts.
        let plain = crate::fixture::slice_project();
        let plain_files = project_files(&plain).unwrap();
        assert!(
            !plain_files
                .keys()
                .any(|k| k.contains("/menu/") || k.contains("ModMenus"))
        );
    }

    #[test]
    fn machine_project_matches_committed_golden_sources() {
        let project = crate::fixture::machine_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/machine-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing machine golden {path}"));
            assert_eq!(&actual, bytes, "machine golden drift in {path}");
        }
    }

    #[test]
    fn machine_project_generates_block_entity_menu_screen_and_assets() {
        let project = crate::fixture::machine_project();
        let files = project_files(&project).expect("machine files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let blocks = get("src/main/java/com/blockia/firecraft/registry/ModMachineBlocks.java");
        assert!(blocks.contains("public static final EmberFurnaceBlock EMBER_FURNACE"));
        assert!(blocks.contains(
            "Registry.register(BuiltInRegistries.BLOCK, FirecraftMod.id(\"ember_furnace\")"
        ));
        let machines = get("src/main/java/com/blockia/firecraft/registry/ModMachines.java");
        assert!(machines.contains(
            "public static final BlockEntityType<EmberFurnaceBlockEntity> EMBER_FURNACE_BE"
        ));
        assert!(machines.contains("new BlockEntityType<>(EmberFurnaceBlockEntity::new, Set.of(ModMachineBlocks.EMBER_FURNACE))"));
        assert!(
            machines.contains("public static final MenuType<EmberFurnaceMenu> EMBER_FURNACE_MENU")
        );
        assert!(machines.contains("firecraft:ember_furnace|furnace|slots:3|in:0|fuel:1|out:2|processes:1|fuel:minecraft:coal:200|redstone:ignored|comparator:true|persist:true|gui:firecraft:ember_furnace_gui"));
        assert!(machines.contains("Blockia machines:"));
        let block = get("src/main/java/com/blockia/firecraft/block/EmberFurnaceBlock.java");
        assert!(block.contains("public class EmberFurnaceBlock extends BaseEntityBlock"));
        assert!(block.contains("return new EmberFurnaceBlockEntity(pos, state);"));
        assert!(
            block.contains(
                "EmberFurnaceBlockEntity.serverTick((ServerLevel) lvl, pos, st, machine);"
            )
        );
        assert!(block.contains("player.openMenu(machine);"));
        assert!(block.contains("return machine.getComparatorOutput();"));
        let be =
            get("src/main/java/com/blockia/firecraft/blockentity/EmberFurnaceBlockEntity.java");
        assert!(be.contains("public class EmberFurnaceBlockEntity extends BlockEntity implements Container, WorldlyContainer, MenuProvider"));
        assert!(be.contains("public static final int SLOT_COUNT = 3;"));
        assert!(be.contains("public static final int INPUT_SLOT = 0;"));
        assert!(be.contains("public static final int FUEL_SLOT = 1;"));
        assert!(be.contains("public static final int OUTPUT_SLOT = 2;"));
        assert!(be.contains("NUMBER_OF_PROCESSES = 1;"));
        assert!(be.contains("PROCESS_INPUT = new String[]{\"minecraft:raw_iron\"};"));
        assert!(be.contains("PROCESS_OUTPUT = new String[]{\"minecraft:iron_ingot\"};"));
        assert!(be.contains("PROCESS_TICKS = new int[]{10};"));
        assert!(be.contains("ContainerHelper.saveAllItems(output, this.items);"));
        assert!(be.contains("ContainerHelper.loadAllItems(input, this.items);"));
        assert!(be.contains("this.progress = input.getIntOr(\"BlockiaProgress\", 0);"));
        assert!(be.contains("AbstractContainerMenu.getRedstoneSignalFromContainer(this)"));
        assert!(be.contains("return new EmberFurnaceMenu(containerId, playerInventory, this);"));
        assert!(be.contains("if (side == Direction.DOWN) {"));
        assert!(be.contains("return slot == INPUT_SLOT || slot == FUEL_SLOT;"));
        let menu = get("src/main/java/com/blockia/firecraft/menu/EmberFurnaceMenu.java");
        assert!(menu.contains("public class EmberFurnaceMenu extends AbstractContainerMenu"));
        assert!(menu.contains("super(ModMachines.EMBER_FURNACE_MENU, containerId);"));
        assert!(menu.contains("new Slot(container, 0, 8, 18, Slot.Section.CONTAINER)"));
        assert!(menu.contains("new Slot(container, 2, 44, 18, Slot.Section.CONTAINER)"));
        assert!(menu.contains("this.addStandardInventorySlots(playerInventory, 8, 48);"));
        assert!(menu.contains("moved = this.moveItemStackTo(stack, 3, 39, true);"));
        assert!(menu.contains("moved = this.moveItemStackTo(stack, 0, 3, false);"));
        let screen = get("src/client/java/com/blockia/firecraft/client/EmberFurnaceScreen.java");
        assert!(screen.contains(
            "public class EmberFurnaceScreen extends AbstractContainerScreen<EmberFurnaceMenu>"
        ));
        assert!(screen.contains("super(menu, inventory, title, 176, 130);"));
        assert!(screen.contains("textures/gui/ember_furnace_gui.png"));
        assert!(screen.contains("GuiPipeline.TEXTURED"));
        assert!(screen.contains("this.playerInventoryTitle"));
        let client = get("src/client/java/com/blockia/firecraft/client/FirecraftClient.java");
        assert!(client.contains("MenuScreens.register(screenRegistry, ModMachines.EMBER_FURNACE_MENU, EmberFurnaceScreen::new);"));
        let items = get("src/main/java/com/blockia/firecraft/registry/ModItems.java");
        assert!(items.contains("public static final Item EMBER_FURNACE = register(\"ember_furnace\", new BlockItem(ModMachineBlocks.EMBER_FURNACE"));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(main.contains("ModMachineBlocks.register();"));
        assert!(main.contains("ModMachines.register();"));
        assert!(
            files.contains_key(
                "src/main/resources/assets/firecraft/textures/block/ember_furnace.png"
            )
        );
        assert!(
            files.contains_key(
                "src/main/resources/assets/firecraft/models/block/ember_furnace.json"
            )
        );
        assert!(
            files
                .contains_key("src/main/resources/assets/firecraft/blockstates/ember_furnace.json")
        );
        assert!(
            files
                .contains_key("src/main/resources/assets/firecraft/models/item/ember_furnace.json")
        );
        assert!(files.contains_key(
            "src/main/resources/data/firecraft/loot_table/blocks/ember_furnace.json"
        ));
        assert!(files.contains_key(
            "src/main/resources/assets/firecraft/textures/gui/ember_furnace_gui.png"
        ));
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        let en = get("src/main/resources/assets/firecraft/lang/en_us.json");
        assert!(fa.contains("block.firecraft.ember_furnace"));
        assert!(fa.contains("کورهٔ اخگر"));
        assert!(fa.contains("container.firecraft.ember_furnace"));
        assert!(en.contains("Ember Furnace"));
        let apis = get("BLOCKIA-APIS.md");
        assert!(apis.contains("BaseEntityBlock"));
        assert!(apis.contains("WorldlyContainer"));
        assert!(apis.contains("ContainerHelper.saveAllItems"));
        assert_eq!(project_files(&project).unwrap(), files);
        // Other goldens stay free of machine artifacts.
        let plain = crate::fixture::slice_project();
        let plain_files = project_files(&plain).unwrap();
        assert!(
            !plain_files
                .keys()
                .any(|k| k.contains("machine") || k.contains("ModMachines"))
        );
    }

    #[test]
    fn crop_project_matches_committed_golden_sources() {
        let project = crate::fixture::crop_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/crop-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing crop golden {path}"));
            assert_eq!(&actual, bytes, "crop golden drift in {path}");
        }
    }

    #[test]
    fn crop_project_generates_stages_seed_item_loot_and_java() {
        let project = crate::fixture::crop_project();
        let files = project_files(&project).expect("crop files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let crops = get("src/main/java/com/blockia/firecraft/registry/ModCrops.java");
        assert!(crops.contains("public final class ModCrops"));
        assert!(crops.contains("public static final EmberCropBlock EMBER_CROP"));
        assert!(crops.contains("firecraft:ember_crop|stages:4|growth:6|light:9|farmland:true:minecraft:farmland|bonemeal:true:2|seed:firecraft:ember_seeds|leaf:#4c9a53|fruit:#ff8a3c|drops:3"));
        assert!(crops.contains("Blockia crops:"));
        let block = get("src/main/java/com/blockia/firecraft/block/EmberCropBlock.java");
        assert!(block.contains("public class EmberCropBlock extends CropBlock"));
        assert!(block.contains("IntegerProperty.create(\"age\", 0, 3)"));
        assert!(block.contains("private static final int GROWTH_SPEED = 6;"));
        assert!(block.contains("private static final int LIGHT_NEED = 9;"));
        assert!(block.contains("private static final boolean FARMLAND_REQUIRED = true;"));
        assert!(block.contains("Identifier.fromNamespaceAndPath(\"minecraft\", \"farmland\")"));
        assert!(block.contains("private static final boolean BONEMEAL_ENABLED = true;"));
        assert!(block.contains("private static final int BONEMEAL_STAGES = 2;"));
        assert!(block.contains("return ModItems.EMBER_SEEDS;"));
        assert!(block.contains("public int getMaxAge() {"));
        assert!(block.contains("return 3;"));
        assert!(block.contains("level.getRawBrightness(pos, 0) < LIGHT_NEED"));
        assert!(block.contains("public void performBonemeal(ServerLevel level"));
        let items = get("src/main/java/com/blockia/firecraft/registry/ModItems.java");
        assert!(items.contains("public static final Item EMBER_SEEDS = register(\"ember_seeds\", new BlockItem(ModCrops.EMBER_CROP"));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(main.contains("ModCrops.register();"));
        let bs: serde_json::Value = serde_json::from_str(&get(
            "src/main/resources/assets/firecraft/blockstates/ember_crop.json",
        ))
        .unwrap();
        assert_eq!(bs["variants"].as_object().unwrap().len(), 4);
        assert_eq!(
            bs["variants"]["age=0"]["model"],
            "firecraft:block/ember_crop_stage0"
        );
        assert_eq!(
            bs["variants"]["age=3"]["model"],
            "firecraft:block/ember_crop_stage3"
        );
        for age in 0..4 {
            let model = get(&format!(
                "src/main/resources/assets/firecraft/models/block/ember_crop_stage{age}.json"
            ));
            assert!(model.contains("\"parent\": \"minecraft:block/crop\""));
            assert!(model.contains(&format!("firecraft:block/ember_crop_stage{age}")));
            let png = files
                .get(&format!(
                    "src/main/resources/assets/firecraft/textures/block/ember_crop_stage{age}.png"
                ))
                .expect("stage png");
            assert_eq!(&png[1..4], b"PNG");
            assert_eq!(u32::from_be_bytes([png[16], png[17], png[18], png[19]]), 16);
            assert_eq!(u32::from_be_bytes([png[20], png[21], png[22], png[23]]), 16);
        }
        let loot: serde_json::Value = serde_json::from_str(&get(
            "src/main/resources/data/firecraft/loot_table/blocks/ember_crop.json",
        ))
        .unwrap();
        assert_eq!(loot["pools"].as_array().unwrap().len(), 3);
        assert_eq!(
            loot["pools"][1]["condition"]["type"],
            "minecraft:match_block"
        );
        assert_eq!(loot["pools"][1]["condition"]["state"]["age"], "3");
        assert_eq!(
            loot["pools"][1]["entries"][0]["name"],
            "firecraft:ember_shard"
        );
        assert_eq!(
            loot["pools"][1]["entries"][0]["modifier"]["type"],
            "minecraft:set_count"
        );
        assert!(
            files.contains_key("src/main/resources/assets/firecraft/models/item/ember_seeds.json")
        );
        assert!(
            files.contains_key("src/main/resources/assets/firecraft/textures/item/ember_seeds.png")
        );
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        let en = get("src/main/resources/assets/firecraft/lang/en_us.json");
        assert!(fa.contains("block.firecraft.ember_crop"));
        assert!(fa.contains("گیاه اخگر"));
        assert!(fa.contains("item.firecraft.ember_seeds"));
        assert!(fa.contains("دانهٔ گیاه اخگر"));
        assert!(en.contains("Ember Crop Seeds"));
        let apis = get("BLOCKIA-APIS.md");
        assert!(apis.contains("CropBlock"));
        assert!(apis.contains("BonemealableBlock"));
        assert_eq!(project_files(&project).unwrap(), files);
        // Other goldens stay free of crop artifacts.
        let plain = crate::fixture::slice_project();
        let plain_files = project_files(&plain).unwrap();
        assert!(
            !plain_files
                .keys()
                .any(|k| k.contains("crop") || k.contains("ModCrops"))
        );
    }

    #[test]
    fn fluid_project_matches_committed_golden_sources() {
        let project = crate::fixture::fluid_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/fluid-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing fluid golden {path}"));
            assert_eq!(&actual, bytes, "fluid golden drift in {path}");
        }
    }

    #[test]
    fn fluid_project_generates_animated_assets_bucket_and_java() {
        let project = crate::fixture::fluid_project();
        let files = project_files(&project).expect("fluid files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let fluids = get("src/main/java/com/blockia/firecraft/registry/ModFluids.java");
        assert!(fluids.contains("public final class ModFluids"));
        assert!(fluids.contains("public static final EmberFluid EMBER_FLUID"));
        assert!(fluids.contains("Blockia fluids:"));
        assert!(
            fluids
                .contains("ResourceKey.create(Registries.ITEM, FirecraftMod.id(\"ember_bucket\"))")
        );
        assert!(fluids.contains(".drag(0.80F)"));
        assert!(fluids.contains("firecraft:ember_fluid|color:#3aa6e0|viscosity:4|frames:8|ticks:2|bucket:firecraft:ember_bucket|block:true|delay:8|dropoff:1|slope:3"));
        let blocks = get("src/main/java/com/blockia/firecraft/registry/ModFluidBlocks.java");
        assert!(blocks.contains("public static final EmberFluidBlock EMBER_FLUID_BLOCK"));
        assert!(blocks.contains("BlockSoundSets.STONE"));
        let fluid_java = get("src/main/java/com/blockia/firecraft/block/EmberFluid.java");
        assert!(fluid_java.contains("public class EmberFluid extends FlowingFluid"));
        assert!(fluid_java.contains("FLOW_DELAY = 8;"));
        assert!(fluid_java.contains("DROP_OFF = 1;"));
        assert!(fluid_java.contains("SLOPE_FIND_DISTANCE = 3;"));
        assert!(fluid_java.contains("canConvertToSource"));
        assert!(fluid_java.contains("FluidTags.WATER"));
        assert!(fluid_java.contains("ModFluidBlocks.EMBER_FLUID_BLOCK.defaultBlockState().setValue(LiquidBlock.LEVEL, getLegacyLevel(state))"));
        let block_java = get("src/main/java/com/blockia/firecraft/block/EmberFluidBlock.java");
        assert!(block_java.contains("public class EmberFluidBlock extends LiquidBlock"));
        let client = get("src/client/java/com/blockia/firecraft/client/FirecraftClient.java");
        assert!(client.contains("FluidRenderingRegistry.register(ModFluids.EMBER_FLUID, new FluidModel.Unbaked(new Material(FirecraftMod.id(\"block/ember_fluid_still\")).withForceTranslucent(true), new Material(FirecraftMod.id(\"block/ember_fluid_flow\")).withForceTranslucent(true), null, null));"));
        let items = get("src/main/java/com/blockia/firecraft/registry/ModItems.java");
        assert!(items.contains("public static final Item EMBER_BUCKET = register(\"ember_bucket\", new BucketItem(ModFluids.EMBER_FLUID, new Item.Properties().stacksTo(1).dispensed(DispenseBehaviorIds.FILLED_BUCKET)"));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(main.contains("ModFluids.register();"));
        assert!(main.contains("ModFluidBlocks.register();"));
        let still = files
            .get("src/main/resources/assets/firecraft/textures/block/ember_fluid_still.png")
            .unwrap();
        assert_eq!(still[0], 0x89);
        assert_eq!(
            u32::from_be_bytes([still[16], still[17], still[18], still[19]]),
            16
        );
        assert_eq!(
            u32::from_be_bytes([still[20], still[21], still[22], still[23]]),
            128
        );
        let flow = files
            .get("src/main/resources/assets/firecraft/textures/block/ember_fluid_flow.png")
            .unwrap();
        assert_eq!(
            u32::from_be_bytes([flow[16], flow[17], flow[18], flow[19]]),
            32
        );
        assert_eq!(
            u32::from_be_bytes([flow[20], flow[21], flow[22], flow[23]]),
            256
        );
        let mcmeta: serde_json::Value = serde_json::from_str(&get(
            "src/main/resources/assets/firecraft/textures/block/ember_fluid_still.png.mcmeta",
        ))
        .unwrap();
        assert_eq!(mcmeta["animation"]["frametime"], 2);
        let bs: serde_json::Value = serde_json::from_str(&get(
            "src/main/resources/assets/firecraft/blockstates/ember_fluid.json",
        ))
        .unwrap();
        assert_eq!(bs["variants"].as_object().unwrap().len(), 16);
        assert_eq!(
            bs["variants"]["level=0"]["model"],
            "firecraft:block/ember_fluid"
        );
        let model: serde_json::Value = serde_json::from_str(&get(
            "src/main/resources/assets/firecraft/models/block/ember_fluid.json",
        ))
        .unwrap();
        assert_eq!(
            model["textures"]["all"],
            "firecraft:block/ember_fluid_still"
        );
        let bucket_model: serde_json::Value = serde_json::from_str(&get(
            "src/main/resources/assets/firecraft/models/item/ember_bucket.json",
        ))
        .unwrap();
        assert_eq!(
            bucket_model["textures"]["layer0"],
            "firecraft:item/ember_bucket"
        );
        let bucket_png = files
            .get("src/main/resources/assets/firecraft/textures/item/ember_bucket.png")
            .unwrap();
        assert_eq!(
            u32::from_be_bytes([
                bucket_png[16],
                bucket_png[17],
                bucket_png[18],
                bucket_png[19]
            ]),
            16
        );
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        let en = get("src/main/resources/assets/firecraft/lang/en_us.json");
        assert!(fa.contains("block.firecraft.ember_fluid"));
        assert!(fa.contains("fluid_type.firecraft.ember_fluid"));
        assert!(fa.contains("item.firecraft.ember_bucket"));
        assert!(fa.contains("سطل آب اخگر"));
        assert!(en.contains("Ember Fluid Bucket"));
        let apis = get("BLOCKIA-APIS.md");
        assert!(apis.contains("FlowingFluid"));
        assert!(apis.contains("FluidRenderingRegistry"));
        assert_eq!(project_files(&project).unwrap(), files);

        // block_form off omits block assets/classes and redirects legacy block to air.
        let mut no_block = project.clone();
        if let Some(Node::Fluid(f)) = no_block.nodes.get_mut(&crate::fixture::fixed_fluid_uuid()) {
            f.block_form = false;
        }
        let report = crate::validate::validate_project(&no_block);
        assert!(
            report.errors.is_empty(),
            "fluid no_block errors: {:?}",
            report.errors
        );
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.code == "fluid.block_form_off")
        );
        let nb = project_files(&no_block).unwrap();
        assert!(!nb.keys().any(|k| k.contains("ModFluidBlocks")
            || k.contains("EmberFluidBlock")
            || k.contains("ember_fluid.json")));
        let nb_fluid = String::from_utf8(
            nb.get("src/main/java/com/blockia/firecraft/block/EmberFluid.java")
                .unwrap()
                .clone(),
        )
        .unwrap();
        assert!(nb_fluid.contains("return Blocks.AIR.defaultBlockState();"));
        let nb_main = String::from_utf8(
            nb.get("src/main/java/com/blockia/firecraft/FirecraftMod.java")
                .unwrap()
                .clone(),
        )
        .unwrap();
        assert!(nb_main.contains("ModFluids.register();"));
        assert!(!nb_main.contains("ModFluidBlocks.register();"));
    }

    #[test]
    fn command_project_matches_committed_golden_sources() {
        let project = crate::fixture::command_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/command-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing command golden {path}"));
            assert_eq!(&actual, bytes, "command golden drift in {path}");
        }
    }

    #[test]
    fn command_project_generates_brigadier_tree_and_persian_support() {
        let project = crate::fixture::command_project();
        let files = project_files(&project).expect("command files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let commands = get("src/main/java/com/blockia/firecraft/registry/ModCommands.java");
        assert!(commands.contains("public final class ModCommands"));
        assert!(commands.contains("firecraft:ember_cmd|literal:ember_cmd|perm:gamemasters|branches:5|args:8|actions:message,sum,heal_player,give_item,message"));
        assert!(commands.contains("Commands.literal(\"ember_cmd\")"));
        assert!(commands.contains(
            ".requires(Commands.hasPermission(CommandPermissionLevels.LEVEL_GAMEMASTERS))"
        ));
        assert!(commands.contains("Commands.literal(\"greet\")"));
        assert!(commands.contains("Commands.argument(\"count\", StringArgument.word())"));
        assert!(
            commands
                .contains(".suggests(SuggestLiteralString.suggestLiteral(\"ember\", \"spark\"))")
        );
        assert!(
            commands.contains("import net.minecraft.commands.suggestions.SuggestLiteralString;")
        );
        assert!(commands.contains("BlockiaCommandSupport.integer(ctx, \"count\", 1, 9)"));
        assert!(commands.contains(
            "BlockiaCommandSupport.choice(ctx, \"word\", new String[]{\"ember\", \"spark\"})"
        ));
        assert!(commands.contains("BlockiaCommandSupport.player(ctx, \"target\")"));
        assert!(commands.contains("ItemArgument.getItem(ctx, \"stack\")"));
        assert!(commands.contains("BlockPosArgument.getBlockPos(ctx, \"pos\")"));
        assert!(commands.contains("final int result = arg_a + arg_b;"));
        assert!(commands.contains("arg_target.setHealth(arg_target.getMaxHealth());"));
        assert!(commands.contains("BuiltInRegistries.ITEM.getValue(Identifier.fromNamespaceAndPath(\"firecraft\", \"ember_shard\"))"));
        assert!(
            commands.contains("message = message.replace(\"{count}\", String.valueOf(arg_count));")
        );
        assert!(commands.contains("message = message.replace(\"{word}\", arg_word);"));
        assert!(commands.contains("Blockia commands:"));
        let support = get("src/main/java/com/blockia/firecraft/command/BlockiaCommandSupport.java");
        assert!(support.contains("public final class BlockiaCommandSupport"));
        assert!(support.contains("عدد «"));
        assert!(support.contains("یکی از این‌ها رو بنویس"));
        assert!(support.contains("بازیکن «"));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(
            main.contains("import net.fabricmc.fabric.api.command.v2.CommandRegistrationCallback;")
        );
        assert!(main.contains("CommandRegistrationCallback.EVENT.register((dispatcher, registryAccess, environment) -> ModCommands.register(dispatcher));"));
        assert!(main.contains("import com.blockia.firecraft.registry.ModCommands;"));
        let apis = get("BLOCKIA-APIS.md");
        assert!(apis.contains("CommandRegistrationCallback"));
        assert!(apis.contains("CommandPermissionLevels"));
        assert!(apis.contains("StringArgument"));
        assert_eq!(project_files(&project).unwrap(), files);
        // Plain slice stays free of command classes.
        let plain = crate::fixture::slice_project();
        let plain_files = project_files(&plain).unwrap();
        assert!(
            !plain_files
                .keys()
                .any(|k| k.contains("ModCommands") || k.contains("BlockiaCommandSupport"))
        );
    }

    #[test]
    fn advancement_project_matches_committed_golden_sources() {
        let project = crate::fixture::advancement_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/advancement-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual = std::fs::read(&target)
                .unwrap_or_else(|_| panic!("missing advancement golden {path}"));
            assert_eq!(&actual, bytes, "advancement golden drift in {path}");
        }
    }

    #[test]
    fn advancement_project_generates_tree_json_lang_and_probe() {
        let project = crate::fixture::advancement_project();
        let files = project_files(&project).expect("advancement files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let root = get("src/main/resources/data/firecraft/advancement/ember_root.json");
        assert!(root.contains("\"items\": ["));
        assert!(root.contains("\"minecraft:inventory_changed\""));
        assert!(root.contains("\"id\": \"firecraft:ember_shard\""));
        assert!(root.contains("\"experience\": 10"));
        assert!(root.contains("\"firecraft:ember_block_from_shards\""));
        assert!(root.contains("advancements.firecraft.ember_root.title"));
        assert!(!root.contains("\"parent\""));
        let child = get("src/main/resources/data/firecraft/advancement/ember_crafter.json");
        assert!(child.contains("\"parent\": \"firecraft:ember_root\""));
        assert!(child.contains("\"minecraft:recipe_unlocked\""));
        assert!(child.contains("\"frame\": \"goal\""));
        assert!(child.contains("\"experience\": 25"));
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        let en = get("src/main/resources/assets/firecraft/lang/en_us.json");
        assert!(fa.contains("اولین اخگر"));
        assert!(fa.contains("advancements.firecraft.ember_root.description"));
        assert!(en.contains("Ember Builder"));
        let mod_adv = get("src/main/java/com/blockia/firecraft/registry/ModAdvancements.java");
        assert!(mod_adv.contains("Blockia advancements:"));
        assert!(mod_adv.contains(
            "firecraft:ember_root|parent:none|trigger:obtain_item:firecraft:ember_shard|icon:firecraft:ember_shard|frame:task|xp:10|recipes:firecraft:ember_block_from_shards"
        ));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(main.contains("ModAdvancements.log();"));
        let fmj = get("src/main/resources/fabric.mod.json");
        assert!(fmj.contains("com.blockia.firecraft.boot.BlockiaBootProbe"));
        let probe = get("src/main/java/com/blockia/firecraft/boot/BlockiaBootProbe.java");
        assert!(probe.contains("FakePlayer.get(level)"));
        assert!(probe.contains("CriteriaTriggers.INVENTORY_CHANGED.trigger"));
        assert!(probe.contains("CriteriaTriggers.RECIPE_UNLOCKED.trigger"));
        assert!(probe.contains("Blockia advancement "));
        assert_eq!(project_files(&project).unwrap(), files);
        let plain = project_files(&crate::fixture::slice_project()).unwrap();
        assert!(
            !plain
                .keys()
                .any(|k| k.contains("ModAdvancements") || k.contains("advancement/"))
        );
    }

    #[test]
    fn dimension_project_matches_committed_golden_sources() {
        let project = crate::fixture::dimension_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/dimension-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual = std::fs::read(&target)
                .unwrap_or_else(|_| panic!("missing dimension golden {path}"));
            assert_eq!(&actual, bytes, "dimension golden drift in {path}");
        }
    }

    #[test]
    fn dimension_project_generates_type_and_dimension_json() {
        let project = crate::fixture::dimension_project();
        let files = project_files(&project).expect("dimension files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let dim = get("src/main/resources/data/firecraft/dimension/ember_realm.json");
        assert!(dim.contains("\"type\": \"firecraft:ember_realm_type\""));
        assert!(dim.contains("\"type\": \"minecraft:flat\""));
        assert!(dim.contains("\"block\": \"minecraft:grass_block\""));
        let ty = get("src/main/resources/data/firecraft/dimension_type/ember_realm_type.json");
        assert!(ty.contains("\"has_skylight\": true"));
        assert!(ty.contains("\"has_ceiling\": false"));
        assert!(ty.contains("\"minecraft:visual/sky_color\": \"#6a8cff\""));
        assert!(ty.contains("\"minecraft:visual/fog_color\": \"#b0c8ff\""));
        assert!(ty.contains("\"height\": 256"));
        let mod_dim = get("src/main/java/com/blockia/firecraft/registry/ModDimensions.java");
        assert!(mod_dim.contains("Blockia dimensions:"));
        assert!(mod_dim.contains("firecraft:ember_realm|type:firecraft:ember_realm_type|skylight:true|ceiling:false|fixedtime:false|scale:1|minY:0|height:256|logical:256|sky:#6a8cff|fog:#b0c8ff|ambient:#101018|ambientLight:0.20|gen:flat|top:minecraft:grass_block|portal:firecraft:ember_block"));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(main.contains("ModDimensions.log();"));
        assert_eq!(project_files(&project).unwrap(), files);
        let plain = project_files(&crate::fixture::slice_project()).unwrap();
        assert!(
            !plain
                .keys()
                .any(|k| k.contains("ModDimensions") || k.contains("dimension/"))
        );
    }

    #[test]
    fn config_project_matches_committed_golden_sources() {
        let project = crate::fixture::config_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/config-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing config golden {path}"));
            assert_eq!(&actual, bytes, "config golden drift in {path}");
        }
    }

    #[test]
    fn config_project_generates_manager_probe_screen_and_lang() {
        let project = crate::fixture::config_project();
        let files = project_files(&project).expect("config files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let cfg = get("src/main/java/com/blockia/firecraft/config/ModConfig.java");
        assert!(cfg.contains("configPath()"));
        assert!(cfg.contains("\"ember_glow\""));
        assert!(cfg.contains("\"0.5\""));
        assert!(cfg.contains("Blockia config clamped"));
        assert!(cfg.contains("Blockia config:"));
        assert!(cfg.contains("Blockia config wrote defaults"));
        assert!(
            cfg.contains("FabricLoader.getInstance().getConfigDir().resolve(\"firecraft.json\")")
        );
        assert!(cfg.contains("GsonBuilder"));
        let probe = get("src/main/java/com/blockia/firecraft/config/BlockiaConfigProbe.java");
        assert!(probe.contains("blockia_config_probe"));
        assert!(probe.contains("notabool"));
        assert!(probe.contains("clamped values "));
        let screen = get("src/client/java/com/blockia/firecraft/client/ConfigScreen.java");
        assert!(screen.contains("public class ConfigScreen extends Screen"));
        assert!(screen.contains("ModConfig.keys()"));
        assert!(screen.contains("config.firecraft.title"));
        let client = get("src/client/java/com/blockia/firecraft/client/FirecraftClient.java");
        assert!(client.contains("ClientCommandRegistrationCallback.EVENT.register"));
        assert!(client.contains("blockia_config"));
        assert!(client.contains("new ConfigScreen()"));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(main.contains("ModConfig.load();"));
        let fmj = get("src/main/resources/fabric.mod.json");
        assert!(fmj.contains("com.blockia.firecraft.config.BlockiaConfigProbe"));
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        let en = get("src/main/resources/assets/firecraft/lang/en_us.json");
        assert!(fa.contains("config.firecraft.ember_glow.label"));
        assert!(fa.contains("درخشش اخگر"));
        assert!(en.contains("config.firecraft.show_hints.comment"));
        assert_eq!(project_files(&project).unwrap(), files);
        let plain = project_files(&crate::fixture::slice_project()).unwrap();
        assert!(
            !plain
                .keys()
                .any(|k| k.contains("ModConfig") || k.contains("ConfigScreen"))
        );
    }

    #[test]
    fn direct_java_project_matches_committed_golden_sources() {
        let project = crate::fixture::direct_java_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/java-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing java golden {path}"));
            assert_eq!(&actual, bytes, "java golden drift in {path}");
        }
    }

    #[test]
    fn direct_java_project_emits_verbatim_custom_package_file() {
        let project = crate::fixture::direct_java_project();
        let files = project_files(&project).expect("java files");
        let file = project.direct_javas()[0];
        let path = crate::direct_java::export_path(&project, file);
        assert_eq!(
            path,
            "src/main/java/com/blockia/firecraft/custom/EmberHelper.java"
        );
        let source = String::from_utf8(files.get(&path).expect("custom file").clone()).unwrap();
        assert_eq!(source, file.source);
        assert!(source.starts_with("// BLOCKIA-CUSTOM"));
        assert!(source.contains("package com.blockia.firecraft.custom;"));
        let apis = String::from_utf8(files.get("BLOCKIA-APIS.md").unwrap().clone()).unwrap();
        assert!(apis.contains("custom/` package boundary"));
        assert_eq!(project_files(&project).unwrap(), files);
        let plain = project_files(&crate::fixture::slice_project()).unwrap();
        assert!(!plain.keys().any(|k| k.contains("/custom/")));
    }

    #[test]
    fn redstone_project_matches_committed_golden_sources() {
        let project = crate::fixture::redstone_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/redstone-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual =
                std::fs::read(&target).unwrap_or_else(|_| panic!("missing redstone golden {path}"));
            assert_eq!(&actual, bytes, "redstone golden drift in {path}");
        }
    }

    #[test]
    fn redstone_presets_generate_expected_java_and_assets() {
        let project = crate::fixture::redstone_project();
        let files = project_files(&project).expect("redstone files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let lever = get("src/main/java/com/blockia/firecraft/block/EmberLeverBlock.java");
        assert!(lever.contains("extends LeverBlock"));
        assert!(lever.contains("SIGNAL_STRENGTH = 15"));
        assert!(lever.contains("ownSignal"));
        let lamp = get("src/main/java/com/blockia/firecraft/block/EmberLampBlock.java");
        assert!(lamp.contains("extends Block"));
        assert!(lamp.contains("THRESHOLD = 1"));
        assert!(lamp.contains("getBestNeighborSignal"));
        assert!(lamp.contains("BooleanProperty LIT"));
        let button = get("src/main/java/com/blockia/firecraft/block/EmberButtonBlock.java");
        assert!(button.contains("extends ButtonBlock"));
        assert!(button.contains("BlockSetType.DEFAULT_WOOD, 20"));
        let observer = get("src/main/java/com/blockia/firecraft/block/EmberObserverBlock.java");
        assert!(observer.contains("extends ObserverBlock"));
        assert!(observer.contains("DirectionalBlock.FACING"));
        let reg = get("src/main/java/com/blockia/firecraft/registry/ModRedstoneBlocks.java");
        assert!(reg.contains("Blockia redstone:"));
        assert!(reg.contains("pushReaction(PushReaction.PUSH_PULL)"));
        assert!(reg.contains("state.getValue(EmberLampBlock.LIT) ? 15 : 0"));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(main.contains("ModRedstoneBlocks.register();"));
        let items = get("src/main/java/com/blockia/firecraft/registry/ModItems.java");
        assert!(items.contains("BlockItem(ModRedstoneBlocks.EMBER_LEVER"));
        assert!(items.contains("BlockItem(ModRedstoneBlocks.EMBER_LAMP"));
        let lamp_bs: serde_json::Value = serde_json::from_str(&get(
            "src/main/resources/assets/firecraft/blockstates/ember_lamp.json",
        ))
        .unwrap();
        assert!(lamp_bs.pointer("/variants/lit=true").is_some());
        assert!(lamp_bs.pointer("/variants/lit=false").is_some());
        let lever_bs: serde_json::Value = serde_json::from_str(&get(
            "src/main/resources/assets/firecraft/blockstates/ember_lever.json",
        ))
        .unwrap();
        assert_eq!(
            lever_bs
                .pointer("/variants")
                .and_then(|v| v.as_object())
                .map(|m| m.len()),
            Some(24)
        );
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        assert!(fa.contains("block.firecraft.ember_lever"));
        assert!(fa.contains("اهرم اخگر"));
        assert!(
            files.contains_key(
                "src/main/resources/data/firecraft/loot_table/blocks/ember_lamp.json"
            )
        );
        assert!(
            files.contains_key(
                "src/main/resources/assets/firecraft/textures/block/ember_observer.png"
            )
        );
        assert_eq!(project_files(&project).unwrap(), files);
    }

    #[test]
    fn profession_project_matches_committed_golden_sources() {
        let project = crate::fixture::profession_project();
        let files = project_files(&project).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../golden/profession-mod");
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::create_dir_all(root).unwrap();
            for (path, bytes) in &files {
                let target = std::path::Path::new(root).join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(target, bytes).unwrap();
            }
            return;
        }
        for (path, bytes) in &files {
            let target = std::path::Path::new(root).join(path);
            let actual = std::fs::read(&target)
                .unwrap_or_else(|_| panic!("missing profession golden {path}"));
            assert_eq!(&actual, bytes, "profession golden drift in {path}");
        }
    }

    #[test]
    fn profession_trades_generate_expected_data_and_java() {
        let project = crate::fixture::profession_project();
        let files = project_files(&project).expect("profession files");
        let get = |p: &str| String::from_utf8(files.get(p).expect(p).clone()).unwrap();
        let reg = get("src/main/java/com/blockia/firecraft/registry/ModProfessions.java");
        assert!(reg.contains("new VillagerProfession("));
        assert!(reg.contains("Blockia professions:"));
        assert!(reg.contains("blockia_profession_probe"));
        assert!(reg.contains("EMBER_SMITH_LEVEL_1"));
        assert!(reg.contains("VILLAGER_WORK_TOOLSMITH"));
        let main = get("src/main/java/com/blockia/firecraft/FirecraftMod.java");
        assert!(main.contains("ModProfessions.register();"));
        let trade = get(
            "src/main/resources/data/firecraft/villager_trade/ember_smith/1/shards_for_emerald.json",
        );
        assert!(trade.contains("\"wants\""));
        assert!(trade.contains("\"firecraft:ember_shard\""));
        assert!(trade.contains("\"max_uses\""));
        let set = get("src/main/resources/data/firecraft/trade_set/ember_smith/level_1.json");
        assert!(set.contains("#firecraft:ember_smith/level_1"));
        let tag =
            get("src/main/resources/data/firecraft/tags/villager_trade/ember_smith/level_1.json");
        assert!(tag.contains("firecraft:ember_smith/1/shards_for_emerald"));
        let poi = get(
            "src/main/resources/data/minecraft/tags/point_of_interest_type/acquirable_job_site.json",
        );
        assert!(poi.contains("firecraft:ember_smith_workstation"));
        let wandering = get(
            "src/main/resources/data/firecraft/villager_trade/wandering_trader/emerald_for_amber.json",
        );
        assert!(wandering.contains("\"reputation_discount\""));
        let fa = get("src/main/resources/assets/firecraft/lang/fa_ir.json");
        assert!(fa.contains("entity.firecraft.villager.ember_smith"));
        assert!(fa.contains("سازندهٔ اخگر"));
        assert_eq!(project_files(&project).unwrap(), files);
    }
}
