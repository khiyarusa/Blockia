//! Stage 50: project sharing (zip/folder with inclusion preview) and original
//! provenance-clean starter templates applied as one undoable transaction.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::ir::{
    BlockNode, BlockShape, BlockTool, ItemNode, ModProject, Node, Provenance, Rarity, RecipeNode,
    RecipeType, TextureNode, ToolTier, canonical_json,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ShareFilePreview {
    pub path: String,
    pub size: usize,
    pub kind: String,
    pub reason_fa: String,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ShareTemplateCard {
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub description_fa: String,
    pub node_count: usize,
    pub provenance_fa: String,
    pub accent_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct ShareView {
    pub files: Vec<ShareFilePreview>,
    pub excluded_notes_fa: Vec<String>,
    pub templates: Vec<ShareTemplateCard>,
    pub last_export_path: Option<String>,
    pub last_export_format: Option<String>,
    pub last_message_fa: String,
    pub summary_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ShareExportRequest {
    pub dir: Option<String>,
    pub format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ShareExportResponse {
    pub ok: bool,
    pub message_fa: String,
    pub path: Option<String>,
    pub files: Vec<ShareFilePreview>,
    pub snapshot: crate::api::Snapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TemplateApplyRequest {
    pub template_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TemplateApplyResponse {
    pub ok: bool,
    pub message_fa: String,
    pub created_ids: Vec<String>,
    pub snapshot: crate::api::Snapshot,
}

pub const TEMPLATE_IDS: [&str; 3] = ["ember_lantern_tpl", "camp_bite_tpl", "ember_tiles_tpl"];

fn fnv64_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in bytes {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn provenance_template() -> Provenance {
    Provenance {
        source: "blockia-template".to_string(),
        author: "تیم بلاکیا".to_string(),
        license: "CC0-1.0".to_string(),
        url: None,
        date: "2026-12-29".to_string(),
        note: "قالب اصلی بلاکیا؛ بدون هیچ فایل مال ماینکرفت".to_string(),
    }
}

fn template_texture(id: String, base: [u8; 4], accent: [u8; 4]) -> TextureNode {
    let size = 16u16;
    let mut pixels = Vec::with_capacity(16 * 16 * 4);
    for y in 0..16u16 {
        for x in 0..16u16 {
            let border = x == 0 || y == 0 || x == 15 || y == 15;
            let inner = (4..12).contains(&x) && (4..12).contains(&y);
            let diag = ((x + y) % 4) == 0;
            let rgba = if border {
                [40, 24, 16, 255]
            } else if inner && diag {
                accent
            } else {
                base
            };
            pixels.extend_from_slice(&rgba);
        }
    }
    TextureNode {
        uuid: Uuid::new_v4().to_string(),
        id,
        size,
        pixels,
        palette: vec![
            format!("#{:02x}{:02x}{:02x}", base[0], base[1], base[2]),
            format!("#{:02x}{:02x}{:02x}", accent[0], accent[1], accent[2]),
        ],
        provenance: provenance_template(),
    }
}

pub fn template_cards() -> Vec<ShareTemplateCard> {
    vec![
        ShareTemplateCard {
            id: "ember_lantern_tpl".to_string(),
            name_fa: "فانوس اخگر قالب".to_string(),
            name_en: "Template Ember Lantern".to_string(),
            description_fa: "یه بلوک فانوس گرم با بافت اصلی و نور ۱۴ که بدون هیچ فایل موجنگ مستقیم توی پروژه ساخته می‌شه.".to_string(),
            node_count: 2,
            provenance_fa: "بافت تازه با مجوز CC0-1.0، ساختهٔ تیم بلاکیا".to_string(),
            accent_hex: "#ff9c4a".to_string(),
        },
        ShareTemplateCard {
            id: "camp_bite_tpl".to_string(),
            name_fa: "لقمهٔ اردوگاه قالب".to_string(),
            name_en: "Template Camp Bite".to_string(),
            description_fa: "دو آیتم و یه دستور ساخت کباب‌کردن لقمه، برای شروع سریع آیتم و رسپی.".to_string(),
            node_count: 4,
            provenance_fa: "بافت تازه با مجوز CC0-1.0، ساختهٔ تیم بلاکیا".to_string(),
            accent_hex: "#ffcf7a".to_string(),
        },
        ShareTemplateCard {
            id: "ember_tiles_tpl".to_string(),
            name_fa: "کاشی‌های اخگر قالب".to_string(),
            name_en: "Template Ember Tiles".to_string(),
            description_fa: "یه خرده‌سنگ و یه بلوک کاشی با دستور ساخت ۲×۲؛ همه‌چیز خودکفا و آمادهٔ بوت.".to_string(),
            node_count: 4,
            provenance_fa: "بافت تازه با مجوز CC0-1.0، ساختهٔ تیم بلاکیا".to_string(),
            accent_hex: "#ff7a4a".to_string(),
        },
    ]
}

pub fn template_nodes(project: &ModProject, template_id: &str) -> Result<Vec<Node>, String> {
    if !TEMPLATE_IDS.contains(&template_id) {
        return Err(format!(
            "قالب «{}» وجود نداره؛ از گالری یکی از قالب‌های اصلی بلاکیا رو انتخاب کن.",
            template_id.trim()
        ));
    }
    let mod_id = project.meta.mod_id.clone();
    let marker = match template_id {
        "ember_lantern_tpl" => "tpl_ember_lantern",
        "camp_bite_tpl" => "tpl_camp_",
        _ => "tpl_ember_tile",
    };
    let existing: Vec<String> = project
        .nodes
        .values()
        .map(|n| n.registry_id().to_string())
        .collect();
    if existing
        .iter()
        .any(|id| id.starts_with(&format!("{mod_id}:{marker}")))
    {
        return Err(
            "از این قالب از قبل توی پروژه چیزهایی داری؛ اول اون‌ها رو حذف کن یا از قالب دیگه‌ای استفاده کن."
                .to_string(),
        );
    }
    match template_id {
        "ember_lantern_tpl" => {
            let tex = template_texture(
                format!("{mod_id}:tpl_ember_lantern_tex"),
                [96, 54, 32, 255],
                [255, 196, 96, 255],
            );
            let tex_uuid = tex.uuid.clone();
            let block = BlockNode {
                uuid: Uuid::new_v4().to_string(),
                id: format!("{mod_id}:tpl_ember_lantern"),
                name_fa: "فانوس اخگر قالب".to_string(),
                name_en: "Template Ember Lantern".to_string(),
                hardness: 2.5,
                resistance: 3.5,
                tool: BlockTool::Pickaxe,
                tool_tier: ToolTier::Iron,
                light: 14,
                sound_group: "glass".to_string(),
                map_color: "orange".to_string(),
                shape: BlockShape::Cube,
                blockstate_props: BTreeMap::new(),
                loot_ref: None,
                tags: vec![],
                texture_ref: Some(tex_uuid),
                model_ref: None,
                creative_tab: mod_id.clone(),
            };
            Ok(vec![Node::Texture(tex), Node::Block(block)])
        }
        "camp_bite_tpl" => {
            let tex = template_texture(
                format!("{mod_id}:tpl_camp_bite_tex"),
                [214, 164, 104, 255],
                [122, 68, 34, 255],
            );
            let tex_uuid = tex.uuid.clone();
            let bite = ItemNode {
                uuid: Uuid::new_v4().to_string(),
                id: format!("{mod_id}:tpl_camp_bite"),
                name_fa: "لقمهٔ اردوگاه".to_string(),
                name_en: "Camp Bite".to_string(),
                max_stack: 64,
                rarity: Rarity::Common,
                glint: false,
                fire_resistant: false,
                lore: vec!["یه لقمهٔ ساده برای شروع قالب بلاکیا.".to_string()],
                tooltip_color: Some("#ffcf7a".to_string()),
                texture_ref: Some(tex_uuid.clone()),
                model_ref: None,
                creative_tab: mod_id.clone(),
            };
            let skewer = ItemNode {
                uuid: Uuid::new_v4().to_string(),
                id: format!("{mod_id}:tpl_camp_skewer"),
                name_fa: "سیخ لقمهٔ اردوگاه".to_string(),
                name_en: "Camp Skewer".to_string(),
                max_stack: 64,
                rarity: Rarity::Common,
                glint: false,
                fire_resistant: false,
                lore: vec!["دو تا لقمه رو کنار هم بذار تا کباب بشن.".to_string()],
                tooltip_color: Some("#ffcf7a".to_string()),
                texture_ref: Some(tex_uuid),
                model_ref: None,
                creative_tab: mod_id.clone(),
            };
            let mut grid = RecipeNode::empty_grid();
            grid[0] = Some(bite.uuid.clone());
            grid[1] = Some(bite.uuid.clone());
            let recipe = RecipeNode {
                uuid: Uuid::new_v4().to_string(),
                id: format!("{mod_id}:tpl_camp_skewer_recipe"),
                recipe_type: RecipeType::Shaped,
                grid,
                result: Some(skewer.uuid.clone()),
                result_count: 1,
                group: Some("template".to_string()),
            };
            Ok(vec![
                Node::Texture(tex),
                Node::Item(bite),
                Node::Item(skewer),
                Node::Recipe(recipe),
            ])
        }
        _ => {
            let tex = template_texture(
                format!("{mod_id}:tpl_ember_tiles_tex"),
                [74, 40, 28, 255],
                [255, 122, 74, 255],
            );
            let tex_uuid = tex.uuid.clone();
            let shard = ItemNode {
                uuid: Uuid::new_v4().to_string(),
                id: format!("{mod_id}:tpl_ember_tile_shard"),
                name_fa: "خردهٔ کاشی اخگر".to_string(),
                name_en: "Ember Tile Shard".to_string(),
                max_stack: 64,
                rarity: Rarity::Common,
                glint: false,
                fire_resistant: true,
                lore: vec!["چهار تا خرده، یه کاشی کامل می‌سازه.".to_string()],
                tooltip_color: Some("#ff9c6a".to_string()),
                texture_ref: Some(tex_uuid.clone()),
                model_ref: None,
                creative_tab: mod_id.clone(),
            };
            let block = BlockNode {
                uuid: Uuid::new_v4().to_string(),
                id: format!("{mod_id}:tpl_ember_tile"),
                name_fa: "کاشی اخگر".to_string(),
                name_en: "Ember Tile".to_string(),
                hardness: 3.0,
                resistance: 4.5,
                tool: BlockTool::Pickaxe,
                tool_tier: ToolTier::Iron,
                light: 0,
                sound_group: "stone".to_string(),
                map_color: "orange".to_string(),
                shape: BlockShape::Cube,
                blockstate_props: BTreeMap::new(),
                loot_ref: None,
                tags: vec![],
                texture_ref: Some(tex_uuid),
                model_ref: None,
                creative_tab: mod_id.clone(),
            };
            let mut grid = RecipeNode::empty_grid();
            for i in [0usize, 1, 3, 4] {
                grid[i] = Some(shard.uuid.clone());
            }
            let recipe = RecipeNode {
                uuid: Uuid::new_v4().to_string(),
                id: format!("{mod_id}:tpl_ember_tile_recipe"),
                recipe_type: RecipeType::Shaped,
                grid,
                result: Some(block.uuid.clone()),
                result_count: 1,
                group: Some("template".to_string()),
            };
            Ok(vec![
                Node::Texture(tex),
                Node::Item(shard),
                Node::Block(block),
                Node::Recipe(recipe),
            ])
        }
    }
}

pub fn share_files(project: &ModProject) -> BTreeMap<String, Vec<u8>> {
    let meta = &project.meta;
    let project_json = canonical_json(project);
    let mut files = BTreeMap::new();
    files.insert("project.json".to_string(), project_json.into_bytes());
    let readme = format!(
        "# {} ({})\n\n{}\n\n{}\n\nساخته‌شده با بلاکیا (Blockia). برای باز کردن: فایل `project.json` رو توی بلاکیا باز کن.\n\nLicense: {}\nVersion: {}\n",
        if meta.name_fa.trim().is_empty() {
            &meta.name_en
        } else {
            &meta.name_fa
        },
        meta.mod_id,
        meta.description_fa,
        meta.description_en,
        meta.license,
        meta.version
    );
    files.insert("README.md".to_string(), readme.into_bytes());
    let mut prov = String::new();
    prov.push_str("# Provenance / منبع دارایی‌ها\n\n");
    prov.push_str("این پروژه فقط دارایی‌های خود کاربر و دارایی‌های اصلی بلاکیا رو داره؛ هیچ فایل مال ماینکرفت/مایکروسافت توش نیست.\n\n");
    prov.push_str("## Textures / بافت‌ها\n");
    let mut tex_count = 0usize;
    let mut textures: Vec<&TextureNode> = project
        .nodes
        .values()
        .filter_map(|n| match n {
            Node::Texture(t) => Some(t),
            _ => None,
        })
        .collect();
    textures.sort_by(|a, b| a.id.cmp(&b.id));
    for t in textures {
        tex_count += 1;
        prov.push_str(&format!(
            "- `{}` — source: {}, author: {}, license: {}, date: {}, note: {}\n",
            t.id,
            t.provenance.source,
            t.provenance.author,
            t.provenance.license,
            t.provenance.date,
            t.provenance.note
        ));
    }
    if tex_count == 0 {
        prov.push_str("- (هیچ بافتی ثبت نشده)\n");
    }
    prov.push_str("\n## Sounds / صداها\n");
    let mut sounds = project.sounds();
    sounds.sort_by(|a, b| a.id.cmp(&b.id));
    for s in &sounds {
        prov.push_str(&format!(
            "- `{}` — source: {}, author: {}, license: {}, note: {}\n",
            s.id, s.provenance.source, s.provenance.author, s.provenance.license, s.provenance.note
        ));
    }
    if sounds.is_empty() {
        prov.push_str("- (هیچ صدایی ثبت نشده)\n");
    }
    files.insert("PROVENANCE.md".to_string(), prov.into_bytes());
    files.insert(
        ".gitignore".to_string(),
        "# Blockia share folder\n.blockia-export.json\n*.bak\n.DS_Store\n"
            .as_bytes()
            .to_vec(),
    );
    let mut manifest_files = Vec::new();
    for (path, bytes) in &files {
        manifest_files.push(serde_json::json!({
            "path": path,
            "size": bytes.len(),
            "hash": fnv64_hex(bytes),
        }));
    }
    let manifest = serde_json::json!({
        "generatedBy": "Blockia",
        "format": 1,
        "project": {
            "modId": meta.mod_id,
            "nameFa": meta.name_fa,
            "nameEn": meta.name_en,
            "version": meta.version,
            "license": meta.license,
            "minecraft": meta.target.minecraft,
            "loader": meta.target.loader,
        },
        "files": manifest_files,
        "secretsIncluded": false,
    });
    let mut manifest_bytes = serde_json::to_string_pretty(&manifest).unwrap_or_default();
    manifest_bytes.push('\n');
    files.insert(
        "share-manifest.json".to_string(),
        manifest_bytes.into_bytes(),
    );
    files
}

fn file_reason(path: &str) -> (&'static str, &'static str) {
    match path {
        "project.json" => (
            "project",
            "کل پروژهٔ بلاکیا؛ آیتم‌ها، بلوک‌ها، بافت‌ها، متن‌ها و تنظیمات",
        ),
        "share-manifest.json" => (
            "json",
            "فهرست فایل‌های بسته با اندازه و هش برای بررسی قبل از باز کردن",
        ),
        "README.md" => ("doc", "راهنمای باز کردن پروژه و اطلاعات مود"),
        "PROVENANCE.md" => ("doc", "منبع، سازنده و مجوز همهٔ بافت‌ها و صداها"),
        ".gitignore" => ("text", "برای خروجی پوشه‌ای/git تا فایل‌های موقت رد بشن"),
        _ => ("doc", "فایل پروژهٔ بلاکیا"),
    }
}

pub fn file_previews(project: &ModProject) -> Vec<ShareFilePreview> {
    share_files(project)
        .into_iter()
        .map(|(path, bytes)| {
            let (kind, reason_fa) = file_reason(&path);
            ShareFilePreview {
                path,
                size: bytes.len(),
                kind: kind.to_string(),
                reason_fa: reason_fa.to_string(),
                hash: fnv64_hex(&bytes),
            }
        })
        .collect()
}

pub fn build_view(
    project: &ModProject,
    last_export_path: Option<String>,
    last_export_format: Option<String>,
    last_message_fa: String,
) -> ShareView {
    let files = file_previews(project);
    ShareView {
        summary_fa: format!(
            "این بسته {} فایل داره و همهٔ فایل‌ها قبل از خروجی همین‌جا با دلیل نمایش داده می‌شن؛ هیچ توکن، کلید یا فایل پشتیبان مخفی توش نیست.",
            crate::export::to_fa_digits(files.len())
        ),
        files,
        excluded_notes_fa: vec![
            "توکن‌های کیف کلید سیستم و کلید API هیچ‌وقت داخل فایل پروژه یا بستهٔ اشتراک نمی‌رن.".to_string(),
            "فایل‌های پشتیبان مهاجرت (migration-backup.json) و اسکرین‌شات انتشار از این بسته بیرون می‌مونن.".to_string(),
        ],
        templates: template_cards(),
        last_export_path,
        last_export_format,
        last_message_fa,
    }
}

pub fn export_share(
    project: &ModProject,
    dir: &Path,
    format: &str,
) -> Result<(String, Vec<ShareFilePreview>), String> {
    let report = crate::validate::validate_project(project);
    if let Some(first) = report.errors.first() {
        return Err(format!(
            "پروژه هنوز {} ایراد داره و اشتراک‌گذاری نمی‌شه: {}",
            crate::export::to_fa_digits(report.errors.len()),
            first.message_fa
        ));
    }
    let files = share_files(project);
    let previews = file_previews(project);
    let base = format!(
        "share-{}-{}",
        project.meta.mod_id,
        if project.meta.version.trim().is_empty() {
            "1.0.0"
        } else {
            project.meta.version.trim()
        }
    );
    fs::create_dir_all(dir).map_err(|e| format!("ساختن پوشهٔ اشتراک نشد: {e}"))?;
    match format {
        "folder" => {
            let folder = dir.join(&base);
            fs::create_dir_all(&folder).map_err(|e| format!("ساختن پوشهٔ خروجی نشد: {e}"))?;
            for (path, bytes) in &files {
                let target: PathBuf = folder.join(path);
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent).map_err(|e| format!("پوشهٔ خروجی: {e}"))?;
                }
                fs::write(&target, bytes).map_err(|e| format!("نوشتن {}: {e}", path))?;
            }
            Ok((folder.to_string_lossy().to_string(), previews))
        }
        _ => {
            let zip_path = dir.join(format!("{base}.zip"));
            let file = File::create(&zip_path).map_err(|e| format!("ساختن zip نشد: {e}"))?;
            let mut zip = ZipWriter::new(file);
            let options =
                SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            for (path, bytes) in &files {
                zip.start_file(path, options)
                    .map_err(|e| format!("ورود به zip نشد: {e}"))?;
                zip.write_all(bytes)
                    .map_err(|e| format!("نوشتن zip نشد: {e}"))?;
            }
            zip.finish().map_err(|e| format!("بستن zip نشد: {e}"))?;
            Ok((zip_path.to_string_lossy().to_string(), previews))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_files_include_manifest_provenance_and_never_secrets() {
        let project = crate::fixture::slice_project();
        let files = share_files(&project);
        for name in [
            "project.json",
            "share-manifest.json",
            "README.md",
            "PROVENANCE.md",
            ".gitignore",
        ] {
            assert!(files.contains_key(name), "missing {name}");
        }
        let manifest: serde_json::Value =
            serde_json::from_slice(files.get("share-manifest.json").unwrap()).unwrap();
        assert_eq!(manifest["secretsIncluded"], false);
        let preview = file_previews(&project);
        assert_eq!(preview.len(), files.len());
        assert!(
            preview
                .iter()
                .all(|f| f.size > 0 && f.hash.len() == 16 && !f.reason_fa.is_empty())
        );
    }

    #[test]
    fn templates_are_valid_provenance_clean_and_one_transaction_undoable() {
        let project = crate::fixture::slice_project();
        for id in TEMPLATE_IDS {
            let mut bus = crate::bus::CommandBus::new(project.clone());
            let outcome = bus
                .apply(
                    crate::command::Command::ApplyTemplate {
                        template_id: id.to_string(),
                    },
                    crate::command::Actor::User,
                )
                .unwrap_or_else(|e| panic!("{id}: {}", e.message_fa));
            assert!(!outcome.created_nodes.is_empty());
            let report = crate::validate::validate_project(bus.project());
            assert!(report.errors.is_empty(), "{id}: {:?}", report.errors);
            let added: Vec<_> = bus
                .project()
                .nodes
                .values()
                .filter(|n| n.registry_id().contains(id.trim_end_matches("_tpl")))
                .collect();
            assert!(!added.is_empty(), "{id}");
            bus.undo().unwrap();
            assert_eq!(
                crate::ir::canonical_json(bus.project()),
                crate::ir::canonical_json(&project)
            );
            let err = bus
                .apply(
                    crate::command::Command::ApplyTemplate {
                        template_id: id.to_string(),
                    },
                    crate::command::Actor::User,
                )
                .unwrap();
            let err2 = bus
                .apply(
                    crate::command::Command::ApplyTemplate {
                        template_id: id.to_string(),
                    },
                    crate::command::Actor::User,
                )
                .unwrap_err();
            assert!(err2.message_fa.contains("از قبل"));
            let _ = err;
            let unknown = bus
                .apply(
                    crate::command::Command::ApplyTemplate {
                        template_id: "does_not_exist".to_string(),
                    },
                    crate::command::Actor::User,
                )
                .unwrap_err();
            assert!(unknown.message_fa.contains("وجود نداره"));
        }
    }
}
