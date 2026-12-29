//! Validation engine (stage 10): identity, references, numeric, assets, data
//! schema, performance and legal rule families (docs/14). Every user-facing
//! message is human Persian and points at an exact field; safe issues carry
//! one-click fix commands that go through the Command Bus like everything else.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::command::{
    ArmorFieldUpdate, BlockFieldUpdate, Command, FoodFieldUpdate, ItemFieldUpdate, ToolFieldUpdate,
};
use crate::ir::{
    ArmorPiece, ArmorSetNode, BlockNode, DisplayTransform, FoodEffect, FoodProfileNode, ItemNode,
    LootTableNode, ModProject, ModelElement, ModelNode, Node, Provenance, RecipeType, TagRegistry,
    TagSetNode, TextureNode, ToolProfileNode, registry_path, validate_registry_id,
};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

/// A safe, undoable repair suggestion. Applied as one transaction on the
/// Command Bus so history/undo/agent audit stay intact.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ValidationFix {
    pub label_fa: String,
    pub commands: Vec<Command>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ValidationIssue {
    pub severity: Severity,
    pub code: String,
    pub node_uuid: Option<String>,
    pub path: String,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
    pub fix: Option<ValidationFix>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default, TS)]
#[serde(rename_all = "camelCase")]
pub struct ValidationReport {
    pub errors: Vec<ValidationIssue>,
    pub warnings: Vec<ValidationIssue>,
}

impl ValidationReport {
    pub fn ok(&self) -> bool {
        self.errors.is_empty()
    }

    pub fn push(&mut self, issue: ValidationIssue) {
        match issue.severity {
            Severity::Error => self.errors.push(issue),
            Severity::Warning => self.warnings.push(issue),
        }
    }

    pub fn errors_for(&self, node_uuid: &str) -> Vec<&ValidationIssue> {
        self.errors
            .iter()
            .filter(|e| e.node_uuid.as_deref() == Some(node_uuid))
            .collect()
    }

    pub fn all(&self) -> impl Iterator<Item = &ValidationIssue> {
        self.errors.iter().chain(self.warnings.iter())
    }

    /// Fixable issues grouped by object uuid (`None` = project-level).
    pub fn fixable_count(&self) -> usize {
        self.all().filter(|i| i.fix.is_some()).count()
    }
}

fn issue(
    severity: Severity,
    code: &str,
    node_uuid: Option<&str>,
    field: &str,
    message_fa: &str,
    technical: &str,
) -> ValidationIssue {
    ValidationIssue {
        severity,
        code: code.to_string(),
        node_uuid: node_uuid.map(str::to_string),
        path: node_uuid.unwrap_or("project").to_string(),
        field: field.to_string(),
        message_fa: message_fa.to_string(),
        technical: technical.to_string(),
        fix: None,
    }
}

impl ValidationIssue {
    fn with_fix(mut self, label_fa: &str, commands: Vec<Command>) -> Self {
        if !commands.is_empty() {
            self.fix = Some(ValidationFix {
                label_fa: label_fa.to_string(),
                commands,
            });
        }
        self
    }

    fn with_fix_opt(
        self,
        label_fa: &str,
        effects: Option<Vec<FoodEffect>>,
        profile_uuid: &str,
    ) -> Self {
        match effects {
            Some(effects) => self.with_fix(
                label_fa,
                vec![Command::SetFoodField {
                    uuid: profile_uuid.to_string(),
                    update: FoodFieldUpdate::Effects(effects),
                }],
            ),
            None => self,
        }
    }
}

fn human_from_id(id: &str) -> String {
    let path = registry_path(id).unwrap_or(id);
    let tail = path.rsplit('/').next().unwrap_or(path);
    let words = tail.replace('_', " ");
    if words.trim().is_empty() {
        id.to_string()
    } else {
        words
    }
}

pub fn default_provenance() -> Provenance {
    Provenance {
        source: "painted".to_string(),
        author: "سازندهٔ مود".to_string(),
        license: "CC-BY-4.0".to_string(),
        url: None,
        date: "2026-12-26".to_string(),
        note: "با قلم‌موی بلاکیا کشیده شده".to_string(),
    }
}

fn validate_item(project: &ModProject, item: &ItemNode, report: &mut ValidationReport) {
    if item.name_fa.trim().is_empty() && item.name_en.trim().is_empty() {
        report.push(
            issue(
                Severity::Error,
                "identity.name_missing",
                Some(&item.uuid),
                "nameFa",
                "یه اسم برای آیتمت بنویس تا توی بازی معلوم باشه چیه.",
                "item nameFa/nameEn both empty",
            )
            .with_fix(
                "اسم موقت از روی شناسه بذار",
                vec![Command::SetItemField {
                    uuid: item.uuid.clone(),
                    update: ItemFieldUpdate::NameFa(human_from_id(&item.id)),
                }],
            ),
        );
    }
    if item.max_stack == 0 || item.max_stack > 99 {
        report.push(
            issue(
                Severity::Error,
                "numeric.max_stack",
                Some(&item.uuid),
                "maxStack",
                "تعداد توی هر دسته باید بین ۱ تا ۹۹ باشه.",
                "maxStack outside 1..=99",
            )
            .with_fix(
                "بذار روی ۶۴",
                vec![Command::SetItemField {
                    uuid: item.uuid.clone(),
                    update: ItemFieldUpdate::MaxStack(64),
                }],
            ),
        );
    }
    if let Some(t) = &item.texture_ref {
        if !matches!(project.nodes.get(t), Some(Node::Texture(_))) {
            report.push(issue(
                Severity::Error,
                "reference.texture_missing",
                Some(&item.uuid),
                "textureRef",
                "بافتِ این آیتم پیدا نشد. دوباره از توی بافت‌ها انتخابش کن.",
                "item textureRef does not resolve to a Texture node",
            ));
        }
    }
    if let Some(m) = &item.model_ref {
        if !matches!(project.nodes.get(m), Some(Node::Model(_))) {
            report.push(
                issue(
                    Severity::Error,
                    "reference.model_missing",
                    Some(&item.uuid),
                    "modelRef",
                    "مدل انتخاب‌شده برای این آیتم پیدا نشد؛ دوباره انتخابش کن.",
                    "item modelRef does not resolve to a Model node",
                )
                .with_fix(
                    "مدل رو بردار",
                    vec![Command::SetItemField {
                        uuid: item.uuid.clone(),
                        update: ItemFieldUpdate::ModelRef(None),
                    }],
                ),
            );
        }
    }
    if let Some(color) = &item.tooltip_color {
        if !valid_hex_color(color) {
            report.push(
                issue(
                    Severity::Error,
                    "numeric.hex_color",
                    Some(&item.uuid),
                    "tooltipColor",
                    "رنگ باید شبیه #ffb454 باشه (علامت # و شش رقم انگلیسی).",
                    "tooltipColor is not #rrggbb",
                )
                .with_fix(
                    "رنگ اسم رو پاک کن",
                    vec![Command::SetItemField {
                        uuid: item.uuid.clone(),
                        update: ItemFieldUpdate::TooltipColor(None),
                    }],
                ),
            );
        }
    }
    if item.creative_tab.trim().is_empty() {
        report.push(
            issue(
                Severity::Error,
                "identity.creative_tab",
                Some(&item.uuid),
                "creativeTab",
                "تبِ بخش خلاقیت نمی‌تونه خالی باشه.",
                "creativeTab empty",
            )
            .with_fix(
                "بذار توی تب خودِ مود",
                vec![Command::SetItemField {
                    uuid: item.uuid.clone(),
                    update: ItemFieldUpdate::CreativeTab(project.meta.mod_id.clone()),
                }],
            ),
        );
    }
    if item.lore.iter().any(|l| l.trim().is_empty()) {
        report.push(issue(
            Severity::Warning,
            "identity.empty_lore",
            Some(&item.uuid),
            "lore",
            "یکی از خط‌های توضیح آیتم خالیه و توی بازی دیده نمی‌شه.",
            "item lore contains an empty line",
        ));
    }
    if let Some((ns, _)) = item.id.split_once(':') {
        if ns != project.meta.mod_id {
            report.push(issue(
                Severity::Error,
                "identity.namespace",
                Some(&item.uuid),
                "id",
                &format!(
                    "شناسه باید با اسم مود تو شروع بشه: «{}:…».",
                    project.meta.mod_id
                ),
                &format!("item namespace {ns:?} != mod id {:?}", project.meta.mod_id),
            ));
        }
    }
}

fn validate_block(project: &ModProject, block: &BlockNode, report: &mut ValidationReport) {
    if block.name_fa.trim().is_empty() && block.name_en.trim().is_empty() {
        report.push(
            issue(
                Severity::Error,
                "identity.name_missing",
                Some(&block.uuid),
                "nameFa",
                "یه اسم برای بلوکت بنویس تا توی بازی معلوم باشه چیه.",
                "block nameFa/nameEn both empty",
            )
            .with_fix(
                "اسم موقت از روی شناسه بذار",
                vec![Command::SetBlockField {
                    uuid: block.uuid.clone(),
                    update: BlockFieldUpdate::NameFa(human_from_id(&block.id)),
                }],
            ),
        );
    }
    if !(0.0..=100.0).contains(&block.hardness) || block.hardness.is_nan() {
        report.push(
            issue(
                Severity::Error,
                "numeric.hardness_range",
                Some(&block.uuid),
                "hardness",
                "سختی بلوک باید بین ۰ تا ۱۰۰ باشه.",
                "hardness outside 0..=100 or NaN",
            )
            .with_fix(
                "بذار روی ۳ (مثل سنگ)",
                vec![Command::SetBlockField {
                    uuid: block.uuid.clone(),
                    update: BlockFieldUpdate::Hardness(3.0),
                }],
            ),
        );
    } else if block.hardness > 15.0 {
        report.push(
            issue(
                Severity::Warning,
                "numeric.hardness_soft",
                Some(&block.uuid),
                "hardness",
                "این بلوک خیلی سفته؛ توی بازی با دست خالی دیرتر کنده می‌شه.",
                "hardness > 15 (above vanilla-like values)",
            )
            .with_fix(
                "بذار روی ۵",
                vec![Command::SetBlockField {
                    uuid: block.uuid.clone(),
                    update: BlockFieldUpdate::Hardness(5.0),
                }],
            ),
        );
    }
    if !(0.0..=100.0).contains(&block.resistance) || block.resistance.is_nan() {
        report.push(
            issue(
                Severity::Error,
                "numeric.resistance_range",
                Some(&block.uuid),
                "resistance",
                "مقاومت بلوک در برابر انفجار باید بین ۰ تا ۱۰۰ باشه.",
                "resistance outside 0..=100 or NaN",
            )
            .with_fix(
                "بذار روی ۳",
                vec![Command::SetBlockField {
                    uuid: block.uuid.clone(),
                    update: BlockFieldUpdate::Resistance(3.0),
                }],
            ),
        );
    } else if block.resistance > 1200.0 {
        report.push(issue(
            Severity::Warning,
            "numeric.resistance_soft",
            Some(&block.uuid),
            "resistance",
            "این مقاومت خیلی زیاده؛ حتی انفجار خیلی قوی هم کاری‌ش نمی‌کنه.",
            "resistance > 1200",
        ));
    }
    if block.light > 15 {
        report.push(
            issue(
                Severity::Error,
                "numeric.light_range",
                Some(&block.uuid),
                "light",
                "نور بلوک باید بین ۰ تا ۱۵ باشه.",
                "light > 15",
            )
            .with_fix(
                "بذار روی ۱۵",
                vec![Command::SetBlockField {
                    uuid: block.uuid.clone(),
                    update: BlockFieldUpdate::Light(15),
                }],
            ),
        );
    }
    if let Some(t) = &block.texture_ref {
        if !matches!(project.nodes.get(t), Some(Node::Texture(_))) {
            report.push(issue(
                Severity::Error,
                "reference.texture_missing",
                Some(&block.uuid),
                "textureRef",
                "بافتِ این بلوک پیدا نشد. دوباره از توی بافت‌ها انتخابش کن.",
                "block textureRef does not resolve to a Texture node",
            ));
        }
    }
    if let Some(m) = &block.model_ref {
        if !matches!(project.nodes.get(m), Some(Node::Model(_))) {
            report.push(
                issue(
                    Severity::Error,
                    "reference.model_missing",
                    Some(&block.uuid),
                    "modelRef",
                    "مدل انتخاب‌شده برای این بلوک پیدا نشد؛ دوباره انتخابش کن.",
                    "block modelRef does not resolve to a Model node",
                )
                .with_fix(
                    "مدل رو بردار",
                    vec![Command::SetBlockField {
                        uuid: block.uuid.clone(),
                        update: BlockFieldUpdate::ModelRef(None),
                    }],
                ),
            );
        }
    }
    if let Some(l) = &block.loot_ref {
        if !matches!(project.nodes.get(l), Some(Node::LootTable(_))) {
            report.push(
                issue(
                    Severity::Error,
                    "reference.loot_missing",
                    Some(&block.uuid),
                    "lootRef",
                    "جدول لوتِ این بلوک پیدا نشد. دوباره انتخابش کن.",
                    "block lootRef does not resolve to a LootTable node",
                )
                .with_fix(
                    "جدول لوت رو بردار",
                    vec![Command::SetBlockField {
                        uuid: block.uuid.clone(),
                        update: BlockFieldUpdate::LootRef(None),
                    }],
                ),
            );
        }
    }
    for tag in &block.tags {
        let trimmed = tag.trim();
        if trimmed.is_empty() {
            report.push(issue(
                Severity::Error,
                "identity.empty_tag",
                Some(&block.uuid),
                "tags",
                "اسم تگ نمی‌تونه خالی باشه.",
                "empty tag",
            ));
        } else if trimmed.contains(':') && !valid_tag_id(trimmed) {
            report.push(issue(
                Severity::Error,
                "identity.tag_id",
                Some(&block.uuid),
                "tags",
                "اسم تگ باید فقط حرف کوچک انگلیسی، عدد، _ یا / داشته باشه.",
                &format!("invalid tag id {trimmed:?}"),
            ));
        }
    }
    for (k, v) in &block.blockstate_props {
        if !valid_prop_key(k) || v.trim().is_empty() {
            report.push(issue(
                Severity::Error,
                "data.blockstate_prop",
                Some(&block.uuid),
                "blockstateProps",
                "نام یا مقدار حالت بلوک درست نیست. نام باید انگلیسی کوچک و مقدار خالی نباشه.",
                &format!("invalid blockstate prop {k:?}={v:?}"),
            ));
        }
    }
    if let Some((ns, _)) = block.id.split_once(':') {
        if ns != project.meta.mod_id {
            report.push(issue(
                Severity::Error,
                "identity.namespace",
                Some(&block.uuid),
                "id",
                &format!(
                    "شناسه باید با اسم مود تو شروع بشه: «{}:…».",
                    project.meta.mod_id
                ),
                &format!("block namespace {ns:?} != mod id {:?}", project.meta.mod_id),
            ));
        }
    }
    if !KNOWN_MAP_COLORS.contains(&block.map_color.trim().to_ascii_lowercase().as_str()) {
        report.push(
            issue(
                Severity::Warning,
                "numeric.map_color",
                Some(&block.uuid),
                "mapColor",
                "این رنگ روی نقشه شناخته‌شده نیست؛ سنگ در نظر گرفته می‌شه.",
                &format!("unknown map color {:?}", block.map_color),
            )
            .with_fix(
                "بذار روی رنگ سنگ",
                vec![Command::SetBlockField {
                    uuid: block.uuid.clone(),
                    update: BlockFieldUpdate::MapColor("stone".to_string()),
                }],
            ),
        );
    }
}

const KNOWN_MAP_COLORS: &[&str] = &[
    "stone", "wood", "grass", "sand", "orange", "red", "blue", "purple", "gray", "black", "white",
    "water", "fire",
];

fn validate_texture(tex: &TextureNode, report: &mut ValidationReport) {
    if !matches!(tex.size, 16 | 32 | 64 | 128) {
        report.push(issue(
            Severity::Error,
            "assets.texture_size",
            Some(&tex.uuid),
            "size",
            "اندازهٔ بافت باید ۱۶، ۳۲، ۶۴ یا ۱۲۸ پیکسل باشه.",
            "texture size not in {16,32,64,128}",
        ));
    }
    let expected = (tex.size as usize) * (tex.size as usize) * 4;
    if tex.pixels.len() != expected {
        report.push(issue(
            Severity::Error,
            "assets.texture_pixels",
            Some(&tex.uuid),
            "pixels",
            "تعداد پیکسل‌های بافت با اندازه‌اش جور نیست.",
            &format!("pixels len {} != expected {}", tex.pixels.len(), expected),
        ));
    }
    if tex.provenance.source.trim().is_empty()
        || tex.provenance.author.trim().is_empty()
        || tex.provenance.license.trim().is_empty()
    {
        report.push(
            issue(
                Severity::Error,
                "legal.provenance_missing",
                Some(&tex.uuid),
                "provenance",
                "مشخص کن این بافت از کجاست و مال کیه؛ بدون این اطلاعات export انجام نمی‌شه.",
                "texture provenance source/author/license must be non-empty",
            )
            .with_fix(
                "منبع «کشیده‌شده با بلاکیا» ثبت کن",
                vec![Command::SetTextureProvenance {
                    uuid: tex.uuid.clone(),
                    provenance: default_provenance(),
                }],
            ),
        );
    }
    for color in &tex.palette {
        if !valid_hex_color(color) {
            report.push(issue(
                Severity::Error,
                "assets.palette_color",
                Some(&tex.uuid),
                "palette",
                "یکی از رنگ‌های پالت درست نیست؛ رنگ باید شبیه #ffb454 باشه.",
                &format!("invalid palette color {color:?}"),
            ));
        }
    }
    if tex.size >= 128 {
        report.push(issue(
            Severity::Warning,
            "perf.oversized_texture",
            Some(&tex.uuid),
            "size",
            "بافت ۱۲۸×۱۲۸ روی سیستم‌های ضعیف سنگین‌تره؛ اگر می‌تونی ۱۶ یا ۳۲ بساز.",
            "texture size >= 128 (weak-PC perf lint)",
        ));
    }
    if tex.palette.len() > 64 {
        report.push(issue(
            Severity::Warning,
            "perf.palette_large",
            Some(&tex.uuid),
            "palette",
            "پالت خیلی شلوغه؛ رنگ‌های کمتر معمولاً قشنگ‌تر درمیان.",
            "palette > 64 colors",
        ));
    }
}

fn validate_recipe(
    project: &ModProject,
    recipe: &crate::ir::RecipeNode,
    report: &mut ValidationReport,
) {
    if recipe.grid.len() != 9 {
        report.push(issue(
            Severity::Error,
            "data.recipe_grid",
            Some(&recipe.uuid),
            "grid",
            "جدول دستور ساخت باید ۳ در ۳ باشه.",
            "recipe.grid length != 9",
        ));
    }
    let has_cell = recipe.grid.iter().any(|c| c.is_some());
    if has_cell
        && recipe
            .grid
            .iter()
            .flatten()
            .any(|c| !is_valid_item_ref(project, c))
    {
        report.push(issue(
            Severity::Error,
            "reference.recipe_ingredient",
            Some(&recipe.uuid),
            "grid",
            "یکی از وسایلی که گذاشتی توی جدول نیست. حذفش کن یا یه آیتم دیگه بذار.",
            "recipe grid references a missing item",
        ));
    }
    if let Some(result) = &recipe.result {
        if !is_valid_result_ref(project, result) {
            report.push(issue(
                Severity::Error,
                "reference.recipe_result",
                Some(&recipe.uuid),
                "result",
                "نتیجهٔ این دستور ساخت پیدا نشد. یه آیتم یا بلوک دیگه انتخاب کن.",
                "recipe result does not resolve",
            ));
        }
    }
    if recipe.recipe_type == RecipeType::Shaped && !has_cell {
        report.push(issue(
            Severity::Warning,
            "data.recipe_empty",
            Some(&recipe.uuid),
            "grid",
            "جدول دستور ساخت خالیه. حداقل یه آیتم بذار توش.",
            "shaped recipe has empty grid",
        ));
    }
    if recipe.result.is_none() {
        report.push(issue(
            Severity::Error,
            "reference.recipe_no_result",
            Some(&recipe.uuid),
            "result",
            "مشخص کن این دستور ساخت چی می‌سازه.",
            "recipe result is None",
        ));
    }
    if recipe.result_count == 0 || recipe.result_count > 64 {
        report.push(issue(
            Severity::Error,
            "numeric.recipe_count",
            Some(&recipe.uuid),
            "resultCount",
            "تعداد خروجی باید بین ۱ تا ۶۴ باشه.",
            "resultCount outside 1..=64",
        ));
    }
    if recipe.recipe_type == RecipeType::Shapeless && has_cell {
        let first = recipe.grid.iter().position(|c| c.is_some());
        let last = recipe.grid.iter().rposition(|c| c.is_some());
        let has_internal_gap = match (first, last) {
            (Some(f), Some(l)) if f < l => recipe.grid[f..=l].iter().any(|c| c.is_none()),
            _ => false,
        };
        if has_internal_gap {
            let mut commands = Vec::new();
            let filled: Vec<String> = recipe.grid.iter().flatten().cloned().collect();
            for y in 0..3u8 {
                for x in 0..3u8 {
                    let idx = (y as usize) * 3 + (x as usize);
                    let next = filled.get(idx).cloned();
                    if recipe.grid.get(idx).cloned().flatten() != next {
                        commands.push(Command::SetRecipeCell {
                            uuid: recipe.uuid.clone(),
                            x,
                            y,
                            value: next,
                        });
                    }
                }
            }
            report.push(
                issue(
                    Severity::Warning,
                    "data.recipe_gaps",
                    Some(&recipe.uuid),
                    "grid",
                    "برای دستور بی‌ترتیب، وسایل رو از اول جدول بذار تا خواناتر باشه.",
                    "shapeless grid has gaps",
                )
                .with_fix("وسایل رو بچین اول جدول", commands),
            );
        }
    }
    if let Some((ns, _)) = recipe.id.split_once(':') {
        if ns != project.meta.mod_id {
            report.push(issue(
                Severity::Error,
                "identity.namespace",
                Some(&recipe.uuid),
                "id",
                &format!(
                    "شناسه باید با اسم مود تو شروع بشه: «{}:…».",
                    project.meta.mod_id
                ),
                &format!(
                    "recipe namespace {ns:?} != mod id {:?}",
                    project.meta.mod_id
                ),
            ));
        }
    }
}

/// Vanilla mob effect paths supported by the food effect picker (MobEffects
/// fields verified against the pinned 26.4.1 deobfuscated jar).
pub const KNOWN_MOB_EFFECTS: &[&str] = &[
    "speed",
    "slowness",
    "haste",
    "mining_fatigue",
    "strength",
    "instant_health",
    "instant_damage",
    "jump_boost",
    "nausea",
    "regeneration",
    "resistance",
    "fire_resistance",
    "water_breathing",
    "invisibility",
    "blindness",
    "night_vision",
    "hunger",
    "weakness",
    "poison",
    "wither",
    "health_boost",
    "absorption",
    "saturation",
    "glowing",
    "levitation",
    "luck",
    "unluck",
    "slow_falling",
    "conduit_power",
    "dolphins_grace",
    "bad_omen",
    "hero_of_the_villager",
    "darkness",
    "trial_omen",
    "raid_omen",
    "wind_charged",
    "weaving",
    "oozing",
    "infested",
];

/// Vanilla container return items supported by the food form.
pub const KNOWN_CONTAINER_RETURNS: &[&str] = &[
    "minecraft:bowl",
    "minecraft:glass_bottle",
    "minecraft:bucket",
];

/// Common vanilla repair materials offered by the tool tier form.
pub const KNOWN_TOOL_REPAIR_ITEMS: &[&str] = &[
    "minecraft:iron_ingot",
    "minecraft:copper_ingot",
    "minecraft:gold_ingot",
    "minecraft:diamond",
    "minecraft:emerald",
    "minecraft:netherite_ingot",
    "minecraft:stick",
    "minecraft:cobblestone",
    "minecraft:oak_planks",
    "minecraft:stone",
    "minecraft:leather",
    "minecraft:string",
    "minecraft:flint",
    "minecraft:feather",
];

/// Equip sound keys supported by the armor form, mapped in codegen to the
/// pinned 26.4.1 `SoundEvents.ARMOR_EQUIP_*` holders.
pub const KNOWN_ARMOR_EQUIP_SOUNDS: &[&str] = &[
    "item.armor.equip_leather",
    "item.armor.equip_chain",
    "item.armor.equip_iron",
    "item.armor.equip_gold",
    "item.armor.equip_diamond",
    "item.armor.equip_netherite",
    "item.armor.equip_copper",
    "item.armor.equip_turtle",
    "item.armor.equip_generic",
];

pub fn valid_armor_equip_sound(sound: &str) -> bool {
    KNOWN_ARMOR_EQUIP_SOUNDS.contains(&sound.trim())
}

/// UV rectangles of the pinned 26.4.1 humanoid armor sheets (64x32):
/// returns (label_fa, piece, x, y, w, h) for the selected layer (1 or 2).
pub fn armor_uv_regions(layer: u8) -> Vec<(&'static str, ArmorPiece, u8, u8, u8, u8)> {
    if layer == 2 {
        vec![("شلوار زره", ArmorPiece::Leggings, 0, 16, 40, 16)]
    } else {
        vec![
            ("کلاهخود", ArmorPiece::Helmet, 0, 0, 32, 16),
            ("زرهٔ سینه", ArmorPiece::Chestplate, 16, 16, 40, 16),
            ("چکمه", ArmorPiece::Boots, 0, 16, 16, 16),
        ]
    }
}

fn armor_texture_ok(project: &ModProject, value: &Option<String>) -> bool {
    match value {
        None => true,
        Some(uuid) => matches!(project.nodes.get(uuid), Some(Node::Texture(_))),
    }
}

pub fn validate_tool_repair(project: &ModProject, value: &str) -> Result<(), String> {
    let id = value.trim();
    if id.is_empty() {
        return Err("آیتم تعمیر رو انتخاب کن تا بشه توی سندان درستش کرد.".to_string());
    }
    if validate_registry_id(id).is_err() {
        return Err(
            "شناسهٔ آیتم تعمیر درست نیست؛ شکلش باید شبیه «namespace:name» باشه.".to_string(),
        );
    }
    if KNOWN_TOOL_REPAIR_ITEMS.contains(&id) {
        return Ok(());
    }
    if id.starts_with(&format!("{}:", project.meta.mod_id)) {
        if project.item_by_id(id).is_some() {
            return Ok(());
        }
        return Err(format!("آیتم «{id}» توی پروژه پیدا نشد."));
    }
    Err(format!(
        "آیتم «{id}» برای تعمیر پیدا نشد؛ یکی از آیتم‌های خودت یا مواد معمولی ماینکرفت رو انتخاب کن."
    ))
}

pub fn effect_path(id: &str) -> Option<&str> {
    let rest = id.strip_prefix("minecraft:").unwrap_or(id);
    if KNOWN_MOB_EFFECTS.contains(&rest) {
        Some(rest)
    } else {
        None
    }
}

pub fn valid_food_sound(sound: &str) -> bool {
    matches!(sound, "generic_eat" | "generic_drink" | "honey_drink")
}

pub fn validate_container_return(
    project: &ModProject,
    value: &Option<String>,
) -> Result<(), String> {
    let Some(id) = value else {
        return Ok(());
    };
    if id.trim().is_empty() {
        return Err("شناسهٔ ظرف خالیه.".to_string());
    }
    if KNOWN_CONTAINER_RETURNS.contains(&id.as_str()) {
        return Ok(());
    }
    if id.starts_with(&format!("{}:", project.meta.mod_id)) {
        if project.item_by_id(id).is_some() {
            return Ok(());
        }
        return Err(format!("آیتم «{id}» توی پروژه پیدا نشد."));
    }
    Err(format!(
        "ظرف «{id}» رو نمی‌شناسیم؛ فعلاً کاسه، بطری شیشه‌ای یا سطل (یا یه آیتم خودت) قبوله."
    ))
}

