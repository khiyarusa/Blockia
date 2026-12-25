//! Validation engine v1: identity, ranges, references and asset provenance.
//! Every user-facing message is human Persian and points at an exact field.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ir::{ModProject, Node, RecipeType, validate_registry_id};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ValidationIssue {
    pub severity: Severity,
    pub node_uuid: Option<String>,
    pub path: String,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default, TS)]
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
}

fn issue(
    severity: Severity,
    node_uuid: Option<&str>,
    field: &str,
    message_fa: &str,
    technical: &str,
) -> ValidationIssue {
    ValidationIssue {
        severity,
        node_uuid: node_uuid.map(str::to_string),
        path: node_uuid.unwrap_or("project").to_string(),
        field: field.to_string(),
        message_fa: message_fa.to_string(),
        technical: technical.to_string(),
    }
}

pub fn validate_project(project: &ModProject) -> ValidationReport {
    let mut report = ValidationReport::default();

    if !crate::ir::valid_namespace(&project.meta.mod_id) {
        report.push(issue(
            Severity::Error,
            None,
            "meta.modId",
            "شناسهٔ مود باید با حرف کوچک انگلیسی شروع بشه و فقط حروف کوچک، عدد و _ داشته باشه.",
            "meta.modId must match [a-z][a-z0-9_]{1,63}",
        ));
    }
    if project.meta.name_fa.trim().is_empty() && project.meta.name_en.trim().is_empty() {
        report.push(issue(
            Severity::Error,
            None,
            "meta.name",
            "یه اسم فارسی یا انگلیسی برای مودت بنویس.",
            "meta.nameFa and meta.nameEn are both empty",
        ));
    }

    // Uniqueness per registry kind.
    let mut registry_ids: BTreeMap<(&'static str, String), &str> = BTreeMap::new();
    for node in project.nodes.values() {
        let kind = node.kind_name();
        let id = node.registry_id().to_string();
        if !matches!(node, Node::LangEntry(_)) {
            if let Err(err) = validate_registry_id(&id) {
                report.push(issue(
                    Severity::Error,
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

    for node in project.nodes.values() {
        match node {
            Node::Item(item) => {
                if item.name_fa.trim().is_empty() && item.name_en.trim().is_empty() {
                    report.push(issue(
                        Severity::Error,
                        Some(&item.uuid),
                        "nameFa",
                        "یه اسم برای آیتمت بنویس تا توی بازی معلوم باشه چیه.",
                        "item nameFa/nameEn both empty",
                    ));
                }
                if item.max_stack == 0 || item.max_stack > 99 {
                    report.push(issue(
                        Severity::Error,
                        Some(&item.uuid),
                        "maxStack",
                        "تعداد توی هر دسته باید بین ۱ تا ۹۹ باشه.",
                        "maxStack outside 1..=99",
                    ));
                }
                if let Some(t) = &item.texture_ref {
                    if !matches!(project.nodes.get(t), Some(Node::Texture(_))) {
                        report.push(issue(
                            Severity::Error,
                            Some(&item.uuid),
                            "textureRef",
                            "بافتِ این آیتم پیدا نشد. دوباره از توی بافت‌ها انتخابش کن.",
                            "item textureRef does not resolve to a Texture node",
                        ));
                    }
                }
                if let Some(color) = &item.tooltip_color {
                    if !valid_hex_color(color) {
                        report.push(issue(
                            Severity::Error,
                            Some(&item.uuid),
                            "tooltipColor",
                            "رنگ باید شبیه #ffb454 باشه (علامت # و شش رقم انگلیسی).",
                            "tooltipColor is not #rrggbb",
                        ));
                    }
                }
                if item.creative_tab.trim().is_empty() {
                    report.push(issue(
                        Severity::Error,
                        Some(&item.uuid),
                        "creativeTab",
                        "تبِ بخش خلاقیت نمی‌تونه خالی باشه.",
                        "creativeTab empty",
                    ));
                }
            }
            Node::Block(block) => {
                if block.name_fa.trim().is_empty() && block.name_en.trim().is_empty() {
                    report.push(issue(
                        Severity::Error,
                        Some(&block.uuid),
                        "nameFa",
                        "یه اسم برای بلوکت بنویس تا توی بازی معلوم باشه چیه.",
                        "block nameFa/nameEn both empty",
                    ));
                }
                if !(0.0..=100.0).contains(&block.hardness) || block.hardness.is_nan() {
                    report.push(issue(
                        Severity::Error,
                        Some(&block.uuid),
                        "hardness",
                        "سختی بلوک باید بین ۰ تا ۱۰۰ باشه.",
                        "hardness outside 0..=100 or NaN",
                    ));
                } else if block.hardness > 15.0 {
                    report.push(issue(
                        Severity::Warning,
                        Some(&block.uuid),
                        "hardness",
                        "این بلوک خیلی سفته؛ توی بازی با دست خالی دیرتر کنده می‌شه.",
                        "hardness > 15 (above vanilla-like values)",
                    ));
                }
                if !(0.0..=100.0).contains(&block.resistance) || block.resistance.is_nan() {
                    report.push(issue(
                        Severity::Error,
                        Some(&block.uuid),
                        "resistance",
                        "مقاومت بلوک در برابر انفجار باید بین ۰ تا ۱۰۰ باشه.",
                        "resistance outside 0..=100 or NaN",
                    ));
                }
                if block.light > 15 {
                    report.push(issue(
                        Severity::Error,
                        Some(&block.uuid),
                        "light",
                        "نور بلوک باید بین ۰ تا ۱۵ باشه.",
                        "light > 15",
                    ));
                }
                if block.shape != crate::ir::BlockShape::Cube
                    && block.shape != crate::ir::BlockShape::Custom
                {
                    report.push(issue(
                        Severity::Warning,
                        Some(&block.uuid),
                        "shape",
                        "این شکل هنوز توی این نسخه کامل ساخته نشده؛ فعلاً به‌صورت مکعب ساده export می‌شه.",
                        "block family shape rendering lands in stage 14",
                    ));
                }
                if let Some(t) = &block.texture_ref {
                    if !matches!(project.nodes.get(t), Some(Node::Texture(_))) {
                        report.push(issue(
                            Severity::Error,
                            Some(&block.uuid),
                            "textureRef",
                            "بافتِ این بلوک پیدا نشد. دوباره از توی بافت‌ها انتخابش کن.",
                            "block textureRef does not resolve to a Texture node",
                        ));
                    }
                }
            }
            Node::Texture(tex) => {
                if !matches!(tex.size, 16 | 32 | 64 | 128) {
                    report.push(issue(
                        Severity::Error,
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
                    report.push(issue(
                        Severity::Error,
                        Some(&tex.uuid),
                        "provenance",
                        "مشخص کن این بافت از کجاست و مال کیه؛ بدون این اطلاعات export انجام نمی‌شه.",
                        "texture provenance source/author/license must be non-empty",
                    ));
                }
            }
            Node::Recipe(recipe) => {
                if recipe.grid.len() != 9 {
                    report.push(issue(
                        Severity::Error,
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
                        Some(&recipe.uuid),
                        "grid",
                        "جدول دستور ساخت خالیه. حداقل یه آیتم بذار توش.",
                        "shaped recipe has empty grid",
                    ));
                }
                if recipe.result.is_none() {
                    report.push(issue(
                        Severity::Error,
                        Some(&recipe.uuid),
                        "result",
                        "مشخص کن این دستور ساخت چی می‌سازه.",
                        "recipe result is None",
                    ));
                }
                if recipe.result_count == 0 || recipe.result_count > 64 {
                    report.push(issue(
                        Severity::Error,
                        Some(&recipe.uuid),
                        "resultCount",
                        "تعداد خروجی باید بین ۱ تا ۶۴ باشه.",
                        "resultCount outside 1..=64",
                    ));
                }
                if recipe.recipe_type == RecipeType::Shapeless && has_cell {
                    let empty_then_filled = recipe
                        .grid
                        .iter()
                        .skip_while(|c| c.is_none())
                        .any(|c| c.is_none());
                    if empty_then_filled {
                        report.push(issue(
                            Severity::Warning,
                            Some(&recipe.uuid),
                            "grid",
                            "برای دستور بی‌ترتیب، وسایل رو از اول جدول بذار تا خواناتر باشه.",
                            "shapeless grid has gaps",
                        ));
                    }
                }
            }
            Node::LangEntry(entry) => {
                if entry.key.trim().is_empty() {
                    report.push(issue(
                        Severity::Error,
                        Some(&entry.uuid),
                        "key",
                        "کلید متن نمی‌تونه خالی باشه.",
                        "lang key empty",
                    ));
                }
                if entry.fa.trim().is_empty() && entry.en.trim().is_empty() {
                    report.push(issue(
                        Severity::Error,
                        Some(&entry.uuid),
                        "fa",
                        "حداقل یه ترجمه (فارسی یا انگلیسی) بنویس.",
                        "lang fa/en both empty",
                    ));
                }
            }
        }
    }

    report
}

pub fn valid_hex_color(color: &str) -> bool {
    let Some(hex) = color.strip_prefix('#') else {
        return false;
    };
    hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit())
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
                if item.texture_ref.as_deref() == Some(node_uuid) {
                    refs.push((
                        item.uuid.clone(),
                        item.id.clone(),
                        vec!["textureRef".into()],
                    ));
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
            _ => {}
        }
    }
    refs
}
