//! Deterministic Fabric 26.4.1 data/asset code generation (stages 07–08).
//! All JSON is built from typed IR structs with sorted keys; no timestamps.

use std::collections::{BTreeMap, BTreeSet};

use crate::ir::{BlockNode, BlockTool, ItemNode, ModProject, Node, ToolTier, registry_path};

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

fn pretty_json(value: &serde_json::Value) -> Vec<u8> {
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

fn blockstate_json(project: &ModProject, block: &BlockNode) -> serde_json::Value {
    let mod_id = &project.meta.mod_id;
    let path = block_path(block);
    serde_json::json!({
        "variants": {
            "": {
                "model": format!("{mod_id}:block/{path}")
            }
        }
    })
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

/// Files for one block: blockstate, block model, block item model, self-drop
/// loot table, and tag JSON files under the 26.x singular data folders.
pub fn block_files(project: &ModProject, block: &BlockNode) -> BTreeMap<String, Vec<u8>> {
    let mod_id = &project.meta.mod_id;
    let path = block_path(block);
    let mut files = BTreeMap::new();
    files.insert(
        format!("assets/{mod_id}/blockstates/{path}.json"),
        pretty_json(&blockstate_json(project, block)),
    );
    files.insert(
        format!("assets/{mod_id}/models/block/{path}.json"),
        pretty_json(&block_model_json(project, block)),
    );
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

/// All block files for the project with merged tags.
pub fn project_block_files(project: &ModProject) -> BTreeMap<String, Vec<u8>> {
    let mut result: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut tags: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for node in project.nodes.values() {
        if let Node::Block(block) = node {
            for tag in effective_block_tags(block) {
                let (path, _) = tag_file_for(&tag, &block.id);
                tags.entry(path).or_default().insert(block.id.clone());
            }
            for (path, bytes) in block_files(project, block) {
                if !path.contains("/tags/") {
                    result.insert(path, bytes);
                }
            }
        }
    }
    for (path, values) in tags {
        let json = serde_json::json!({
            "replace": false,
            "values": values.into_iter().collect::<Vec<_>>()
        });
        result.insert(path, pretty_json(&json));
    }
    result
}

/// Minimal schema check used by tests and pre-export validation: verifies
/// blockstate/model/loot JSON have the expected pinned-version shapes.
pub fn validate_block_files(files: &BTreeMap<String, Vec<u8>>, block: &BlockNode) -> Vec<String> {
    let mut issues = Vec::new();
    let mod_id = block.id.split_once(':').map(|(n, _)| n).unwrap_or("");
    let path = block_path(block);
    let bs_path = format!("assets/{mod_id}/blockstates/{path}.json");
    match files
        .get(&bs_path)
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
    {
        Some(v) => {
            if v.pointer("/variants//model")
                .and_then(|m| m.as_str())
                .is_none()
            {
                issues.push(format!("{bs_path}: missing variants[''].model"));
            }
        }
        None => issues.push(format!("{bs_path}: missing or invalid JSON")),
    }
    let model_path = format!("assets/{mod_id}/models/block/{path}.json");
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::{fixed_block_uuid, fixed_item_uuid, slice_project};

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
        assert!(files.contains_key("data/firecraft/tags/block/custom_tag.json") == false);
    }
}