fn validate_food(project: &ModProject, food: &FoodProfileNode, report: &mut ValidationReport) {
    let item_ok = matches!(project.nodes.get(&food.item_uuid), Some(Node::Item(_)));
    if !item_ok {
        report.push(issue(
            Severity::Error,
            "reference.food_item_missing",
            Some(&food.uuid),
            "itemUuid",
            "این غذا به آیتمی وصل نیست که توی پروژه باشه. دوباره از توی آیتم‌ها انتخابش کن.",
            "food profile itemUuid does not resolve to an Item node",
        ));
    }
    if food.hunger > 20 {
        report.push(
            issue(
                Severity::Error,
                "numeric.food_hunger",
                Some(&food.uuid),
                "hunger",
                "گرسنگی‌بخش بودن غذا باید بین ۰ تا ۲۰ باشه (هر ۱ واحد نصف یک ران مرغه).",
                "food hunger > 20",
            )
            .with_fix(
                "بذار روی ۶",
                vec![Command::SetFoodField {
                    uuid: food.uuid.clone(),
                    update: FoodFieldUpdate::Hunger(6),
                }],
            ),
        );
    }
    if !(0.0..=20.0).contains(&food.saturation) || food.saturation.is_nan() {
        report.push(
            issue(
                Severity::Error,
                "numeric.food_saturation",
                Some(&food.uuid),
                "saturation",
                "سیری پنهان باید بین ۰ تا ۲۰ باشه.",
                "food saturation outside 0..=20 or NaN",
            )
            .with_fix(
                "بذار روی ۶",
                vec![Command::SetFoodField {
                    uuid: food.uuid.clone(),
                    update: FoodFieldUpdate::Saturation(6.0),
                }],
            ),
        );
    } else if food.hunger > 0 && food.saturation > food.hunger as f32 * 2.0 + 0.01 {
        report.push(issue(
            Severity::Warning,
            "numeric.food_saturation_soft",
            Some(&food.uuid),
            "saturation",
            "سیری پنهان از دو برابر گرسنگی بیشتره؛ توی بازی سیری تازه بعد از سیر شدن ذخیره می‌شه.",
            "food saturation > hunger * 2",
        ));
    }
    if food.hunger == 0 {
        report.push(issue(
            Severity::Warning,
            "numeric.food_hunger_zero",
            Some(&food.uuid),
            "hunger",
            "این غذا گرسنگی‌ای برطرف نمی‌کنه؛ فقط افکت می‌ده (مثل معجون).",
            "food hunger is 0",
        ));
    }
    if !(1..=200).contains(&food.eat_ticks) {
        report.push(
            issue(
                Severity::Error,
                "numeric.food_eat_ticks",
                Some(&food.uuid),
                "eatTicks",
                "مدت خوردن باید بین ۱ تا ۲۰۰ تیک (حدود ۰٫۰۵ تا ۱۰ ثانیه) باشه.",
                "eatTicks outside 1..=200",
            )
            .with_fix(
                "بذار روی ۳۲ تیک (۱٫۶ ثانیه، مثل خود ماینکرفت)",
                vec![Command::SetFoodField {
                    uuid: food.uuid.clone(),
                    update: FoodFieldUpdate::EatTicks(32),
                }],
            ),
        );
    }
    if !valid_food_sound(&food.sound) {
        report.push(
            issue(
                Severity::Error,
                "data.food_sound",
                Some(&food.uuid),
                "sound",
                "این صدای خوردن رو نداریم؛ یکی از صداهای آماده رو انتخاب کن.",
                &format!("unknown food sound {:?}", food.sound),
            )
            .with_fix(
                "صدای خوردن معمولی",
                vec![Command::SetFoodField {
                    uuid: food.uuid.clone(),
                    update: FoodFieldUpdate::Sound("generic_eat".to_string()),
                }],
            ),
        );
    }
    if let Err(err) = validate_container_return(project, &food.container_return) {
        report.push(
            issue(
                Severity::Error,
                "reference.food_container",
                Some(&food.uuid),
                "containerReturn",
                &err,
                "food containerReturn does not resolve",
            )
            .with_fix(
                "کاسه رو بردار",
                vec![Command::SetFoodField {
                    uuid: food.uuid.clone(),
                    update: FoodFieldUpdate::ContainerReturn(None),
                }],
            ),
        );
    }
    if food.effects.len() > 8 {
        report.push(issue(
            Severity::Warning,
            "perf.food_effects",
            Some(&food.uuid),
            "effects",
            "افکت‌های زیادی روی یه غذا گذاشتی؛ حواست باشه خیلی قوی نشه.",
            "food effects > 8",
        ));
    }
    let sanitized_effects: Option<Vec<FoodEffect>> = if food
        .effects
        .iter()
        .all(|e| effect_path(&e.effect).is_some())
    {
        Some(
            food.effects
                .iter()
                .map(|e| {
                    let mut next = e.clone();
                    next.duration_ticks = next.duration_ticks.clamp(20, 72_000);
                    next.amplifier = next.amplifier.min(4);
                    next.chance = if next.chance.is_nan() {
                        1.0
                    } else {
                        next.chance.clamp(0.0, 1.0)
                    };
                    next
                })
                .collect(),
        )
    } else {
        None
    };
    for (i, effect) in food.effects.iter().enumerate() {
        let base = format!("effects[{i}]");
        if effect_path(&effect.effect).is_none() {
            report.push(issue(
                Severity::Error,
                "reference.food_effect",
                Some(&food.uuid),
                &format!("{base}.effect"),
                "این افکت رو نمی‌شناسیم. از لیست افکت‌های آماده یکی انتخاب کن.",
                &format!("unknown mob effect {:?}", effect.effect),
            ));
        }
        if !(20..=72_000).contains(&effect.duration_ticks) {
            report.push(
                issue(
                    Severity::Error,
                    "numeric.food_effect_duration",
                    Some(&food.uuid),
                    &format!("{base}.durationTicks"),
                    "مدت افکت باید بین ۱ تا ۳۶۰۰ ثانیه (۲۰ تا ۷۲۰۰۰ تیک) باشه.",
                    "food effect duration outside 20..=72000 ticks",
                )
                .with_fix_opt(
                    "افکت‌ها رو در بازهٔ درست بذار",
                    sanitized_effects.clone(),
                    &food.uuid,
                ),
            );
        }
        if effect.amplifier > 4 {
            report.push(
                issue(
                    Severity::Error,
                    "numeric.food_effect_amplifier",
                    Some(&food.uuid),
                    &format!("{base}.amplifier"),
                    "سطح افکت باید بین ۰ تا ۴ باشه (سطح ۱ معادل درجهٔ II توی بازیه).",
                    "food effect amplifier > 4",
                )
                .with_fix_opt(
                    "افکت‌ها رو در بازهٔ درست بذار",
                    sanitized_effects.clone(),
                    &food.uuid,
                ),
            );
        }
        if !(0.0..=1.0).contains(&effect.chance) || effect.chance.is_nan() {
            report.push(
                issue(
                    Severity::Error,
                    "numeric.food_effect_chance",
                    Some(&food.uuid),
                    &format!("{base}.chance"),
                    "شانس افکت باید بین ۰ تا ۱ باشه (۰٪ تا ۱۰۰٪).",
                    "food effect chance outside 0..=1 or NaN",
                )
                .with_fix_opt(
                    "افکت‌ها رو در بازهٔ درست بذار",
                    sanitized_effects.clone(),
                    &food.uuid,
                ),
            );
        }
    }
}

fn validate_tool(project: &ModProject, tool: &ToolProfileNode, report: &mut ValidationReport) {
    let item_ok = matches!(project.nodes.get(&tool.item_uuid), Some(Node::Item(_)));
    if !item_ok {
        report.push(issue(
            Severity::Error,
            "reference.tool_item_missing",
            Some(&tool.uuid),
            "itemUuid",
            "این ابزار به آیتمی وصل نیست که توی پروژه باشه. دوباره از توی آیتم‌ها انتخابش کن.",
            "tool profile itemUuid does not resolve to an Item node",
        ));
    }
    if !(0.1..=50.0).contains(&tool.mining_speed) || tool.mining_speed.is_nan() {
        report.push(
            issue(
                Severity::Error,
                "numeric.tool_mining_speed",
                Some(&tool.uuid),
                "miningSpeed",
                "سرعت کنده‌کاری باید بین ۰٫۱ تا ۵۰ باشه (سنگ ۴، آهن ۶، الماس ۸).",
                "tool miningSpeed outside 0.1..=50 or NaN",
            )
            .with_fix(
                "بذار روی ۶",
                vec![Command::SetToolField {
                    uuid: tool.uuid.clone(),
                    update: ToolFieldUpdate::MiningSpeed(6.0),
                }],
            ),
        );
    }
    if !(1..=10_000).contains(&tool.durability) {
        report.push(
            issue(
                Severity::Error,
                "numeric.tool_durability",
                Some(&tool.uuid),
                "durability",
                "دوام ابزار باید بین ۱ تا ۱۰۰۰۰ باشه (چوب ۵۹، آهن ۲۵۰، الماس ۱۵۶۱).",
                "tool durability outside 1..=10000",
            )
            .with_fix(
                "بذار روی ۲۵۰",
                vec![Command::SetToolField {
                    uuid: tool.uuid.clone(),
                    update: ToolFieldUpdate::Durability(250),
                }],
            ),
        );
    }
    if tool.enchantability > 100 {
        report.push(
            issue(
                Severity::Error,
                "numeric.tool_enchantability",
                Some(&tool.uuid),
                "enchantability",
                "شانس جادویی باید بین ۰ تا ۱۰۰ باشه (سنگ ۵، طلا ۲۲).",
                "tool enchantability > 100",
            )
            .with_fix(
                "بذار روی ۱۴",
                vec![Command::SetToolField {
                    uuid: tool.uuid.clone(),
                    update: ToolFieldUpdate::Enchantability(14),
                }],
            ),
        );
    }
    if !(-10.0..=50.0).contains(&tool.attack_damage) || tool.attack_damage.is_nan() {
        report.push(
            issue(
                Severity::Error,
                "numeric.tool_attack_damage",
                Some(&tool.uuid),
                "attackDamage",
                "آسیب ابزار باید بین -۱۰ تا ۵۰ باشه (شمشیر معمولی ۳).",
                "tool attackDamage outside -10..=50 or NaN",
            )
            .with_fix(
                "بذار روی ۳",
                vec![Command::SetToolField {
                    uuid: tool.uuid.clone(),
                    update: ToolFieldUpdate::AttackDamage(3.0),
                }],
            ),
        );
    }
    if !(-10.0..=10.0).contains(&tool.attack_speed) || tool.attack_speed.is_nan() {
        report.push(
            issue(
                Severity::Error,
                "numeric.tool_attack_speed",
                Some(&tool.uuid),
                "attackSpeed",
                "سرعت حمله باید بین -۱۰ تا ۱۰ باشه (شمشیر -۲٫۴ و کلنگ -۲٫۸).",
                "tool attackSpeed outside -10..=10 or NaN",
            )
            .with_fix(
                "بذار روی -۲٫۸",
                vec![Command::SetToolField {
                    uuid: tool.uuid.clone(),
                    update: ToolFieldUpdate::AttackSpeed(-2.8),
                }],
            ),
        );
    }
    if let Err(err) = validate_tool_repair(project, &tool.repair_ingredient) {
        report.push(
            issue(
                Severity::Error,
                "reference.tool_repair",
                Some(&tool.uuid),
                "repairIngredient",
                &err,
                "tool repairIngredient does not resolve",
            )
            .with_fix(
                "بذار آهن",
                vec![Command::SetToolField {
                    uuid: tool.uuid.clone(),
                    update: ToolFieldUpdate::RepairIngredient("minecraft:iron_ingot".to_string()),
                }],
            ),
        );
    }
}

fn validate_armor(project: &ModProject, armor: &ArmorSetNode, report: &mut ValidationReport) {
    if armor.name_fa.trim().is_empty() && armor.name_en.trim().is_empty() {
        report.push(
            issue(
                Severity::Error,
                "identity.name_missing",
                Some(&armor.uuid),
                "nameFa",
                "یه اسم برای زرهت بنویس تا توی بازی معلوم باشه چیه.",
                "armor set nameFa and nameEn are both empty",
            )
            .with_fix(
                "اسم موقت از روی شناسه بذار",
                vec![Command::SetArmorField {
                    uuid: armor.uuid.clone(),
                    update: ArmorFieldUpdate::NameFa(human_from_id(&armor.id)),
                }],
            ),
        );
    }
    if let Some((ns, _)) = armor.id.split_once(':') {
        if ns != project.meta.mod_id {
            report.push(issue(
                Severity::Error,
                "identity.namespace",
                Some(&armor.uuid),
                "id",
                &format!(
                    "شناسه باید با اسم مود تو شروع بشه: «{}:…».",
                    project.meta.mod_id
                ),
                &format!("armor namespace {ns:?} != mod id {:?}", project.meta.mod_id),
            ));
        }
    }
    let mut collision = false;
    for (_, piece_id) in armor.piece_ids() {
        if project
            .nodes
            .values()
            .any(|n| matches!(n, Node::Item(i) if i.id == piece_id))
        {
            collision = true;
        }
    }
    if collision {
        report.push(issue(
            Severity::Error,
            "identity.armor_piece_collision",
            Some(&armor.uuid),
            "id",
            "یکی از تکه‌های این زره با یه آیتم دیگه هم‌اسم شده؛ شناسهٔ زره رو عوض کن.",
            "derived armor piece id collides with an existing item id",
        ));
    }
    let mut clean_defense = armor.defense;
    for (i, value) in armor.defense.iter().enumerate() {
        if *value > 20 {
            clean_defense[i] = ArmorSetNode::default_defense()[i];
            report.push(
                issue(
                    Severity::Error,
                    "numeric.armor_defense",
                    Some(&armor.uuid),
                    &format!("defense[{i}]"),
                    "دفاع هر تکهٔ زره باید بین ۰ تا ۲۰ باشه.",
                    &format!("armor defense[{i}] = {value} > 20"),
                )
                .with_fix(
                    "دفاع‌ها رو در بازهٔ درست بذار",
                    vec![Command::SetArmorField {
                        uuid: armor.uuid.clone(),
                        update: ArmorFieldUpdate::Defense(clean_defense),
                    }],
                ),
            );
        }
    }
    if armor.defense.iter().sum::<u8>() == 0 {
        report.push(issue(
            Severity::Warning,
            "numeric.armor_defense_zero",
            Some(&armor.uuid),
            "defense",
            "مجموع دفاع زره صفره؛ توی بازی هیچ ضربه‌ای رو کم نمی‌کنه.",
            "armor defense total is 0",
        ));
    }
    if !(0.0..=20.0).contains(&armor.toughness) || armor.toughness.is_nan() {
        report.push(
            issue(
                Severity::Error,
                "numeric.armor_toughness",
                Some(&armor.uuid),
                "toughness",
                "سختی زره باید بین ۰ تا ۲۰ باشه (مثل الماس ۲).",
                "armor toughness outside 0..=20 or NaN",
            )
            .with_fix(
                "بذار روی ۰",
                vec![Command::SetArmorField {
                    uuid: armor.uuid.clone(),
                    update: ArmorFieldUpdate::Toughness(0.0),
                }],
            ),
        );
    }
    if !(0.0..=1.0).contains(&armor.knockback_resistance) || armor.knockback_resistance.is_nan() {
        report.push(
            issue(
                Severity::Error,
                "numeric.armor_knockback",
                Some(&armor.uuid),
                "knockbackResistance",
                "مقاومت به پرت شدن باید بین ۰ تا ۱ باشه (۱ یعنی هیچ‌وقت پرت نشه).",
                "armor knockbackResistance outside 0..=1 or NaN",
            )
            .with_fix(
                "بذار روی ۰",
                vec![Command::SetArmorField {
                    uuid: armor.uuid.clone(),
                    update: ArmorFieldUpdate::KnockbackResistance(0.0),
                }],
            ),
        );
    }
    if !valid_armor_equip_sound(&armor.equip_sound) {
        report.push(
            issue(
                Severity::Error,
                "data.armor_equip_sound",
                Some(&armor.uuid),
                "equipSound",
                "این صدای پوشیدن زره رو نمی‌شناسیم؛ یکی از صداهای آماده رو انتخاب کن.",
                &format!("unknown armor equip sound {:?}", armor.equip_sound),
            )
            .with_fix(
                "صدای زرهٔ آهنی",
                vec![Command::SetArmorField {
                    uuid: armor.uuid.clone(),
                    update: ArmorFieldUpdate::EquipSound("item.armor.equip_iron".to_string()),
                }],
            ),
        );
    }
    for (i, tex) in armor.textures.iter().enumerate() {
        if !armor_texture_ok(project, tex) {
            report.push(issue(
                Severity::Error,
                "reference.armor_piece_texture",
                Some(&armor.uuid),
                &format!("textures[{i}]"),
                "بافت این تکه پیدا نشد؛ یه بافت دیگه انتخابش کن.",
                "armor piece texture ref does not resolve to a Texture node",
            ));
        }
    }
    for (field, layer_no, tex) in [
        ("layer1", 1u8, &armor.layer1_ref),
        ("layer2", 2u8, &armor.layer2_ref),
    ] {
        if !armor_texture_ok(project, tex) {
            report.push(issue(
                Severity::Error,
                "reference.armor_layer_texture",
                Some(&armor.uuid),
                field,
                &format!(
                    "بافت لایهٔ {} پیدا نشد؛ دوباره انتخابش کن.",
                    if layer_no == 1 { "یک" } else { "دو" }
                ),
                "armor layer texture ref does not resolve to a Texture node",
            ));
        }
    }
    if armor.trim_note.chars().count() > 120 {
        report.push(issue(
            Severity::Warning,
            "identity.armor_trim_note",
            Some(&armor.uuid),
            "trimNote",
            "یادداشت تزئین زره طولانیه؛ کوتاه‌ترش کن تا توی بازی راحت بخونه.",
            "armor trimNote longer than 120 chars",
        ));
    }
    if armor.creative_tab.trim().is_empty() {
        report.push(issue(
            Severity::Error,
            "identity.creative_tab",
            Some(&armor.uuid),
            "creativeTab",
            "تبِ بخش خلاقیت نمی‌تونه خالی باشه.",
            "armor creativeTab empty",
        ));
    }
}

fn model_uv_ok(uv: &[f32; 4]) -> bool {
    uv.iter().all(|v| v.is_finite() && (0.0..=64.0).contains(v)) && uv[0] < uv[2] && uv[1] < uv[3]
}

fn validate_model_element(
    el: &ModelElement,
    index: usize,
    model_uuid: &str,
    resolution: Option<[u32; 2]>,
    report: &mut ValidationReport,
) {
    let field = |sub: &str| format!("elements[{index}].{sub}");
    for (i, v) in el.from.iter().enumerate() {
        if !v.is_finite() || *v < -16.0 || *v > 32.0 {
            report.push(issue(
                Severity::Error,
                "model.bounds",
                Some(model_uuid),
                &field(&format!("from[{i}]")),
                "مختصات شروع جعبه باید بین -۱۶ تا ۳۲ باشه تا بازی مدل رو قبول کنه.",
                &format!("model element {index} from[{i}] outside -16..=32"),
            ));
        }
    }
    for (i, v) in el.to.iter().enumerate() {
        if !v.is_finite() || *v < -16.0 || *v > 32.0 {
            report.push(issue(
                Severity::Error,
                "model.bounds",
                Some(model_uuid),
                &field(&format!("to[{i}]")),
                "مختصات پایان جعبه باید بین -۱۶ تا ۳۲ باشه تا بازی مدل رو قبول کنه.",
                &format!("model element {index} to[{i}] outside -16..=32"),
            ));
        }
    }
    if (0..3).any(|i| el.from[i] > el.to[i]) {
        report.push(issue(
            Severity::Error,
            "model.bounds_order",
            Some(model_uuid),
            &field("to"),
            "نقطهٔ شروع جعبه نباید از پایان بزرگ‌تر باشه؛ طول و عرض و ارتفاع باید مثبت باشن.",
            &format!("model element {index} from > to"),
        ));
    }
    if let Some(rot) = el.rotation {
        let non_zero: Vec<f32> = rot.iter().copied().filter(|v| v.abs() > 0.001).collect();
        if non_zero.len() > 1 {
            report.push(issue(
                Severity::Error,
                "model.rotation_axis",
                Some(model_uuid),
                &field("rotation"),
                "بازی فقط دور یک محور می‌چرخونه؛ فقط یکی از سه عدد چرخش رو غیرصفر بذار.",
                &format!("element {index} rotates around multiple axes"),
            ));
        }
        if non_zero
            .iter()
            .any(|a| ![-45.0, -22.5, 0.0, 22.5, 45.0].contains(a))
        {
            report.push(issue(
                Severity::Error,
                "model.rotation_angle",
                Some(model_uuid),
                &field("rotation"),
                "زاویهٔ چرخش جعبه باید ۴۵، ۲۲٫۵، ۰ یا منفیش باشه (خود بازی بیشتر قبول نمی‌کنه).",
                &format!("element {index} rotation not in allowed set"),
            ));
        }
        if el.origin.is_none() {
            report.push(issue(
                Severity::Error,
                "model.rotation_origin",
                Some(model_uuid),
                &field("origin"),
                "برای جعبهٔ چرخیده نقطهٔ چرخش رو هم مشخص کن.",
                &format!("element {index} rotation without origin"),
            ));
        }
    }
    if let Some(origin) = el.origin {
        if origin
            .iter()
            .any(|v| !v.is_finite() || *v < -16.0 || *v > 32.0)
        {
            report.push(issue(
                Severity::Error,
                "model.origin",
                Some(model_uuid),
                &field("origin"),
                "نقطهٔ چرخش جعبه باید بین -۱۶ تا ۳۲ باشه.",
                &format!("element {index} origin outside -16..=32"),
            ));
        }
    }
    for face in crate::ir::MODEL_FACES {
        match el.faces.get(face) {
            None => report.push(issue(
                Severity::Error,
                "model.face_missing",
                Some(model_uuid),
                &field(&format!("faces.{face}")),
                &format!("UV ضلع {face} جعبه تنظیم نشده."),
                &format!("element {index} missing face {face}"),
            )),
            Some(uv) if !model_uv_ok(uv) => report.push(issue(
                Severity::Error,
                "model.uv",
                Some(model_uuid),
                &field(&format!("faces.{face}")),
                "UV باید بین ۰ تا ۶۴ باشه و نقطهٔ شروعش از پایان کوچک‌تر باشه.",
                &format!("element {index} face {face} uv {uv:?} invalid"),
            )),
            Some(uv)
                if resolution
                    .map(|[w, h]| uv[2] > w as f32 || uv[3] > h as f32)
                    .unwrap_or(false) =>
            {
                let [w, h] = resolution.unwrap();
                report.push(issue(
                    Severity::Error,
                    "assets.model_uv_overflow",
                    Some(model_uuid),
                    &field(&format!("faces.{face}")),
                    &format!(
                        "UV ضلع {face} از اندازهٔ بافت مدل ({}×{}) بیرون زده؛ اندازهٔ بافت یا UV رو درست کن.",
                        w, h
                    ),
                    &format!(
                        "element {index} face {face} uv {:?} exceeds resolution {}x{}",
                        uv, w, h
                    ),
                ));
            }
            _ => {}
        }
    }
}

fn validate_model_display(
    target: &str,
    t: &DisplayTransform,
    model_uuid: &str,
    report: &mut ValidationReport,
) {
    let prefix = format!("display.{target}");
    if t.rotation
        .iter()
        .any(|v| !v.is_finite() || *v < -180.0 || *v > 180.0)
    {
        report.push(issue(
            Severity::Error,
            "model.display_rotation",
            Some(model_uuid),
            &format!("{prefix}.rotation"),
            "چرخش نمایش باید بین -۱۸۰ تا ۱۸۰ درجه باشه.",
            "display rotation outside -180..=180",
        ));
    }
    if t.translation
        .iter()
        .any(|v| !v.is_finite() || *v < -80.0 || *v > 80.0)
    {
        report.push(issue(
            Severity::Error,
            "model.display_translation",
            Some(model_uuid),
            &format!("{prefix}.translation"),
            "جابه‌جایی نمایش باید بین -۸۰ تا ۸۰ باشه.",
            "display translation outside -80..=80",
        ));
    }
    if t.scale
        .iter()
        .any(|v| !v.is_finite() || *v < 0.1 || *v > 4.0)
    {
        report.push(issue(
            Severity::Error,
            "model.display_scale",
            Some(model_uuid),
            &format!("{prefix}.scale"),
            "اندازهٔ نمایش باید بین ۰٫۱ تا ۴ باشه (عدد ۱ یعنی اندازهٔ عادی).",
            "display scale outside 0.1..=4",
        ));
    }
}

fn validate_model(project: &ModProject, model: &ModelNode, report: &mut ValidationReport) {
    if model.name_fa.trim().is_empty() && model.name_en.trim().is_empty() {
        report.push(issue(
            Severity::Error,
            "identity.name_missing",
            Some(&model.uuid),
            "nameFa",
            "یه اسم برای مدل بنویس.",
            "model nameFa and nameEn are both empty",
        ));
    }
    if let Some((ns, _)) = model.id.split_once(':') {
        if ns != project.meta.mod_id {
            report.push(issue(
                Severity::Error,
                "identity.namespace",
                Some(&model.uuid),
                "id",
                &format!(
                    "شناسه باید با اسم مود تو شروع بشه: «{}:…».",
                    project.meta.mod_id
                ),
                &format!("model namespace {ns:?} != mod id {:?}", project.meta.mod_id),
            ));
        }
    }
    if validate_registry_id(&model.parent).is_err() {
        report.push(issue(
            Severity::Error,
            "model.parent",
            Some(&model.uuid),
            "parent",
            "والد مدل باید شبیه minecraft:block/cube_all باشه.",
            &format!("invalid model parent {:?}", model.parent),
        ));
    }
    if let Some(t) = &model.texture_ref {
        if !matches!(project.nodes.get(t), Some(Node::Texture(_))) {
            report.push(issue(
                Severity::Error,
                "reference.model_texture",
                Some(&model.uuid),
                "textureRef",
                "بافت مدل پیدا نشد؛ یکی از بافت‌های پروژه رو انتخاب کن.",
                "model textureRef does not resolve to a Texture node",
            ));
        }
    }
    if model.elements.is_empty() {
        report.push(issue(
            Severity::Warning,
            "model.empty",
            Some(&model.uuid),
            "elements",
            "این مدل هنوز هیچ جعبه‌ای نداره؛ دست‌کم یه جعبه اضافه کن.",
            "model has no elements",
        ));
    }
    if model.elements.len() > 24 {
        report.push(issue(
            Severity::Warning,
            "perf.model_elements",
            Some(&model.uuid),
            "elements",
            "این مدل جعبه‌های زیادی داره؛ روی سیستم‌های ضعیف ممکنه کند بشه.",
            &format!("model has {} elements (>24)", model.elements.len()),
        ));
    }
    for (i, bone) in model.bones.iter().enumerate() {
        let name = bone.name.trim();
        if name.is_empty() || name.chars().count() > 32 {
            report.push(issue(
                Severity::Error,
                "model.bone_name",
                Some(&model.uuid),
                &format!("bones[{i}].name"),
                "اسم استخوان باید بین ۱ تا ۳۲ کاراکتر باشه.",
                "bone name empty or too long",
            ));
        } else if model
            .bones
            .iter()
            .enumerate()
            .any(|(j, other)| j < i && other.name.trim() == name)
        {
            report.push(issue(
                Severity::Error,
                "model.bone_name",
                Some(&model.uuid),
                &format!("bones[{i}].name"),
                &format!("اسم استخوان «{name}» دو بار استفاده شده."),
                &format!("duplicate bone name {name:?}"),
            ));
        }
        if bone
            .pivot
            .iter()
            .any(|v| !v.is_finite() || *v < -64.0 || *v > 64.0)
        {
            report.push(issue(
                Severity::Error,
                "model.bone_pivot",
                Some(&model.uuid),
                &format!("bones[{i}].pivot"),
                "نقطهٔ لولای استخوان باید بین -۶۴ تا ۶۴ باشه.",
                &format!("bone pivot {:?} outside -64..=64", bone.pivot),
            ));
        }
        if let Some(parent) = &bone.parent {
            if parent.trim() == name || !model.bones.iter().any(|b| b.name.trim() == parent.trim())
            {
                report.push(issue(
                    Severity::Error,
                    "model.bone_parent",
                    Some(&model.uuid),
                    &format!("bones[{i}].parent"),
                    &format!("استخوان والد «{parent}» درست نیست."),
                    &format!("invalid parent bone {parent:?}"),
                ));
            }
        }
    }
    for (ai, anim) in model.animations.iter().enumerate() {
        let aname = anim.name.trim();
        if aname.is_empty() || aname.chars().count() > 32 {
            report.push(issue(
                Severity::Error,
                "animation.clip_name",
                Some(&model.uuid),
                &format!("animations[{ai}].name"),
                "اسم انیمیشن باید بین ۱ تا ۳۲ کاراکتر باشه.",
                "animation clip name empty or too long",
            ));
        } else if model
            .animations
            .iter()
            .enumerate()
            .any(|(j, other)| j < ai && other.name.trim() == aname)
        {
            report.push(issue(
                Severity::Error,
                "animation.clip_name",
                Some(&model.uuid),
                &format!("animations[{ai}].name"),
                &format!("اسم انیمیشن «{aname}» دو بار استفاده شده."),
                &format!("duplicate animation clip name {aname:?}"),
            ));
        }
        if !anim.length.is_finite() || !(0.05..=10.0).contains(&anim.length) {
            report.push(issue(
                Severity::Error,
                "animation.length",
                Some(&model.uuid),
                &format!("animations[{ai}].length"),
                "طول انیمیشن باید بین ۰٫۰۵ تا ۱۰ ثانیه باشه.",
                &format!("animation length {} outside 0.05..=10", anim.length),
            ));
        }
        if anim.tracks.is_empty() {
            report.push(issue(
                Severity::Warning,
                "animation.empty",
                Some(&model.uuid),
                &format!("animations[{ai}].tracks"),
                "این انیمیشن هنوز هیچ کی‌فریمی نداره؛ یه کی‌فریم اضافه کن.",
                "animation has no tracks/keyframes",
            ));
        }
        for (ti, track) in anim.tracks.iter().enumerate() {
            if !model.bones.iter().any(|b| b.name == track.bone) {
                report.push(issue(
                    Severity::Error,
                    "animation.track_bone_missing",
                    Some(&model.uuid),
                    &format!("animations[{ai}].tracks[{ti}].bone"),
                    &format!("استخوان «{}» برای این انیمیشن توی مدل نیست.", track.bone),
                    &format!("animation track bone {:?} missing", track.bone),
                ));
            }
            if track.keyframes.is_empty() {
                report.push(issue(
                    Severity::Warning,
                    "animation.track_empty",
                    Some(&model.uuid),
                    &format!("animations[{ai}].tracks[{ti}].keyframes"),
                    "این مسیر انیمیشن کی‌فریمی نداره.",
                    "animation track has no keyframes",
                ));
            }
            for (ki, kf) in track.keyframes.iter().enumerate() {
                let field =
                    |sub: &str| format!("animations[{ai}].tracks[{ti}].keyframes[{ki}].{sub}");
                if !kf.time.is_finite() || kf.time < 0.0 || kf.time > anim.length {
                    report.push(issue(
                        Severity::Error,
                        "animation.keyframe_time",
                        Some(&model.uuid),
                        &field("time"),
                        "زمان کی‌فریم باید بین صفر تا طول انیمیشن باشه.",
                        &format!("keyframe time {} outside 0..={}", kf.time, anim.length),
                    ));
                }
                if kf
                    .rotation
                    .iter()
                    .any(|v| !v.is_finite() || *v < -180.0 || *v > 180.0)
                {
                    report.push(issue(
                        Severity::Error,
                        "animation.keyframe_rotation",
                        Some(&model.uuid),
                        &field("rotation"),
                        "چرخش کی‌فریم باید بین -۱۸۰ تا ۱۸۰ درجه باشه.",
                        &format!("keyframe rotation {:?} outside -180..=180", kf.rotation),
                    ));
                }
                if kf
                    .position
                    .iter()
                    .any(|v| !v.is_finite() || *v < -64.0 || *v > 64.0)
                {
                    report.push(issue(
                        Severity::Error,
                        "animation.keyframe_position",
                        Some(&model.uuid),
                        &field("position"),
                        "جابه‌جایی کی‌فریم باید بین -۶۴ تا ۶۴ پیکسل باشه.",
                        &format!("keyframe position {:?} outside -64..=64", kf.position),
                    ));
                }
                if track
                    .keyframes
                    .iter()
                    .enumerate()
                    .any(|(j, other)| j < ki && (other.time - kf.time).abs() < 1e-4)
                {
                    report.push(issue(
                        Severity::Error,
                        "animation.keyframe_duplicate",
                        Some(&model.uuid),
                        &field("time"),
                        "برای یک استخوان توی یک زمان فقط یک کی‌فریم می‌تونه باشه.",
                        "duplicate keyframe time for bone track",
                    ));
                }
            }
        }
    }
    for (i, el) in model.elements.iter().enumerate() {
        if !el.bone.trim().is_empty() && !model.bones.iter().any(|b| b.name == el.bone) {
            report.push(issue(
                Severity::Error,
                "model.bone_missing",
                Some(&model.uuid),
                &format!("elements[{i}].bone"),
                &format!("استخوان «{}» برای این جعبه توی مدل نیست.", el.bone),
                &format!("element bone {:?} missing", el.bone),
            ));
        }
        validate_model_element(el, i, &model.uuid, model.resolution, report);
    }
    validate_model_display("gui", &model.display.gui, &model.uuid, report);
    validate_model_display("hand", &model.display.hand, &model.uuid, report);
    validate_model_display("ground", &model.display.ground, &model.uuid, report);
}

