//! Stage 36 advancements: trigger validation, parent tree cycle checks,
//! display/lang/reward generation and 26.4.1 advancement JSON.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::{AdvancementFrame, AdvancementNode, AdvancementTriggerKind, ModProject, Node};

fn valid_id(value: &str) -> bool {
    crate::ir::validate_registry_id(value.trim()).is_ok()
}

/// Every item-like registry id the project actually defines.
pub fn project_item_ids(project: &ModProject) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for node in project.nodes.values() {
        match node {
            Node::Item(item) => ids.push(item.id.clone()),
            Node::Block(block) => ids.push(block.id.clone()),
            Node::Machine(machine) => ids.push(machine.id.clone()),
            Node::Redstone(redstone) => ids.push(redstone.id.clone()),
            _ => {}
        }
    }
    for armor in project.armor_sets() {
        for (_, id) in armor.piece_ids() {
            ids.push(id);
        }
    }
    for crop in project.crops() {
        ids.push(crop.seed_item.clone());
    }
    for fluid in project.fluids() {
        ids.push(fluid.bucket_item.clone());
    }
    for egg in project.spawn_egg_item_ids() {
        ids.push(egg);
    }
    // A fluid with block form also gives its block id an item form.
    for fluid in project.fluids() {
        if fluid.block_form {
            ids.push(fluid.id.clone());
        }
    }
    ids.sort();
    ids.dedup();
    ids
}

fn item_exists(project: &ModProject, id: &str) -> bool {
    valid_id(id) && project_item_ids(project).iter().any(|i| i == id)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdvancementIssue {
    pub severity: &'static str,
    pub code: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

fn aissue(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> AdvancementIssue {
    AdvancementIssue {
        severity: "error",
        code,
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

fn awarning(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> AdvancementIssue {
    AdvancementIssue {
        severity: "warning",
        code,
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

fn project_recipe_ids(project: &ModProject) -> Vec<String> {
    let mut ids: Vec<String> = project
        .nodes
        .values()
        .filter_map(|n| match n {
            Node::Recipe(r) => Some(r.id.clone()),
            _ => None,
        })
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

pub fn default_advancement(
    project: &ModProject,
    uuid: String,
    id: String,
    name_fa: String,
    name_en: String,
) -> AdvancementNode {
    let items = project_item_ids(project);
    let default_icon = items.first().cloned().unwrap_or_default();
    let fa = if name_fa.trim().is_empty() {
        "دستاورد تازه".to_string()
    } else {
        name_fa.trim().to_string()
    };
    let en = if name_en.trim().is_empty() {
        "New Advancement".to_string()
    } else {
        name_en.trim().to_string()
    };
    AdvancementNode {
        uuid,
        id,
        description_fa: format!("{fa} رو کامل کن."),
        description_en: format!("Complete {en}."),
        name_fa: fa,
        name_en: en,
        icon: default_icon.clone(),
        frame: AdvancementFrame::Task,
        parent: None,
        trigger_kind: AdvancementTriggerKind::ObtainItem,
        trigger_target: default_icon,
        reward_xp: 10,
        reward_recipes: vec![],
    }
}

fn parent_label(parent: Option<&str>) -> String {
    match parent.map(str::trim).filter(|p| !p.is_empty()) {
        Some(p) => p.to_string(),
        None => "none".to_string(),
    }
}

/// Parent chain walk; returns (depth, cycle_detected, missing_parent).
fn walk_parents(project: &ModProject, node: &AdvancementNode) -> (u32, bool, bool) {
    let mut depth = 0u32;
    let mut seen: Vec<String> = vec![node.id.clone()];
    let mut current = node.parent.clone();
    while let Some(parent) = current
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
    {
        if seen.iter().any(|s| s == &parent) {
            return (depth, true, false);
        }
        seen.push(parent.clone());
        depth += 1;
        match project.advancement_by_id(&parent) {
            Some(parent_node) => current = parent_node.parent.clone(),
            None => return (depth, false, true),
        }
    }
    (depth, false, false)
}

fn vanilla_ref(value: &str) -> bool {
    let v = value.trim();
    let bare = v.strip_prefix('#').unwrap_or(v);
    bare.starts_with("minecraft:") && crate::ir::validate_registry_id(bare).is_ok()
}

pub fn advancement_issues(project: &ModProject, node: &AdvancementNode) -> Vec<AdvancementIssue> {
    let mut out = Vec::new();
    if node.name_fa.trim().is_empty() && node.name_en.trim().is_empty() {
        out.push(aissue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای دستاورد بنویس.",
            "advancement name fa/en both empty",
        ));
    }
    if !valid_id(&node.id) {
        out.push(aissue(
            "advancement.bad_id",
            "id",
            "شناسهٔ دستاورد باید شبیه «اسم‌مود:اسم_دستاورد» باشه.",
            format!("invalid advancement id {:?}", node.id),
        ));
    } else if project
        .advancements()
        .into_iter()
        .any(|other| other.uuid != node.uuid && other.id == node.id)
    {
        out.push(aissue(
            "advancement.id_conflict",
            "id",
            format!(
                "دستاورد دیگه‌ای با شناسهٔ «{}» داری؛ یه اسم دیگه انتخاب کن.",
                node.id
            ),
            format!("duplicate advancement id {}", node.id),
        ));
    }
    if !item_exists(project, node.icon.trim()) && !vanilla_ref(&node.icon) {
        out.push(aissue(
            "reference.advancement_icon",
            "icon",
            format!(
                "آیکون «{}» پیدا نشد؛ باید شناسهٔ یه آیتم یا بلوکی باشه که توی پروژه ساختی.",
                node.icon.trim()
            ),
            format!("advancement icon {:?} missing", node.icon),
        ));
    }
    let target = node.trigger_target.trim();
    match node.trigger_kind {
        AdvancementTriggerKind::ObtainItem => {
            if !item_exists(project, target) && !vanilla_ref(target) {
                out.push(aissue(
                    "reference.advancement_item",
                    "triggerTarget",
                    format!(
                        "آیتم «{target}» برای شرط دستاورد پیدا نشد؛ باید توی پروژه ساخته شده باشه."
                    ),
                    format!("advancement obtain_item target {target:?} missing"),
                ));
            }
        }
        AdvancementTriggerKind::KillMob => {
            if project.mobs().iter().all(|m| m.id != target) && !vanilla_ref(target) {
                out.push(aissue(
                    "reference.advancement_mob",
                    "triggerTarget",
                    format!("موجود «{target}» برای شرط کشتن پیدا نشد؛ اول توی پروژه بسازش."),
                    format!("advancement kill_mob target {target:?} missing"),
                ));
            }
        }
        AdvancementTriggerKind::EnterBiome => {
            if project.biomes().iter().all(|b| b.id != target) && !vanilla_ref(target) {
                out.push(aissue(
                    "reference.advancement_biome",
                    "triggerTarget",
                    format!("زیست‌بوم «{target}» برای شرط ورود پیدا نشد؛ اول توی پروژه بسازش."),
                    format!("advancement enter_biome target {target:?} missing"),
                ));
            }
        }
        AdvancementTriggerKind::CraftRecipe => {
            if !project_recipe_ids(project).iter().any(|r| r == target) && !vanilla_ref(target) {
                out.push(aissue(
                    "reference.advancement_recipe",
                    "triggerTarget",
                    format!("دستور ساخت «{target}» برای شرط ساخت پیدا نشد؛ اول توی پروژه بسازش."),
                    format!("advancement craft_recipe target {target:?} missing"),
                ));
            }
        }
    }
    if let Some(parent) = node
        .parent
        .as_deref()
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        if parent == node.id {
            out.push(aissue(
                "advancement.parent_cycle",
                "parent",
                "یه دستاورد نمی‌تونه والد خودش باشه؛ یه دستاورد دیگه یا «بدون والد» انتخاب کن.",
                "advancement parent points to itself",
            ));
        } else if project.advancement_by_id(parent).is_none() {
            out.push(aissue(
                "reference.advancement_parent",
                "parent",
                format!(
                    "دستاورد والد «{parent}» پیدا نشد؛ یا توی پروژه بسازش یا «بدون والد» بذار."
                ),
                format!("advancement parent {parent:?} missing"),
            ));
        } else {
            let (_, cycle, _) = walk_parents(project, node);
            if cycle {
                out.push(aissue(
                    "advancement.parent_cycle",
                    "parent",
                    "زنجیرهٔ والد دستاوردها حلقه شده؛ یه والد دیگه انتخاب کن تا چرخه درست نشه.",
                    "advancement parent chain cycle",
                ));
            }
        }
    }
    if node.reward_xp > 10_000 {
        out.push(aissue(
            "numeric.advancement_reward_xp",
            "rewardXp",
            "تجربهٔ جایزه دستاورد باید بین ۰ تا ۱۰۰۰۰ باشه.",
            format!("advancement reward xp {} > 10000", node.reward_xp),
        ));
    }
    let mut seen_recipes: Vec<String> = Vec::new();
    for (idx, recipe) in node.reward_recipes.iter().enumerate() {
        let recipe = recipe.trim();
        if !project_recipe_ids(project).iter().any(|r| r == recipe) && !vanilla_ref(recipe) {
            out.push(aissue(
                "reference.advancement_reward_recipe",
                format!("rewardRecipes[{idx}]"),
                format!("دستور ساخت «{recipe}» توی جایزه‌ها پیدا نشد؛ اول توی پروژه بسازش."),
                format!("advancement reward recipe {recipe:?} missing"),
            ));
        } else if seen_recipes.iter().any(|r| r == recipe) {
            out.push(aissue(
                "advancement.duplicate_reward_recipe",
                format!("rewardRecipes[{idx}]"),
                format!("دستور ساخت «{recipe}» دو بار توی جایزه‌ها تکرار شده."),
                format!("duplicate advancement reward recipe {recipe}"),
            ));
        } else {
            seen_recipes.push(recipe.to_string());
        }
    }
    if node.description_fa.trim().is_empty() && node.description_en.trim().is_empty() {
        out.push(awarning(
            "advancement.description_missing",
            "descriptionFa",
            "توضیح دستاورد خالیه؛ بازی همون اسم دستاورد رو زیر عنوان نشون می‌ده.",
            "advancement description fa/en both empty",
        ));
    }
    out
}

pub fn advancement_summary(node: &AdvancementNode) -> String {
    format!(
        "{}|parent:{}|trigger:{}:{}|icon:{}|frame:{}|xp:{}|recipes:{}",
        node.id,
        parent_label(node.parent.as_deref()),
        node.trigger_kind.as_str(),
        node.trigger_target.trim(),
        node.icon.trim(),
        node.frame.as_str(),
        node.reward_xp,
        node.reward_recipes.join(",")
    )
}

pub fn trigger_label_fa(node: &AdvancementNode) -> String {
    let target = node.trigger_target.trim();
    match node.trigger_kind {
        AdvancementTriggerKind::ObtainItem => format!("آیتم «{target}» رو به دست بیار"),
        AdvancementTriggerKind::KillMob => format!("موجود «{target}» رو شکست بده"),
        AdvancementTriggerKind::EnterBiome => format!("وارد زیست‌بوم «{target}» بشو"),
        AdvancementTriggerKind::CraftRecipe => format!("دستور ساخت «{target}» رو باز کن"),
    }
}

pub fn frame_label_fa(frame: AdvancementFrame) -> &'static str {
    match frame {
        AdvancementFrame::Task => "کار معمولی",
        AdvancementFrame::Goal => "هدف",
        AdvancementFrame::Challenge => "چالش",
    }
}

pub fn advancement_title_key(project: &ModProject, node: &AdvancementNode) -> String {
    let path = crate::ir::registry_path(&node.id).unwrap_or(node.id.as_str());
    format!("advancements.{}.{}.title", project.meta.mod_id, path)
}

pub fn advancement_description_key(project: &ModProject, node: &AdvancementNode) -> String {
    let path = crate::ir::registry_path(&node.id).unwrap_or(node.id.as_str());
    format!("advancements.{}.{}.description", project.meta.mod_id, path)
}

/// Deterministic 26.4.1 advancement JSON value.
pub fn advancement_json_value(project: &ModProject, node: &AdvancementNode) -> serde_json::Value {
    let target = node.trigger_target.trim();
    let (criterion_key, criterion) = match node.trigger_kind {
        AdvancementTriggerKind::ObtainItem => (
            "obtain_item",
            serde_json::json!({
                "trigger": "minecraft:inventory_changed",
                "conditions": {
                    "items": [
                        { "items": target }
                    ]
                }
            }),
        ),
        AdvancementTriggerKind::KillMob => (
            "kill_mob",
            serde_json::json!({
                "trigger": "minecraft:player_killed_entity",
                "conditions": {
                    "entity": {
                        "type": "minecraft:entity_properties",
                        "entity": "this",
                        "predicate": {
                            "minecraft:entity_type": target
                        }
                    }
                }
            }),
        ),
        AdvancementTriggerKind::EnterBiome => (
            "enter_biome",
            serde_json::json!({
                "trigger": "minecraft:location",
                "conditions": {
                    "player": {
                        "type": "minecraft:entity_properties",
                        "entity": "this",
                        "predicate": {
                            "minecraft:location": {
                                "biomes": target
                            }
                        }
                    }
                }
            }),
        ),
        AdvancementTriggerKind::CraftRecipe => (
            "craft_recipe",
            serde_json::json!({
                "trigger": "minecraft:recipe_unlocked",
                "conditions": {
                    "recipes": target
                }
            }),
        ),
    };
    let mut display = serde_json::Map::new();
    display.insert("icon".into(), serde_json::json!({ "id": node.icon.trim() }));
    display.insert(
        "title".into(),
        serde_json::json!({ "translate": advancement_title_key(project, node) }),
    );
    display.insert(
        "description".into(),
        serde_json::json!({ "translate": advancement_description_key(project, node) }),
    );
    if node.frame != AdvancementFrame::Task {
        display.insert("frame".into(), serde_json::json!(node.frame.as_str()));
    }
    let parent_value = node
        .parent
        .as_deref()
        .map(str::trim)
        .filter(|p| !p.is_empty());
    if parent_value.is_none() {
        // Visible root advancements must declare a background in 26.4.1.
        display.insert(
            "background".into(),
            serde_json::json!("minecraft:gui/advancements/backgrounds/stone"),
        );
    }
    let mut obj = serde_json::Map::new();
    if let Some(parent) = parent_value {
        obj.insert("parent".into(), serde_json::json!(parent));
    }
    obj.insert("display".into(), serde_json::Value::Object(display));
    obj.insert(
        "criteria".into(),
        serde_json::json!({ criterion_key: criterion }),
    );
    obj.insert("requirements".into(), serde_json::json!([[criterion_key]]));
    let mut rewards = serde_json::Map::new();
    if node.reward_xp > 0 {
        rewards.insert("experience".into(), serde_json::json!(node.reward_xp));
    }
    if !node.reward_recipes.is_empty() {
        rewards.insert(
            "recipes".into(),
            serde_json::json!(
                node.reward_recipes
                    .iter()
                    .map(|r| r.trim().to_string())
                    .collect::<Vec<_>>()
            ),
        );
    }
    if !rewards.is_empty() {
        obj.insert("rewards".into(), serde_json::Value::Object(rewards));
    }
    serde_json::Value::Object(obj)
}

pub fn advancement_json_pretty(project: &ModProject, node: &AdvancementNode) -> String {
    let mut s = serde_json::to_string_pretty(&advancement_json_value(project, node))
        .unwrap_or_else(|_| "{}".to_string());
    s.push('\n');
    s
}

pub fn advancement_lang_entries(
    project: &ModProject,
    node: &AdvancementNode,
) -> Vec<(String, String, String)> {
    let title_fa = if node.name_fa.trim().is_empty() {
        node.name_en.trim().to_string()
    } else {
        node.name_fa.trim().to_string()
    };
    let title_en = if node.name_en.trim().is_empty() {
        node.name_fa.trim().to_string()
    } else {
        node.name_en.trim().to_string()
    };
    let desc_fa = if node.description_fa.trim().is_empty() {
        if node.description_en.trim().is_empty() {
            title_fa.clone()
        } else {
            node.description_en.trim().to_string()
        }
    } else {
        node.description_fa.trim().to_string()
    };
    let desc_en = if node.description_en.trim().is_empty() {
        if node.description_fa.trim().is_empty() {
            title_en.clone()
        } else {
            node.description_fa.trim().to_string()
        }
    } else {
        node.description_en.trim().to_string()
    };
    vec![
        (advancement_title_key(project, node), title_fa, title_en),
        (advancement_description_key(project, node), desc_fa, desc_en),
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct AdvancementPreview {
    pub trigger_label_fa: String,
    pub parent_label_fa: String,
    pub frame_label_fa: String,
    pub icon_label_fa: String,
    pub rewards_label_fa: String,
    pub tree_depth: u32,
    pub summary: String,
    pub json_preview: String,
    pub title_key: String,
    pub description_key: String,
}

pub fn advancement_preview(project: &ModProject, node: &AdvancementNode) -> AdvancementPreview {
    let (depth, _, _) = walk_parents(project, node);
    let parent_label_fa = match node
        .parent
        .as_deref()
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        Some(parent) => format!("والد: {parent}"),
        None => "دستاورد ریشه (بدون والد)".to_string(),
    };
    let mut reward_parts: Vec<String> = Vec::new();
    if node.reward_xp > 0 {
        reward_parts.push(format!("{} تجربه", node.reward_xp));
    }
    if !node.reward_recipes.is_empty() {
        reward_parts.push(format!(
            "باز کردن {} دستور ساخت: {}",
            node.reward_recipes.len(),
            node.reward_recipes.join("، ")
        ));
    }
    let rewards_label_fa = if reward_parts.is_empty() {
        "بدون جایزه".to_string()
    } else {
        reward_parts.join(" + ")
    };
    AdvancementPreview {
        trigger_label_fa: trigger_label_fa(node),
        parent_label_fa,
        frame_label_fa: frame_label_fa(node.frame).to_string(),
        icon_label_fa: format!("آیکون: {}", node.icon.trim()),
        rewards_label_fa,
        tree_depth: depth,
        summary: advancement_summary(node),
        json_preview: advancement_json_pretty(project, node),
        title_key: advancement_title_key(project, node),
        description_key: advancement_description_key(project, node),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advancement_fixture_is_clean_and_preview_has_json_and_tree() {
        let project = crate::fixture::advancement_project();
        let advances = project.advancements();
        assert_eq!(advances.len(), 2);
        for node in &advances {
            let issues = advancement_issues(&project, node);
            assert!(issues.is_empty(), "advancement issues: {issues:?}");
        }
        let root = project.advancement_by_id("firecraft:ember_root").unwrap();
        assert_eq!(root.parent, None);
        assert_eq!(root.icon, "firecraft:ember_shard");
        assert_eq!(root.trigger_kind, AdvancementTriggerKind::ObtainItem);
        assert_eq!(root.reward_xp, 10);
        assert_eq!(
            root.reward_recipes,
            vec!["firecraft:ember_block_from_shards"]
        );
        let preview = advancement_preview(&project, root);
        assert_eq!(preview.tree_depth, 0);
        assert!(preview.trigger_label_fa.contains("firecraft:ember_shard"));
        assert!(preview.parent_label_fa.contains("ریشه"));
        assert!(preview.rewards_label_fa.contains("10 تجربه"));
        assert!(preview.rewards_label_fa.contains("ember_block_from_shards"));
        assert!(
            preview
                .json_preview
                .contains("\"trigger\": \"minecraft:inventory_changed\"")
        );
        assert!(preview.json_preview.contains("\"items\": ["));
        assert!(preview.title_key.ends_with(".title"));
        let child = project
            .advancement_by_id("firecraft:ember_crafter")
            .unwrap();
        let cprev = advancement_preview(&project, child);
        assert_eq!(cprev.tree_depth, 1);
        assert!(cprev.parent_label_fa.contains("firecraft:ember_root"));
        assert!(
            cprev
                .json_preview
                .contains("\"parent\": \"firecraft:ember_root\"")
        );
        assert!(
            cprev
                .json_preview
                .contains("\"trigger\": \"minecraft:recipe_unlocked\"")
        );
        assert!(cprev.json_preview.contains("\"frame\": \"goal\""));
        assert_eq!(
            advancement_summary(root),
            "firecraft:ember_root|parent:none|trigger:obtain_item:firecraft:ember_shard|icon:firecraft:ember_shard|frame:task|xp:10|recipes:firecraft:ember_block_from_shards"
        );
    }

    #[test]
    fn advancement_issues_catch_cycles_references_and_ranges() {
        let base = crate::fixture::advancement_project();
        let mut project = base.clone();
        let mut root = project
            .advancement_by_id("firecraft:ember_root")
            .unwrap()
            .clone();
        root.icon = "firecraft:nope".to_string();
        root.trigger_target = "firecraft:nope".to_string();
        root.reward_xp = 20_000;
        root.reward_recipes = vec![
            "firecraft:ember_block_from_shards".to_string(),
            "firecraft:ember_block_from_shards".to_string(),
            "firecraft:nope_recipe".to_string(),
        ];
        root.description_fa.clear();
        root.description_en.clear();
        project
            .nodes
            .insert(root.uuid.clone(), Node::Advancement(root.clone()));
        let issues = advancement_issues(&project, &root);
        let has = |code: &str| issues.iter().any(|i| i.code == code);
        assert!(has("reference.advancement_icon"));
        assert!(has("reference.advancement_item"));
        assert!(has("numeric.advancement_reward_xp"));
        assert!(has("reference.advancement_reward_recipe"));
        assert!(has("advancement.duplicate_reward_recipe"));
        assert!(has("advancement.description_missing"));

        // Self parent and two-node cycle are rejected.
        root.parent = Some(root.id.clone());
        let issues = advancement_issues(&project, &root);
        assert!(issues.iter().any(|i| i.code == "advancement.parent_cycle"));
        let mut child = project
            .advancement_by_id("firecraft:ember_crafter")
            .unwrap()
            .clone();
        root.parent = Some(child.id.clone());
        child.parent = Some(root.id.clone());
        project
            .nodes
            .insert(root.uuid.clone(), Node::Advancement(root.clone()));
        project
            .nodes
            .insert(child.uuid.clone(), Node::Advancement(child.clone()));
        let issues = advancement_issues(&project, &child);
        assert!(issues.iter().any(|i| i.code == "advancement.parent_cycle"));
        // Missing parent.
        child.parent = Some("firecraft:missing".to_string());
        let issues = advancement_issues(&project, &child);
        assert!(
            issues
                .iter()
                .any(|i| i.code == "reference.advancement_parent")
        );

        // Trigger references for mob/biome/recipe.
        let mob_project = crate::fixture::mob_project();
        let mut mob_adv = default_advancement(
            &mob_project,
            "adv-mob".to_string(),
            "firecraft:kill_test".to_string(),
            "شکارچی".to_string(),
            "Hunter".to_string(),
        );
        mob_adv.icon = "firecraft:ember_shard".to_string();
        mob_adv.trigger_kind = AdvancementTriggerKind::KillMob;
        mob_adv.trigger_target = "firecraft:no_mob".to_string();
        let issues = advancement_issues(&mob_project, &mob_adv);
        assert!(issues.iter().any(|i| i.code == "reference.advancement_mob"));
        let biome_project = crate::fixture::biome_project();
        mob_adv.trigger_kind = AdvancementTriggerKind::EnterBiome;
        mob_adv.trigger_target = "firecraft:no_biome".to_string();
        let issues = advancement_issues(&biome_project, &mob_adv);
        assert!(
            issues
                .iter()
                .any(|i| i.code == "reference.advancement_biome")
        );
        mob_adv.trigger_kind = AdvancementTriggerKind::CraftRecipe;
        mob_adv.trigger_target = "firecraft:no_recipe".to_string();
        let issues = advancement_issues(&base, &mob_adv);
        assert!(
            issues
                .iter()
                .any(|i| i.code == "reference.advancement_recipe")
        );
    }
}