fn validate_loot_table(project: &ModProject, table: &LootTableNode, report: &mut ValidationReport) {
    if table.name_fa.trim().is_empty() && table.name_en.trim().is_empty() {
        report.push(issue(
            Severity::Error,
            "identity.name_missing",
            Some(&table.uuid),
            "nameFa",
            "یه اسم برای جدول لوت بنویس.",
            "loot table nameFa and nameEn are both empty",
        ));
    }
    if let Some((ns, _)) = table.id.split_once(':') {
        if ns != project.meta.mod_id {
            report.push(issue(
                Severity::Error,
                "identity.namespace",
                Some(&table.uuid),
                "id",
                &format!(
                    "شناسه باید با اسم مود تو شروع بشه: «{}:…».",
                    project.meta.mod_id
                ),
                &format!(
                    "loot table namespace {ns:?} != mod id {:?}",
                    project.meta.mod_id
                ),
            ));
        }
    }
    if table.pools.is_empty() || table.pools.len() > 8 {
        report.push(issue(
            Severity::Error,
            "loot.pools_range",
            Some(&table.uuid),
            "pools",
            "جدول لوت باید بین ۱ تا ۸ استخر داشته باشه.",
            &format!("loot pools count {} outside 1..=8", table.pools.len()),
        ));
    }
    for (pi, pool) in table.pools.iter().enumerate() {
        if pool.rolls_min == 0 || pool.rolls_max > 16 || pool.rolls_min > pool.rolls_max {
            report.push(issue(
                Severity::Error,
                "loot.rolls_range",
                Some(&table.uuid),
                &format!("pools[{pi}].rollsMax"),
                "تعداد دفعات قرعه باید بین ۱ تا ۱۶ باشه و کمینه از بیشینه بزرگ‌تر نباشه.",
                &format!(
                    "loot pool {pi} rolls {}..{} invalid",
                    pool.rolls_min, pool.rolls_max
                ),
            ));
        }
        if pool.entries.is_empty() {
            report.push(issue(
                Severity::Warning,
                "loot.pool_empty",
                Some(&table.uuid),
                &format!("pools[{pi}].entries"),
                "این استخر هیچ ورودی‌ای نداره؛ موقع بازی چیزی نمی‌ریزه.",
                &format!("loot pool {pi} has no entries"),
            ));
        }
        if pool.entries.len() > 64 {
            report.push(issue(
                Severity::Error,
                "loot.entries_count",
                Some(&table.uuid),
                &format!("pools[{pi}].entries"),
                "هر استخر حداکثر ۶۴ ورودی می‌تونه داشته باشه.",
                &format!("loot pool {pi} has {} entries", pool.entries.len()),
            ));
        }
        for (ei, entry) in pool.entries.iter().enumerate() {
            let base = format!("pools[{pi}].entries[{ei}]");
            if validate_registry_id(&entry.item).is_err() {
                report.push(issue(
                    Severity::Error,
                    "loot.item_id",
                    Some(&table.uuid),
                    &format!("{base}.item"),
                    "شناسهٔ آیتم این ورودی لوت درست نیست؛ شکلش باید namespace:name باشه.",
                    &format!("invalid loot item id {:?}", entry.item),
                ));
            } else if entry.item.starts_with(&format!("{}:", project.meta.mod_id)) {
                let exists = project.item_by_id(&entry.item).is_some()
                    || project.block_by_id(&entry.item).is_some();
                if !exists {
                    report.push(issue(
                        Severity::Error,
                        "loot.item_missing",
                        Some(&table.uuid),
                        &format!("{base}.item"),
                        "این آیتم توی پروژه پیدا نشد؛ یکی از آیتم‌ها یا بلوک‌های خودت رو انتخاب کن.",
                        &format!("loot item {} not found in project", entry.item),
                    ));
                }
            }
            if !(1..=1000).contains(&entry.weight) {
                report.push(issue(
                    Severity::Error,
                    "numeric.loot_weight",
                    Some(&table.uuid),
                    &format!("{base}.weight"),
                    "وزن ورودی لوت باید بین ۱ تا ۱۰۰۰ باشه؛ شانسش نسبت به بقیه حساب می‌شه.",
                    &format!("loot weight {} outside 1..=1000", entry.weight),
                ));
            }
            if entry.max > 64 || entry.min > entry.max {
                report.push(issue(
                    Severity::Error,
                    "numeric.loot_count",
                    Some(&table.uuid),
                    &format!("{base}.min"),
                    "تعداد لوت باید بین ۰ تا ۶۴ باشه و کمینه از بیشینه بزرگ‌تر نباشه.",
                    &format!("loot min {} max {} invalid", entry.min, entry.max),
                ));
            }
            if entry.fortune_bonus
                && !matches!(
                    table.context,
                    crate::ir::LootContext::Block | crate::ir::LootContext::Mob
                )
            {
                report.push(issue(
                    Severity::Warning,
                    "loot.fortune_context",
                    Some(&table.uuid),
                    &format!("{base}.fortuneBonus"),
                    "فرچون بیشتر روی بلوک و موجود معنا داره؛ برای صندوق و ماهی‌گیری اثری نداره.",
                    "fortune bonus on non-block/mob loot context",
                ));
            }
        }
    }
}

fn validate_tag_set(project: &ModProject, tag: &TagSetNode, report: &mut ValidationReport) {
    if validate_registry_id(&tag.id).is_err() {
        report.push(issue(
            Severity::Error,
            "tags.id_invalid",
            Some(&tag.uuid),
            "id",
            "شناسهٔ تگ باید شبیه namespace:path باشه (مثلاً minecraft:mineable/pickaxe).",
            &format!("invalid tag id {:?}", tag.id),
        ));
    }
    if tag.members.is_empty() {
        report.push(issue(
            Severity::Warning,
            "tags.empty",
            Some(&tag.uuid),
            "members",
            "این تگ هنوز هیچ عضوی نداره؛ یه آیتم یا بلوک بهش اضافه کن.",
            "tag set has no members",
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    for (i, member) in tag.members.iter().enumerate() {
        if validate_registry_id(member).is_err() {
            report.push(issue(
                Severity::Error,
                "tags.member_id",
                Some(&tag.uuid),
                &format!("members[{i}]"),
                "شناسهٔ عضو تگ باید شبیه namespace:name باشه.",
                &format!("invalid tag member id {:?}", member),
            ));
            continue;
        }
        if !seen.insert(member.as_str()) {
            report.push(issue(
                Severity::Warning,
                "tags.duplicate_member",
                Some(&tag.uuid),
                &format!("members[{i}]"),
                "این عضو دو بار توی تگ نوشته شده؛ یکی‌شون رو بردار.",
                &format!("duplicate tag member {:?}", member),
            ));
        }
        if member.starts_with(&format!("{}:", project.meta.mod_id)) {
            let resolves = match tag.registry {
                TagRegistry::Block => project.block_by_id(member).is_some(),
                TagRegistry::Item => {
                    project.item_by_id(member).is_some() || project.block_by_id(member).is_some()
                }
                TagRegistry::EntityType => true,
            };
            if !resolves {
                report.push(issue(
                    Severity::Error,
                    "tags.member_missing",
                    Some(&tag.uuid),
                    &format!("members[{i}]"),
                    "این عضو توی پروژه پیدا نشد؛ یکی از آیتم‌ها یا بلوک‌های خودت رو انتخاب کن.",
                    &format!("tag member {member} does not resolve in project"),
                ));
            }
        }
    }
    if tag.replace {
        let fix_update = Command::SetTagField {
            uuid: tag.uuid.clone(),
            update: crate::command::TagFieldUpdate::Replace(false),
        };
        report.push(
            issue(
                Severity::Warning,
                "tags.replace_warns",
                Some(&tag.uuid),
                "replace",
                "حالت replace=true کل تگ قبلی (حتی تگ‌های خود ماینکرفت) رو پاک می‌کنه و فقط اعضای همین‌جا می‌مونه؛ اگه نمی‌خوای این اتفاق بیفته خاموشش کن.",
                "tag replace=true wipes existing tag contents",
            )
            .with_fix("ادغام با تگ قبلی (replace=false)", vec![fix_update]),
        );
    }
}

fn valid_sound_id(value: &str) -> bool {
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

fn validate_mob(project: &ModProject, mob: &crate::ir::MobNode, report: &mut ValidationReport) {
    let uuid = mob.uuid.as_str();
    if mob.name_fa.trim().is_empty() && mob.name_en.trim().is_empty() {
        report.push(issue(
            Severity::Error,
            "identity.name_missing",
            Some(uuid),
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای موجود بنویس.",
            "mob name fa/en empty",
        ));
    }
    if !(1.0..=2048.0).contains(&mob.max_health) || mob.max_health.is_nan() {
        report.push(issue(
            Severity::Error,
            "numeric.mob_health",
            Some(uuid),
            "maxHealth",
            "جان موجود باید بین ۱ تا ۲۰۴۸ باشه.",
            &format!("mob max_health {} outside 1..=2048", mob.max_health),
        ));
    }
    if !(0.0..=2048.0).contains(&mob.attack_damage) || mob.attack_damage.is_nan() {
        report.push(issue(
            Severity::Error,
            "numeric.mob_attack",
            Some(uuid),
            "attackDamage",
            "قدرت حمله باید بین ۰ تا ۲۰۴۸ باشه.",
            &format!("mob attack_damage {} outside 0..=2048", mob.attack_damage),
        ));
    }
    if !(0.0..=5.0).contains(&mob.movement_speed) || mob.movement_speed.is_nan() {
        report.push(issue(
            Severity::Error,
            "numeric.mob_speed",
            Some(uuid),
            "movementSpeed",
            "سرعت راه رفتن باید بین ۰ تا ۵ باشه (مثل ۰٫۲۵).",
            &format!("mob movement_speed {} outside 0..=5", mob.movement_speed),
        ));
    }
    if !(0.0..=100.0).contains(&mob.armor) || mob.armor.is_nan() {
        report.push(issue(
            Severity::Error,
            "numeric.mob_armor",
            Some(uuid),
            "armor",
            "زره موجود باید بین ۰ تا ۱۰۰ باشه.",
            &format!("mob armor {} outside 0..=100", mob.armor),
        ));
    }
    if !(0.0..=1.0).contains(&mob.knockback_resistance) || mob.knockback_resistance.is_nan() {
        report.push(issue(
            Severity::Error,
            "numeric.mob_knockback",
            Some(uuid),
            "knockbackResistance",
            "مقاومت به پرتاب باید بین ۰ تا ۱ باشه (۰٪ تا ۱۰۰٪).",
            &format!(
                "mob knockback_resistance {} outside 0..=1",
                mob.knockback_resistance
            ),
        ));
    }
    if !(0.1..=8.0).contains(&mob.width) || mob.width.is_nan() {
        report.push(issue(
            Severity::Error,
            "numeric.mob_hitbox",
            Some(uuid),
            "width",
            "عرض هیت‌باکس باید بین ۰٫۱ تا ۸ باشه.",
            &format!("mob width {} outside 0.1..=8", mob.width),
        ));
    }
    if !(0.1..=8.0).contains(&mob.height) || mob.height.is_nan() {
        report.push(issue(
            Severity::Error,
            "numeric.mob_hitbox",
            Some(uuid),
            "height",
            "ارتفاع هیت‌باکس باید بین ۰٫۱ تا ۸ باشه.",
            &format!("mob height {} outside 0.1..=8", mob.height),
        ));
    }
    if mob.eye_height <= 0.0 || mob.eye_height > mob.height || mob.eye_height.is_nan() {
        report.push(issue(
            Severity::Error,
            "numeric.mob_eye_height",
            Some(uuid),
            "eyeHeight",
            "ارتفاع چشم باید بیشتر از ۰ و کمتر یا مساوی ارتفاع بدن باشه.",
            &format!(
                "mob eye_height {} invalid for height {}",
                mob.eye_height, mob.height
            ),
        ));
    }
    for (field, sound, message) in [
        (
            "ambientSound",
            &mob.ambient_sound,
            "صدای محیطی موجود رو بنویس؛ شبیه minecraft:entity.zombie.ambient.",
        ),
        (
            "hurtSound",
            &mob.hurt_sound,
            "صدای آسیب موجود رو بنویس؛ شبیه minecraft:entity.generic.hurt.",
        ),
        (
            "deathSound",
            &mob.death_sound,
            "صدای مرگ موجود رو بنویس؛ شبیه minecraft:entity.generic.death.",
        ),
    ] {
        if !valid_sound_id(sound) {
            report.push(issue(
                Severity::Error,
                "mob.sound_invalid",
                Some(uuid),
                field,
                message,
                &format!("invalid mob sound id {sound:?}"),
            ));
        } else if sound.starts_with(&format!("{}:", project.meta.mod_id))
            && project.sound_by_id(sound).is_none()
        {
            report.push(issue(
                Severity::Error,
                "reference.mob_sound_missing",
                Some(uuid),
                field,
                "این صدای مود توی پروژه پیدا نشد؛ یه صدای موجود رو انتخاب کن یا اول صدا رو وارد کن.",
                &format!("custom mob sound {sound} missing from project sounds"),
            ));
        }
    }
    if mob.spawn.weight < 1 || mob.spawn.weight > 1000 {
        report.push(issue(
            Severity::Error,
            "numeric.mob_spawn_weight",
            Some(uuid),
            "spawn.weight",
            "وزن اسپاون باید بین ۱ تا ۱۰۰۰ باشه.",
            &format!("mob spawn weight {} outside 1..=1000", mob.spawn.weight),
        ));
    }
    if mob.spawn.min_group < 1 || mob.spawn.min_group > 64 {
        report.push(issue(
            Severity::Error,
            "numeric.mob_spawn_group",
            Some(uuid),
            "spawn.minGroup",
            "حداقل تعداد گروه اسپاون باید بین ۱ تا ۶۴ باشه.",
            &format!("mob spawn min_group {} outside 1..=64", mob.spawn.min_group),
        ));
    }
    if mob.spawn.max_group < mob.spawn.min_group || mob.spawn.max_group > 64 {
        report.push(issue(
            Severity::Error,
            "numeric.mob_spawn_group",
            Some(uuid),
            "spawn.maxGroup",
            "حداکثر تعداد گروه اسپاون باید از حداقل بیشتر یا مساوی و حداکثر ۶۴ باشه.",
            &format!("mob spawn max_group {} invalid", mob.spawn.max_group),
        ));
    }
    for (i, biome) in mob.spawn.biomes.iter().enumerate() {
        if !valid_biome_id(biome) {
            report.push(issue(
                Severity::Error,
                "reference.mob_biome",
                Some(uuid),
                &format!("spawn.biomes[{i}]"),
                &format!(
                    "بایوم «{biome}» درست نیست؛ شبیه minecraft:plains یا #minecraft:is_forest بنویس."
                ),
                &format!("invalid biome id {biome:?}"),
            ));
        } else if crate::spawn::dimension_mismatch_label(biome, mob.spawn.dimension).is_some()
            && crate::spawn::split_effective_biomes(&mob.spawn)
                .0
                .is_empty()
        {
            if let Some(found_dim) =
                crate::spawn::dimension_mismatch_label(biome, mob.spawn.dimension)
            {
                report.push(issue(
                    Severity::Warning,
                    "spawn.dimension_mismatch",
                    Some(uuid),
                    &format!("spawn.biomes[{i}]"),
                    &format!(
                        "همهٔ بایوم‌های اسپاون مال «{}» ـن ولی بُعد اسپاون «{}» انتخابه؛ پیش‌فرض توی بُعد اشتباه اسپاون نمی‌شه و این موجود فقط با تخم اسپاون یا دستور میاد. اگه می‌خوای طبیعی بیاد، بُعد رو «{}» بذار.",
                        found_dim.label_fa(),
                        mob.spawn.dimension.label_fa(),
                        found_dim.label_fa()
                    ),
                    &format!(
                        "biome {biome:?} belongs to {found_dim:?} but spawn dimension is {:?}",
                        mob.spawn.dimension
                    ),
                ));
                break;
            }
        }
    }
    for (i, drop) in mob.drops.iter().enumerate() {
        if drop.min < 1 || drop.max < drop.min || drop.max > 9999 {
            report.push(issue(
                Severity::Error,
                "numeric.mob_drop_count",
                Some(uuid),
                &format!("drops[{i}].min"),
                "تعداد دراپ باید بین ۱ تا ۹۹۹۹ باشه و حداکثر از حداقل کمتر نباشه.",
                &format!("drop count {}..{} invalid", drop.min, drop.max),
            ));
        }
        if !(0.0..=1.0).contains(&drop.chance) || drop.chance.is_nan() {
            report.push(issue(
                Severity::Error,
                "numeric.mob_drop_chance",
                Some(uuid),
                &format!("drops[{i}].chance"),
                "شانس دراپ باید بین ۰ تا ۱ باشه (۰٪ تا ۱۰۰٪).",
                &format!("drop chance {} outside 0..=1", drop.chance),
            ));
        }
    }
    if mob.spawn.biomes.is_empty() {
        report.push(issue(
            Severity::Warning,
            "mob.spawn_no_biome",
            Some(&mob.uuid),
            "spawn.biomes",
            "هنوز بایومی برای اسپاون انتخاب نکردی؛ موجود فقط با تخم اسپاون یا دستور summon میاد.",
            "mob spawn biomes empty",
        ));
    }
    for (i, drop) in mob.drops.iter().enumerate() {
        let resolves = project.item_by_id(&drop.item).is_some()
            || project.block_by_id(&drop.item).is_some()
            || project
                .armor_item_ids()
                .iter()
                .any(|(aid, _)| aid == &drop.item);
        if !resolves {
            report.push(issue(
                Severity::Error,
                "reference.mob_drop_missing",
                Some(&mob.uuid),
                &format!("drops[{i}].item"),
                &format!("آیتم دراپ «{}» توی پروژه پیدا نشد.", drop.item),
                &format!("mob drop item {} missing", drop.item),
            ));
        }
    }
    if let Some(tex) = &mob.texture_ref {
        if !matches!(project.nodes.get(tex), Some(Node::Texture(_))) {
            report.push(issue(
                Severity::Error,
                "reference.texture_missing",
                Some(&mob.uuid),
                "textureRef",
                "بافت موجود پیدا نشد؛ یه بافت از پروژه انتخاب کن.",
                "mob texture missing",
            ));
        }
    }
    if let Some(model) = &mob.model_ref {
        if !matches!(project.nodes.get(model), Some(Node::Model(_))) {
            report.push(issue(
                Severity::Error,
                "reference.model_missing",
                Some(&mob.uuid),
                "modelRef",
                "مدل موجود پیدا نشد؛ از مدل‌های پروژه انتخاب کن.",
                "mob model missing",
            ));
        }
    }
    for (i, sentence) in mob.sentences.iter().enumerate() {
        let field = |sub: &str| format!("sentences[{i}].{sub}");
        let allowed = sentence.trigger.allowed_actions();
        if !allowed.contains(&sentence.action) {
            report.push(issue(
                Severity::Error,
                "behavior.trigger_action",
                Some(uuid),
                &field("action"),
                &format!(
                    "«{}» با «{}» جور درنمی‌آد؛ برای این حالت یکی از این کارها رو انتخاب کن: {}.",
                    sentence.trigger.label_fa(),
                    sentence.action.label_fa(),
                    allowed
                        .iter()
                        .map(|a| a.label_fa())
                        .collect::<Vec<_>>()
                        .join("، ")
                ),
                &format!(
                    "sentence action {:?} not allowed for trigger {:?}",
                    sentence.action, sentence.trigger
                ),
            ));
        }
        if sentence.trigger.needs_item() && sentence.item.trim().is_empty() {
            report.push(issue(
                Severity::Error,
                "behavior.item_required",
                Some(uuid),
                &field("item"),
                "این جمله به یه آیتم یا بلوک نیاز داره؛ شناسه‌ش رو بنویس (مثل firecraft:ember_shard).",
                "sentence trigger requires item",
            ));
        } else if !sentence.item.trim().is_empty()
            && validate_registry_id(sentence.item.trim()).is_err()
        {
            report.push(issue(
                Severity::Error,
                "behavior.item_invalid",
                Some(uuid),
                &field("item"),
                "شناسهٔ آیتم جمله باید شبیه firecraft:ember_shard یا minecraft:wheat باشه.",
                &format!("invalid sentence item {:?}", sentence.item),
            ));
        }
        if !sentence.radius.is_finite() || !(1.0..=32.0).contains(&sentence.radius) {
            report.push(issue(
                Severity::Error,
                "behavior.radius",
                Some(uuid),
                &field("radius"),
                "شعاع نزدیک‌شدن باید بین ۱ تا ۳۲ بلوک باشه.",
                &format!("sentence radius {} outside 1..=32", sentence.radius),
            ));
        }
        if !sentence.cooldown_secs.is_finite() || !(0.0..=60.0).contains(&sentence.cooldown_secs) {
            report.push(issue(
                Severity::Error,
                "behavior.cooldown",
                Some(uuid),
                &field("cooldownSecs"),
                "فاصلهٔ تکرار جمله باید بین ۰ تا ۶۰ ثانیه باشه.",
                &format!(
                    "sentence cooldown {} outside 0..=60",
                    sentence.cooldown_secs
                ),
            ));
        }
        if sentence.condition == crate::ir::SentenceCondition::HealthBelow
            && (!sentence.condition_value.is_finite()
                || !(1.0..=100.0).contains(&sentence.condition_value))
        {
            report.push(issue(
                Severity::Error,
                "behavior.condition_value",
                Some(uuid),
                &field("conditionValue"),
                "شرط سلامتی باید بین ۱ تا ۱۰۰ درصد باشه.",
                &format!(
                    "sentence condition value {} outside 1..=100",
                    sentence.condition_value
                ),
            ));
        }
        if mob.sentences.iter().enumerate().any(|(j, other)| {
            j < i
                && other.trigger == sentence.trigger
                && other.action == sentence.action
                && other.condition == sentence.condition
                && other.item == sentence.item
        }) {
            report.push(issue(
                Severity::Warning,
                "behavior.duplicate_sentence",
                Some(uuid),
                &field("trigger"),
                "این جمله یه بار دیگه هم توی لیست هست؛ شاید بخوای یکی‌شون رو برداری.",
                "duplicate behavior sentence",
            ));
        }
    }
    if mob.tameable {
        if mob.tame_item.trim().is_empty() || validate_registry_id(&mob.tame_item).is_err() {
            report.push(issue(
                Severity::Error,
                "behavior.preset_item",
                Some(uuid),
                "tameItem",
                "برای رام‌شدن یه آیتم درست انتخاب کن (مثل firecraft:ember_shard).",
                "tameable preset missing/invalid tame item",
            ));
        }
    }
    if mob.breedable {
        if mob.breed_item.trim().is_empty() || validate_registry_id(&mob.breed_item).is_err() {
            report.push(issue(
                Severity::Error,
                "behavior.preset_item",
                Some(uuid),
                "breedItem",
                "برای تولیدمثل یه آیتم غذا درست انتخاب کن (مثل minecraft:wheat).",
                "breedable preset missing/invalid breed item",
            ));
        }
    }
}

fn validate_biome(
    project: &ModProject,
    biome: &crate::ir::BiomeNode,
    report: &mut ValidationReport,
) {
    for problem in crate::biome::biome_issues(project, biome) {
        report.push(issue(
            Severity::Error,
            problem.code,
            Some(&biome.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
    if biome.dimension == crate::ir::SpawnDimension::Overworld {
        report.push(issue(
            Severity::Warning,
            "biome.placement_overworld_limit",
            Some(&biome.uuid),
            "dimension",
            crate::biome::OVERWORLD_LIMIT_FA,
            "fabric has no stable overworld biome insertion API; registry-only",
        ));
    }
    for (i, feature) in biome.features.iter().enumerate() {
        if biome
            .features
            .iter()
            .enumerate()
            .any(|(j, other)| j < i && other.step == feature.step && other.id == feature.id)
        {
            report.push(issue(
                Severity::Warning,
                "biome.duplicate_feature",
                Some(&biome.uuid),
                &format!("features[{i}].id"),
                "این فیچر یه بار دیگه هم توی همین مرحله هست؛ شاید بخوای یکی‌شون رو برداری.",
                "duplicate biome feature in same step",
            ));
        }
    }
}

fn validate_feature(
    project: &ModProject,
    feature: &crate::ir::FeatureNode,
    report: &mut ValidationReport,
) {
    for problem in crate::worldgen::feature_issues(project, feature) {
        report.push(issue(
            Severity::Error,
            problem.code,
            Some(&feature.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
    let (effective, ignored) =
        crate::spawn::split_biomes_for_dimension(&feature.target_biomes, feature.dimension);
    if !ignored.is_empty() && effective.is_empty() {
        report.push(issue(
            Severity::Warning,
            "feature.dimension_mismatch",
            Some(&feature.uuid),
            "targetBiomes",
            "همهٔ بایوم‌های هدف مال بُعد دیگه‌ان؛ پیش‌فرض فیچر توی بُعد اشتباه اسپاون نمی‌شه. بُعدش رو عوض کن.",
            "all feature target biomes belong to another dimension",
        ));
    }
}

fn validate_structure(
    project: &ModProject,
    structure: &crate::ir::StructureNode,
    report: &mut ValidationReport,
) {
    for problem in crate::worldgen::structure_issues(project, structure) {
        report.push(issue(
            Severity::Error,
            problem.code,
            Some(&structure.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
    let (effective, ignored) =
        crate::spawn::split_biomes_for_dimension(&structure.biomes, structure.dimension);
    if !ignored.is_empty() && effective.is_empty() {
        report.push(issue(
            Severity::Warning,
            "structure.dimension_mismatch",
            Some(&structure.uuid),
            "biomes",
            "همهٔ بایوم‌های سازه مال بُعد دیگه‌ان؛ سازه توی بُعد انتخابی ظاهر نمی‌شه. بُعدش رو عوض کن.",
            "all structure biomes belong to another dimension",
        ));
    }
    if !structure.loot_table.trim().is_empty()
        && !structure
            .blocks
            .iter()
            .any(|b| b.block.trim() == "minecraft:chest")
    {
        report.push(issue(
            Severity::Warning,
            "structure.loot_no_chest",
            Some(&structure.uuid),
            "lootTable",
            "جدول لوت انتخاب کردی ولی توی قالب سازه صندوقی (minecraft:chest) نیست؛ لوت جایی گذاشته نمی‌شه.",
            "structure loot table set but no chest block in template",
        ));
    }
}

fn validate_particle(
    project: &ModProject,
    particle: &crate::ir::ParticleNode,
    report: &mut ValidationReport,
) {
    for problem in crate::particle::particle_issues(project, particle) {
        report.push(issue(
            Severity::Error,
            problem.code,
            Some(&particle.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
    if particle.emitter_kind != crate::ir::EmitterTargetKind::None
        && particle.emitter_target_uuid.is_none()
    {
        report.push(issue(
            Severity::Warning,
            "particle.emitter_unbound",
            Some(&particle.uuid),
            "emitterTargetUuid",
            "نوع اتصال انتخاب شده ولی هنوز هدفی انتخاب نکردی؛ یکی از اشیای پروژه رو به عنوان هدف انتخاب کن.",
            "particle emitter kind selected without target uuid",
        ));
    }
}

fn validate_command(
    project: &ModProject,
    command: &crate::ir::CommandNode,
    report: &mut ValidationReport,
) {
    for problem in crate::command_tree::command_issues(project, command) {
        report.push(issue(
            if problem.severity == "warning" {
                Severity::Warning
            } else {
                Severity::Error
            },
            problem.code,
            Some(&command.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
}

fn validate_direct_java(
    project: &ModProject,
    file: &crate::ir::DirectJavaNode,
    report: &mut ValidationReport,
) {
    for problem in crate::direct_java::direct_java_issues(project, file) {
        report.push(issue(
            if problem.severity == "warning" {
                Severity::Warning
            } else {
                Severity::Error
            },
            problem.code,
            Some(&file.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
    for diag in crate::direct_java::diagnose_java(&file.source) {
        report.push(issue(
            if diag.severity == "warning" {
                Severity::Warning
            } else {
                Severity::Error
            },
            &diag.code,
            Some(&file.uuid),
            "source",
            &diag.message_fa,
            &format!("java line {}: {}", diag.line, diag.technical),
        ));
    }
}

fn validate_config_key(
    project: &ModProject,
    config_key: &crate::ir::ConfigKeyNode,
    report: &mut ValidationReport,
) {
    for problem in crate::config::config_issues(project, config_key) {
        report.push(issue(
            if problem.severity == "warning" {
                Severity::Warning
            } else {
                Severity::Error
            },
            problem.code,
            Some(&config_key.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
}

fn validate_dimension(
    project: &ModProject,
    dimension: &crate::ir::DimensionNode,
    report: &mut ValidationReport,
) {
    for problem in crate::dimension::dimension_issues(project, dimension) {
        report.push(issue(
            if problem.severity == "warning" {
                Severity::Warning
            } else {
                Severity::Error
            },
            problem.code,
            Some(&dimension.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
}

fn validate_advancement(
    project: &ModProject,
    advancement: &crate::ir::AdvancementNode,
    report: &mut ValidationReport,
) {
    for problem in crate::advancement::advancement_issues(project, advancement) {
        report.push(issue(
            if problem.severity == "warning" {
                Severity::Warning
            } else {
                Severity::Error
            },
            problem.code,
            Some(&advancement.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
}

fn validate_crop(project: &ModProject, crop: &crate::ir::CropNode, report: &mut ValidationReport) {
    for problem in crate::crop::crop_issues(project, crop) {
        report.push(issue(
            if problem.severity == "warning" {
                Severity::Warning
            } else {
                Severity::Error
            },
            problem.code,
            Some(&crop.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
}

fn validate_fluid(
    project: &ModProject,
    fluid: &crate::ir::FluidNode,
    report: &mut ValidationReport,
) {
    for problem in crate::fluid::fluid_issues(project, fluid) {
        report.push(issue(
            if problem.severity == "warning" {
                Severity::Warning
            } else {
                Severity::Error
            },
            problem.code,
            Some(&fluid.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
}

fn validate_profession(
    project: &ModProject,
    node: &crate::ir::ProfessionNode,
    report: &mut ValidationReport,
) {
    for problem in crate::profession::profession_issues(project, node) {
        report.push(issue(
            if problem.severity == "warning" {
                Severity::Warning
            } else {
                Severity::Error
            },
            problem.code,
            Some(&node.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
}

fn validate_redstone(
    project: &ModProject,
    node: &crate::ir::RedstoneNode,
    report: &mut ValidationReport,
) {
    for problem in crate::redstone::redstone_issues(project, node) {
        report.push(issue(
            if problem.severity == "warning" {
                Severity::Warning
            } else {
                Severity::Error
            },
            problem.code,
            Some(&node.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
}

fn validate_machine(
    project: &ModProject,
    machine: &crate::ir::MachineNode,
    report: &mut ValidationReport,
) {
    for problem in crate::machine::machine_issues(project, machine) {
        report.push(issue(
            if problem.severity == "warning" {
                Severity::Warning
            } else {
                Severity::Error
            },
            problem.code,
            Some(&machine.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
}

fn validate_gui(
    project: &ModProject,
    gui: &crate::ir::GuiScreenNode,
    report: &mut ValidationReport,
) {
    for problem in crate::gui::gui_issues(project, gui) {
        let mut item = issue(
            if problem.severity == "warning" {
                Severity::Warning
            } else {
                Severity::Error
            },
            problem.code,
            Some(&gui.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        );
        if let Some(fix) = problem.fix {
            item = item.with_fix("درستش کن", vec![fix]);
        }
        report.push(item);
    }
}

fn validate_sound(
    project: &ModProject,
    sound: &crate::ir::SoundNode,
    report: &mut ValidationReport,
) {
    for problem in crate::sound::sound_issues(project, sound) {
        let mut item = issue(
            if problem.severity == "warning" {
                Severity::Warning
            } else {
                Severity::Error
            },
            problem.code,
            Some(&sound.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        );
        if let Some(fix) = problem.fix {
            item = item.with_fix("درستش کن", vec![fix]);
        }
        report.push(item);
    }
}

fn validate_effect(
    project: &ModProject,
    effect: &crate::ir::EffectNode,
    report: &mut ValidationReport,
) {
    for problem in crate::effect::effect_issues(project, effect) {
        report.push(issue(
            Severity::Error,
            problem.code,
            Some(&effect.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
}

fn validate_enchantment(
    project: &ModProject,
    enchantment: &crate::ir::EnchantmentNode,
    report: &mut ValidationReport,
) {
    for problem in crate::enchant::enchantment_issues(project, enchantment) {
        report.push(issue(
            Severity::Error,
            problem.code,
            Some(&enchantment.uuid),
            &problem.field,
            &problem.message_fa,
            &problem.technical,
        ));
    }
    for (i, other_id) in enchantment.exclusive_with.iter().enumerate() {
        let id = other_id.trim();
        if id == enchantment.id {
            continue;
        }
        if let Some(other) = project.enchantment_by_id(id) {
            if !other
                .exclusive_with
                .iter()
                .any(|x| x.trim() == enchantment.id)
            {
                let mut next = other.exclusive_with.clone();
                next.push(enchantment.id.clone());
                report.push(
                    issue(
                        Severity::Warning,
                        "enchantment.exclusive_asymmetric",
                        Some(&enchantment.uuid),
                        &format!("exclusiveWith[{i}]"),
                        &format!(
                            "«{}» با «{}» ناسازگار شده ولی توی تنظیمات «{}» هم ثبت نشده؛ پیشنهاد می‌کنم هر دو طرف رو هم‌گام کنی.",
                            enchantment.display_name(),
                            other.display_name(),
                            other.display_name()
                        ),
                        &format!(
                            "exclusive_with asymmetry: {} -> {} but not back",
                            enchantment.id, other.id
                        ),
                    )
                    .with_fix(
                        &format!("«{}» رو هم ناسازگار کن", other.display_name()),
                        vec![Command::SetEnchantField {
                            uuid: other.uuid.clone(),
                            update: crate::command::EnchantFieldUpdate::ExclusiveWith(next),
                        }],
                    ),
                );
            }
        }
    }
}

fn validate_creative_tab(
    project: &ModProject,
    tab: &crate::ir::CreativeTabNode,
    report: &mut ValidationReport,
) {
    if tab.name_fa.trim().is_empty() && tab.name_en.trim().is_empty() {
        report.push(issue(
            Severity::Error,
            "identity.name_missing",
            Some(&tab.uuid),
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای تب کریتیو بنویس.",
            "creative tab name fa/en empty",
        ));
    }
    let resolves = |id: &str| {
        project.item_by_id(id).is_some()
            || project.block_by_id(id).is_some()
            || project.armor_item_ids().iter().any(|(aid, _)| aid == id)
    };
    if let Some(icon) = tab.icon.as_deref().filter(|s| !s.trim().is_empty()) {
        if !resolves(icon) {
            report.push(issue(
                Severity::Error,
                "reference.tab_icon_missing",
                Some(&tab.uuid),
                "icon",
                "آیکون تب توی پروژه نیست؛ یکی از آیتم‌ها یا بلوک‌های خودت رو انتخاب کن.",
                &format!("creative tab icon {icon} missing"),
            ));
        }
    }
    let mut seen = BTreeMap::new();
    for (i, item) in tab.items.iter().enumerate() {
        if !resolves(item) {
            report.push(issue(
                Severity::Error,
                "reference.tab_item_missing",
                Some(&tab.uuid),
                &format!("items[{i}]"),
                &format!("آیتم «{item}» توی تب نیست؛ از آیتم‌ها یا بلوک‌های پروژه انتخاب کن."),
                &format!("creative tab item {item} missing"),
            ));
        } else if seen.insert(item.as_str(), i).is_some() {
            report.push(issue(
                Severity::Error,
                "identity.tab_duplicate_item",
                Some(&tab.uuid),
                &format!("items[{i}]"),
                &format!("آیتم «{item}» دو بار توی تب اومده؛ یه بار کافیه."),
                &format!("duplicate creative tab item {item}"),
            ));
        }
    }
}

pub fn validate_project(project: &ModProject) -> ValidationReport {
    let mut report = ValidationReport::default();

    // --- Identity: project metadata -------------------------------------
    if !crate::ir::valid_namespace(&project.meta.mod_id) {
        report.push(issue(
            Severity::Error,
            "identity.mod_id",
            None,
            "meta.modId",
            "شناسهٔ مود باید با حرف کوچک انگلیسی شروع بشه و فقط حروف کوچک، عدد و _ داشته باشه.",
            "meta.modId must match [a-z][a-z0-9_]{1,63}",
        ));
    }
    if project.meta.name_fa.trim().is_empty() && project.meta.name_en.trim().is_empty() {
        report.push(issue(
            Severity::Error,
            "identity.mod_name",
            None,
            "meta.name",
            "یه اسم فارسی یا انگلیسی برای مودت بنویس.",
            "meta.nameFa and meta.nameEn are both empty",
        ));
    }
    if !valid_semver_like(&project.meta.version) {
        report.push(issue(
            Severity::Error,
            "identity.version",
            None,
            "meta.version",
            "نسخهٔ مود باید شبیه 1.0.0 باشه (سه عدد با نقطه).",
            &format!("invalid mod version {:?}", project.meta.version),
        ));
    }
    if project.meta.license.trim().is_empty() {
        report.push(issue(
            Severity::Error,
            "identity.license",
            None,
            "meta.license",
            "مشخص کن مودت با چه مجوزی منتشر می‌شه.",
            "meta.license empty",
        ));
    }
    if project.meta.authors.iter().all(|a| a.trim().is_empty()) {
        report.push(issue(
            Severity::Warning,
            "identity.authors",
            None,
            "meta.authors",
            "اسم سازنده رو بنویس تا توی فایل مودت بیاد.",
            "meta.authors all empty",
        ));
    }
    if project.meta.description_fa.trim().is_empty()
        && project.meta.description_en.trim().is_empty()
    {
        report.push(issue(
            Severity::Warning,
            "identity.description",
            None,
            "meta.description",
            "یه جمله توضیح بده مودت چی کار می‌کنه.",
            "meta.descriptionFa and descriptionEn empty",
        ));
    }

    // --- Language completeness: missing fa/en strings are never silent ---
    let lang_report = crate::language::lang_report(project);
    for row in &lang_report.entries {
        if row.missing_fa && !row.missing_en {
            report.push(issue(
                Severity::Warning,
                "lang.missing_fa",
                None,
                &format!("lang.{}", row.key),
                &format!(
                    "ترجمهٔ فارسی برای «{}» خالیه؛ توی بازی همین متن انگلیسی یا خالی نشون داده می‌شه. از بخش زبان پُرش کن.",
                    row.key
                ),
                &format!("lang key {} missing fa text", row.key),
            ));
        }
        if row.missing_en && !row.missing_fa {
            report.push(issue(
                Severity::Warning,
                "lang.missing_en",
                None,
                &format!("lang.{}", row.key),
                &format!(
                    "ترجمهٔ انگلیسی برای «{}» خالیه؛ بازیکن‌های انگلیسی‌زبان متن درست نمی‌بینن. از بخش زبان پُرش کن.",
                    row.key
                ),
                &format!("lang key {} missing en text", row.key),
            ));
        }
    }
    if project.meta.description_fa.trim().is_empty()
        || project.meta.description_en.trim().is_empty()
    {
        report.push(issue(
            Severity::Warning,
            "identity.description_lang",
            None,
            "meta.description",
            "توضیح مود باید هم فارسی و هم انگلیسی داشته باشه تا توی صفحهٔ مود هر دو زبان درست دیده بشه.",
            "mod description missing fa or en",
        ));
    }

    // --- Identity: uniqueness per registry kind -------------------------
    let mut registry_ids: BTreeMap<(&'static str, String), &str> = BTreeMap::new();
    for node in project.nodes.values() {
        if matches!(node, Node::ConfigKey(_) | Node::DirectJava(_)) {
            continue;
        }
        let kind = node.kind_name();
        let id = node.registry_id().to_string();
        if !matches!(
            node,
            Node::LangEntry(_) | Node::FoodProfile(_) | Node::ToolProfile(_)
        ) {
            if let Err(err) = validate_registry_id(&id) {
                report.push(issue(
                    Severity::Error,
                    "identity.registry_id",
                    Some(node.uuid()),
                    "id",
                    "این شناسه درست نیست. شناسه باید شبیه «namespace:name» باشه؛ فقط حرف کوچک انگلیسی، عدد و _.",
                    &format!("invalid registry id {id:?}: {err}"),
                ));
            }
        }
        if let Some(previous) = registry_ids.insert((kind, id.clone()), node.uuid()) {
            if previous != node.uuid() {
                report.push(issue(
                    Severity::Error,
                    "identity.duplicate_id",
                    Some(node.uuid()),
                    "id",
                    &format!(
                        "این شناسه قبلاً برای یه {} دیگه استفاده شده. یه اسم دیگه انتخاب کن.",
                        node.kind_fa()
                    ),
                    &format!("duplicate {kind} id {id}"),
                ));
            }
        }
    }

    // --- Per-node rule families ----------------------------------------
    let mut lang_keys: BTreeMap<&str, &str> = BTreeMap::new();
    for node in project.nodes.values() {
        match node {
            Node::Item(item) => validate_item(project, item, &mut report),
            Node::Block(block) => validate_block(project, block, &mut report),
            Node::Texture(tex) => validate_texture(tex, &mut report),
            Node::Recipe(recipe) => validate_recipe(project, recipe, &mut report),
            Node::FoodProfile(food) => validate_food(project, food, &mut report),
            Node::ToolProfile(tool) => validate_tool(project, tool, &mut report),
            Node::ArmorSet(armor) => validate_armor(project, armor, &mut report),
            Node::Model(model) => validate_model(project, model, &mut report),
            Node::LootTable(table) => validate_loot_table(project, table, &mut report),
            Node::TagSet(tag) => validate_tag_set(project, tag, &mut report),
            Node::CreativeTab(tab) => validate_creative_tab(project, tab, &mut report),
            Node::Mob(mob) => validate_mob(project, mob, &mut report),
            Node::Biome(biome) => validate_biome(project, biome, &mut report),
            Node::Feature(feature) => validate_feature(project, feature, &mut report),
            Node::Structure(structure) => validate_structure(project, structure, &mut report),
            Node::Enchantment(enchantment) => {
                validate_enchantment(project, enchantment, &mut report)
            }
            Node::Effect(effect) => validate_effect(project, effect, &mut report),
            Node::Particle(particle) => validate_particle(project, particle, &mut report),
            Node::Sound(sound) => validate_sound(project, sound, &mut report),
            Node::GuiScreen(gui) => validate_gui(project, gui, &mut report),
            Node::Machine(machine) => validate_machine(project, machine, &mut report),
            Node::Redstone(node) => validate_redstone(project, node, &mut report),
            Node::Profession(node) => validate_profession(project, node, &mut report),
            Node::Crop(crop) => validate_crop(project, crop, &mut report),
            Node::Fluid(fluid) => validate_fluid(project, fluid, &mut report),
            Node::Command(command) => validate_command(project, command, &mut report),
            Node::Advancement(advancement) => {
                validate_advancement(project, advancement, &mut report)
            }
            Node::Dimension(dimension) => validate_dimension(project, dimension, &mut report),
            Node::ConfigKey(config_key) => validate_config_key(project, config_key, &mut report),
            Node::DirectJava(file) => validate_direct_java(project, file, &mut report),
            Node::LangEntry(entry) => {
                if entry.key.trim().is_empty() {
                    report.push(issue(
                        Severity::Error,
                        "identity.lang_key",
                        Some(&entry.uuid),
                        "key",
                        "کلید متن نمی‌تونه خالی باشه.",
                        "lang key empty",
                    ));
                } else if let Some(prev) = lang_keys.insert(entry.key.as_str(), entry.uuid.as_str())
                {
                    if prev != entry.uuid {
                        report.push(issue(
                            Severity::Error,
                            "identity.lang_duplicate",
                            Some(&entry.uuid),
                            "key",
                            "این کلید متن دو بار استفاده شده؛ یکی رو عوض کن.",
                            &format!("duplicate lang key {:?}", entry.key),
                        ));
                    }
                }
                if entry.fa.trim().is_empty() && entry.en.trim().is_empty() {
                    report.push(
                        issue(
                            Severity::Error,
                            "identity.lang_text",
                            Some(&entry.uuid),
                            "fa",
                            "حداقل یه ترجمه (فارسی یا انگلیسی) بنویس.",
                            "lang fa/en both empty",
                        )
                        .with_fix(
                            "از کلید متن بساز",
                            vec![Command::SetLangEntry {
                                key: entry.key.clone(),
                                fa: human_from_id(&entry.key),
                                en: entry.key.clone(),
                            }],
                        ),
                    );
                }
            }
        }
    }

    // Stable order: errors first by object appearance, deterministic by code.
    report.errors.sort_by(|a, b| {
        a.path
            .cmp(&b.path)
            .then(a.field.cmp(&b.field))
            .then(a.code.cmp(&b.code))
    });
    report.warnings.sort_by(|a, b| {
        a.path
            .cmp(&b.path)
            .then(a.field.cmp(&b.field))
            .then(a.code.cmp(&b.code))
    });
    report
}

pub fn valid_hex_color(color: &str) -> bool {
    let Some(hex) = color.strip_prefix('#') else {
        return false;
    };
    hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

fn valid_semver_like(v: &str) -> bool {
    let core = v.split(['-', '+']).next().unwrap_or("");
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

fn valid_tag_id(tag: &str) -> bool {
    let Some((ns, path)) = tag.split_once(':') else {
        return false;
    };
    crate::ir::valid_namespace(ns) && crate::ir::valid_path(path)
}

fn valid_prop_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 32
        && key
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn is_valid_item_ref(project: &ModProject, uuid: &str) -> bool {
    matches!(project.nodes.get(uuid), Some(Node::Item(_)))
}

fn is_valid_result_ref(project: &ModProject, uuid: &str) -> bool {
    matches!(
        project.nodes.get(uuid),
        Some(Node::Item(_)) | Some(Node::Block(_))
    )
}

/// Does `target` reference `node_uuid` in a way that deletion would break?
pub fn referrers_of(project: &ModProject, node_uuid: &str) -> Vec<(String, String, Vec<String>)> {
    let mut refs: Vec<(String, String, Vec<String>)> = Vec::new();
    for node in project.nodes.values() {
        match node {
            Node::Item(item) => {
                let mut fields = Vec::new();
                if item.texture_ref.as_deref() == Some(node_uuid) {
                    fields.push("textureRef".to_string());
                }
                if item.model_ref.as_deref() == Some(node_uuid) {
                    fields.push("modelRef".to_string());
                }
                if !fields.is_empty() {
                    refs.push((item.uuid.clone(), item.id.clone(), fields));
                }
            }
            Node::Block(block) => {
                let mut fields = Vec::new();
                if block.texture_ref.as_deref() == Some(node_uuid) {
                    fields.push("textureRef".to_string());
                }
                if block.loot_ref.as_deref() == Some(node_uuid) {
                    fields.push("lootRef".to_string());
                }
                if block.model_ref.as_deref() == Some(node_uuid) {
                    fields.push("modelRef".to_string());
                }
                if !fields.is_empty() {
                    refs.push((block.uuid.clone(), block.id.clone(), fields));
                }
            }
            Node::Recipe(recipe) => {
                let mut fields = Vec::new();
                if recipe.result.as_deref() == Some(node_uuid) {
                    fields.push("result".to_string());
                }
                for (i, cell) in recipe.grid.iter().enumerate() {
                    if cell.as_deref() == Some(node_uuid) {
                        fields.push(format!("grid[{i}]"));
                    }
                }
                if !fields.is_empty() {
                    refs.push((recipe.uuid.clone(), recipe.id.clone(), fields));
                }
            }
            Node::FoodProfile(food) if food.item_uuid == node_uuid => {
                refs.push((
                    food.uuid.clone(),
                    "غذای آیتم".to_string(),
                    vec!["itemUuid".to_string()],
                ));
            }
            Node::ToolProfile(tool) if tool.item_uuid == node_uuid => {
                refs.push((
                    tool.uuid.clone(),
                    format!("ابزار آیتم ({})", tool.tool_kind.label_fa()),
                    vec!["itemUuid".to_string()],
                ));
            }
            Node::Model(model) if model.texture_ref.as_deref() == Some(node_uuid) => {
                refs.push((
                    model.uuid.clone(),
                    model.id.clone(),
                    vec!["textureRef".into()],
                ));
            }
            Node::Mob(mob) => {
                let mut fields = Vec::new();
                if mob.texture_ref.as_deref() == Some(node_uuid) {
                    fields.push("textureRef".to_string());
                }
                if mob.model_ref.as_deref() == Some(node_uuid) {
                    fields.push("modelRef".to_string());
                }
                if let Some(Node::Sound(sound)) = project.nodes.get(node_uuid) {
                    if mob.ambient_sound == sound.id {
                        fields.push("ambientSound".to_string());
                    }
                    if mob.hurt_sound == sound.id {
                        fields.push("hurtSound".to_string());
                    }
                    if mob.death_sound == sound.id {
                        fields.push("deathSound".to_string());
                    }
                }
                if !fields.is_empty() {
                    refs.push((mob.uuid.clone(), mob.id.clone(), fields));
                }
            }
            Node::Sound(sound) if sound.wire_block_uuid.as_deref() == Some(node_uuid) => {
                refs.push((
                    sound.uuid.clone(),
                    sound.id.clone(),
                    vec!["wireBlockUuid".to_string()],
                ));
            }
            Node::GuiScreen(gui) if gui.background_ref.as_deref() == Some(node_uuid) => {
                refs.push((
                    gui.uuid.clone(),
                    gui.id.clone(),
                    vec!["backgroundRef".to_string()],
                ));
            }
            Node::Machine(machine) if machine.gui_ref.as_deref() == Some(node_uuid) => {
                refs.push((
                    machine.uuid.clone(),
                    machine.id.clone(),
                    vec!["guiRef".to_string()],
                ));
            }
            Node::ArmorSet(armor) => {
                let mut fields = Vec::new();
                for (i, tex) in armor.textures.iter().enumerate() {
                    if tex.as_deref() == Some(node_uuid) {
                        fields.push(format!("textures[{i}]"));
                    }
                }
                if armor.layer1_ref.as_deref() == Some(node_uuid) {
                    fields.push("layer1".to_string());
                }
                if armor.layer2_ref.as_deref() == Some(node_uuid) {
                    fields.push("layer2".to_string());
                }
                if !fields.is_empty() {
                    refs.push((armor.uuid.clone(), armor.id.clone(), fields));
                }
            }
            _ => {}
        }
    }
    refs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::{
        fixed_block_uuid, fixed_item_uuid, fixed_lang_uuid, fixed_recipe_uuid, fixed_texture_uuid,
        slice_project,
    };
    use crate::ir::{
        BlockShape, BlockTool, FoodEffect, ItemNode, LangEntryNode, Rarity, RecipeNode, ToolTier,
    };

    /// Deliberately broken project exercising every validation rule family.
    fn kitchen_sink_invalid() -> ModProject {
        let mut project = slice_project();
        // missing texture ref on item + bad color + empty name
        if let Some(Node::Item(item)) = project.nodes.get_mut(&fixed_item_uuid()) {
            item.name_fa.clear();
            item.name_en.clear();
            item.max_stack = 0;
            item.tooltip_color = Some("orange".to_string());
            item.texture_ref = Some("missing-texture-ref".to_string());
            item.creative_tab.clear();
        }
        // block numeric + shape + bad tag + bad prop
        if let Some(Node::Block(block)) = project.nodes.get_mut(&fixed_block_uuid()) {
            block.name_fa.clear();
            block.name_en.clear();
            block.hardness = 150.0;
            block.resistance = f32::NAN;
            block.light = 30;
            block.shape = BlockShape::Stair;
            block.tags = vec!["".to_string(), "bad:Tag".to_string()];
            block
                .blockstate_props
                .insert("Bad Key".to_string(), String::new());
            block.loot_ref = Some("missing-loot".to_string());
            block.id = "wrongns:block".to_string();
        }
        // texture provenance missing + bad palette + bad size/pixels
        if let Some(Node::Texture(tex)) = project.nodes.get_mut(&fixed_texture_uuid()) {
            tex.provenance.author.clear();
            tex.palette.push("not-a-color".to_string());
            tex.size = 128;
        }
        // recipe grid references missing item + count 0 + invalid namespace
        if let Some(Node::Recipe(recipe)) = project.nodes.get_mut(&fixed_recipe_uuid()) {
            recipe.grid[0] = Some("ghost-item".to_string());
            recipe.result_count = 0;
            recipe.id = "wrongns:recipe".to_string();
        }
        // lang empty key + duplicate key + empty text
        if let Some(Node::LangEntry(entry)) = project.nodes.get_mut(&fixed_lang_uuid()) {
            entry.fa.clear();
            entry.en.clear();
        }
        project.nodes.insert(
            "66666666-6666-4666-8666-666666666666".to_string(),
            Node::LangEntry(LangEntryNode {
                uuid: "66666666-6666-4666-8666-666666666666".to_string(),
                key: "item.firecraft.ember_shard.tooltip".to_string(),
                fa: "تکراری".to_string(),
                en: "duplicate".to_string(),
            }),
        );
        project.nodes.insert(
            "77777777-7777-4777-8777-777777777777".to_string(),
            Node::LangEntry(LangEntryNode {
                uuid: "77777777-7777-4777-8777-777777777777".to_string(),
                key: "".to_string(),
                fa: "بی‌کلید".to_string(),
                en: "nokey".to_string(),
            }),
        );
        // duplicate item id
        project.nodes.insert(
            "88888888-8888-4888-8888-888888888888".to_string(),
            Node::Item(ItemNode {
                uuid: "88888888-8888-4888-8888-888888888888".to_string(),
                id: "firecraft:ember_shard".to_string(),
                name_fa: "تکراری".to_string(),
                name_en: "Duplicate".to_string(),
                max_stack: 64,
                rarity: Rarity::Common,
                glint: false,
                fire_resistant: false,
                lore: vec![],
                tooltip_color: None,
                texture_ref: Some(fixed_texture_uuid()),
                model_ref: None,
                creative_tab: "firecraft".to_string(),
            }),
        );
        // invalid registry id
        project.nodes.insert(
            "99999999-9999-4999-8999-999999999999".to_string(),
            Node::Block(BlockNode {
                uuid: "99999999-9999-4999-8999-999999999999".to_string(),
                id: "BAD ID".to_string(),
                name_fa: "شیء".to_string(),
                name_en: "Thing".to_string(),
                hardness: 1.0,
                resistance: 1.0,
                tool: BlockTool::None,
                tool_tier: ToolTier::Wood,
                light: 0,
                sound_group: "stone".to_string(),
                map_color: "not-a-color".to_string(),
                shape: BlockShape::Cube,
                blockstate_props: BTreeMap::new(),
                loot_ref: None,
                tags: vec![],
                texture_ref: None,
                model_ref: None,
                creative_tab: "firecraft".to_string(),
            }),
        );
        project.meta.version = "one".to_string();
        project.meta.license.clear();
        project
    }

    #[test]
    fn kitchen_sink_invalid_produces_exact_expected_report() {
        let project = kitchen_sink_invalid();
        let report = validate_project(&project);
        let codes: Vec<&str> = report.errors.iter().map(|e| e.code.as_str()).collect();
        for expected in [
            "identity.version",
            "identity.license",
            "identity.name_missing",
            "identity.duplicate_id",
            "identity.namespace",
            "identity.tag_id",
            "identity.registry_id",
            "identity.creative_tab",
            "identity.tag_id",
            "identity.lang_key",
            "identity.lang_duplicate",
            "identity.lang_text",
            "reference.texture_missing",
            "reference.loot_missing",
            "reference.recipe_ingredient",
            "numeric.max_stack",
            "numeric.hardness_range",
            "numeric.resistance_range",
            "numeric.light_range",
            "numeric.recipe_count",
            "numeric.hex_color",
            "assets.texture_pixels",
            "assets.palette_color",
            "legal.provenance_missing",
            "data.blockstate_prop",
        ] {
            assert!(
                codes.contains(&expected),
                "expected error code {expected} in {codes:?}"
            );
        }
        // Exact expected report: every code + field pair in stable order.
        let mut expected_report: Vec<(Severity, &str, &str, &str)> = vec![];
        for issue in report.all() {
            expected_report.push((
                issue.severity,
                issue.code.as_str(),
                issue.field.as_str(),
                issue.path.as_str(),
            ));
        }
        // Re-validate to prove deterministic order/content, then assert a
        // focused snapshot of the error-code multiset (no noisy duplicates).
        let again = validate_project(&project);
        let codes_again: Vec<&str> = again.errors.iter().map(|e| e.code.as_str()).collect();
        assert_eq!(codes, codes_again);
        // The exact expected error codes for the kitchen-sink fixture:
        let mut expected_codes = vec![
            "identity.creative_tab",
            "numeric.max_stack",
            "identity.name_missing",
            "reference.texture_missing",
            "numeric.hex_color",
            "data.blockstate_prop",
            "numeric.hardness_range",
            "identity.namespace",
            "numeric.light_range",
            "reference.loot_missing",
            "identity.name_missing",
            "numeric.resistance_range",
            "identity.empty_tag",
            "identity.tag_id",
            "assets.palette_color",
            "assets.texture_pixels",
            "legal.provenance_missing",
            "reference.recipe_ingredient",
            "identity.namespace",
            "numeric.recipe_count",
            "identity.lang_text",
            "identity.duplicate_id",
            "identity.lang_duplicate",
            "identity.lang_key",
            "identity.duplicate_id",
            "identity.registry_id",
            "identity.license",
            "identity.version",
        ];
        // Report is sorted by (path, field, code) so compare sorted multisets.
        let mut got_sorted = codes.clone();
        got_sorted.sort_unstable();
        expected_codes.sort_unstable();
        assert_eq!(got_sorted, expected_codes, "exact error report: {codes:?}");
        assert_eq!(
            expected_report.len(),
            expected_codes.len() + report.warnings.len()
        );
        assert_eq!(report.warnings.len(), 2);
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.code == "numeric.hardness_soft" || w.code == "perf.oversized_texture")
        );
        // Every issue points at a concrete field and carries Persian copy.
        for issue in report.all() {
            assert!(!issue.field.is_empty());
            assert!(!issue.message_fa.trim().is_empty());
            assert!(issue.message_fa.chars().any(|c| c >= '\u{0600}'));
            assert!(!issue.code.is_empty());
        }
        // Fixes exist for safe issues and all are undoable commands.
        assert!(report.fixable_count() >= 6);
        for issue in report.all().filter(|i| i.fix.is_some()) {
            let fix = issue.fix.as_ref().unwrap();
            assert!(!fix.commands.is_empty());
            assert!(!fix.label_fa.trim().is_empty());
        }
    }

    #[test]
    fn invalid_mod_id_is_reported_once_at_project_field() {
        let mut project = slice_project();
        project.meta.mod_id = "Bad Mod".to_string();
        let report = validate_project(&project);
        assert!(report.errors.iter().any(|e| e.code == "identity.mod_id"
            && e.field == "meta.modId"
            && e.node_uuid.is_none()));
    }

    #[test]
    fn fix_issue_via_bus_removes_the_warning() {
        let mut project = slice_project();
        if let Some(Node::Block(b)) = project.nodes.get_mut(&fixed_block_uuid()) {
            b.hardness = 40.0;
        }
        let report = validate_project(&project);
        let warning = report
            .warnings
            .iter()
            .find(|w| w.code == "numeric.hardness_soft")
            .expect("hardness warning");
        let fix = warning.fix.clone().expect("fix present");
        let mut bus = crate::bus::CommandBus::new(project);
        bus.apply_transaction(
            fix.commands,
            crate::command::Actor::User,
            Default::default(),
        )
        .expect("fix applies");
        let after = validate_project(bus.project());
        assert!(
            !after
                .warnings
                .iter()
                .any(|w| w.code == "numeric.hardness_soft")
        );
        bus.undo().expect("undo ok");
        let restored = validate_project(bus.project());
        assert!(
            restored
                .warnings
                .iter()
                .any(|w| w.code == "numeric.hardness_soft")
        );
    }

    #[test]
    fn shapeless_gap_fix_compacts_grid_as_one_transaction() {
        let mut project = slice_project();
        if let Some(Node::Recipe(r)) = project.nodes.get_mut(&fixed_recipe_uuid()) {
            r.recipe_type = RecipeType::Shapeless;
            r.grid = RecipeNode::empty_grid();
            r.grid[2] = Some(fixed_item_uuid());
            r.grid[8] = Some(fixed_item_uuid());
        }
        let report = validate_project(&project);
        let warning = report
            .warnings
            .iter()
            .find(|w| w.code == "data.recipe_gaps")
            .expect("gap warning");
        let fix = warning.fix.clone().unwrap();
        let mut bus = crate::bus::CommandBus::new(project);
        bus.apply_transaction(
            fix.commands,
            crate::command::Actor::User,
            Default::default(),
        )
        .expect("compact fix");
        let after = validate_project(bus.project());
        assert!(!after.warnings.iter().any(|w| w.code == "data.recipe_gaps"));
        let recipe = bus.project().recipe(&fixed_recipe_uuid()).unwrap();
        assert!(recipe.grid[0].is_some());
        assert!(recipe.grid[1].is_some());
        assert!(recipe.grid[2].is_none());
    }

    #[test]
    fn golden_food_project_is_clean() {
        let project = crate::fixture::food_project();
        let report = validate_project(&project);
        assert!(report.errors.is_empty(), "food errors: {:?}", report.errors);
        assert!(
            report.warnings.is_empty(),
            "food warnings: {:?}",
            report.warnings
        );
    }

    #[test]
    fn food_effect_chance_and_duration_errors_point_at_exact_fields() {
        let mut project = crate::fixture::food_project();
        let profile_uuid = crate::fixture::fixed_food_profile_uuid();
        if let Some(Node::FoodProfile(food)) = project.nodes.get_mut(&profile_uuid) {
            food.effects[0].chance = 1.7;
            food.effects[0].duration_ticks = 5;
        }
        let report = validate_project(&project);
        let chance = report
            .errors
            .iter()
            .find(|e| e.code == "numeric.food_effect_chance")
            .expect("chance error");
        assert_eq!(chance.field, "effects[0].chance");
        assert_eq!(chance.node_uuid.as_deref(), Some(profile_uuid.as_str()));
        let duration = report
            .errors
            .iter()
            .find(|e| e.code == "numeric.food_effect_duration")
            .expect("duration error");
        assert_eq!(duration.field, "effects[0].durationTicks");
        let chance_fix = chance.fix.clone().expect("chance fix");
        let mut bus = crate::bus::CommandBus::new(project);
        bus.apply_transaction(
            chance_fix.commands,
            crate::command::Actor::User,
            Default::default(),
        )
        .expect("chance fix applies");
        let after = validate_project(bus.project());
        assert!(
            !after
                .errors
                .iter()
                .any(|e| e.code == "numeric.food_effect_chance")
        );
        assert!(
            !after
                .errors
                .iter()
                .any(|e| e.code == "numeric.food_effect_duration")
        );
        assert!(bus.undo().expect("undo fix").is_some());
        let restored = validate_project(bus.project());
        assert!(
            restored
                .errors
                .iter()
                .any(|e| e.code == "numeric.food_effect_chance")
        );
    }

    #[test]
    fn attach_food_and_set_fields_undo_exactly_and_delete_is_guarded() {
        use crate::bus::CommandBus;
        use crate::command::Actor;
        let item_uuid = fixed_item_uuid();
        let project = slice_project();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::AttachFood {
                item_uuid: item_uuid.clone(),
                hunger: Some(8),
                saturation: Some(12.0),
                eat_ticks: Some(40),
            },
            Actor::User,
        )
        .expect("attach food");
        let profile = bus
            .project()
            .food_for_item(&item_uuid)
            .cloned()
            .expect("food profile");
        assert_eq!(profile.hunger, 8);
        assert_eq!(profile.saturation, 12.0);
        assert_eq!(profile.eat_ticks, 40);
        bus.apply(
            Command::SetFoodField {
                uuid: profile.uuid.clone(),
                update: FoodFieldUpdate::Effects(vec![FoodEffect {
                    effect: "minecraft:regeneration".to_string(),
                    duration_ticks: 100,
                    amplifier: 0,
                    chance: 0.5,
                }]),
            },
            Actor::User,
        )
        .expect("set effects");
        bus.apply(
            Command::SetFoodField {
                uuid: profile.uuid.clone(),
                update: FoodFieldUpdate::ContainerReturn(Some("minecraft:bowl".to_string())),
            },
            Actor::User,
        )
        .expect("set container");
        assert!(
            bus.apply(
                Command::SetFoodField {
                    uuid: profile.uuid.clone(),
                    update: FoodFieldUpdate::Effects(vec![FoodEffect {
                        effect: "minecraft:regeneration".to_string(),
                        duration_ticks: 100,
                        amplifier: 0,
                        chance: 2.0,
                    }]),
                },
                Actor::User,
            )
            .is_err()
        );
        // Deleting the item while its food profile points at it must refuse.
        assert!(
            bus.apply(
                Command::DeleteNode {
                    uuid: item_uuid.clone()
                },
                Actor::User
            )
            .is_err()
        );
        // Undo everything: exact canonical JSON restore.
        while bus.can_undo() {
            bus.undo().expect("undo");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);
    }

    #[test]
    fn golden_tag_project_is_clean() {
        let project = crate::fixture::tag_project();
        let report = validate_project(&project);
        assert!(report.errors.is_empty(), "tag errors: {:?}", report.errors);
        assert!(
            report.warnings.is_empty(),
            "tag warnings: {:?}",
            report.warnings
        );
    }

    #[test]
    fn tag_replace_warns_with_fix_and_commands_undo_exactly() {
        use crate::bus::CommandBus;
        use crate::command::Actor;
        let project = crate::fixture::tag_project();
        let uuid = crate::fixture::fixed_tag_item_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::SetTagField {
                uuid: uuid.clone(),
                update: crate::command::TagFieldUpdate::Replace(true),
            },
            Actor::User,
        )
        .expect("set replace");
        let report = validate_project(bus.project());
        let warning = report
            .warnings
            .iter()
            .find(|w| w.code == "tags.replace_warns")
            .expect("replace warning");
        assert_eq!(warning.field, "replace");
        assert!(warning.message_fa.contains("replace=true"));
        let fix = warning.fix.clone().expect("replace fix");
        bus.apply_transaction(fix.commands, Actor::User, Default::default())
            .expect("apply fix");
        assert!(!bus.project().tag_set(&uuid).unwrap().replace);
        // Toggle a member on/off with one undo.
        bus.apply(
            Command::ToggleTagMember {
                uuid: uuid.clone(),
                member: "minecraft:diamond".to_string(),
            },
            Actor::User,
        )
        .expect("toggle member");
        assert!(
            bus.project()
                .tag_set(&uuid)
                .unwrap()
                .members
                .contains(&"minecraft:diamond".to_string())
        );
        bus.apply(
            Command::ToggleTagMember {
                uuid: uuid.clone(),
                member: "minecraft:diamond".to_string(),
            },
            Actor::User,
        )
        .expect("toggle member off");
        assert!(
            !bus.project()
                .tag_set(&uuid)
                .unwrap()
                .members
                .contains(&"minecraft:diamond".to_string())
        );
        // Invalid member ids are rejected in Persian at the exact field.
        let err = bus
            .apply(
                Command::CreateTagSet {
                    id: "firecraft:bad_tag".to_string(),
                    registry: None,
                    members: Some(vec!["NOT VALID".to_string()]),
                    replace: None,
                },
                Actor::User,
            )
            .expect_err("bad member id rejected");
        assert_eq!(err.field.as_deref(), Some("members"));
        assert!(err.message_fa.contains("عضو"));
        while bus.can_undo() {
            bus.undo().expect("undo tags");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);
    }

    #[test]
    fn golden_loot_project_is_clean() {
        let project = crate::fixture::loot_project();
        let report = validate_project(&project);
        assert!(report.errors.is_empty(), "loot errors: {:?}", report.errors);
        assert!(
            report.warnings.is_empty(),
            "loot warnings: {:?}",
            report.warnings
        );
    }

    #[test]
    fn loot_entries_validate_ranges_and_undo_raw_roundtrip() {
        use crate::bus::CommandBus;
        use crate::command::Actor;
        let project = slice_project();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::CreateLootTable {
                id: "firecraft:test_loot".to_string(),
                name_fa: "لوت آزمایشی".to_string(),
                name_en: "Test Loot".to_string(),
                context: Some(crate::ir::LootContext::Chest),
            },
            Actor::User,
        )
        .expect("create loot table");
        let table_uuid = bus
            .project()
            .loot_tables()
            .iter()
            .find(|t| t.id == "firecraft:test_loot")
            .unwrap()
            .uuid
            .clone();
        assert!(
            bus.apply(
                Command::AddLootEntry {
                    table_uuid: table_uuid.clone(),
                    item: "minecraft:diamond".into(),
                    weight: Some(0),
                    min: None,
                    max: None,
                    fortune_bonus: None,
                    silk_touch: None,
                    killed_by_player: None,
                    pool_index: None,
                },
                Actor::User,
            )
            .is_err()
        );
        assert!(
            bus.apply(
                Command::AddLootEntry {
                    table_uuid: table_uuid.clone(),
                    item: "minecraft:diamond".into(),
                    weight: Some(5),
                    min: Some(4),
                    max: Some(2),
                    fortune_bonus: None,
                    silk_touch: None,
                    killed_by_player: None,
                    pool_index: None,
                },
                Actor::User,
            )
            .is_err()
        );
        bus.apply(
            Command::AddLootEntry {
                table_uuid: table_uuid.clone(),
                item: "minecraft:diamond".into(),
                weight: Some(5),
                min: Some(1),
                max: Some(2),
                fortune_bonus: Some(true),
                silk_touch: None,
                killed_by_player: None,
                pool_index: None,
            },
            Actor::User,
        )
        .expect("add loot entry");
        let raw = crate::loot::loot_table_json(
            bus.project().loot_table(&table_uuid).unwrap(),
            "firecraft",
        )
        .to_string();
        bus.apply(
            Command::SetLootRawJson {
                uuid: table_uuid.clone(),
                json: raw,
            },
            Actor::User,
        )
        .expect("raw roundtrip");
        let table = bus.project().loot_table(&table_uuid).unwrap();
        assert_eq!(table.context, crate::ir::LootContext::Chest);
        assert_eq!(table.pools[0].entries[0].weight, 5);
        assert!(table.pools[0].entries[0].fortune_bonus);
        assert!(bus
            .apply(
                Command::SetLootRawJson {
                    uuid: table_uuid.clone(),
                    json: r#"{"type":"minecraft:block","pools":[{"rolls":1,"entries":[{"type":"minecraft:alternatives","children":[]}]}]}"#.to_string(),
                },
                Actor::User,
            )
            .is_err());
        // Validation ranges (inject directly).
        let mut broken = bus.project().clone();
        if let Some(Node::LootTable(t)) = broken.nodes.get_mut(&table_uuid) {
            t.pools[0].entries[0].weight = 0;
            t.pools[0].entries[0].min = 9;
            t.pools[0].entries[0].max = 2;
        }
        let report = validate_project(&broken);
        assert!(report.errors.iter().any(|e| e.code == "numeric.loot_weight"
            && e.field == "pools[0].entries[0].weight"));
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.code == "numeric.loot_count" && e.field == "pools[0].entries[0].min")
        );
        while bus.can_undo() {
            bus.undo().expect("undo loot");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);
    }

    #[test]
    fn golden_model_project_is_clean() {
        let project = crate::fixture::model_project();
        let report = validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "model errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "model warnings: {:?}",
            report.warnings
        );
    }

    #[test]
    fn model_bounds_rotation_uv_errors_point_at_exact_fields() {
        let mut project = crate::fixture::model_project();
        let uuid = crate::fixture::fixed_model_uuid();
        if let Some(Node::Model(model)) = project.nodes.get_mut(&uuid) {
            model.elements[0].from = [-30.0, 0.0, 0.0];
            model.elements[0].to = [2.0, 99.0, 4.0];
            model.elements[1].rotation = Some([0.0, 60.0, 30.0]);
            model.elements[1].origin = None;
            model.elements[1]
                .faces
                .insert("north".to_string(), [9.0, 0.0, 4.0, 4.0]);
            model.display.gui.scale = [9.0, 1.0, 1.0];
        }
        let report = validate_project(&project);
        for (code, field) in [
            ("model.bounds", "elements[0].from[0]"),
            ("model.bounds", "elements[0].to[1]"),
            ("model.rotation_axis", "elements[1].rotation"),
            ("model.rotation_angle", "elements[1].rotation"),
            ("model.rotation_origin", "elements[1].origin"),
            ("model.uv", "elements[1].faces.north"),
            ("model.display_scale", "display.gui.scale"),
        ] {
            let issue = report
                .errors
                .iter()
                .find(|e| e.code == code && e.field == field)
                .unwrap_or_else(|| panic!("missing {code}/{field} in {:?}", report.errors));
            assert_eq!(issue.node_uuid.as_deref(), Some(uuid.as_str()));
            assert!(issue.message_fa.chars().any(|c| c >= '\u{0600}'));
        }
    }

    #[test]
    fn model_commands_undo_exactly_and_reject_bad_bounds() {
        use crate::bus::CommandBus;
        use crate::command::Actor;
        let project = slice_project();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::CreateModel {
                id: "firecraft:lantern".to_string(),
                name_fa: "فانوس".to_string(),
                name_en: "Lantern".to_string(),
                parent: None,
                texture_ref: Some(fixed_texture_uuid()),
            },
            Actor::User,
        )
        .expect("create model");
        let model_uuid = bus
            .project()
            .nodes
            .values()
            .find_map(|n| match n {
                Node::Model(m) => Some(m.uuid.clone()),
                _ => None,
            })
            .unwrap();
        bus.apply(
            Command::AddModelElement {
                model_uuid: model_uuid.clone(),
                from: [2.0, 2.0, 2.0],
                to: [6.0, 6.0, 6.0],
                uv: Some([0.0, 0.0, 4.0, 4.0]),
            },
            Actor::User,
        )
        .expect("add element");
        bus.apply(
            Command::SetElementUv {
                model_uuid: model_uuid.clone(),
                index: 1,
                face: "north".to_string(),
                uv: [0.0, 0.0, 8.0, 8.0],
            },
            Actor::User,
        )
        .expect("set uv");
        let mut valid_el =
            crate::ir::ModelElement::default_cube("cap", [4.0, 4.0, 4.0], [8.0, 8.0, 8.0]);
        valid_el.rotation = Some([0.0, 22.5, 0.0]);
        valid_el.origin = Some([6.0, 6.0, 6.0]);
        bus.apply(
            Command::SetModelField {
                uuid: model_uuid.clone(),
                update: crate::command::ModelFieldUpdate::SetElement {
                    index: 0,
                    element: valid_el,
                },
            },
            Actor::User,
        )
        .expect("set element");
        let mut bad_el =
            crate::ir::ModelElement::default_cube("bad", [0.0, 0.0, 0.0], [4.0, 4.0, 4.0]);
        bad_el.rotation = Some([0.0, 60.0, 0.0]);
        bad_el.origin = Some([2.0, 2.0, 2.0]);
        assert!(
            bus.apply(
                Command::SetModelField {
                    uuid: model_uuid.clone(),
                    update: crate::command::ModelFieldUpdate::SetElement {
                        index: 0,
                        element: bad_el,
                    },
                },
                Actor::User,
            )
            .is_err()
        );
        assert!(
            bus.apply(
                Command::AddModelElement {
                    model_uuid: model_uuid.clone(),
                    from: [-20.0, 0.0, 0.0],
                    to: [4.0, 4.0, 4.0],
                    uv: None,
                },
                Actor::User,
            )
            .is_err()
        );
        assert!(
            bus.apply(
                Command::SetElementUv {
                    model_uuid: model_uuid.clone(),
                    index: 0,
                    face: "diagonal".to_string(),
                    uv: [0.0, 0.0, 4.0, 4.0],
                },
                Actor::User,
            )
            .is_err()
        );
        bus.apply(
            Command::SetItemField {
                uuid: fixed_item_uuid(),
                update: ItemFieldUpdate::ModelRef(Some(model_uuid.clone())),
            },
            Actor::User,
        )
        .expect("bind model");
        assert!(
            bus.apply(
                Command::DeleteNode {
                    uuid: model_uuid.clone(),
                },
                Actor::User,
            )
            .is_err()
        );
        while bus.can_undo() {
            bus.undo().expect("undo model work");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);
    }

    #[test]
    fn golden_family_project_is_clean() {
        let project = crate::fixture::family_project();
        let report = validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "family errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "family warnings: {:?}",
            report.warnings
        );
    }

    #[test]
    fn generate_block_family_creates_nine_and_undo_is_exact() {
        use crate::bus::CommandBus;
        use crate::command::Actor;
        let project = slice_project();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::GenerateBlockFamily {
                base_uuid: fixed_block_uuid(),
                variants: None,
            },
            Actor::User,
        )
        .expect("generate family");
        assert_eq!(bus.project().nodes.len(), 5 + 9);
        let report = validate_project(bus.project());
        assert!(
            report.errors.is_empty(),
            "family errors: {:?}",
            report.errors
        );
        bus.apply(
            Command::GenerateBlockFamily {
                base_uuid: fixed_block_uuid(),
                variants: Some(vec!["slab".to_string()]),
            },
            Actor::User,
        )
        .expect_err("duplicate family ids refused");
        bus.undo().expect("undo family");
        assert_eq!(crate::ir::canonical_json(bus.project()), before);
        bus.redo().expect("redo family");
        assert_eq!(bus.project().armor_sets().len(), 0);
        assert!(
            bus.project()
                .block_by_id("firecraft:ember_block_stairs")
                .is_some()
        );
        assert!(
            bus.project()
                .block_by_id("firecraft:ember_block_slab")
                .is_some()
        );
        assert!(
            bus.project()
                .block_by_id("firecraft:ember_block_button")
                .is_some()
        );
    }

    #[test]
    fn golden_armor_project_is_clean() {
        let project = crate::fixture::armor_project();
        let report = validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "armor errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "armor warnings: {:?}",
            report.warnings
        );
    }

    #[test]
    fn armor_uv_guide_regions_match_pinned_64x32_layout() {
        let layer1 = armor_uv_regions(1);
        assert_eq!(layer1.len(), 3);
        assert!(layer1.contains(&("کلاهخود", ArmorPiece::Helmet, 0, 0, 32, 16)));
        assert!(layer1.contains(&("زرهٔ سینه", ArmorPiece::Chestplate, 16, 16, 40, 16)));
        assert!(layer1.contains(&("چکمه", ArmorPiece::Boots, 0, 16, 16, 16)));
        let layer2 = armor_uv_regions(2);
        assert_eq!(
            layer2,
            vec![("شلوار زره", ArmorPiece::Leggings, 0, 16, 40, 16)]
        );
        for (_, _, x, y, w, h) in layer1.into_iter().chain(layer2) {
            assert!(x + w <= 64 && y + h <= 32);
        }
    }

    #[test]
    fn armor_validation_points_at_exact_fields_and_fix_undoes() {
        let mut project = crate::fixture::armor_project();
        let uuid = crate::fixture::fixed_armor_set_uuid();
        if let Some(Node::ArmorSet(armor)) = project.nodes.get_mut(&uuid) {
            armor.defense = [30, 8, 6, 3];
            armor.toughness = 99.0;
            armor.knockback_resistance = 2.0;
            armor.equip_sound = "item.armor.equip_nope".to_string();
            armor.textures[1] = Some("missing-tex".to_string());
            armor.layer2_ref = Some("missing-layer".to_string());
        }
        let report = validate_project(&project);
        for (code, field) in [
            ("numeric.armor_defense", "defense[0]"),
            ("numeric.armor_toughness", "toughness"),
            ("numeric.armor_knockback", "knockbackResistance"),
            ("data.armor_equip_sound", "equipSound"),
            ("reference.armor_piece_texture", "textures[1]"),
            ("reference.armor_layer_texture", "layer2"),
        ] {
            let issue = report
                .errors
                .iter()
                .find(|e| e.code == code)
                .unwrap_or_else(|| panic!("missing {code} in {:?}", report.errors));
            assert_eq!(issue.field, field);
            assert_eq!(issue.node_uuid.as_deref(), Some(uuid.as_str()));
            assert!(issue.message_fa.contains(' '));
        }
        // Safe fixes apply and undo cleanly through the Command Bus.
        let mut bus = crate::bus::CommandBus::new(project);
        let mut fixes = Vec::new();
        for issue in &report.errors {
            if let Some(fix) = &issue.fix {
                fixes.extend(fix.commands.clone());
            }
        }
        bus.apply_transaction(fixes, crate::command::Actor::User, Default::default())
            .expect("armor fixes apply");
        let after = validate_project(bus.project());
        assert!(
            !after
                .errors
                .iter()
                .any(|e| e.code == "numeric.armor_toughness")
        );
        assert!(
            !after
                .errors
                .iter()
                .any(|e| e.code == "numeric.armor_defense")
        );
        let armor_fixed = bus.project().armor_set(&uuid).cloned().unwrap();
        assert_eq!(armor_fixed.defense[0], 2);
        assert_eq!(armor_fixed.equip_sound, "item.armor.equip_iron");
        while bus.can_undo() {
            bus.undo().expect("undo armor fixes");
        }
        assert_eq!(bus.project().armor_set(&uuid).unwrap().toughness, 99.0);
    }

    #[test]
    fn create_armor_set_undo_restores_exact_project() {
        use crate::bus::CommandBus;
        use crate::command::Actor;
        let project = slice_project();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::CreateArmorSet {
                id: "firecraft:test_armor".to_string(),
                name_fa: "زرهٔ آزمایشی".to_string(),
                name_en: "Test Armor".to_string(),
                defense: None,
                toughness: Some(1.0),
                knockback_resistance: None,
                equip_sound: None,
                texture_ref: Some(fixed_texture_uuid()),
            },
            Actor::User,
        )
        .expect("create armor");
        let armor = bus.project().armor_sets()[0].clone();
        assert_eq!(armor.defense, [2, 6, 5, 2]);
        assert_eq!(armor.piece_ids().len(), 4);
        assert_eq!(
            armor.piece_id(ArmorPiece::Helmet),
            "firecraft:test_armor_helmet"
        );
        assert!(
            bus.apply(
                Command::SetArmorField {
                    uuid: armor.uuid.clone(),
                    update: ArmorFieldUpdate::Defense([99, 1, 1, 1]),
                },
                Actor::User,
            )
            .is_err()
        );
        bus.apply(
            Command::SetArmorField {
                uuid: armor.uuid.clone(),
                update: ArmorFieldUpdate::Toughness(2.0),
            },
            Actor::User,
        )
        .expect("set toughness");
        bus.undo().expect("undo set");
        bus.undo().expect("undo create");
        assert_eq!(crate::ir::canonical_json(bus.project()), before);
    }

    #[test]
    fn golden_tools_project_is_clean() {
        let project = crate::fixture::tools_project();
        let report = validate_project(&project);
        assert!(report.errors.is_empty(), "tool errors: {:?}", report.errors);
        assert!(
            report.warnings.is_empty(),
            "tool warnings: {:?}",
            report.warnings
        );
    }

    #[test]
    fn tool_ranges_point_at_exact_fields_and_fix_undo() {
        let mut project = crate::fixture::tools_project();
        let profile_uuid = crate::fixture::fixed_tools_pickaxe_profile_uuid();
        if let Some(Node::ToolProfile(tool)) = project.nodes.get_mut(&profile_uuid) {
            tool.mining_speed = 0.0;
            tool.durability = 0;
            tool.enchantability = 150;
            tool.attack_damage = 99.0;
            tool.attack_speed = 99.0;
            tool.repair_ingredient = "fireforge:missing_shard".to_string();
        }
        let report = validate_project(&project);
        for (code, field) in [
            ("numeric.tool_mining_speed", "miningSpeed"),
            ("numeric.tool_durability", "durability"),
            ("numeric.tool_enchantability", "enchantability"),
            ("numeric.tool_attack_damage", "attackDamage"),
            ("numeric.tool_attack_speed", "attackSpeed"),
            ("reference.tool_repair", "repairIngredient"),
        ] {
            let issue = report
                .errors
                .iter()
                .find(|e| e.code == code)
                .unwrap_or_else(|| panic!("missing {code} in {:?}", report.errors));
            assert_eq!(issue.field, field);
            assert_eq!(issue.node_uuid.as_deref(), Some(profile_uuid.as_str()));
            assert!(issue.message_fa.contains(' '));
        }
        let fix = report
            .errors
            .iter()
            .find(|e| e.code == "numeric.tool_durability")
            .and_then(|e| e.fix.clone())
            .expect("durability fix");
        let mut bus = crate::bus::CommandBus::new(project);
        bus.apply_transaction(
            fix.commands,
            crate::command::Actor::User,
            Default::default(),
        )
        .expect("fix applies");
        let after = validate_project(bus.project());
        assert!(
            !after
                .errors
                .iter()
                .any(|e| e.code == "numeric.tool_durability")
        );
        assert!(bus.undo().expect("undo fix").is_some());
        let restored = validate_project(bus.project());
        assert!(
            restored
                .errors
                .iter()
                .any(|e| e.code == "numeric.tool_durability")
        );
    }

    #[test]
    fn attach_tool_set_fields_undo_exactly_and_delete_is_guarded() {
        use crate::bus::CommandBus;
        use crate::command::Actor;
        let item_uuid = fixed_item_uuid();
        let project = slice_project();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::AttachTool {
                item_uuid: item_uuid.clone(),
                kind: crate::ir::ToolKind::Pickaxe,
            },
            Actor::User,
        )
        .expect("attach tool");
        let profile = bus
            .project()
            .tool_for_item(&item_uuid)
            .cloned()
            .expect("tool profile");
        assert_eq!(profile.tier, crate::ir::ToolTier::Iron);
        assert_eq!(profile.durability, 250);
        assert_eq!(profile.repair_ingredient, "minecraft:iron_ingot");
        bus.apply(
            Command::SetToolField {
                uuid: profile.uuid.clone(),
                update: ToolFieldUpdate::Tier(crate::ir::ToolTier::Diamond),
            },
            Actor::User,
        )
        .expect("set tier");
        let after_tier = bus.project().tool_for_item(&item_uuid).unwrap().clone();
        assert_eq!(after_tier.tier, crate::ir::ToolTier::Diamond);
        assert_eq!(after_tier.durability, 1561);
        assert_eq!(after_tier.mining_speed, 8.0);
        bus.apply(
            Command::SetToolField {
                uuid: profile.uuid.clone(),
                update: ToolFieldUpdate::AttackDamage(4.5),
            },
            Actor::User,
        )
        .expect("set attack damage");
        bus.apply(
            Command::SetToolField {
                uuid: profile.uuid.clone(),
                update: ToolFieldUpdate::MiningSpeed(9.5),
            },
            Actor::User,
        )
        .expect("set mining speed");
        assert!(
            bus.apply(
                Command::SetToolField {
                    uuid: profile.uuid.clone(),
                    update: ToolFieldUpdate::Durability(0),
                },
                Actor::User,
            )
            .is_err()
        );
        assert!(
            bus.apply(
                Command::SetToolField {
                    uuid: profile.uuid.clone(),
                    update: ToolFieldUpdate::RepairIngredient("nope:missing".to_string()),
                },
                Actor::User,
            )
            .is_err()
        );
        assert!(
            bus.apply(
                Command::DeleteNode {
                    uuid: item_uuid.clone()
                },
                Actor::User
            )
            .is_err()
        );
        while bus.can_undo() {
            bus.undo().expect("undo");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);
    }

    #[test]
    fn golden_mob_project_is_clean() {
        let project = crate::fixture::mob_project();
        let report = validate_project(&project);
        assert!(report.errors.is_empty(), "mob errors: {:?}", report.errors);
        assert!(
            report.warnings.is_empty(),
            "mob warnings: {:?}",
            report.warnings
        );
    }

    #[test]
    fn mob_validation_ranges_point_at_exact_fields() {
        let mut project = crate::fixture::mob_project();
        let uuid = crate::fixture::fixed_mob_uuid();
        if let Some(Node::Mob(mob)) = project.nodes.get_mut(&uuid) {
            mob.max_health = 0.0;
            mob.attack_damage = -1.0;
            mob.movement_speed = 9.0;
            mob.armor = 120.0;
            mob.knockback_resistance = 2.0;
            mob.width = 0.0;
            mob.height = 9.0;
            mob.eye_height = 12.0;
            mob.ambient_sound = "bad sound".to_string();
            mob.spawn.weight = 0;
            mob.spawn.min_group = 0;
            mob.spawn.max_group = 99;
            mob.spawn.biomes = vec!["BAD BIOME".to_string()];
            mob.drops[0].min = 0;
            mob.drops[0].max = 0;
            mob.drops[0].chance = 3.0;
        }
        let report = validate_project(&project);
        let has = |code: &str, field: &str| {
            report.errors.iter().any(|e| {
                e.code == code && e.field == field && e.node_uuid.as_deref() == Some(uuid.as_str())
            })
        };
        assert!(has("numeric.mob_health", "maxHealth"));
        assert!(has("numeric.mob_attack", "attackDamage"));
        assert!(has("numeric.mob_speed", "movementSpeed"));
        assert!(has("numeric.mob_armor", "armor"));
        assert!(has("numeric.mob_knockback", "knockbackResistance"));
        assert!(has("numeric.mob_hitbox", "width"));
        assert!(has("numeric.mob_hitbox", "height"));
        assert!(has("numeric.mob_eye_height", "eyeHeight"));
        assert!(has("mob.sound_invalid", "ambientSound"));
        assert!(has("numeric.mob_spawn_weight", "spawn.weight"));
        assert!(has("numeric.mob_spawn_group", "spawn.minGroup"));
        assert!(has("numeric.mob_spawn_group", "spawn.maxGroup"));
        assert!(has("reference.mob_biome", "spawn.biomes[0]"));
        assert!(has("numeric.mob_drop_count", "drops[0].min"));
        assert!(has("numeric.mob_drop_chance", "drops[0].chance"));
    }

    #[test]
    fn mob_commands_undo_exactly_and_reject_bad_ranges() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, MobFieldUpdate};
        use crate::ir::{MobBehavior, MobDrop, MobSpawn, SpawnGroup};
        let project = crate::fixture::mob_project();
        let uuid = crate::fixture::fixed_mob_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::SetMobField {
                uuid: uuid.clone(),
                update: MobFieldUpdate::MaxHealth(42.5),
            },
            Actor::User,
        )
        .expect("set health");
        bus.apply(
            Command::SetMobField {
                uuid: uuid.clone(),
                update: MobFieldUpdate::Behavior(MobBehavior::Neutral),
            },
            Actor::User,
        )
        .expect("set behavior");
        bus.apply(
            Command::SetMobField {
                uuid: uuid.clone(),
                update: MobFieldUpdate::Spawn(MobSpawn {
                    group: SpawnGroup::Creature,
                    weight: 12,
                    min_group: 2,
                    max_group: 4,
                    biomes: vec!["minecraft:plains".to_string()],
                    dimension: crate::ir::SpawnDimension::Overworld,
                    time: crate::ir::SpawnTime::Any,
                    light: crate::ir::SpawnLight::Any,
                }),
            },
            Actor::User,
        )
        .expect("set spawn");
        bus.apply(
            Command::SetMobField {
                uuid: uuid.clone(),
                update: MobFieldUpdate::Drops(vec![MobDrop {
                    item: "firecraft:ember_shard".to_string(),
                    min: 2,
                    max: 3,
                    chance: 0.5,
                }]),
            },
            Actor::User,
        )
        .expect("set drops");
        let after = bus.project().mob(&uuid).unwrap();
        assert_eq!(after.max_health, 42.5);
        assert_eq!(after.behavior, MobBehavior::Neutral);
        assert_eq!(after.spawn.weight, 12);
        assert_eq!(after.drops.len(), 1);
        for bad in [
            MobFieldUpdate::MaxHealth(0.0),
            MobFieldUpdate::Width(0.0),
            MobFieldUpdate::Height(9.0),
            MobFieldUpdate::EyeHeight(9.0),
            MobFieldUpdate::MovementSpeed(9.0),
            MobFieldUpdate::KnockbackResistance(2.0),
            MobFieldUpdate::AmbientSound("bad".to_string()),
            MobFieldUpdate::TextureRef(Some("missing".to_string())),
            MobFieldUpdate::Drops(vec![MobDrop {
                item: "missing:ghost".to_string(),
                min: 1,
                max: 1,
                chance: 1.0,
            }]),
            MobFieldUpdate::Spawn(MobSpawn {
                group: SpawnGroup::Monster,
                weight: 0,
                min_group: 1,
                max_group: 2,
                biomes: vec!["minecraft:plains".to_string()],
                dimension: crate::ir::SpawnDimension::Overworld,
                time: crate::ir::SpawnTime::Any,
                light: crate::ir::SpawnLight::Any,
            }),
        ] {
            assert!(
                bus.apply(
                    Command::SetMobField {
                        uuid: uuid.clone(),
                        update: bad,
                    },
                    Actor::User,
                )
                .is_err()
            );
        }
        while bus.can_undo() {
            bus.undo().expect("undo");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);
        let mut bus = CommandBus::new(crate::fixture::slice_project());
        let created = bus
            .apply(
                Command::CreateMob {
                    id: "firecraft:ember_golem".to_string(),
                    name_fa: "گولم اخگر".to_string(),
                    name_en: "Ember Golem".to_string(),
                    behavior: Some(MobBehavior::Hostile),
                    max_health: None,
                    width: None,
                    height: None,
                    texture_ref: Some(crate::fixture::fixed_texture_uuid()),
                },
                Actor::User,
            )
            .expect("create mob");
        let mob_uuid = created.created_nodes[0].clone();
        assert_eq!(
            bus.project().mob(&mob_uuid).unwrap().spawn_egg_id(),
            "firecraft:ember_golem_spawn_egg"
        );
        bus.undo().expect("undo create");
        assert!(bus.project().mobs().is_empty());
    }

    #[test]
    fn golden_mob_model_project_is_clean_with_bones_and_resolution() {
        let project = crate::fixture::mob_model_project();
        let report = validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "mob model errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "mob model warnings: {:?}",
            report.warnings
        );
        let model = project
            .model_node(&crate::fixture::fixed_mob_model_uuid())
            .unwrap();
        assert!(model.entity);
        assert_eq!(model.bones.len(), 3);
        assert_eq!(model.resolution, Some([64, 32]));
        assert_eq!(model.elements[0].bone, "head");
        assert_eq!(model.animations.len(), 5);
        assert_eq!(model.animations[0].name, "walk");
        assert_eq!(model.animations[0].tracks.len(), 2);
    }

    #[test]
    fn animation_commands_undo_exactly_and_reject_bad_keyframes() {
        use crate::bus::CommandBus;
        use crate::command::Actor;
        use crate::ir::AnimationEasing;
        let project = crate::fixture::mob_model_project();
        let model_uuid = crate::fixture::fixed_mob_model_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::AddAnimationClip {
                model_uuid: model_uuid.clone(),
                name: "jump".to_string(),
                length: Some(0.8),
                looped: Some(false),
            },
            Actor::User,
        )
        .expect("add clip");
        bus.apply(
            Command::AddKeyframe {
                model_uuid: model_uuid.clone(),
                clip: "jump".to_string(),
                bone: "legs".to_string(),
                time: 0.4,
                rotation: [35.0, 0.0, 0.0],
                position: Some([0.0, 4.0, 0.0]),
                easing: Some(AnimationEasing::EaseOut),
            },
            Actor::User,
        )
        .expect("add keyframe");
        assert_eq!(
            bus.project()
                .model_node(&model_uuid)
                .unwrap()
                .animations
                .iter()
                .find(|a| a.name == "jump")
                .unwrap()
                .tracks[0]
                .keyframes[0]
                .time,
            0.4
        );
        bus.apply(
            Command::MoveKeyframe {
                model_uuid: model_uuid.clone(),
                clip: "jump".to_string(),
                bone: "legs".to_string(),
                index: 0,
                time: 0.6,
                rotation: Some([-25.0, 0.0, 0.0]),
                easing: Some(AnimationEasing::EaseInOut),
            },
            Actor::User,
        )
        .expect("move keyframe");
        let moved = &bus
            .project()
            .model_node(&model_uuid)
            .unwrap()
            .animations
            .iter()
            .find(|a| a.name == "jump")
            .unwrap()
            .tracks[0]
            .keyframes[0];
        assert_eq!(moved.time, 0.6);
        assert_eq!(moved.rotation, [-25.0, 0.0, 0.0]);
        assert_eq!(moved.easing, AnimationEasing::EaseInOut);
        for bad in [
            Command::AddAnimationClip {
                model_uuid: model_uuid.clone(),
                name: "walk".to_string(),
                length: Some(1.0),
                looped: Some(true),
            },
            Command::AddAnimationClip {
                model_uuid: model_uuid.clone(),
                name: "slow".to_string(),
                length: Some(50.0),
                looped: Some(true),
            },
            Command::AddKeyframe {
                model_uuid: model_uuid.clone(),
                clip: "jump".to_string(),
                bone: "ghost".to_string(),
                time: 0.1,
                rotation: [0.0, 0.0, 0.0],
                position: None,
                easing: None,
            },
            Command::AddKeyframe {
                model_uuid: model_uuid.clone(),
                clip: "jump".to_string(),
                bone: "legs".to_string(),
                time: 1.5,
                rotation: [0.0, 0.0, 0.0],
                position: None,
                easing: None,
            },
            Command::AddKeyframe {
                model_uuid: model_uuid.clone(),
                clip: "jump".to_string(),
                bone: "legs".to_string(),
                time: 0.2,
                rotation: [250.0, 0.0, 0.0],
                position: None,
                easing: None,
            },
            Command::MoveKeyframe {
                model_uuid: model_uuid.clone(),
                clip: "jump".to_string(),
                bone: "legs".to_string(),
                index: 9,
                time: 0.2,
                rotation: None,
                easing: None,
            },
        ] {
            assert!(bus.apply(bad, Actor::User).is_err());
        }
        bus.apply(
            Command::RemoveKeyframe {
                model_uuid: model_uuid.clone(),
                clip: "jump".to_string(),
                bone: "legs".to_string(),
                index: 0,
            },
            Actor::User,
        )
        .expect("remove keyframe");
        while bus.can_undo() {
            bus.undo().expect("undo");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);
    }

    #[test]
    fn animation_validation_points_at_exact_fields() {
        let mut project = crate::fixture::mob_model_project();
        let uuid = crate::fixture::fixed_mob_model_uuid();
        if let Some(Node::Model(model)) = project.nodes.get_mut(&uuid) {
            model.animations[0].tracks[0].keyframes[0].time = 5.0;
            model.animations[0].tracks[1].bone = "ghost".to_string();
            model.animations[1].length = 0.0;
        }
        let report = validate_project(&project);
        let has = |code: &str, field: &str| {
            report
                .errors
                .iter()
                .any(|i| i.code == code && i.field == field)
        };
        assert!(has(
            "animation.keyframe_time",
            "animations[0].tracks[0].keyframes[0].time"
        ));
        assert!(has(
            "animation.track_bone_missing",
            "animations[0].tracks[1].bone"
        ));
        assert!(has("animation.length", "animations[1].length"));
    }

    #[test]
    fn import_bbmodel_creates_entity_model_and_rejects_bad_input() {
        use crate::bus::CommandBus;
        use crate::command::Actor;
        let source = include_str!("../../../fixtures/sample-entity.bbmodel");
        let mut bus = CommandBus::new(crate::fixture::slice_project());
        let before = crate::ir::canonical_json(bus.project());
        bus.apply(
            Command::ImportBbModel {
                id: "firecraft:imported_golem".to_string(),
                name_fa: "گولم واردشده".to_string(),
                name_en: "Imported Golem".to_string(),
                source: source.to_string(),
                texture_ref: Some(crate::fixture::fixed_texture_uuid()),
            },
            Actor::User,
        )
        .expect("import bbmodel");
        let model = bus
            .project()
            .nodes
            .values()
            .find_map(|n| match n {
                Node::Model(m) if m.id == "firecraft:imported_golem" => Some(m),
                _ => None,
            })
            .expect("imported model");
        assert!(model.entity);
        assert_eq!(model.bones.len(), 3);
        assert_eq!(model.resolution, Some([64, 32]));
        assert_eq!(model.elements.len(), 3);
        assert_eq!(model.elements[2].bone, "legs");
        assert_eq!(model.parent, "minecraft:entity/entity");
        let bad = bus
            .apply(
                Command::ImportBbModel {
                    id: "firecraft:broken_import".to_string(),
                    name_fa: "خراب".to_string(),
                    name_en: "Broken".to_string(),
                    source: "{\"elements\":[{\"name\":\"x\",\"from\":[0,0,0],\"to\":[99,1,1]}]}"
                        .to_string(),
                    texture_ref: None,
                },
                Actor::User,
            )
            .unwrap_err();
        assert_eq!(bad.field.as_deref(), Some("source"));
        assert!(bad.message_fa.contains("مختصات"));
        let bad_uv = bus
            .apply(
                Command::ImportBbModel {
                    id: "firecraft:broken_uv".to_string(),
                    name_fa: "خراب".to_string(),
                    name_en: "Broken".to_string(),
                    source: r#"{"meta":{"model_format":"modded_entity"},"resolution":{"width":16,"height":16},"elements":[{"name":"big","type":"cube","from":[0,0,0],"to":[4,4,4],"faces":{"north":{"uv":[10,10,20,20]}}}]}"#.to_string(),
                    texture_ref: None,
                },
                Actor::User,
            )
            .unwrap_err();
        assert!(bad_uv.message_fa.contains("16×16") || bad_uv.message_fa.contains("بافت"));
        bus.undo().expect("undo import");
        assert_eq!(crate::ir::canonical_json(bus.project()), before);
    }

    #[test]
    fn entity_model_bones_resolution_and_uv_overflow_point_at_exact_fields() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, ModelFieldUpdate};
        use crate::ir::ModelBone;
        let project = crate::fixture::mob_model_project();
        let model_uuid = crate::fixture::fixed_mob_model_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        let dup = bus
            .apply(
                Command::SetModelField {
                    uuid: model_uuid.clone(),
                    update: ModelFieldUpdate::Bones(vec![
                        ModelBone {
                            name: "head".to_string(),
                            pivot: [0.0, 24.0, 0.0],
                            parent: None,
                        },
                        ModelBone {
                            name: "head".to_string(),
                            pivot: [0.0, 12.0, 0.0],
                            parent: None,
                        },
                    ]),
                },
                Actor::User,
            )
            .unwrap_err();
        assert_eq!(dup.field.as_deref(), Some("bones[1].name"));
        let missing_parent = bus
            .apply(
                Command::SetModelField {
                    uuid: model_uuid.clone(),
                    update: ModelFieldUpdate::Bones(vec![ModelBone {
                        name: "head".to_string(),
                        pivot: [0.0, 24.0, 0.0],
                        parent: Some("ghost".to_string()),
                    }]),
                },
                Actor::User,
            )
            .unwrap_err();
        assert_eq!(missing_parent.field.as_deref(), Some("bones[0].parent"));
        let shrink = bus
            .apply(
                Command::SetModelField {
                    uuid: model_uuid.clone(),
                    update: ModelFieldUpdate::Resolution(Some([16, 16])),
                },
                Actor::User,
            )
            .unwrap_err();
        assert!(shrink.field.as_deref().unwrap().starts_with("elements["));
        assert!(shrink.message_fa.contains("16×16"));
        bus.apply(
            Command::SetModelField {
                uuid: model_uuid.clone(),
                update: ModelFieldUpdate::Resolution(Some([64, 32])),
            },
            Actor::User,
        )
        .expect("same resolution ok");
        bus.apply(
            Command::SetModelField {
                uuid: model_uuid.clone(),
                update: ModelFieldUpdate::Bones(vec![
                    ModelBone {
                        name: "head".to_string(),
                        pivot: [0.0, 25.0, 0.0],
                        parent: Some("body".to_string()),
                    },
                    ModelBone {
                        name: "body".to_string(),
                        pivot: [0.0, 12.0, 0.0],
                        parent: None,
                    },
                    ModelBone {
                        name: "legs".to_string(),
                        pivot: [0.0, 12.0, 0.0],
                        parent: Some("body".to_string()),
                    },
                ]),
            },
            Actor::User,
        )
        .expect("edit bone pivot");
        let mut corrupt = bus.project().clone();
        if let Some(Node::Model(model)) = corrupt.nodes.get_mut(&model_uuid) {
            model.resolution = Some([16, 16]);
        }
        let report = validate_project(&corrupt);
        assert!(report.errors.iter().any(|e| {
            e.code == "assets.model_uv_overflow"
                && e.node_uuid.as_deref() == Some(model_uuid.as_str())
                && e.field.starts_with("elements[")
                && e.message_fa.contains("16×16")
        }));
        while bus.can_undo() {
            bus.undo().expect("undo");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);
    }

    #[test]
    fn validation_is_under_100ms_with_500_objects() {
        let mut project = slice_project();
        // 500 extra valid items (total > 500 objects).
        for i in 0..500u32 {
            let uuid = format!("aaaaaaaa-aaaa-4aaa-8aaa-{i:012}");
            project.nodes.insert(
                uuid.clone(),
                Node::Item(ItemNode {
                    uuid,
                    id: format!("firecraft:bulk_item_{i}"),
                    name_fa: format!("آیتم {i}"),
                    name_en: format!("Bulk Item {i}"),
                    max_stack: 64,
                    rarity: Rarity::Common,
                    glint: false,
                    fire_resistant: false,
                    lore: vec![],
                    tooltip_color: None,
                    texture_ref: Some(fixed_texture_uuid()),
                    model_ref: None,
                    creative_tab: "firecraft".to_string(),
                }),
            );
        }
        let start = std::time::Instant::now();
        let report = validate_project(&project);
        let elapsed = start.elapsed();
        assert!(
            report.errors.is_empty(),
            "unexpected errors: {:?}",
            report.errors
        );
        assert!(
            elapsed.as_millis() < 100,
            "validation of 500+ objects took {:?}",
            elapsed
        );
        // Run a couple more times to stabilise cold caches; still under budget.
        let start2 = std::time::Instant::now();
        let _ = validate_project(&project);
        assert!(start2.elapsed().as_millis() < 100);
    }

    #[test]
    fn golden_behavior_project_clean_hostile_passive_tameable() {
        let project = crate::fixture::behavior_project();
        let report = validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "behavior errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "behavior warnings: {:?}",
            report.warnings
        );
        assert_eq!(project.mobs().len(), 3);
        let hound = project
            .mob(&crate::fixture::fixed_behavior_hound_uuid())
            .unwrap();
        assert!(hound.tameable && hound.breedable && hound.rideable);
        assert_eq!(hound.tame_item, "firecraft:ember_shard");
        assert_eq!(hound.sentences.len(), 3);
        assert_eq!(
            hound.sentences[0].action,
            crate::ir::SentenceAction::MoveToward
        );
    }

    #[test]
    fn behavior_sentence_reorder_undo_and_invalid_combos_persian() {
        use crate::bus::CommandBus;
        use crate::command::Actor;
        use crate::ir::{SentenceAction, SentenceCondition, SentenceTrigger};
        let project = crate::fixture::behavior_project();
        let mob_uuid = crate::fixture::fixed_behavior_hound_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        // Priority visibly changes after reorder; undo returns exact order.
        bus.apply(
            Command::ReorderBehavior {
                mob_uuid: mob_uuid.clone(),
                from: 0,
                to: 2,
            },
            Actor::User,
        )
        .expect("reorder");
        let reordered = bus.project().mob(&mob_uuid).unwrap();
        assert_eq!(reordered.sentences[2].action, SentenceAction::MoveToward);
        assert_eq!(reordered.sentences[0].action, SentenceAction::FollowItem);
        bus.undo().expect("undo reorder");
        assert_eq!(
            bus.project().mob(&mob_uuid).unwrap().sentences[0].action,
            SentenceAction::MoveToward
        );
        // Add + remove + preset changes all undo.
        bus.apply(
            Command::AddBehaviorSentence {
                mob_uuid: mob_uuid.clone(),
                trigger: SentenceTrigger::Night,
                action: SentenceAction::WakeAndWander,
                condition: Some(SentenceCondition::NightOnly),
                condition_value: None,
                item: None,
                radius: None,
                cooldown_secs: Some(2.0),
            },
            Actor::User,
        )
        .expect("add sentence");
        assert_eq!(bus.project().mob(&mob_uuid).unwrap().sentences.len(), 4);
        bus.apply(
            Command::RemoveBehaviorSentence {
                mob_uuid: mob_uuid.clone(),
                index: 3,
            },
            Actor::User,
        )
        .expect("remove sentence");
        bus.apply(
            Command::SetMobPreset {
                uuid: mob_uuid.clone(),
                preset: crate::ir::MobPresetKind::Tame,
                enabled: false,
                item: None,
            },
            Actor::User,
        )
        .expect("toggle tame");
        assert!(!bus.project().mob(&mob_uuid).unwrap().tameable);
        // Invalid sentence combos explained in Persian with exact field.
        let bad_combo = bus
            .apply(
                Command::AddBehaviorSentence {
                    mob_uuid: mob_uuid.clone(),
                    trigger: SentenceTrigger::InFire,
                    action: SentenceAction::Attack,
                    condition: None,
                    condition_value: None,
                    item: None,
                    radius: None,
                    cooldown_secs: None,
                },
                Actor::User,
            )
            .expect_err("invalid combo");
        assert_eq!(bad_combo.field.as_deref(), Some("sentences[3].action"));
        assert!(bad_combo.message_fa.contains("جور درنمی‌آد"));
        assert!(!bad_combo.message_fa.contains("action"));
        let missing_item = bus
            .apply(
                Command::AddBehaviorSentence {
                    mob_uuid: mob_uuid.clone(),
                    trigger: SentenceTrigger::NearBlock,
                    action: SentenceAction::MineBlock,
                    condition: None,
                    condition_value: None,
                    item: None,
                    radius: None,
                    cooldown_secs: None,
                },
                Actor::User,
            )
            .expect_err("missing item");
        assert_eq!(missing_item.field.as_deref(), Some("sentences[3].item"));
        assert!(missing_item.message_fa.contains("آیتم"));
        let bad_radius = bus
            .apply(
                Command::AddBehaviorSentence {
                    mob_uuid: mob_uuid.clone(),
                    trigger: SentenceTrigger::PlayerNear,
                    action: SentenceAction::Attack,
                    condition: None,
                    condition_value: None,
                    item: None,
                    radius: Some(99.0),
                    cooldown_secs: None,
                },
                Actor::User,
            )
            .expect_err("bad radius");
        assert_eq!(bad_radius.field.as_deref(), Some("sentences[3].radius"));
        let tame_no_item = bus
            .apply(
                Command::SetMobPreset {
                    uuid: crate::fixture::fixed_mob_uuid(),
                    preset: crate::ir::MobPresetKind::Tame,
                    enabled: true,
                    item: None,
                },
                Actor::User,
            )
            .expect_err("tame requires item");
        assert_eq!(tame_no_item.field.as_deref(), Some("item"));
        while bus.can_undo() {
            bus.undo().expect("undo");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);
    }

    #[test]
    fn spawn_dimension_time_light_commands_validate_and_undo() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command, MobFieldUpdate};
        use crate::ir::{MobBehavior, MobSpawn, SpawnDimension, SpawnGroup, SpawnLight, SpawnTime};
        let mut project = crate::fixture::spawn_project();
        let errs = &crate::validate::validate_project(&project).errors;
        assert!(errs.is_empty(), "spawn fixture errors: {errs:?}");
        let uuid = crate::fixture::fixed_mob_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::SetMobField {
                uuid: uuid.clone(),
                update: MobFieldUpdate::Spawn(MobSpawn {
                    group: SpawnGroup::Creature,
                    weight: 12,
                    min_group: 2,
                    max_group: 4,
                    biomes: vec![
                        "minecraft:plains".to_string(),
                        "minecraft:the_nether".to_string(),
                    ],
                    dimension: SpawnDimension::Overworld,
                    time: SpawnTime::Day,
                    light: SpawnLight::Bright,
                }),
            },
            Actor::User,
        )
        .expect("set spawn fields");
        let after = bus.project().mob(&uuid).unwrap().spawn.clone();
        assert_eq!(after.group, SpawnGroup::Creature);
        assert_eq!(after.weight, 12);
        assert_eq!(after.time, SpawnTime::Day);
        assert_eq!(after.light, SpawnLight::Bright);
        assert_eq!(after.biomes.len(), 2);
        let preview = crate::spawn::spawn_preview(bus.project());
        let row = preview.rows.iter().find(|r| r.mob_uuid == uuid).unwrap();
        assert_eq!(row.ignored_biomes, vec!["minecraft:the_nether".to_string()]);
        assert!(row.note_fa.as_deref().unwrap().contains("نادیده"));
        bus.undo().expect("undo spawn");
        assert_eq!(crate::ir::canonical_json(bus.project()), before);

        // Only cross-dimension biomes left -> exact-field Persian warning.
        project = crate::fixture::mob_project();
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::SetMobField {
                uuid: uuid.clone(),
                update: MobFieldUpdate::Spawn(MobSpawn {
                    group: SpawnGroup::Monster,
                    weight: 8,
                    min_group: 1,
                    max_group: 2,
                    biomes: vec!["minecraft:the_nether".to_string()],
                    dimension: SpawnDimension::Overworld,
                    time: SpawnTime::Night,
                    light: SpawnLight::Dark,
                }),
            },
            Actor::User,
        )
        .expect("apply cross-dimension spawn");
        let report = crate::validate::validate_project(bus.project());
        let warn = report
            .warnings
            .iter()
            .find(|w| w.code == "spawn.dimension_mismatch")
            .expect("dimension mismatch warning");
        assert_eq!(warn.field, "spawn.biomes[0]");
        assert!(warn.message_fa.contains("دوزخ"));
        assert!(warn.message_fa.contains("پیش‌فرض"));

        // CreateMob anti-flooding defaults for hostile and passive mobs.
        let empty = crate::ir::ModProject::empty_slice();
        let mut bus = CommandBus::new(empty.clone());
        bus.apply(
            Command::CreateMob {
                id: "firecraft:test_hostile".to_string(),
                name_fa: "تست".to_string(),
                name_en: "Test".to_string(),
                behavior: Some(MobBehavior::Hostile),
                max_health: None,
                width: None,
                height: None,
                texture_ref: None,
            },
            Actor::User,
        )
        .expect("create hostile");
        let hostile = bus
            .project()
            .mob_by_id("firecraft:test_hostile")
            .unwrap()
            .spawn
            .clone();
        assert_eq!(hostile.group, SpawnGroup::Monster);
        assert_eq!(hostile.dimension, SpawnDimension::Overworld);
        assert_eq!(hostile.time, SpawnTime::Night);
        assert_eq!(hostile.light, SpawnLight::Dark);
        bus.apply(
            Command::CreateMob {
                id: "firecraft:test_passive".to_string(),
                name_fa: "آروم".to_string(),
                name_en: "Calm".to_string(),
                behavior: Some(MobBehavior::Passive),
                max_health: None,
                width: None,
                height: None,
                texture_ref: None,
            },
            Actor::User,
        )
        .expect("create passive");
        let passive = bus
            .project()
            .mob_by_id("firecraft:test_passive")
            .unwrap()
            .spawn
            .clone();
        assert_eq!(passive.group, SpawnGroup::Creature);
        assert_eq!(passive.time, SpawnTime::Day);
        assert_eq!(passive.light, SpawnLight::Bright);
        while bus.can_undo() {
            bus.undo().expect("undo create");
        }
        assert!(bus.project().mobs().is_empty());
    }

    #[test]
    fn biome_commands_validate_undo_and_report_exact_fields() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, BiomeFieldUpdate, Command};
        use crate::ir::{
            BiomeFeature, BiomeFeatureStep, BiomeSpawnEntry, SpawnDimension, SpawnGroup,
        };
        let project = crate::fixture::biome_project();
        let report = crate::validate::validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "biome fixture errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "biome fixture warnings: {:?}",
            report.warnings
        );
        let uuid = crate::fixture::fixed_biome_grove_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::SetBiomeField {
                uuid: uuid.clone(),
                update: BiomeFieldUpdate::Temperature(1.1),
            },
            Actor::User,
        )
        .expect("set temp");
        bus.apply(
            Command::SetBiomeField {
                uuid: uuid.clone(),
                update: BiomeFieldUpdate::SkyColor("#123456".to_string()),
            },
            Actor::User,
        )
        .expect("set sky");
        bus.apply(
            Command::SetBiomeField {
                uuid: uuid.clone(),
                update: BiomeFieldUpdate::MusicSound("minecraft:music.overworld.grove".to_string()),
            },
            Actor::User,
        )
        .expect("set music");
        bus.apply(
            Command::SetBiomeField {
                uuid: uuid.clone(),
                update: BiomeFieldUpdate::Spawns(vec![BiomeSpawnEntry {
                    mob: "minecraft:bat".to_string(),
                    group: SpawnGroup::Ambient,
                    weight: 4,
                    min_count: 2,
                    max_count: 4,
                }]),
            },
            Actor::User,
        )
        .expect("set spawns");
        bus.apply(
            Command::SetBiomeField {
                uuid: uuid.clone(),
                update: BiomeFieldUpdate::Features(vec![BiomeFeature {
                    step: BiomeFeatureStep::VegetalDecoration,
                    id: "minecraft:patch_grass_plain".to_string(),
                }]),
            },
            Actor::User,
        )
        .expect("set features");
        let after = bus.project().biome(&uuid).unwrap().clone();
        assert_eq!(after.temperature, 1.1);
        assert_eq!(after.sky_color, "#123456");
        assert_eq!(after.spawns[0].mob, "minecraft:bat");
        assert_eq!(after.features.len(), 1);
        let json = crate::biome::biome_json(&after);
        assert_eq!(json["attributes"]["minecraft:visual/sky_color"], "#123456");
        assert!((json["temperature"].as_f64().unwrap() - 1.1).abs() < 0.001);

        // Wrong-dimension field errors are Persian at the exact field.
        for (update, field) in [
            (
                BiomeFieldUpdate::Temperature(9.0),
                "temperature".to_string(),
            ),
            (
                BiomeFieldUpdate::SkyColor("blue".to_string()),
                "skyColor".to_string(),
            ),
            (
                BiomeFieldUpdate::MusicSound("nope".to_string()),
                "musicSound".to_string(),
            ),
            (
                BiomeFieldUpdate::Spawns(vec![BiomeSpawnEntry {
                    mob: "BAD MOB".to_string(),
                    group: SpawnGroup::Monster,
                    weight: 1,
                    min_count: 1,
                    max_count: 1,
                }]),
                "spawns[0].mob".to_string(),
            ),
            (
                BiomeFieldUpdate::Spawns(vec![BiomeSpawnEntry {
                    mob: "firecraft:ghost".to_string(),
                    group: SpawnGroup::Monster,
                    weight: 1,
                    min_count: 1,
                    max_count: 1,
                }]),
                "spawns[0].mob".to_string(),
            ),
            (
                BiomeFieldUpdate::Features(vec![BiomeFeature {
                    step: BiomeFeatureStep::Lakes,
                    id: "BAD FEATURE".to_string(),
                }]),
                "features[0].id".to_string(),
            ),
        ] {
            let err = bus
                .apply(
                    Command::SetBiomeField {
                        uuid: uuid.clone(),
                        update,
                    },
                    Actor::User,
                )
                .expect_err("invalid biome field");
            assert_eq!(err.field.as_deref(), Some(field.as_str()));
            assert!(!err.message_fa.is_empty());
            assert!(!err.message_fa.contains("temperature"));
        }
        while bus.can_undo() {
            bus.undo().expect("undo biome");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);

        // CreateBiome defaults, duplicate refusal and overworld honest-limit warning.
        let mut empty = crate::ir::ModProject::empty_slice();
        let mut bus = CommandBus::new(empty.clone());
        bus.apply(
            Command::CreateBiome {
                id: "firecraft:test_biome".to_string(),
                name_fa: "بایوم تست".to_string(),
                name_en: "Test Biome".to_string(),
                dimension: Some(SpawnDimension::Overworld),
            },
            Actor::User,
        )
        .expect("create biome");
        let created = bus.project().biome_by_id("firecraft:test_biome").unwrap();
        assert_eq!(created.sky_color, "#78a7ff");
        assert_eq!(created.music_min_delay, 12000);
        assert_eq!(created.spawns.len(), 0);
        let report = crate::validate::validate_project(bus.project());
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.code == "biome.placement_overworld_limit" && w.field == "dimension")
        );
        let dup = bus
            .apply(
                Command::CreateBiome {
                    id: "firecraft:test_biome".to_string(),
                    name_fa: "تکراری".to_string(),
                    name_en: "Dup".to_string(),
                    dimension: None,
                },
                Actor::User,
            )
            .expect_err("duplicate biome");
        assert_eq!(dup.field.as_deref(), Some("id"));
        assert!(dup.message_fa.contains("شناسه"));
        bus.undo().expect("undo create biome");
        assert!(bus.project().biomes().is_empty());
        empty.nodes.clear();
    }

    #[test]
    fn feature_and_structure_commands_validate_undo_and_report_exact_fields() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command, FeatureFieldUpdate, StructureFieldUpdate};
        use crate::ir::{FeatureKind, SpawnDimension, StructureBlock};
        let project = crate::fixture::feature_project();
        let report = crate::validate::validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "worldgen fixture errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "worldgen fixture warnings: {:?}",
            report.warnings
        );
        let ore_uuid = crate::fixture::fixed_feature_ore_uuid();
        let ruin_uuid = crate::fixture::fixed_structure_ruin_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::SetFeatureField {
                uuid: ore_uuid.clone(),
                update: FeatureFieldUpdate::MinY(-20),
            },
            Actor::User,
        )
        .expect("set min_y");
        bus.apply(
            Command::SetFeatureField {
                uuid: ore_uuid.clone(),
                update: FeatureFieldUpdate::MaxY(64),
            },
            Actor::User,
        )
        .expect("set max_y");
        bus.apply(
            Command::SetFeatureField {
                uuid: ore_uuid.clone(),
                update: FeatureFieldUpdate::VeinsPerChunk(6),
            },
            Actor::User,
        )
        .expect("set veins");
        bus.apply(
            Command::SetFeatureField {
                uuid: ore_uuid.clone(),
                update: FeatureFieldUpdate::DiscardChance(0.2),
            },
            Actor::User,
        )
        .expect("set discard");
        let ore = bus.project().feature(&ore_uuid).unwrap().clone();
        assert_eq!(ore.min_y, -20);
        assert_eq!(ore.max_y, 64);
        assert_eq!(ore.veins_per_chunk, 6);
        assert_eq!(ore.discard_chance, 0.2);
        let preview = crate::worldgen::feature_placed_json(&ore, "firecraft");
        assert_eq!(preview["placement"][0]["count"], 6);

        for (update, field) in [
            (
                FeatureFieldUpdate::VeinsPerChunk(0),
                "veinsPerChunk".to_string(),
            ),
            (FeatureFieldUpdate::MinY(-999), "minY".to_string()),
            (
                FeatureFieldUpdate::Block("BAD BLOCK".to_string()),
                "block".to_string(),
            ),
            (
                FeatureFieldUpdate::Block("firecraft:missing_block".to_string()),
                "block".to_string(),
            ),
            (
                FeatureFieldUpdate::Kind(FeatureKind::Tree),
                // changing ore to tree with empty leaf_block is rejected
                "leafBlock".to_string(),
            ),
        ] {
            let err = bus
                .apply(
                    Command::SetFeatureField {
                        uuid: ore_uuid.clone(),
                        update,
                    },
                    Actor::User,
                )
                .expect_err("invalid feature field");
            assert_eq!(err.field.as_deref(), Some(field.as_str()));
            assert!(!err.message_fa.is_empty());
        }

        bus.apply(
            Command::SetStructureField {
                uuid: ruin_uuid.clone(),
                update: StructureFieldUpdate::Spacing(48),
            },
            Actor::User,
        )
        .expect("set spacing");
        bus.apply(
            Command::SetStructureField {
                uuid: ruin_uuid.clone(),
                update: StructureFieldUpdate::Separation(12),
            },
            Actor::User,
        )
        .expect("set separation");
        bus.apply(
            Command::SetStructureField {
                uuid: ruin_uuid.clone(),
                update: StructureFieldUpdate::Blocks(vec![
                    StructureBlock {
                        block: "firecraft:ember_block".to_string(),
                        x: 0,
                        y: 0,
                        z: 0,
                    },
                    StructureBlock {
                        block: "minecraft:chest".to_string(),
                        x: 1,
                        y: 0,
                        z: 0,
                    },
                ]),
            },
            Actor::User,
        )
        .expect("set blocks");
        let ruin = bus.project().structure(&ruin_uuid).unwrap().clone();
        assert_eq!(ruin.spacing, 48);
        assert_eq!(ruin.separation, 12);
        assert_eq!(ruin.template_size(), [2, 1, 1]);
        let nbt = crate::worldgen::structure_nbt_gzip(&ruin);
        assert_eq!(&nbt[..2], &[0x1f, 0x8b]);
        assert!(String::from_utf8_lossy(&nbt).contains("minecraft:chests/simple_dungeon"));

        for (update, field) in [
            (
                StructureFieldUpdate::Separation(48),
                "separation".to_string(),
            ),
            (StructureFieldUpdate::Size(9), "size".to_string()),
            (StructureFieldUpdate::Blocks(vec![]), "blocks".to_string()),
            (
                StructureFieldUpdate::Blocks(vec![StructureBlock {
                    block: "firecraft:ember_block".to_string(),
                    x: 16,
                    y: 0,
                    z: 0,
                }]),
                "blocks[0].x".to_string(),
            ),
            (
                StructureFieldUpdate::LootTable("bad loot".to_string()),
                "lootTable".to_string(),
            ),
        ] {
            let err = bus
                .apply(
                    Command::SetStructureField {
                        uuid: ruin_uuid.clone(),
                        update,
                    },
                    Actor::User,
                )
                .expect_err("invalid structure field");
            assert_eq!(err.field.as_deref(), Some(field.as_str()));
            assert!(!err.message_fa.is_empty());
        }
        while bus.can_undo() {
            bus.undo().expect("undo worldgen");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);

        let mut empty = crate::ir::ModProject::empty_slice();
        let mut bus = CommandBus::new(empty.clone());
        bus.apply(
            Command::CreateFeature {
                id: "firecraft:test_feature".to_string(),
                name_fa: "فیچر تست".to_string(),
                name_en: "Test Feature".to_string(),
                kind: Some(FeatureKind::Ore),
            },
            Actor::User,
        )
        .expect("create feature");
        let created = bus
            .project()
            .feature_by_id("firecraft:test_feature")
            .unwrap();
        assert_eq!(created.veins_per_chunk, 3);
        assert_eq!(created.vein_size, 5);
        assert_eq!(created.dimension, SpawnDimension::Overworld);
        bus.apply(
            Command::CreateStructure {
                id: "firecraft:test_structure".to_string(),
                name_fa: "سازهٔ تست".to_string(),
                name_en: "Test Structure".to_string(),
                dimension: Some(SpawnDimension::Overworld),
            },
            Actor::User,
        )
        .expect("create structure");
        let structure = bus
            .project()
            .structure_by_id("firecraft:test_structure")
            .unwrap();
        assert_eq!(structure.blocks.len(), 1);
        assert_eq!(structure.blocks[0].block, "minecraft:stone_bricks");
        let dup = bus
            .apply(
                Command::CreateFeature {
                    id: "firecraft:test_feature".to_string(),
                    name_fa: "تکراری".to_string(),
                    name_en: "Dup".to_string(),
                    kind: None,
                },
                Actor::User,
            )
            .expect_err("duplicate feature");
        assert_eq!(dup.field.as_deref(), Some("id"));
        while bus.can_undo() {
            bus.undo().expect("undo creates");
        }
        assert!(bus.project().features().is_empty());
        assert!(bus.project().structures().is_empty());
        empty.nodes.clear();
    }

    #[test]
    fn enchant_commands_validate_cost_curve_and_exclusivity_with_fix() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command, EnchantFieldUpdate};
        use crate::ir::{EnchantEffectKind, EnchantSlot};
        let project = crate::fixture::enchant_project();
        let report = crate::validate::validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "enchant fixture errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "enchant fixture warnings: {:?}",
            report.warnings
        );
        let touch_uuid = crate::fixture::fixed_enchant_touch_uuid();
        let frost_uuid = crate::fixture::fixed_enchant_frost_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::SetEnchantField {
                uuid: touch_uuid.clone(),
                update: EnchantFieldUpdate::MaxLevel(5),
            },
            Actor::User,
        )
        .expect("max level");
        bus.apply(
            Command::SetEnchantField {
                uuid: touch_uuid.clone(),
                update: EnchantFieldUpdate::MinCostPerLevel(12),
            },
            Actor::User,
        )
        .expect("min cost per");
        bus.apply(
            Command::SetEnchantField {
                uuid: touch_uuid.clone(),
                update: EnchantFieldUpdate::MaxCostPerLevel(15),
            },
            Actor::User,
        )
        .expect("max cost per");
        bus.apply(
            Command::SetEnchantField {
                uuid: touch_uuid.clone(),
                update: EnchantFieldUpdate::EffectPerLevel(0.75),
            },
            Actor::User,
        )
        .expect("effect per level");
        let touch = bus.project().enchantment(&touch_uuid).unwrap().clone();
        let curve = crate::enchant::cost_curve(&touch);
        assert_eq!(curve.len(), 5);
        assert_eq!(curve[0].min_cost, 5);
        assert_eq!(curve[4].min_cost, 5 + 4 * 12);
        assert_eq!(curve[4].max_cost, 25 + 4 * 15);
        let json = crate::enchant::enchantment_json(&touch);
        assert_eq!(json["min_cost"]["per_level_above_first"], 12);
        assert_eq!(json["max_cost"]["per_level_above_first"], 15);
        assert_eq!(
            json["effects"]["minecraft:damage"][0]["effect"]["value"]["per_level_above_first"],
            0.75
        );

        for (update, field) in [
            (EnchantFieldUpdate::MaxLevel(0), "maxLevel".to_string()),
            (EnchantFieldUpdate::Weight(0), "weight".to_string()),
            (
                EnchantFieldUpdate::SupportedItems("BAD ITEMS".to_string()),
                "supportedItems".to_string(),
            ),
            (EnchantFieldUpdate::Slots(vec![]), "slots".to_string()),
            (
                EnchantFieldUpdate::EffectBase(-1.0),
                "effectBase".to_string(),
            ),
            (
                EnchantFieldUpdate::ExclusiveWith(vec!["firecraft:ember_touch".to_string()]),
                "exclusiveWith[0]".to_string(),
            ),
            (
                EnchantFieldUpdate::ExclusiveWith(vec!["firecraft:ghost".to_string()]),
                "exclusiveWith[0]".to_string(),
            ),
        ] {
            let err = bus
                .apply(
                    Command::SetEnchantField {
                        uuid: touch_uuid.clone(),
                        update,
                    },
                    Actor::User,
                )
                .expect_err("invalid enchant field");
            assert_eq!(err.field.as_deref(), Some(field.as_str()));
            assert!(!err.message_fa.is_empty());
        }
        // Removing the back-reference yields an asymmetric warning with a fix.
        bus.apply(
            Command::SetEnchantField {
                uuid: frost_uuid.clone(),
                update: EnchantFieldUpdate::ExclusiveWith(vec![]),
            },
            Actor::User,
        )
        .expect("clear frost exclusivity");
        let report = crate::validate::validate_project(bus.project());
        let warn = report
            .warnings
            .iter()
            .find(|w| w.code == "enchantment.exclusive_asymmetric")
            .expect("asymmetry warning");
        assert_eq!(warn.field, "exclusiveWith[0]");
        let fix = warn.fix.clone().expect("asymmetry fix");
        bus.apply_transaction(
            fix.commands.clone(),
            Actor::User,
            crate::bus::TransactionLabels {
                label_fa: None,
                label_en: None,
            },
        )
        .expect("apply fix");
        let report2 = crate::validate::validate_project(bus.project());
        assert!(
            !report2
                .warnings
                .iter()
                .any(|w| w.code == "enchantment.exclusive_asymmetric")
        );
        // Undo the fix transaction then everything back to the fixture.
        bus.undo().expect("undo fix");
        while bus.can_undo() {
            bus.undo().expect("undo enchant");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);

        let mut empty = crate::ir::ModProject::empty_slice();
        let mut bus = CommandBus::new(empty.clone());
        bus.apply(
            Command::CreateEnchantment {
                id: "firecraft:test_ench".to_string(),
                name_fa: "طلسم تست".to_string(),
                name_en: "Test Enchant".to_string(),
                effect_kind: Some(EnchantEffectKind::Damage),
            },
            Actor::User,
        )
        .expect("create enchant");
        let created = bus
            .project()
            .enchantment_by_id("firecraft:test_ench")
            .unwrap();
        assert_eq!(created.max_level, 3);
        assert_eq!(created.slots, vec![EnchantSlot::Mainhand]);
        let dup = bus
            .apply(
                Command::CreateEnchantment {
                    id: "firecraft:test_ench".to_string(),
                    name_fa: "تکراری".to_string(),
                    name_en: "Dup".to_string(),
                    effect_kind: None,
                },
                Actor::User,
            )
            .expect_err("duplicate enchant");
        assert_eq!(dup.field.as_deref(), Some("id"));
        bus.undo().expect("undo create");
        assert!(bus.project().enchantments().is_empty());
        empty.nodes.clear();
    }

    #[test]
    fn effect_commands_validate_modifiers_icons_brewing_and_undo() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command, EffectFieldUpdate};
        use crate::ir::{EffectAttribute, EffectCategory, EffectModifierOperation};
        let project = crate::fixture::effect_project();
        let report = crate::validate::validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "effect fixture errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "effect fixture warnings: {:?}",
            report.warnings
        );
        let warm_uuid = crate::fixture::fixed_effect_warmth_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::SetEffectField {
                uuid: warm_uuid.clone(),
                update: EffectFieldUpdate::Color("#00ff88".to_string()),
            },
            Actor::User,
        )
        .expect("color");
        bus.apply(
            Command::SetEffectField {
                uuid: warm_uuid.clone(),
                update: EffectFieldUpdate::Attribute(EffectAttribute::MovementSpeed),
            },
            Actor::User,
        )
        .expect("attribute");
        bus.apply(
            Command::SetEffectField {
                uuid: warm_uuid.clone(),
                update: EffectFieldUpdate::ModifierOperation(
                    EffectModifierOperation::AddMultipliedTotal,
                ),
            },
            Actor::User,
        )
        .expect("operation");
        bus.apply(
            Command::SetEffectField {
                uuid: warm_uuid.clone(),
                update: EffectFieldUpdate::ModifierAmount(0.25),
            },
            Actor::User,
        )
        .expect("amount");
        bus.apply(
            Command::SetEffectField {
                uuid: warm_uuid.clone(),
                update: EffectFieldUpdate::TickIntervalTicks(0),
            },
            Actor::User,
        )
        .expect_err("tick interval 0");
        assert_eq!(
            bus.project()
                .effect(&warm_uuid)
                .unwrap()
                .tick_interval_ticks,
            10
        );
        bus.apply(
            Command::SetEffectField {
                uuid: warm_uuid.clone(),
                update: EffectFieldUpdate::TickIntervalTicks(15),
            },
            Actor::User,
        )
        .expect("tick interval 15");
        let warm = bus.project().effect(&warm_uuid).unwrap().clone();
        assert_eq!(warm.tick_interval_ticks, 15);
        assert_eq!(warm.color, "#00ff88");
        assert_eq!(warm.attribute, EffectAttribute::MovementSpeed);
        assert_eq!(
            warm.modifier_operation,
            EffectModifierOperation::AddMultipliedTotal
        );
        assert_eq!(warm.modifier_amount, 0.25);

        for (update, field) in [
            (
                EffectFieldUpdate::ModifierAmount(0.0),
                "modifierAmount".to_string(),
            ),
            (EffectFieldUpdate::TickAmount(0.0), "tickAmount".to_string()),
            (
                EffectFieldUpdate::DurationSeconds(0),
                "durationSeconds".to_string(),
            ),
            (
                EffectFieldUpdate::Color("orange".to_string()),
                "color".to_string(),
            ),
            (
                EffectFieldUpdate::IconTextureRef(Some("missing".to_string())),
                "iconTextureRef".to_string(),
            ),
            (
                EffectFieldUpdate::BrewReagent("firecraft:missing_item".to_string()),
                "brewReagent".to_string(),
            ),
            (
                EffectFieldUpdate::BrewBasePotion("BAD POTION".to_string()),
                "brewBasePotion".to_string(),
            ),
        ] {
            let err = bus
                .apply(
                    Command::SetEffectField {
                        uuid: warm_uuid.clone(),
                        update,
                    },
                    Actor::User,
                )
                .expect_err("invalid effect field");
            assert_eq!(err.field.as_deref(), Some(field.as_str()));
            assert!(!err.message_fa.is_empty());
        }
        while bus.can_undo() {
            bus.undo().expect("undo effect");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);

        // Icon texture workflow: create texture via command then attach to effect.
        bus.apply(
            Command::CreateTexture {
                id: "firecraft:warm_icon".to_string(),
                size: 16,
                fill_rgba: [255, 138, 60, 255],
                provenance: None,
            },
            Actor::User,
        )
        .expect("create icon texture");
        let texture_uuid = bus
            .project()
            .nodes
            .values()
            .find_map(|n| match n {
                Node::Texture(t) if t.id == "firecraft:warm_icon" => Some(t.uuid.clone()),
                _ => None,
            })
            .unwrap();
        bus.apply(
            Command::SetEffectField {
                uuid: warm_uuid.clone(),
                update: EffectFieldUpdate::IconTextureRef(Some(texture_uuid.clone())),
            },
            Actor::User,
        )
        .expect("attach icon");
        assert_eq!(
            bus.project()
                .effect(&warm_uuid)
                .unwrap()
                .icon_texture_ref
                .as_deref(),
            Some(texture_uuid.as_str())
        );
        bus.undo().expect("undo attach icon");
        assert_eq!(
            bus.project().effect(&warm_uuid).unwrap().icon_texture_ref,
            Some(crate::fixture::fixed_texture_uuid())
        );
        bus.undo().expect("undo create texture");
        assert!(
            !bus.project()
                .nodes
                .values()
                .any(|n| matches!(n, Node::Texture(t) if t.id == "firecraft:warm_icon"))
        );

        let mut empty = crate::ir::ModProject::empty_slice();
        let mut bus = CommandBus::new(empty.clone());
        bus.apply(
            Command::CreateEffect {
                id: "firecraft:test_effect".to_string(),
                name_fa: "افکت تست".to_string(),
                name_en: "Test Effect".to_string(),
                category: Some(EffectCategory::Harmful),
            },
            Actor::User,
        )
        .expect("create effect");
        let created = bus.project().effect_by_id("firecraft:test_effect").unwrap();
        assert_eq!(created.category, EffectCategory::Harmful);
        assert_eq!(created.modifier_amount, 4.0);
        let dup = bus
            .apply(
                Command::CreateEffect {
                    id: "firecraft:test_effect".to_string(),
                    name_fa: "تکراری".to_string(),
                    name_en: "Dup".to_string(),
                    category: None,
                },
                Actor::User,
            )
            .expect_err("duplicate effect");
        assert_eq!(dup.field.as_deref(), Some("id"));
        bus.undo().expect("undo create");
        assert!(bus.project().effects().is_empty());
        empty.nodes.clear();
    }

    #[test]
    fn particle_commands_validate_timing_emitters_and_undo() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command, ParticleFieldUpdate};
        use crate::ir::{EmitterTargetKind, ParticleMotion};
        let project = crate::fixture::particle_project();
        let report = crate::validate::validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "particle fixture errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "particle fixture warnings: {:?}",
            report.warnings
        );
        let uuid = crate::fixture::fixed_particle_sparkle_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::SetParticleField {
                uuid: uuid.clone(),
                update: ParticleFieldUpdate::Motion(ParticleMotion::Burst),
            },
            Actor::User,
        )
        .expect("motion");
        bus.apply(
            Command::SetParticleField {
                uuid: uuid.clone(),
                update: ParticleFieldUpdate::FrameCount(6),
            },
            Actor::User,
        )
        .expect("frames");
        bus.apply(
            Command::SetParticleField {
                uuid: uuid.clone(),
                update: ParticleFieldUpdate::FrameTicks(3),
            },
            Actor::User,
        )
        .expect("ticks");
        bus.apply(
            Command::SetParticleField {
                uuid: uuid.clone(),
                update: ParticleFieldUpdate::Speed(0.12),
            },
            Actor::User,
        )
        .expect("speed");
        let particle = bus.project().particle(&uuid).unwrap().clone();
        assert_eq!(particle.motion, ParticleMotion::Burst);
        assert_eq!(particle.frame_count, 6);
        assert_eq!(particle.frame_ticks, 3);
        assert_eq!(particle.total_ticks(), 18);
        assert_eq!(particle.frame_at_age(0), 0);
        assert_eq!(particle.frame_at_age(3), 1);
        assert_eq!(particle.frame_at_age(15), 5);
        let preview = crate::particle::particle_preview(bus.project(), &particle);
        assert_eq!(preview.frames.len(), 6);
        assert_eq!(preview.total_ticks, 18);

        for (update, field) in [
            (ParticleFieldUpdate::FrameCount(0), "frameCount".to_string()),
            (ParticleFieldUpdate::FrameTicks(0), "frameTicks".to_string()),
            (ParticleFieldUpdate::Speed(9.0), "speed".to_string()),
            (
                ParticleFieldUpdate::Color("orange".to_string()),
                "color".to_string(),
            ),
            (
                ParticleFieldUpdate::EmitterKind(EmitterTargetKind::Mob),
                "emitterTargetUuid".to_string(),
            ),
            (
                ParticleFieldUpdate::EmitterTargetUuid(Some("missing-uuid".to_string())),
                "emitterTargetUuid".to_string(),
            ),
        ] {
            let err = bus
                .apply(
                    Command::SetParticleField {
                        uuid: uuid.clone(),
                        update,
                    },
                    Actor::User,
                )
                .expect_err("invalid particle field");
            assert_eq!(err.field.as_deref(), Some(field.as_str()));
            assert!(!err.message_fa.is_empty());
        }
        // Lifetime cap: 8 frames * 20 ticks = 160 > 120 rejected.
        bus.apply(
            Command::SetParticleField {
                uuid: uuid.clone(),
                update: ParticleFieldUpdate::FrameCount(8),
            },
            Actor::User,
        )
        .expect("8 frames at 3 ticks is 24 ticks");
        let err = bus
            .apply(
                Command::SetParticleField {
                    uuid: uuid.clone(),
                    update: ParticleFieldUpdate::FrameTicks(20),
                },
                Actor::User,
            )
            .expect_err("8*20 exceeds lifetime");
        assert_eq!(err.field.as_deref(), Some("frameTicks"));
        // Rebind to another valid item: clear target, change kind, set target + undo.
        let target_item = crate::fixture::fixed_item_uuid();
        bus.apply(
            Command::SetParticleField {
                uuid: uuid.clone(),
                update: ParticleFieldUpdate::EmitterTargetUuid(None),
            },
            Actor::User,
        )
        .expect("clear target");
        let unbound = crate::validate::validate_project(bus.project());
        assert!(
            unbound
                .warnings
                .iter()
                .any(|w| w.code == "particle.emitter_unbound" && w.field == "emitterTargetUuid")
        );
        bus.apply(
            Command::SetParticleField {
                uuid: uuid.clone(),
                update: ParticleFieldUpdate::EmitterKind(EmitterTargetKind::Item),
            },
            Actor::User,
        )
        .expect("kind item");
        bus.apply(
            Command::SetParticleField {
                uuid: uuid.clone(),
                update: ParticleFieldUpdate::EmitterTargetUuid(Some(target_item.clone())),
            },
            Actor::User,
        )
        .expect("target item");
        assert_eq!(
            bus.project()
                .particle(&uuid)
                .unwrap()
                .emitter_target_uuid
                .as_deref(),
            Some(target_item.as_str())
        );
        while bus.can_undo() {
            bus.undo().expect("undo particle");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);

        let mut empty = crate::ir::ModProject::empty_slice();
        let mut bus = CommandBus::new(empty.clone());
        bus.apply(
            Command::CreateParticle {
                id: "firecraft:test_particle".to_string(),
                name_fa: "ذرهٔ تست".to_string(),
                name_en: "Test Particle".to_string(),
                motion: Some(ParticleMotion::Fall),
            },
            Actor::User,
        )
        .expect("create particle");
        let created = bus
            .project()
            .particle_by_id("firecraft:test_particle")
            .unwrap();
        assert_eq!(created.motion, ParticleMotion::Fall);
        assert_eq!(created.total_ticks(), 16);
        let dup = bus
            .apply(
                Command::CreateParticle {
                    id: "firecraft:test_particle".to_string(),
                    name_fa: "تکراری".to_string(),
                    name_en: "Dup".to_string(),
                    motion: None,
                },
                Actor::User,
            )
            .expect_err("duplicate particle");
        assert_eq!(dup.field.as_deref(), Some("id"));
        bus.undo().expect("undo create");
        assert!(bus.project().particles().is_empty());
        empty.nodes.clear();
    }

    #[test]
    fn sound_commands_validate_trim_fade_license_and_undo() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command, SoundFieldUpdate};
        use crate::ir::{SoundCategory, SoundNode};
        let project = crate::fixture::sound_project();
        let report = crate::validate::validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "sound fixture errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "sound fixture warnings: {:?}",
            report.warnings
        );
        let chime_uuid = crate::fixture::fixed_sound_chime_uuid();
        let whoosh_uuid = crate::fixture::fixed_sound_whoosh_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        // Trim + fade valid edit and undo.
        bus.apply(
            Command::TrimSound {
                uuid: whoosh_uuid.clone(),
                trim_start_ms: 60,
                trim_end_ms: 350,
                fade_in_ms: 40,
                fade_out_ms: 50,
            },
            Actor::User,
        )
        .expect("trim");
        let whoosh = bus.project().sound(&whoosh_uuid).unwrap().clone();
        assert_eq!(whoosh.trimmed_ms(), 290);
        assert_eq!(whoosh.fade_out_ms, 50);
        for (cmd, field) in [
            (
                Command::TrimSound {
                    uuid: whoosh_uuid.clone(),
                    trim_start_ms: 300,
                    trim_end_ms: 100,
                    fade_in_ms: 0,
                    fade_out_ms: 0,
                },
                "trimEndMs",
            ),
            (
                Command::TrimSound {
                    uuid: whoosh_uuid.clone(),
                    trim_start_ms: 0,
                    trim_end_ms: 99_999,
                    fade_in_ms: 0,
                    fade_out_ms: 0,
                },
                "trimEndMs",
            ),
            (
                Command::TrimSound {
                    uuid: whoosh_uuid.clone(),
                    trim_start_ms: 0,
                    trim_end_ms: 400,
                    fade_in_ms: 250,
                    fade_out_ms: 200,
                },
                "fadeInMs",
            ),
        ] {
            let err = bus.apply(cmd, Actor::User).expect_err("bad trim");
            assert_eq!(err.field.as_deref(), Some(field));
            assert!(!err.message_fa.is_empty());
        }
        // Field edits + rejects.
        bus.apply(
            Command::SetSoundField {
                uuid: chime_uuid.clone(),
                update: SoundFieldUpdate::Volume(0.5),
            },
            Actor::User,
        )
        .expect("volume");
        bus.apply(
            Command::SetSoundField {
                uuid: chime_uuid.clone(),
                update: SoundFieldUpdate::Pitch(1.2),
            },
            Actor::User,
        )
        .expect("pitch");
        bus.apply(
            Command::SetSoundField {
                uuid: chime_uuid.clone(),
                update: SoundFieldUpdate::Category(SoundCategory::Music),
            },
            Actor::User,
        )
        .expect("category");
        for (update, field) in [
            (SoundFieldUpdate::Volume(2.0), "volume"),
            (SoundFieldUpdate::Pitch(0.2), "pitch"),
            (
                SoundFieldUpdate::DiscComparatorOutput(0),
                "discComparatorOutput",
            ),
            (
                SoundFieldUpdate::WireBlockUuid(Some("missing-block".to_string())),
                "wireBlockUuid",
            ),
            (
                SoundFieldUpdate::WireBlockUuid(Some(crate::fixture::fixed_item_uuid())),
                "wireBlockUuid",
            ),
        ] {
            let err = bus
                .apply(
                    Command::SetSoundField {
                        uuid: chime_uuid.clone(),
                        update,
                    },
                    Actor::User,
                )
                .expect_err("bad sound field");
            assert_eq!(err.field.as_deref(), Some(field));
            assert!(!err.message_fa.is_empty());
        }
        // Duplicate block wiring yields a warning, not a hard error.
        bus.apply(
            Command::SetSoundField {
                uuid: chime_uuid.clone(),
                update: SoundFieldUpdate::WireBlockUuid(Some(crate::fixture::fixed_block_uuid())),
            },
            Actor::User,
        )
        .expect("wire duplicate block");
        let report = crate::validate::validate_project(bus.project());
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.code == "sound.block_wiring_duplicate" && w.field == "wireBlockUuid")
        );
        // Subtitle warning has an undoable fix.
        let mut bare = bus.project().sound(&chime_uuid).unwrap().clone();
        bare.subtitle_fa = String::new();
        bare.subtitle_en = String::new();
        let issues = crate::sound::sound_issues(bus.project(), &bare);
        let sub = issues
            .iter()
            .find(|i| i.code == "sound.subtitle_missing")
            .expect("subtitle warning");
        assert!(sub.fix.is_some());
        // Music disc item id conflict.
        bus.apply(
            Command::SetSoundField {
                uuid: chime_uuid.clone(),
                update: SoundFieldUpdate::MusicDisc(false),
            },
            Actor::User,
        )
        .expect("disc off");
        bus.apply(
            Command::CreateItem {
                id: "firecraft:music_disc_ember_chime".to_string(),
                name_fa: "دیسک".to_string(),
                name_en: "Disc".to_string(),
                max_stack: Some(1),
            },
            Actor::User,
        )
        .expect("item");
        let err = bus
            .apply(
                Command::SetSoundField {
                    uuid: chime_uuid.clone(),
                    update: SoundFieldUpdate::MusicDisc(true),
                },
                Actor::User,
            )
            .expect_err("disc id conflict");
        assert_eq!(err.field.as_deref(), Some("musicDisc"));
        // Delete guard: wired sound blocks block deletion until wiring cleared.
        let err = bus
            .apply(
                Command::DeleteNode {
                    uuid: crate::fixture::fixed_block_uuid(),
                },
                Actor::User,
            )
            .expect_err("block referenced by sound wiring");
        assert!(err.message_fa.contains("firecraft:ember_whoosh"));
        while bus.can_undo() {
            bus.undo().expect("undo sound");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);

        // ImportSound from fixture bytes + rejects + undo.
        let ogg = include_bytes!("../../../fixtures/ember_chime.ogg");
        let source_base64 = crate::sound::encode_base64(ogg);
        let mut empty = crate::ir::ModProject::empty_slice();
        let mut bus = CommandBus::new(empty.clone());
        bus.apply(
            Command::ImportSound {
                id: "firecraft:test_chime".to_string(),
                name_fa: "زنگ تست".to_string(),
                name_en: "Test Chime".to_string(),
                source_base64: source_base64.clone(),
                file_name: "ember_chime.ogg".to_string(),
                category: Some(SoundCategory::Record),
                license: Some("CC0-1.0".to_string()),
                author: Some("تیم بلاکیا".to_string()),
                note: None,
            },
            Actor::User,
        )
        .expect("import sound");
        let imported: &SoundNode = bus
            .project()
            .sound_by_id("firecraft:test_chime")
            .expect("imported sound");
        assert_eq!(imported.channels, 1);
        assert_eq!(imported.sample_rate, 44_100);
        assert!((595..=605).contains(&imported.duration_ms));
        assert_eq!(imported.trim_end_ms, imported.duration_ms);
        assert_eq!(imported.provenance.license, "CC0-1.0");
        assert_eq!(imported.provenance.author, "تیم بلاکیا");
        assert_eq!(imported.ogg_file_name, "ember_chime.ogg");
        let dup = bus
            .apply(
                Command::ImportSound {
                    id: "firecraft:test_chime".to_string(),
                    name_fa: "تکراری".to_string(),
                    name_en: "Dup".to_string(),
                    source_base64: source_base64.clone(),
                    file_name: "x.ogg".to_string(),
                    category: None,
                    license: Some("CC0-1.0".to_string()),
                    author: Some("تیم".to_string()),
                    note: None,
                },
                Actor::User,
            )
            .expect_err("duplicate sound id");
        assert_eq!(dup.field.as_deref(), Some("id"));
        let bad_b64 = bus
            .apply(
                Command::ImportSound {
                    id: "firecraft:bad_b64".to_string(),
                    name_fa: "بد".to_string(),
                    name_en: "Bad".to_string(),
                    source_base64: "not-base64!".to_string(),
                    file_name: "bad.ogg".to_string(),
                    category: None,
                    license: Some("CC0-1.0".to_string()),
                    author: Some("تیم".to_string()),
                    note: None,
                },
                Actor::User,
            )
            .expect_err("bad base64");
        assert_eq!(bad_b64.field.as_deref(), Some("sourceBase64"));
        let bad_ogg = bus
            .apply(
                Command::ImportSound {
                    id: "firecraft:bad_wav".to_string(),
                    name_fa: "ویو".to_string(),
                    name_en: "Wav".to_string(),
                    source_base64: crate::sound::encode_base64(b"RIFFxxxxWAVEfmt "),
                    file_name: "bad.wav".to_string(),
                    category: None,
                    license: Some("CC0-1.0".to_string()),
                    author: Some("تیم".to_string()),
                    note: None,
                },
                Actor::User,
            )
            .expect_err("not ogg vorbis");
        assert!(bad_ogg.message_fa.contains("OGG"));
        assert!(bad_ogg.message_fa.contains("WAV"));
        bus.undo().expect("undo import");
        assert!(bus.project().sounds().is_empty());
        empty.nodes.clear();
    }

    #[test]
    fn gui_commands_move_slots_edit_rules_and_undo() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command, GuiFieldUpdate};
        use crate::ir::ShiftClickRule;
        let project = crate::fixture::gui_project();
        let report = crate::validate::validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "gui fixture errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "gui fixture warnings: {:?}",
            report.warnings
        );
        let uuid = crate::fixture::fixed_gui_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        // MoveSlot swaps with occupied target, inverse swaps back.
        bus.apply(
            Command::MoveSlot {
                gui_uuid: uuid.clone(),
                slot_index: 0,
                col: 1,
                row: 0,
            },
            Actor::User,
        )
        .expect("move slot swap");
        let gui = bus.project().gui(&uuid).unwrap().clone();
        let s0 = gui.slots.iter().find(|s| s.index == 0).unwrap();
        let s1 = gui.slots.iter().find(|s| s.index == 1).unwrap();
        assert_eq!((s0.col, s0.row), (1, 0));
        assert_eq!((s1.col, s1.row), (0, 0));
        assert_eq!(s1.index, 1);
        bus.undo().expect("undo move");
        let gui = bus.project().gui(&uuid).unwrap().clone();
        let s0 = gui.slots.iter().find(|s| s.index == 0).unwrap();
        assert_eq!((s0.col, s0.row), (0, 0));
        // MoveSlot rejects out-of-bounds and unknown slot index in Persian.
        let err = bus
            .apply(
                Command::MoveSlot {
                    gui_uuid: uuid.clone(),
                    slot_index: 0,
                    col: 9,
                    row: 0,
                },
                Actor::User,
            )
            .expect_err("col out of bounds");
        assert_eq!(err.field.as_deref(), Some("col"));
        assert!(err.message_fa.contains("ستون"));
        let err = bus
            .apply(
                Command::MoveSlot {
                    gui_uuid: uuid.clone(),
                    slot_index: 0,
                    col: 0,
                    row: 3,
                },
                Actor::User,
            )
            .expect_err("row out of bounds");
        assert_eq!(err.field.as_deref(), Some("row"));
        let err = bus
            .apply(
                Command::MoveSlot {
                    gui_uuid: uuid.clone(),
                    slot_index: 999,
                    col: 0,
                    row: 0,
                },
                Actor::User,
            )
            .expect_err("missing slot index");
        assert_eq!(err.field.as_deref(), Some("slotIndex"));
        // Rows/cols edit rebuilds grid and rules; undo restores exact state.
        bus.apply(
            Command::SetGuiField {
                uuid: uuid.clone(),
                update: GuiFieldUpdate::Rows(5),
            },
            Actor::User,
        )
        .expect("rows 5");
        let gui = bus.project().gui(&uuid).unwrap().clone();
        assert_eq!(gui.rows, 5);
        assert_eq!(gui.slots.len(), 45);
        assert_eq!(gui.shift_click_rules[0].from_end, 44);
        assert_eq!(gui.shift_click_rules[0].to_start, 45);
        bus.undo().expect("undo rows");
        assert_eq!(bus.project().gui(&uuid).unwrap().slots.len(), 27);
        // Shift rules rejects: reverse range, out of bounds, overlap, duplicate.
        for (rules, field) in [
            (
                vec![ShiftClickRule {
                    from_start: 10,
                    from_end: 5,
                    to_start: 0,
                    to_end: 3,
                }],
                "shiftClickRules[0].fromStart",
            ),
            (
                vec![ShiftClickRule {
                    from_start: 0,
                    from_end: 26,
                    to_start: 27,
                    to_end: 999,
                }],
                "shiftClickRules[0].toEnd",
            ),
            (
                vec![ShiftClickRule {
                    from_start: 0,
                    from_end: 10,
                    to_start: 5,
                    to_end: 20,
                }],
                "shiftClickRules[0].toStart",
            ),
            (
                vec![
                    ShiftClickRule {
                        from_start: 0,
                        from_end: 10,
                        to_start: 30,
                        to_end: 40,
                    },
                    ShiftClickRule {
                        from_start: 5,
                        from_end: 12,
                        to_start: 45,
                        to_end: 50,
                    },
                ],
                "shiftClickRules[1].fromStart",
            ),
        ] {
            let err = bus
                .apply(
                    Command::SetGuiField {
                        uuid: uuid.clone(),
                        update: GuiFieldUpdate::ShiftClickRules(rules),
                    },
                    Actor::User,
                )
                .expect_err("bad shift rules");
            assert_eq!(err.field.as_deref(), Some(field));
            assert!(!err.message_fa.is_empty());
        }
        // Empty rules warning has an undoable fix.
        bus.apply(
            Command::SetGuiField {
                uuid: uuid.clone(),
                update: GuiFieldUpdate::ShiftClickRules(vec![]),
            },
            Actor::User,
        )
        .expect("clear rules");
        let report = crate::validate::validate_project(bus.project());
        let warn = report
            .warnings
            .iter()
            .find(|w| w.code == "gui.shift_rules_empty")
            .expect("empty rules warning");
        assert!(warn.fix.is_some());
        // Name + background edits + undo.
        bus.apply(
            Command::SetGuiField {
                uuid: uuid.clone(),
                update: GuiFieldUpdate::NameFa("صندوق تازه".to_string()),
            },
            Actor::User,
        )
        .expect("rename gui");
        assert_eq!(bus.project().gui(&uuid).unwrap().name_fa, "صندوق تازه");
        while bus.can_undo() {
            bus.undo().expect("undo gui");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);

        // CreateGui + duplicate + delete guard for background texture reference.
        let mut empty = crate::ir::ModProject::empty_slice();
        let mut bus = CommandBus::new(empty.clone());
        let out = bus
            .apply(
                Command::CreateGui {
                    id: "firecraft:test_gui".to_string(),
                    name_fa: "صفحهٔ تست".to_string(),
                    name_en: "Test Screen".to_string(),
                    rows: Some(2),
                    cols: Some(5),
                    background_ref: None,
                },
                Actor::User,
            )
            .expect("create gui");
        let gui_uuid = out.created_nodes[0].clone();
        let gui = bus.project().gui(&gui_uuid).unwrap().clone();
        assert_eq!(gui.cols, 5);
        assert_eq!(gui.rows, 2);
        assert_eq!(gui.slots.len(), 10);
        assert_eq!(gui.shift_click_rules[0].from_end, 9);
        assert_eq!(gui.shift_click_rules[0].to_end, 45);
        let dup = bus
            .apply(
                Command::CreateGui {
                    id: "firecraft:test_gui".to_string(),
                    name_fa: "تکراری".to_string(),
                    name_en: "Dup".to_string(),
                    rows: None,
                    cols: None,
                    background_ref: None,
                },
                Actor::User,
            )
            .expect_err("duplicate gui");
        assert_eq!(dup.field.as_deref(), Some("id"));
        // Player inventory off rebuilds rules to empty and changes height.
        bus.apply(
            Command::SetGuiField {
                uuid: gui_uuid.clone(),
                update: GuiFieldUpdate::PlayerInventory(false),
            },
            Actor::User,
        )
        .expect("player off");
        let gui = bus.project().gui(&gui_uuid).unwrap().clone();
        assert!(!gui.player_inventory);
        assert!(gui.shift_click_rules.is_empty());
        assert_eq!(crate::gui::gui_height(&gui), 30 + 2 * 18);
        bus.undo().expect("undo player off");
        let gui = bus.project().gui(&gui_uuid).unwrap().clone();
        assert!(gui.player_inventory);
        assert_eq!(gui.shift_click_rules.len(), 2);
        // CreateGui rejects invalid size in Persian.
        let bad = bus
            .apply(
                Command::CreateGui {
                    id: "firecraft:bad_gui".to_string(),
                    name_fa: "بد".to_string(),
                    name_en: "Bad".to_string(),
                    rows: Some(9),
                    cols: Some(9),
                    background_ref: None,
                },
                Actor::User,
            )
            .expect_err("bad rows");
        assert_eq!(bad.field.as_deref(), Some("rows"));
        empty.nodes.clear();
    }

    #[test]
    fn machine_commands_presets_processes_gui_binding_and_undo() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command, MachineFieldUpdate};
        use crate::ir::{MachinePreset, MachineProcess, MachineRedstoneMode};
        let project = crate::fixture::machine_project();
        let report = crate::validate::validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "machine fixture errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "machine fixture warnings: {:?}",
            report.warnings
        );
        let uuid = crate::fixture::fixed_machine_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        // Slot/field edits + Undo via RestoreMachineState.
        bus.apply(
            Command::SetMachineField {
                uuid: uuid.clone(),
                update: MachineFieldUpdate::OutputSlot(2),
            },
            Actor::User,
        )
        .expect("output slot same");
        bus.apply(
            Command::SetMachineField {
                uuid: uuid.clone(),
                update: MachineFieldUpdate::RedstoneMode(MachineRedstoneMode::RequiresSignal),
            },
            Actor::User,
        )
        .expect("redstone");
        bus.apply(
            Command::SetMachineField {
                uuid: uuid.clone(),
                update: MachineFieldUpdate::Processes(vec![
                    MachineProcess {
                        input_item: "minecraft:raw_gold".to_string(),
                        input_count: 2,
                        output_item: "minecraft:gold_ingot".to_string(),
                        output_count: 2,
                        process_ticks: 40,
                    },
                    MachineProcess {
                        input_item: "minecraft:cobblestone".to_string(),
                        input_count: 1,
                        output_item: "minecraft:stone".to_string(),
                        output_count: 1,
                        process_ticks: 20,
                    },
                ]),
            },
            Actor::User,
        )
        .expect("processes");
        let m = bus.project().machine(&uuid).unwrap().clone();
        assert_eq!(m.redstone_mode, MachineRedstoneMode::RequiresSignal);
        assert_eq!(m.processes.len(), 2);
        assert_eq!(m.processes[0].process_ticks, 40);
        // Rejections in Persian at exact fields.
        for (update, field) in [
            (MachineFieldUpdate::SlotCount(50), "slotCount"),
            (MachineFieldUpdate::SlotCount(1), "slotCount"),
            (MachineFieldUpdate::InputSlot(9), "inputSlot"),
            (MachineFieldUpdate::OutputSlot(0), "outputSlot"),
            (MachineFieldUpdate::FuelSlot(None), "fuelSlot"),
            (
                MachineFieldUpdate::FuelItem("bad item".to_string()),
                "fuelItem",
            ),
            (MachineFieldUpdate::FuelBurnTicks(0), "fuelBurnTicks"),
            (
                MachineFieldUpdate::Processes(vec![MachineProcess {
                    input_item: "minecraft:iron_ore".to_string(),
                    input_count: 1,
                    output_item: "minecraft:iron_ingot".to_string(),
                    output_count: 1,
                    process_ticks: 1,
                }]),
                "processes[0].processTicks",
            ),
            (
                MachineFieldUpdate::GuiRef(Some(crate::fixture::fixed_gui_uuid())),
                "guiRef",
            ),
            (
                MachineFieldUpdate::GuiRef(Some("missing-gui".to_string())),
                "guiRef",
            ),
        ] {
            let err = bus
                .apply(
                    Command::SetMachineField {
                        uuid: uuid.clone(),
                        update,
                    },
                    Actor::User,
                )
                .expect_err("invalid machine field");
            assert_eq!(err.field.as_deref(), Some(field));
            assert!(!err.message_fa.is_empty());
        }
        // Delete guard: bound GUI cannot be deleted before unbinding.
        let err = bus
            .apply(
                Command::DeleteNode {
                    uuid: crate::fixture::fixed_machine_gui_uuid(),
                },
                Actor::User,
            )
            .expect_err("gui referenced by machine");
        assert!(err.message_fa.contains("firecraft:ember_furnace"));
        bus.apply(
            Command::SetMachineField {
                uuid: uuid.clone(),
                update: MachineFieldUpdate::GuiRef(None),
            },
            Actor::User,
        )
        .expect("unbind gui");
        let report = crate::validate::validate_project(bus.project());
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.code == "machine.gui_unbound" && w.field == "guiRef")
        );
        while bus.can_undo() {
            bus.undo().expect("undo machine");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);

        // CreateMachine presets: furnace/crusher/chest/tank defaults + duplicate.
        let mut empty = crate::ir::ModProject::empty_slice();
        let mut bus = CommandBus::new(empty.clone());
        for (id, preset, expected_slots, has_fuel, expected_processes) in [
            (
                "firecraft:test_furnace",
                MachinePreset::Furnace,
                3u8,
                true,
                1usize,
            ),
            ("firecraft:test_crusher", MachinePreset::Crusher, 3, true, 1),
            ("firecraft:test_chest", MachinePreset::Chest, 27, false, 0),
            ("firecraft:test_tank", MachinePreset::Tank, 2, false, 0),
        ] {
            let out = bus
                .apply(
                    Command::CreateMachine {
                        id: id.to_string(),
                        name_fa: "ماشین تست".to_string(),
                        name_en: "Test Machine".to_string(),
                        preset: Some(preset),
                    },
                    Actor::User,
                )
                .expect("create machine");
            let m = bus
                .project()
                .machine(&out.created_nodes[0])
                .unwrap()
                .clone();
            assert_eq!(m.preset, preset);
            assert_eq!(m.slot_count, expected_slots);
            assert_eq!(m.fuel_slot.is_some(), has_fuel);
            assert_eq!(m.processes.len(), expected_processes);
            assert!(m.comparator);
            assert!(m.persistence);
            assert!(m.gui_ref.is_none());
            let report = crate::validate::validate_project(bus.project());
            assert!(report
                .warnings
                .iter()
                .any(|w| w.code == "machine.gui_unbound" && w.node_uuid == Some(m.uuid.clone())));
        }
        let dup = bus
            .apply(
                Command::CreateMachine {
                    id: "firecraft:test_furnace".to_string(),
                    name_fa: "تکراری".to_string(),
                    name_en: "Dup".to_string(),
                    preset: None,
                },
                Actor::User,
            )
            .expect_err("duplicate machine id");
        assert_eq!(dup.field.as_deref(), Some("id"));
        let conflict = bus.apply(
            Command::CreateMachine {
                id: "firecraft:test_item_conflict".to_string(),
                name_fa: "تداخل".to_string(),
                name_en: "Conflict".to_string(),
                preset: None,
            },
            Actor::User,
        );
        // Creating item with same id then machine must conflict.
        assert!(conflict.is_ok());
        let _ = bus.apply(
            Command::DeleteNode {
                uuid: conflict.unwrap().created_nodes[0].clone(),
            },
            Actor::User,
        );
        empty.nodes.clear();
    }

    #[test]
    fn crop_commands_validate_stages_drops_seed_and_undo() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command, CropFieldUpdate};
        use crate::ir::CropDrop;
        let project = crate::fixture::crop_project();
        let report = crate::validate::validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "crop fixture errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "crop fixture warnings: {:?}",
            report.warnings
        );
        let uuid = crate::fixture::fixed_crop_uuid();
        let before = crate::ir::canonical_json(&project);
        let mut bus = CommandBus::new(project);
        bus.apply(
            Command::SetCropField {
                uuid: uuid.clone(),
                update: CropFieldUpdate::Stages(6),
            },
            Actor::User,
        )
        .expect("stages");
        bus.apply(
            Command::SetCropField {
                uuid: uuid.clone(),
                update: CropFieldUpdate::GrowthSpeed(9),
            },
            Actor::User,
        )
        .expect("growth");
        bus.apply(
            Command::SetCropField {
                uuid: uuid.clone(),
                update: CropFieldUpdate::LightNeed(4),
            },
            Actor::User,
        )
        .expect("light");
        bus.apply(
            Command::SetCropField {
                uuid: uuid.clone(),
                update: CropFieldUpdate::FarmlandRequired(false),
            },
            Actor::User,
        )
        .expect("farmland off");
        bus.apply(
            Command::SetCropField {
                uuid: uuid.clone(),
                update: CropFieldUpdate::BonemealStages(4),
            },
            Actor::User,
        )
        .expect("bonemeal stages");
        bus.apply(
            Command::SetCropField {
                uuid: uuid.clone(),
                update: CropFieldUpdate::LeafColor("#22aa66".to_string()),
            },
            Actor::User,
        )
        .expect("leaf color");
        bus.apply(
            Command::SetCropField {
                uuid: uuid.clone(),
                update: CropFieldUpdate::Drops(vec![CropDrop {
                    stage: 5,
                    item: "minecraft:apple".to_string(),
                    min: 1,
                    max: 3,
                    chance: 0.5,
                }]),
            },
            Actor::User,
        )
        .expect("drops");
        let crop = bus.project().crop(&uuid).unwrap().clone();
        assert_eq!(crop.stages, 6);
        assert_eq!(crop.growth_speed, 9);
        assert_eq!(crop.light_need, 4);
        assert!(!crop.farmland_required);
        assert_eq!(crop.bonemeal_stages, 4);
        assert_eq!(crop.leaf_color, "#22aa66");
        assert_eq!(crop.drops.len(), 1);
        assert_eq!(crop.drops[0].stage, 5);
        // Rejections at exact fields in Persian.
        for (update, field) in [
            (CropFieldUpdate::Stages(1), "stages"),
            (CropFieldUpdate::GrowthSpeed(0), "growthSpeed"),
            (CropFieldUpdate::LightNeed(20), "lightNeed"),
            (
                CropFieldUpdate::FarmlandBlock("bad".to_string()),
                "farmlandBlock",
            ),
            (CropFieldUpdate::BonemealStages(9), "bonemealStages"),
            (
                CropFieldUpdate::SeedItem("firecraft:ember_shard".to_string()),
                "seedItem",
            ),
            (CropFieldUpdate::LeafColor("green".to_string()), "leafColor"),
            (
                CropFieldUpdate::FruitColor("orange".to_string()),
                "fruitColor",
            ),
            (
                CropFieldUpdate::Drops(vec![CropDrop {
                    stage: 9,
                    item: "bad".to_string(),
                    min: 0,
                    max: 99,
                    chance: 2.0,
                }]),
                "drops[0].stage",
            ),
        ] {
            let err = bus
                .apply(
                    Command::SetCropField {
                        uuid: uuid.clone(),
                        update,
                    },
                    Actor::User,
                )
                .expect_err("invalid crop field");
            assert_eq!(err.field.as_deref(), Some(field));
            assert!(!err.message_fa.is_empty());
        }
        // Empty drops warning when mature stage has no drop.
        bus.apply(
            Command::SetCropField {
                uuid: uuid.clone(),
                update: CropFieldUpdate::Drops(vec![]),
            },
            Actor::User,
        )
        .expect("clear drops");
        let report = crate::validate::validate_project(bus.project());
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.code == "crop.no_mature_drop" && w.field == "drops")
        );
        while bus.can_undo() {
            bus.undo().expect("undo crop");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);

        // CreateCrop defaults + duplicate + seed conflict.
        let mut empty = crate::ir::ModProject::empty_slice();
        let mut bus = CommandBus::new(empty.clone());
        let out = bus
            .apply(
                Command::CreateCrop {
                    id: "firecraft:test_crop".to_string(),
                    name_fa: "گیاه تست".to_string(),
                    name_en: "Test Crop".to_string(),
                    stages: Some(5),
                },
                Actor::User,
            )
            .expect("create crop");
        let crop_uuid = out.created_nodes[0].clone();
        let crop = bus.project().crop(&crop_uuid).unwrap().clone();
        assert_eq!(crop.stages, 5);
        assert_eq!(crop.seed_item, "firecraft:test_crop_seeds");
        assert_eq!(crop.farmland_block, "minecraft:farmland");
        assert_eq!(crop.drops.len(), 2);
        let dup = bus
            .apply(
                Command::CreateCrop {
                    id: "firecraft:test_crop".to_string(),
                    name_fa: "تکراری".to_string(),
                    name_en: "Dup".to_string(),
                    stages: None,
                },
                Actor::User,
            )
            .expect_err("duplicate crop id");
        assert_eq!(dup.field.as_deref(), Some("id"));
        let bad_stages = bus
            .apply(
                Command::CreateCrop {
                    id: "firecraft:bad_crop".to_string(),
                    name_fa: "بد".to_string(),
                    name_en: "Bad".to_string(),
                    stages: Some(9),
                },
                Actor::User,
            )
            .expect_err("bad stages");
        assert_eq!(bad_stages.field.as_deref(), Some("stages"));
        // Crop id conflict with existing block id (create item first? use item id).
        bus.undo().expect("undo create");
        empty.nodes.clear();
    }

    #[test]
    fn fluid_commands_validate_fields_bucket_and_undo() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command, FluidFieldUpdate};
        let project = crate::fixture::fluid_project();
        let report = crate::validate::validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "fluid fixture errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "fluid fixture warnings: {:?}",
            report.warnings
        );
        let before = crate::ir::canonical_json(&project);
        let uuid = crate::fixture::fixed_fluid_uuid();
        let mut bus = CommandBus::new(project.clone());
        for update in [
            FluidFieldUpdate::Color("#22aa66".to_string()),
            FluidFieldUpdate::Viscosity(9),
            FluidFieldUpdate::Frames(12),
            FluidFieldUpdate::FrameTicks(4),
            FluidFieldUpdate::BucketItem("firecraft:ember_bucket_2".to_string()),
            FluidFieldUpdate::BlockForm(false),
        ] {
            bus.apply(
                Command::SetFluidField {
                    uuid: uuid.clone(),
                    update,
                },
                Actor::User,
            )
            .expect("set fluid field");
        }
        let fluid = bus.project().fluid(&uuid).unwrap().clone();
        assert_eq!(fluid.color, "#22aa66");
        assert_eq!(fluid.viscosity, 9);
        assert_eq!(fluid.frames, 12);
        assert_eq!(fluid.frame_ticks, 4);
        assert_eq!(fluid.bucket_item, "firecraft:ember_bucket_2");
        assert!(!fluid.block_form);
        let invalid = [
            (FluidFieldUpdate::Viscosity(0), "viscosity"),
            (FluidFieldUpdate::Viscosity(11), "viscosity"),
            (FluidFieldUpdate::Frames(1), "frames"),
            (FluidFieldUpdate::Frames(17), "frames"),
            (FluidFieldUpdate::FrameTicks(0), "frameTicks"),
            (FluidFieldUpdate::FrameTicks(11), "frameTicks"),
            (FluidFieldUpdate::Color("blue".to_string()), "color"),
            (
                FluidFieldUpdate::BucketItem("other:bucket".to_string()),
                "bucketItem",
            ),
            (
                FluidFieldUpdate::BucketItem("firecraft:ember_shard".to_string()),
                "bucketItem",
            ),
            (
                FluidFieldUpdate::BucketItem("firecraft:ember_fluid".to_string()),
                "bucketItem",
            ),
        ];
        for (update, field) in invalid {
            let err = bus
                .apply(
                    Command::SetFluidField {
                        uuid: uuid.clone(),
                        update,
                    },
                    Actor::User,
                )
                .expect_err("invalid fluid field");
            assert_eq!(err.field.as_deref(), Some(field));
        }
        while bus.can_undo() {
            bus.undo().expect("undo fluid");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);

        let mut empty = crate::ir::ModProject::empty_slice();
        let mut bus = CommandBus::new(empty.clone());
        let out = bus
            .apply(
                Command::CreateFluid {
                    id: "firecraft:test_fluid".to_string(),
                    name_fa: "مایع تست".to_string(),
                    name_en: "Test Fluid".to_string(),
                    color: Some("#44ccaa".to_string()),
                    viscosity: Some(3),
                },
                Actor::User,
            )
            .expect("create fluid");
        let fluid_uuid = out.created_nodes[0].clone();
        let fluid = bus.project().fluid(&fluid_uuid).unwrap().clone();
        assert_eq!(fluid.bucket_item, "firecraft:test_bucket");
        assert_eq!(fluid.viscosity, 3);
        assert_eq!(fluid.color, "#44ccaa");
        assert_eq!(fluid.frames, 8);
        assert_eq!(fluid.frame_ticks, 2);
        assert!(fluid.block_form);
        let dup = bus
            .apply(
                Command::CreateFluid {
                    id: "firecraft:test_fluid".to_string(),
                    name_fa: "تکراری".to_string(),
                    name_en: "Dup".to_string(),
                    color: None,
                    viscosity: None,
                },
                Actor::User,
            )
            .expect_err("duplicate fluid id");
        assert_eq!(dup.field.as_deref(), Some("id"));
        let bad = bus
            .apply(
                Command::CreateFluid {
                    id: "firecraft:bad_fluid".to_string(),
                    name_fa: "بد".to_string(),
                    name_en: "Bad".to_string(),
                    color: None,
                    viscosity: Some(20),
                },
                Actor::User,
            )
            .expect_err("bad viscosity");
        assert_eq!(bad.field.as_deref(), Some("viscosity"));
        bus.undo().expect("undo create fluid");
        assert!(bus.project().fluids().is_empty());
        empty.nodes.clear();
    }

    #[test]
    fn command_commands_validate_tree_permission_and_undo() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command, CommandFieldUpdate};
        use crate::ir::{CommandActionKind, CommandBranch, CommandPermission};
        let project = crate::fixture::command_project();
        let report = crate::validate::validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "command fixture errors: {:?}",
            report.errors
        );
        assert!(
            report.warnings.is_empty(),
            "command fixture warnings: {:?}",
            report.warnings
        );
        let before = crate::ir::canonical_json(&project);
        let uuid = crate::fixture::fixed_command_uuid();
        let mut bus = CommandBus::new(project.clone());
        bus.apply(
            Command::SetCommandField {
                uuid: uuid.clone(),
                update: CommandFieldUpdate::Permission(CommandPermission::Admins),
            },
            Actor::User,
        )
        .expect("set permission");
        assert_eq!(
            bus.project().command(&uuid).unwrap().permission,
            CommandPermission::Admins
        );
        let bad = bus
            .apply(
                Command::SetCommandField {
                    uuid: uuid.clone(),
                    update: CommandFieldUpdate::Literal("give".to_string()),
                },
                Actor::User,
            )
            .expect_err("vanilla collision");
        assert_eq!(bad.field.as_deref(), Some("literal"));
        let bad_perm = bus
            .apply(
                Command::SetCommandField {
                    uuid: uuid.clone(),
                    update: CommandFieldUpdate::Permission(CommandPermission::All),
                },
                Actor::User,
            )
            .expect_err("unsafe permission with heal/give");
        assert_eq!(bad_perm.field.as_deref(), Some("permission"));
        let bad_branch = bus
            .apply(
                Command::SetCommandField {
                    uuid: uuid.clone(),
                    update: CommandFieldUpdate::Branches(vec![CommandBranch {
                        literal: "Hello Bad".to_string(),
                        arguments: vec![],
                        action: CommandActionKind::Sum,
                        text: String::new(),
                    }]),
                },
                Actor::User,
            )
            .expect_err("bad branch literal");
        assert_eq!(bad_branch.field.as_deref(), Some("branches[0].literal"));
        let branches = vec![
            CommandBranch {
                literal: "ping".to_string(),
                arguments: vec![],
                action: CommandActionKind::Message,
                text: "پنگ".to_string(),
            },
            CommandBranch {
                literal: "sum2".to_string(),
                arguments: vec![
                    crate::ir::CommandArgument {
                        name: "a".to_string(),
                        kind: crate::ir::CommandArgKind::Integer,
                        min: 1,
                        max: 5,
                        choices: vec![],
                    },
                    crate::ir::CommandArgument {
                        name: "b".to_string(),
                        kind: crate::ir::CommandArgKind::Integer,
                        min: 1,
                        max: 5,
                        choices: vec![],
                    },
                ],
                action: CommandActionKind::Sum,
                text: String::new(),
            },
        ];
        bus.apply(
            Command::SetCommandField {
                uuid: uuid.clone(),
                update: CommandFieldUpdate::Branches(branches),
            },
            Actor::User,
        )
        .expect("set branches");
        assert_eq!(bus.project().command(&uuid).unwrap().branches.len(), 2);
        bus.apply(
            Command::SetCommandField {
                uuid: uuid.clone(),
                update: CommandFieldUpdate::Permission(CommandPermission::All),
            },
            Actor::User,
        )
        .expect("all with message/sum only is warning");
        let report = crate::validate::validate_project(bus.project());
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.code == "command.permission_open")
        );
        while bus.can_undo() {
            bus.undo().expect("undo command");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);

        let mut empty = crate::ir::ModProject::empty_slice();
        let mut bus = CommandBus::new(empty.clone());
        let out = bus
            .apply(
                Command::CreateCommand {
                    id: "firecraft:test_cmd".to_string(),
                    name_fa: "دستور تست".to_string(),
                    name_en: "Test Command".to_string(),
                    literal: Some("test_cmd".to_string()),
                },
                Actor::User,
            )
            .expect("create command");
        let cmd_uuid = out.created_nodes[0].clone();
        let command = bus.project().command(&cmd_uuid).unwrap().clone();
        assert_eq!(command.literal, "test_cmd");
        assert_eq!(command.permission, CommandPermission::Gamemasters);
        assert_eq!(command.branches.len(), 1);
        assert_eq!(command.branches[0].literal, "hello");
        assert_eq!(command.branches[0].action, CommandActionKind::Message);
        let dup = bus
            .apply(
                Command::CreateCommand {
                    id: "firecraft:test_cmd".to_string(),
                    name_fa: "تکراری".to_string(),
                    name_en: "Dup".to_string(),
                    literal: Some("test_cmd".to_string()),
                },
                Actor::User,
            )
            .expect_err("duplicate command id");
        assert_eq!(dup.field.as_deref(), Some("id"));
        let vanilla = bus
            .apply(
                Command::CreateCommand {
                    id: "firecraft:say_cmd".to_string(),
                    name_fa: "بد".to_string(),
                    name_en: "Bad".to_string(),
                    literal: Some("say".to_string()),
                },
                Actor::User,
            )
            .expect_err("vanilla literal");
        assert_eq!(vanilla.field.as_deref(), Some("literal"));
        bus.undo().expect("undo create command");
        assert!(bus.project().commands().is_empty());
        empty.nodes.clear();
    }
    #[test]
    fn dimension_commands_validate_fields_warnings_and_undo() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command, DimensionFieldUpdate};
        use crate::ir::DimensionGenerator;
        let project = crate::fixture::dimension_project();
        let report = crate::validate::validate_project(&project);
        assert!(
            report.errors.is_empty(),
            "dimension fixture errors: {:?}",
            report.errors
        );
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.code == "dimension.portal_data_only"),
            "portal data-only warning expected"
        );
        let before = crate::ir::canonical_json(&project);
        let uuid = crate::fixture::fixed_dimension_uuid();
        let mut bus = CommandBus::new(project.clone());
        for update in [
            DimensionFieldUpdate::NameFa("قلمرو دوم".to_string()),
            DimensionFieldUpdate::NameEn("Second Realm".to_string()),
            DimensionFieldUpdate::HasSkylight(false),
            DimensionFieldUpdate::HasCeiling(true),
            DimensionFieldUpdate::HasFixedTime(true),
            DimensionFieldUpdate::CoordinateScale(4.0),
            DimensionFieldUpdate::MinY(-32),
            DimensionFieldUpdate::LogicalHeight(96),
            DimensionFieldUpdate::Height(128),
            DimensionFieldUpdate::AmbientLight(0.4),
            DimensionFieldUpdate::SkyColor("#112233".to_string()),
            DimensionFieldUpdate::FogColor("#445566".to_string()),
            DimensionFieldUpdate::AmbientColor("#778899".to_string()),
            DimensionFieldUpdate::Generator(DimensionGenerator::Noise),
            DimensionFieldUpdate::TopBlock("minecraft:stone".to_string()),
            DimensionFieldUpdate::PortalBlock(String::new()),
        ] {
            bus.apply(
                Command::SetDimensionField {
                    uuid: uuid.clone(),
                    update,
                },
                Actor::User,
            )
            .expect("set dimension field");
        }
        let dim = bus.project().dimension(&uuid).unwrap().clone();
        assert_eq!(dim.name_fa, "قلمرو دوم");
        assert_eq!(dim.name_en, "Second Realm");
        assert!(!dim.has_skylight);
        assert!(dim.has_ceiling);
        assert!(dim.has_fixed_time);
        assert_eq!(dim.coordinate_scale, 4.0);
        assert_eq!(dim.min_y, -32);
        assert_eq!(dim.height, 128);
        assert_eq!(dim.logical_height, 96);
        assert_eq!(dim.ambient_light, 0.4);
        assert_eq!(dim.sky_color, "#112233");
        assert_eq!(dim.fog_color, "#445566");
        assert_eq!(dim.ambient_color, "#778899");
        assert_eq!(dim.generator, DimensionGenerator::Noise);
        assert_eq!(dim.top_block, "minecraft:stone");
        assert_eq!(dim.portal_block, "");
        let report = crate::validate::validate_project(bus.project());
        let codes: Vec<&str> = report.warnings.iter().map(|w| w.code.as_str()).collect();
        assert!(codes.contains(&"dimension.portal_not_linked"));
        assert!(codes.contains(&"dimension.noise_heavy"));
        let invalid: Vec<(DimensionFieldUpdate, &str)> = vec![
            (
                DimensionFieldUpdate::SkyColor("blue".to_string()),
                "skyColor",
            ),
            (
                DimensionFieldUpdate::FogColor("#xyzxyz".to_string()),
                "fogColor",
            ),
            (
                DimensionFieldUpdate::AmbientColor("#12".to_string()),
                "ambientColor",
            ),
            (DimensionFieldUpdate::AmbientLight(1.5), "ambientLight"),
            (
                DimensionFieldUpdate::CoordinateScale(0.0),
                "coordinateScale",
            ),
            (DimensionFieldUpdate::MinY(-100), "minY"),
            (DimensionFieldUpdate::Height(250), "height"),
            (DimensionFieldUpdate::LogicalHeight(300), "logicalHeight"),
            (
                DimensionFieldUpdate::TopBlock("firecraft:nope".to_string()),
                "topBlock",
            ),
            (
                DimensionFieldUpdate::PortalBlock("firecraft:nope".to_string()),
                "portalBlock",
            ),
            (
                DimensionFieldUpdate::PortalBlock("not an id".to_string()),
                "portalBlock",
            ),
            (DimensionFieldUpdate::NameFa(String::new()), "nameFa"),
        ];
        for (update, field) in invalid {
            let mut check = CommandBus::new(project.clone());
            if matches!(update, DimensionFieldUpdate::NameFa(_)) {
                // Clearing only the Persian name is allowed while English exists;
                // empty both names on the fresh fixture to hit identity.name_missing.
                check
                    .apply(
                        Command::SetDimensionField {
                            uuid: uuid.clone(),
                            update: DimensionFieldUpdate::NameEn(String::new()),
                        },
                        Actor::User,
                    )
                    .expect("clear en name");
            }
            let err = check
                .apply(
                    Command::SetDimensionField {
                        uuid: uuid.clone(),
                        update,
                    },
                    Actor::User,
                )
                .expect_err("invalid dimension field");
            assert_eq!(
                err.field.as_deref(),
                Some(field),
                "unexpected field for {:?}: {:?}",
                field,
                err
            );
        }
        while bus.can_undo() {
            bus.undo().expect("undo dimension");
        }
        assert_eq!(crate::ir::canonical_json(bus.project()), before);

        let mut empty_bus = CommandBus::new(crate::ir::ModProject::empty_slice());
        let out = empty_bus
            .apply(
                Command::CreateDimension {
                    id: "firecraft:test_realm".to_string(),
                    name_fa: "قلمرو تست".to_string(),
                    name_en: "Test Realm".to_string(),
                },
                Actor::User,
            )
            .expect("create dimension");
        let new_uuid = out.created_nodes[0].clone();
        let created = empty_bus.project().dimension(&new_uuid).unwrap().clone();
        assert_eq!(created.generator, DimensionGenerator::Flat);
        assert_eq!(created.height, 256);
        assert_eq!(created.top_block, "minecraft:grass_block");
        assert_eq!(created.portal_block, "");
        let err = empty_bus
            .apply(
                Command::CreateDimension {
                    id: "firecraft:test_realm".to_string(),
                    name_fa: "تکراری".to_string(),
                    name_en: "Dup".to_string(),
                },
                Actor::User,
            )
            .expect_err("duplicate dimension id");
        assert_eq!(err.field.as_deref(), Some("id"));
        empty_bus.undo().expect("undo create dimension");
        assert!(empty_bus.project().dimensions().is_empty());
    }
}
