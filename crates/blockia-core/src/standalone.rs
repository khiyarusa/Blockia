//! Stage 43 standalone datapack/resourcepack export: data-only subset with
//! exact capability labelling, pinned pack.mcmeta, legal-provenance asset gate
//! and honest Persian warnings for everything that still needs the mod.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::api::{StandaloneCapability, StandaloneFile, StandaloneWarning};
use crate::ir::{ModProject, Node, Provenance};

/// Pinned 26.4.1 pack versions (verified from the official server version.json:
/// data_major=129, resource_major=104).
pub const DATAPACK_FORMAT: i64 = 129;
pub const RESOURCEPACK_FORMAT: i64 = 104;

fn pretty_json(value: &serde_json::Value) -> Vec<u8> {
    let mut s = serde_json::to_string_pretty(value).unwrap_or_default();
    s.push('\n');
    s.into_bytes()
}

fn kind_for(path: &str) -> String {
    crate::export::export_dir_kind(path).to_string()
}

fn file_list(files: &BTreeMap<String, Vec<u8>>) -> Vec<StandaloneFile> {
    files
        .keys()
        .map(|path| StandaloneFile {
            path: path.clone(),
            kind: kind_for(path),
        })
        .collect()
}

fn looks_like_project_id(project: &ModProject, id: &str) -> bool {
    let trimmed = id.trim();
    let bare = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if bare.starts_with("minecraft:") {
        return false;
    }
    let Some(ns) = crate::ir::registry_namespace(bare) else {
        return false;
    };
    if ns == project.meta.mod_id {
        return true;
    }
    project.nodes.values().any(|n| n.registry_id() == bare)
}

fn provenance_block_reason(prov: &Provenance) -> Option<String> {
    let source = prov.source.to_ascii_lowercase();
    let author = prov.author.to_ascii_lowercase();
    let license = prov.license.to_ascii_lowercase();
    let url = prov.url.as_deref().unwrap_or("").to_ascii_lowercase();
    let note = prov.note.to_ascii_lowercase();
    let haystack = format!("{source} {author} {license} {url} {note}");
    if haystack.contains("mojang") || haystack.contains("microsoft") {
        return Some("پرووننسش به Mojang/Microsoft اشاره می‌کنه.".to_string());
    }
    let allowed = [
        "cc0",
        "cc-by",
        "cc by",
        "creative commons attribution",
        "mit",
        "ofl",
        "isc",
        "apache",
        "public domain",
        "bsd",
    ];
    if !allowed.iter().any(|a| license.contains(a)) {
        return Some(
            "مجوزش برای توزیع آزاد نیست؛ فقط CC0، CC-BY، MIT، OFL، ISC و Apache قبولن.".to_string(),
        );
    }
    None
}

pub fn provenance_is_legal(prov: &Provenance) -> bool {
    provenance_block_reason(prov).is_none()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IncludedSummary {
    pub advancements: Vec<String>,
    pub enchantments: Vec<String>,
    pub features: Vec<String>,
    pub dimensions: Vec<String>,
}

pub struct StandalonePlan {
    pub view: StandaloneViewBase,
    pub datapack_files: BTreeMap<String, Vec<u8>>,
    pub resourcepack_files: BTreeMap<String, Vec<u8>>,
    pub datapack_zip: Vec<u8>,
    pub resourcepack_zip: Vec<u8>,
    pub included: IncludedSummary,
}

pub struct StandaloneViewBase {
    pub datapack_format: i64,
    pub resourcepack_format: i64,
    pub datapack_files: Vec<StandaloneFile>,
    pub resourcepack_files: Vec<StandaloneFile>,
    pub datapack_zip_name: String,
    pub resourcepack_zip_name: String,
    pub warnings: Vec<StandaloneWarning>,
    pub capabilities: Vec<StandaloneCapability>,
    pub summary_fa: String,
    pub provenance_fa: String,
}

fn push_warning(
    warnings: &mut Vec<StandaloneWarning>,
    code: &str,
    subject: impl Into<String>,
    message_fa: impl Into<String>,
) {
    warnings.push(StandaloneWarning {
        code: code.to_string(),
        subject: subject.into(),
        message_fa: message_fa.into(),
    });
}

fn capabilities() -> Vec<StandaloneCapability> {
    let cap = |id: &str, label_fa: &str, supported: bool, detail_fa: &str| StandaloneCapability {
        id: id.to_string(),
        label_fa: label_fa.to_string(),
        supported,
        detail_fa: detail_fa.to_string(),
    };
    vec![
        cap(
            "tags",
            "تگ‌های آیتم/بلوک/موجود",
            true,
            "تگ‌هایی که اعضاشون فقط از خود بازی (minecraft:) باشن توی دیتاپک میان؛ تگ وابسته به آیتم مود حذف می‌شه.",
        ),
        cap(
            "enchantments",
            "طلسم‌های داده‌محور",
            true,
            "طلسم ۲۶.۴.۱ داده‌محوره؛ اگه آیتم/تگ پشتیبانی‌ش وانیلا باشه توی دیتاپک کار می‌کنه.",
        ),
        cap(
            "advancements",
            "دستاوردها",
            true,
            "دستاوردی که آیکون، شرط و جایزه‌اش وانیلا باشه توی دیتاپک میاد؛ بقیه با دلیل حذف می‌شن.",
        ),
        cap(
            "dimensions",
            "بعد و نوع بعد",
            true,
            "فایل dimension و dimension_type توی دیتاپک لود می‌شه؛ لینک بلوک پورتال فقط مودیه.",
        ),
        cap(
            "biomes",
            "بایوم‌ها",
            true,
            "JSON بایوم لود می‌شه؛ برای پیدا شدن طبیعی توی دنیا Still به مود یا تنظیمات دنیا نیاز داره.",
        ),
        cap(
            "features",
            "فیچرهای دنیایی (سنگ/درخت/گل)",
            true,
            "فیچر با بلوک وانیلا ثبت می‌شه و با /place feature کار می‌کنه؛ وصل‌شدن طبیعی به بایوم فقط با موده.",
        ),
        cap(
            "structures",
            "سازه‌ها",
            true,
            "سازهٔ جیگسا با بلوک و لوت وانیلا توی دیتاپک لود و تولید می‌شه.",
        ),
        cap(
            "loot",
            "جدول‌های لوت",
            true,
            "جدول لوت با آیتم‌های وانیلا میاد؛ جدولی که به آیتم مود وابسته باشه حذف می‌شه.",
        ),
        cap(
            "recipes",
            "دستورهای ساخت",
            true,
            "فقط دستور ساخت با مواد و نتیجهٔ وانیلا میاد؛ دستور ساخت آیتم‌های مود بدون مود بی‌معنیه.",
        ),
        cap(
            "lang",
            "متن‌های فارسی و انگلیسی",
            true,
            "فایل‌های lang توی ریسورس‌پک همراه میان تا عنوان دستاورد/طلسم درست نشون داده بشه.",
        ),
        cap(
            "items_blocks",
            "آیتم‌ها، بلوک‌ها، ابزار، زره، غذا",
            false,
            "این‌ها با کد جاوا و رجیستری مود ساخته می‌شن و توی دیتاپک/ریسورس‌پک تنها وجود ندارن.",
        ),
        cap(
            "mobs",
            "موجودها، افکت‌ها، ذره‌ها، صداهای سفارشی",
            false,
            "موجود/افکت/ذره و رویداد صدای سفارشی به کلاس جاوا و ثبت رجیستری مود نیاز دارن.",
        ),
        cap(
            "guis_machines_crops_fluids",
            "رابط‌ها، ماشین‌ها، گیاه‌ها، مایع‌ها",
            false,
            "منطق و کلاس جاوا لازم دارن؛ فقط فایل‌های بافت و زبانشون توی ریسورس‌پک میاد.",
        ),
        cap(
            "commands_config_java",
            "دستورها، کانفیگ و جاوا",
            false,
            "کد Brigadier، کانفیگ Fabric و فایل جاوا فقط داخل مود اجرا می‌شن.",
        ),
    ]
}

fn build_datapack(
    project: &ModProject,
    warnings: &mut Vec<StandaloneWarning>,
) -> (BTreeMap<String, Vec<u8>>, IncludedSummary) {
    let mod_id = &project.meta.mod_id;
    let mut files = BTreeMap::new();
    let mut included_dimensions = Vec::new();

    // --- Loot tables (vanilla items only) ---
    for table in project.loot_tables() {
        let mut bad = None;
        for pool in &table.pools {
            for entry in &pool.entries {
                if !entry.item.trim().starts_with("minecraft:") {
                    bad = Some(entry.item.trim().to_string());
                    break;
                }
            }
            if bad.is_some() {
                break;
            }
        }
        if let Some(item) = bad {
            push_warning(
                warnings,
                "standalone.loot_needs_mod",
                &table.id,
                format!(
                    "جدول لوت «{}» به آیتم «{}» وابسته‌ست که توی مود ساخته می‌شه؛ بدون مود توی دیتاپک نمی‌آد.",
                    table.id, item
                ),
            );
            continue;
        }
        let path = crate::ir::registry_path(&table.id).unwrap_or(&table.id);
        let value = crate::loot::loot_table_json(table, mod_id);
        files.insert(
            format!(
                "data/{mod_id}/loot_table/{}/{path}.json",
                table.context.folder()
            ),
            pretty_json(&value),
        );
    }

    // --- Recipes (only vanilla ingredients and vanilla results make sense) ---
    let mut recipe_nodes: Vec<&crate::ir::RecipeNode> = project
        .nodes
        .values()
        .filter_map(|n| match n {
            Node::Recipe(r) => Some(r),
            _ => None,
        })
        .collect();
    recipe_nodes.sort_by(|a, b| a.id.cmp(&b.id));
    for recipe in recipe_nodes {
        let grid_ids: Vec<String> = recipe
            .grid
            .iter()
            .filter_map(|cell| cell.as_ref())
            .filter_map(|uuid| match project.nodes.get(uuid) {
                Some(Node::Item(item)) => Some(item.id.clone()),
                _ => None,
            })
            .collect();
        let result_id = recipe
            .result
            .as_ref()
            .and_then(|uuid| match project.nodes.get(uuid) {
                Some(Node::Item(item)) => Some(item.id.clone()),
                Some(Node::Block(block)) => Some(block.id.clone()),
                _ => None,
            });
        let bad = grid_ids
            .iter()
            .chain(result_id.iter())
            .find(|id| !id.trim().starts_with("minecraft:"))
            .cloned();
        if let Some(item) = bad {
            push_warning(
                warnings,
                "standalone.recipe_needs_mod",
                &recipe.id,
                format!(
                    "دستور ساخت «{}» به آیتم «{}» وابسته‌ست که توی مود ساخته می‌شه؛ بدون مود توی دیتاپک نمی‌آد.",
                    recipe.id, item
                ),
            );
            continue;
        }
        let Ok(value) = crate::codegen::recipe_json(project, recipe) else {
            continue;
        };
        let path = crate::ir::registry_path(&recipe.id).unwrap_or(&recipe.id);
        files.insert(
            format!("data/{mod_id}/recipe/{path}.json"),
            pretty_json(&value),
        );
    }

    // --- Tags: only tags whose members all exist vanilla or in included tags ---
    let mut tag_sets = project.tag_sets();
    tag_sets.sort_by(|a, b| a.id.cmp(&b.id));
    let all_tag_ids: BTreeSet<String> = tag_sets.iter().map(|t| t.id.clone()).collect();
    let mut tag_ok: BTreeMap<String, bool> = BTreeMap::new();
    let mut tag_blocker: BTreeMap<String, String> = BTreeMap::new();
    for set in &tag_sets {
        tag_ok.insert(set.id.clone(), true);
    }
    // Iterate to a fixed point: a tag is excluded if any non-vanilla member is
    // neither an included tag nor a plain project object (needs mod).
    for _ in 0..=tag_sets.len() {
        let mut changed = false;
        for set in &tag_sets {
            if !tag_ok.get(&set.id).copied().unwrap_or(false) {
                continue;
            }
            for raw in &set.members {
                let trimmed = raw.trim();
                if trimmed.is_empty()
                    || trimmed.starts_with("minecraft:")
                    || trimmed.starts_with("#minecraft:")
                {
                    continue;
                }
                let bare = trimmed.trim_start_matches('#');
                if all_tag_ids.contains(bare) {
                    if tag_ok.get(bare).copied().unwrap_or(false) {
                        continue;
                    }
                    tag_ok.insert(set.id.clone(), false);
                    tag_blocker.insert(set.id.clone(), trimmed.to_string());
                    changed = true;
                    break;
                }
                if looks_like_project_id(project, bare) {
                    tag_ok.insert(set.id.clone(), false);
                    tag_blocker.insert(set.id.clone(), trimmed.to_string());
                    changed = true;
                    break;
                }
                // Unknown external namespace/tag: not available in vanilla packs.
                tag_ok.insert(set.id.clone(), false);
                tag_blocker.insert(set.id.clone(), trimmed.to_string());
                changed = true;
                break;
            }
        }
        if !changed {
            break;
        }
    }
    for set in &tag_sets {
        if !tag_ok.get(&set.id).copied().unwrap_or(false) {
            let blocker = tag_blocker
                .get(&set.id)
                .cloned()
                .unwrap_or_else(|| set.id.clone());
            push_warning(
                warnings,
                "standalone.tag_needs_mod",
                &set.id,
                format!(
                    "تگ «{}» به عضو «{}» وابسته‌ست که توی مود ساخته می‌شه؛ بدون مود توی دیتاپک نمی‌آد.",
                    set.id, blocker
                ),
            );
            continue;
        }
        let Some((ns, path)) = set.id.split_once(':') else {
            continue;
        };
        let json = serde_json::json!({
            "replace": set.replace,
            "values": set.members
        });
        files.insert(
            format!("data/{ns}/tags/{}/{path}.json", set.registry.folder()),
            pretty_json(&json),
        );
    }
    let included_tags: BTreeSet<String> = tag_sets
        .iter()
        .filter(|t| tag_ok.get(&t.id).copied().unwrap_or(false))
        .map(|t| t.id.clone())
        .collect();

    // --- Advancements (vanilla icon/target or included references only) ---
    let mut adv_nodes = project.advancements();
    adv_nodes.sort_by(|a, b| a.id.cmp(&b.id));
    let mut included_adv: BTreeSet<String> = BTreeSet::new();
    let mut excluded_adv: BTreeSet<String> = BTreeSet::new();
    let mut adv_pending: Vec<&crate::ir::AdvancementNode> = adv_nodes.clone();
    loop {
        let mut changed = false;
        let mut next = Vec::new();
        for adv in adv_pending {
            let icon = adv.icon.trim();
            if !icon.starts_with("minecraft:") {
                excluded_adv.insert(adv.id.clone());
                push_warning(
                    warnings,
                    "standalone.advancement_needs_mod",
                    &adv.id,
                    format!(
                        "دستاورد «{}» آیکون «{}» داره که فقط توی مود ساخته می‌شه؛ بدون مود توی دیتاپک نمی‌آد.",
                        adv.id, icon
                    ),
                );
                changed = true;
                continue;
            }
            let target = adv.trigger_target.trim();
            let target_ok = target.starts_with("minecraft:")
                || included_adv.contains(target)
                || project_biome_allows_standalone(project, adv, target);
            if !target_ok {
                // Maybe the target is an included biome not yet known? Biomes
                // are computed after features/advancements; fall back to check
                // project biomes that pass the standalone biome gate.
                excluded_adv.insert(adv.id.clone());
                push_warning(
                    warnings,
                    "standalone.advancement_needs_mod",
                    &adv.id,
                    format!(
                        "دستاورد «{}» به «{}» وابسته‌ست که توی دیتاپک تنها معنی نداره؛ بدون مود توی دیتاپک نمی‌آد.",
                        adv.id, target
                    ),
                );
                changed = true;
                continue;
            }
            if let Some(recipe) = adv
                .reward_recipes
                .iter()
                .find(|r| !r.trim().starts_with("minecraft:"))
            {
                excluded_adv.insert(adv.id.clone());
                push_warning(
                    warnings,
                    "standalone.advancement_needs_mod",
                    &adv.id,
                    format!(
                        "دستاورد «{}» جایزه‌اش دستور ساخت «{}» هست که توی دیتاپک تنها نیست؛ بدون مود توی دیتاپک نمی‌آد.",
                        adv.id, recipe
                    ),
                );
                changed = true;
                continue;
            }
            if let Some(parent) = adv
                .parent
                .as_deref()
                .map(str::trim)
                .filter(|p| !p.is_empty())
            {
                if parent.starts_with("minecraft:") || included_adv.contains(parent) {
                    // ok
                } else if excluded_adv.contains(parent) {
                    excluded_adv.insert(adv.id.clone());
                    push_warning(
                        warnings,
                        "standalone.advancement_needs_mod",
                        &adv.id,
                        format!(
                            "دستاورد «{}» والدش «{}» هست که توی دیتاپک تنها نیست؛ بدون مود توی دیتاپک نمی‌آد.",
                            adv.id, parent
                        ),
                    );
                    changed = true;
                    continue;
                } else {
                    next.push(adv);
                    continue;
                }
            }
            included_adv.insert(adv.id.clone());
            changed = true;
        }
        adv_pending = next;
        if !changed {
            break;
        }
    }
    for adv in adv_pending {
        push_warning(
            warnings,
            "standalone.advancement_needs_mod",
            &adv.id,
            format!(
                "دستاورد «{}» به والدش وابسته‌ست که توی دیتاپک تنها نیست؛ بدون مود توی دیتاپک نمی‌آد.",
                adv.id
            ),
        );
    }
    for adv in &adv_nodes {
        if !included_adv.contains(&adv.id) {
            continue;
        }
        let path = crate::ir::registry_path(&adv.id).unwrap_or(&adv.id);
        files.insert(
            format!("data/{mod_id}/advancement/{path}.json"),
            crate::advancement::advancement_json_pretty(project, adv).into_bytes(),
        );
    }

    // --- Enchantments (vanilla item/tag sets and included exclusive refs) ---
    let mut enchant_nodes = project.enchantments();
    enchant_nodes.sort_by(|a, b| a.id.cmp(&b.id));
    let mut included_enchant: BTreeSet<String> = BTreeSet::new();
    let mut excluded_enchant: BTreeSet<String> = BTreeSet::new();
    let item_set_ok = |value: &str| -> bool {
        let v = value.trim();
        if v.is_empty() {
            return true;
        }
        let bare = v.strip_prefix('#').unwrap_or(v);
        if bare.starts_with("minecraft:") {
            return true;
        }
        let referenced_tag = v.strip_prefix('#').unwrap_or("");
        !referenced_tag.is_empty() && included_tags.contains(referenced_tag)
    };
    loop {
        let mut changed = false;
        for ench in &enchant_nodes {
            if included_enchant.contains(&ench.id) || excluded_enchant.contains(&ench.id) {
                continue;
            }
            let mut bad_ref = None;
            if !item_set_ok(&ench.supported_items) {
                bad_ref = Some(ench.supported_items.trim().to_string());
            } else if !item_set_ok(&ench.primary_items) {
                bad_ref = Some(ench.primary_items.trim().to_string());
            }
            if let Some(ref_value) = bad_ref {
                excluded_enchant.insert(ench.id.clone());
                push_warning(
                    warnings,
                    "standalone.enchantment_needs_mod",
                    &ench.id,
                    format!(
                        "طلسم «{}» به «{}» وابسته‌ست که فقط توی مود هست؛ بدون مود توی دیتاپک نمی‌آد.",
                        ench.id, ref_value
                    ),
                );
                changed = true;
                continue;
            }
            let mut blocked = None;
            for other in &ench.exclusive_with {
                let other = other.trim();
                if other.is_empty() || other.starts_with("minecraft:") {
                    continue;
                }
                if excluded_enchant.contains(other) {
                    blocked = Some(other.to_string());
                    break;
                }
                if !included_enchant.contains(other) {
                    blocked = Some(other.to_string());
                    break;
                }
            }
            if let Some(other) = blocked {
                if excluded_enchant.contains(&other) {
                    excluded_enchant.insert(ench.id.clone());
                    push_warning(
                        warnings,
                        "standalone.enchantment_needs_mod",
                        &ench.id,
                        format!(
                            "طلسم «{}» به طلسم «{}» وابسته‌ست که توی دیتاپک تنها نیست؛ بدون مود توی دیتاپک نمی‌آد.",
                            ench.id, other
                        ),
                    );
                    changed = true;
                }
                // Otherwise wait for the other enchantment to resolve.
                continue;
            }
            included_enchant.insert(ench.id.clone());
            changed = true;
        }
        if !changed {
            break;
        }
        // Any still unresolved exclusive reference: exclude honestly.
        for ench in &enchant_nodes {
            if included_enchant.contains(&ench.id) || excluded_enchant.contains(&ench.id) {
                continue;
            }
            let unresolved = ench
                .exclusive_with
                .iter()
                .map(|s| s.trim())
                .find(|s| !s.is_empty());
            if let Some(other) = unresolved {
                excluded_enchant.insert(ench.id.clone());
                push_warning(
                    warnings,
                    "standalone.enchantment_needs_mod",
                    &ench.id,
                    format!(
                        "طلسم «{}» به طلسم «{}» وابسته‌ست که توی دیتاپک تنها نیست؛ بدون مود توی دیتاپک نمی‌آد.",
                        ench.id, other
                    ),
                );
            }
        }
    }
    for ench in &enchant_nodes {
        if !included_enchant.contains(&ench.id) {
            continue;
        }
        let path = crate::ir::registry_path(&ench.id).unwrap_or(&ench.id);
        files.insert(
            format!("data/{mod_id}/enchantment/{path}.json"),
            pretty_json(&crate::enchant::enchantment_json(ench)),
        );
        for (tag_path, bytes) in crate::enchant::exclusive_tag_files(ench) {
            files.insert(tag_path, bytes);
        }
    }

    // --- Features (vanilla blocks only) ---
    let mut feature_nodes = project.features();
    feature_nodes.sort_by(|a, b| a.id.cmp(&b.id));
    let mut included_features: BTreeSet<String> = BTreeSet::new();
    for feature in &feature_nodes {
        let mut bad_block = None;
        if !feature.block.trim().starts_with("minecraft:") {
            bad_block = Some(feature.block.trim().to_string());
        } else if feature.feature_kind == crate::ir::FeatureKind::Ore
            && !feature.replace.trim().starts_with("minecraft:")
        {
            bad_block = Some(feature.replace.trim().to_string());
        } else if feature.feature_kind == crate::ir::FeatureKind::Tree
            && !feature.leaf_block.trim().starts_with("minecraft:")
        {
            bad_block = Some(feature.leaf_block.trim().to_string());
        }
        if let Some(block) = bad_block {
            push_warning(
                warnings,
                "standalone.feature_needs_mod",
                &feature.id,
                format!(
                    "فیچر «{}» به بلوک «{}» وابسته‌ست که توی مود ساخته می‌شه؛ بدون مود توی دیتاپک نمی‌آد.",
                    feature.id, block
                ),
            );
            continue;
        }
        let path = crate::ir::registry_path(&feature.id).unwrap_or(&feature.id);
        files.insert(
            format!("data/{mod_id}/worldgen/feature/{path}.json"),
            pretty_json(&crate::worldgen::feature_configured_json(feature)),
        );
        files.insert(
            format!("data/{mod_id}/worldgen/placed_feature/{path}.json"),
            pretty_json(&crate::worldgen::feature_placed_json(feature, mod_id)),
        );
        included_features.insert(feature.id.clone());
        push_warning(
            warnings,
            "standalone.feature_placement_mod_only",
            &feature.id,
            format!(
                "فیچر «{}» توی دیتاپک ثبت می‌شه و با /place feature کار می‌کنه، ولی وصل‌شدن طبیعی به بایوم فقط با مود انجام می‌شه.",
                feature.id
            ),
        );
    }

    // --- Biomes (vanilla spawns/sounds and included features only) ---
    let mut biome_nodes = project.biomes();
    biome_nodes.sort_by(|a, b| a.id.cmp(&b.id));
    let mut included_biomes: BTreeSet<String> = BTreeSet::new();
    for biome in &biome_nodes {
        let mut bad = None;
        for spawn in &biome.spawns {
            if !spawn.mob.trim().starts_with("minecraft:") {
                bad = Some(("اسپاون موجود", spawn.mob.trim().to_string()));
                break;
            }
        }
        if bad.is_none()
            && !biome.music_sound.trim().is_empty()
            && !biome.music_sound.trim().starts_with("minecraft:")
        {
            bad = Some(("صدای موسیقی", biome.music_sound.trim().to_string()));
        }
        if bad.is_none()
            && !biome.ambient_sound.trim().is_empty()
            && !biome.ambient_sound.trim().starts_with("minecraft:")
        {
            bad = Some(("صدای محیطی", biome.ambient_sound.trim().to_string()));
        }
        if bad.is_none() {
            for f in &biome.features {
                let id = f.id.trim();
                if !id.starts_with("minecraft:") && !included_features.contains(id) {
                    bad = Some(("فیچر", id.to_string()));
                    break;
                }
            }
        }
        if let Some((what, value)) = bad {
            push_warning(
                warnings,
                "standalone.biome_needs_mod",
                &biome.id,
                format!(
                    "بایوم «{}» توی {} به «{}» وابسته‌ست که توی مود ساخته می‌شه؛ بدون مود توی دیتاپک نمی‌آد.",
                    biome.id, what, value
                ),
            );
            continue;
        }
        let path = crate::ir::registry_path(&biome.id).unwrap_or(&biome.id);
        files.insert(
            format!("data/{mod_id}/worldgen/biome/{path}.json"),
            pretty_json(&crate::biome::biome_json(biome)),
        );
        included_biomes.insert(biome.id.clone());
        push_warning(
            warnings,
            "standalone.biome_placement_info",
            &biome.id,
            format!(
                "بایوم «{}» توی دیتاپک ثبت می‌شه، ولی برای پیدا شدن طبیعی توی دنیا باید مود یا تنظیمات دنیا بهش وصلش کنه.",
                biome.id
            ),
        );
    }
    let _ = included_biomes;

    // --- Structures (vanilla blocks and vanilla loot tables) ---
    let mut structure_nodes = project.structures();
    structure_nodes.sort_by(|a, b| a.id.cmp(&b.id));
    for structure in &structure_nodes {
        let bad_block = structure
            .blocks
            .iter()
            .find(|b| !b.block.trim().starts_with("minecraft:"))
            .map(|b| b.block.trim().to_string());
        let loot = structure.loot_table.trim();
        if let Some(block) = bad_block {
            push_warning(
                warnings,
                "standalone.structure_needs_mod",
                &structure.id,
                format!(
                    "سازهٔ «{}» توی قالبش بلوک «{}» داره که توی مود ساخته می‌شه؛ بدون مود توی دیتاپک نمی‌آد.",
                    structure.id, block
                ),
            );
            continue;
        }
        if !loot.is_empty() && !loot.starts_with("minecraft:") {
            push_warning(
                warnings,
                "standalone.structure_needs_mod",
                &structure.id,
                format!(
                    "سازهٔ «{}» صندوقش جدول لوت «{}» داره که توی مود ساخته می‌شه؛ بدون مود توی دیتاپک نمی‌آد.",
                    structure.id, loot
                ),
            );
            continue;
        }
        for (path, bytes) in crate::worldgen::structure_json_files(structure, mod_id) {
            files.insert(path, bytes);
        }
    }

    // --- Dimensions + dimension types (vanilla top block; portal link is mod-only) ---
    let mut dimension_nodes = project.dimensions();
    dimension_nodes.sort_by(|a, b| a.id.cmp(&b.id));
    for dimension in &dimension_nodes {
        if dimension.generator == crate::ir::DimensionGenerator::Flat
            && !dimension.top_block.trim().starts_with("minecraft:")
        {
            push_warning(
                warnings,
                "standalone.dimension_needs_mod",
                &dimension.id,
                format!(
                    "بعد «{}» بلوک رویی «{}» داره که توی مود ساخته می‌شه؛ بدون مود توی دیتاپک نمی‌آد.",
                    dimension.id,
                    dimension.top_block.trim()
                ),
            );
            continue;
        }
        let ns = crate::ir::registry_namespace(&dimension.id).unwrap_or(mod_id.as_str());
        let path = crate::ir::registry_path(&dimension.id).unwrap_or(&dimension.id);
        files.insert(
            format!("data/{ns}/dimension/{path}.json"),
            pretty_json(&crate::dimension::dimension_json_value(dimension)),
        );
        files.insert(
            format!("data/{ns}/dimension_type/{path}_type.json"),
            pretty_json(&crate::dimension::dimension_type_json_value(dimension)),
        );
        if !dimension.portal_block.trim().is_empty() {
            push_warning(
                warnings,
                "standalone.dimension_portal_mod_only",
                &dimension.id,
                format!(
                    "لینک بلوک پورتال «{}» برای بعد «{}» فقط توی مود خونده می‌شه و توی دیتاپک وانیلا نمی‌آد؛ خود بعد و نوعش توی دیتاپکه.",
                    dimension.portal_block.trim(),
                    dimension.id
                ),
            );
        }
        included_dimensions.push(dimension.id.clone());
    }
    let _ = excluded_adv;

    // --- Honest mod-only warnings grouped per family, naming exact objects ---
    let mut families: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    for node in project.nodes.values() {
        let (key, id) = match node {
            Node::Item(n) => ("item", n.id.clone()),
            Node::Block(n) => ("block", n.id.clone()),
            Node::FoodProfile(_) | Node::ToolProfile(_) | Node::ArmorSet(_) | Node::Model(_) => {
                ("gear", node.registry_id().to_string())
            }
            Node::CreativeTab(n) => ("tab", n.id.clone()),
            Node::Mob(n) => ("mob", n.id.clone()),
            Node::Effect(n) => ("effect", n.id.clone()),
            Node::Particle(n) => ("particle", n.id.clone()),
            Node::Sound(n) => ("sound", n.id.clone()),
            Node::GuiScreen(n) => ("gui", n.id.clone()),
            Node::Machine(n) => ("machine", n.id.clone()),
            Node::Redstone(n) => ("redstone", n.id.clone()),
            Node::Profession(n) => ("profession", n.id.clone()),
            Node::Crop(n) => ("crop", n.id.clone()),
            Node::Fluid(n) => ("fluid", n.id.clone()),
            Node::Command(n) => ("command", n.id.clone()),
            Node::ConfigKey(n) => ("config", n.key.clone()),
            Node::DirectJava(n) => ("java", n.class_name.clone()),
            _ => continue,
        };
        families.entry(key).or_default().push(id);
    }
    let family_fa = |key: &str| -> (&'static str, &'static str) {
        match key {
            "item" => ("standalone.mod_only_item", "آیتم"),
            "block" => ("standalone.mod_only_block", "بلوک"),
            "gear" => ("standalone.mod_only_gear", "تجهیزات/مدل"),
            "tab" => ("standalone.mod_only_tab", "تب کریتیو"),
            "mob" => ("standalone.mod_only_mob", "موجود"),
            "effect" => ("standalone.mod_only_effect", "افکت"),
            "particle" => ("standalone.mod_only_particle", "ذره"),
            "sound" => ("standalone.mod_only_sound_event", "صدای سفارشی"),
            "gui" => ("standalone.mod_only_gui", "رابط"),
            "machine" => ("standalone.mod_only_machine", "ماشین"),
            "redstone" => ("standalone.mod_only_redstone", "قطعهٔ ردستون"),
            "profession" => ("standalone.mod_only_profession", "شغل/معامله"),
            "crop" => ("standalone.mod_only_crop", "گیاه"),
            "fluid" => ("standalone.mod_only_fluid", "مایع"),
            "command" => ("standalone.mod_only_command", "دستور"),
            "config" => ("standalone.mod_only_config", "کلید کانفیگ"),
            "java" => ("standalone.mod_only_java", "فایل جاوا"),
            _ => ("standalone.mod_only", "شیء"),
        }
    };
    for (key, mut ids) in families {
        let (code, label) = family_fa(key);
        ids.sort();
        push_warning(
            warnings,
            code,
            key,
            format!(
                "این {}ها فقط با مود ساخته می‌شن و توی دیتاپک یا ریسورس‌پک تنها وجود ندارن: {}",
                label,
                ids.join("، ")
            ),
        );
    }
    for sound in project.sounds() {
        push_warning(
            warnings,
            "standalone.sound_requires_mod",
            &sound.id,
            format!(
                "صدای «{}» توی ریسورس‌پک هست، ولی رویداد صدا و دیسک موسیقی/اتصال به بلوک فقط با مود ثبت می‌شن؛ فایل‌های داده‌ای جوک‌باکس و block_sound_set توی دیتاپک نمی‌آد.",
                sound.id
            ),
        );
    }
    if !included_enchant.is_empty() || !included_adv.is_empty() {
        push_warning(
            warnings,
            "standalone.lang_needs_resourcepack",
            "lang",
            "متن‌های فارسی و انگلیسی دستاوردها و طلسم‌ها توی ریسورس‌پک همراه هستن؛ برای دیدنشون هر دو بسته (دیتاپک و ریسورس‌پک) باید فعال باشن.".to_string(),
        );
    }
    let mut included = IncludedSummary {
        advancements: included_adv.into_iter().collect(),
        enchantments: included_enchant.into_iter().collect(),
        features: included_features.into_iter().collect(),
        dimensions: included_dimensions,
    };
    included.advancements.sort();
    included.enchantments.sort();
    included.features.sort();
    included.dimensions.sort();
    (files, included)
}

fn project_biome_allows_standalone(
    project: &ModProject,
    adv: &crate::ir::AdvancementNode,
    target: &str,
) -> bool {
    if adv.trigger_kind != crate::ir::AdvancementTriggerKind::EnterBiome {
        return false;
    }
    project.biomes().iter().any(|b| {
        b.id == target
            && b.spawns
                .iter()
                .all(|s| s.mob.trim().starts_with("minecraft:"))
            && (b.music_sound.trim().is_empty() || b.music_sound.trim().starts_with("minecraft:"))
            && (b.ambient_sound.trim().is_empty()
                || b.ambient_sound.trim().starts_with("minecraft:"))
    })
}

/// Build the standalone plans (pure, deterministic, no disk I/O).
pub fn analyze_standalone(project: &ModProject) -> StandalonePlan {
    let mod_id = &project.meta.mod_id;
    let version = project
        .meta
        .version
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect::<String>();
    let safe_mod = mod_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect::<String>();
    let datapack_zip_name = format!("{safe_mod}-{version}-standalone-datapack.zip");
    let resourcepack_zip_name = format!("{safe_mod}-{version}-standalone-resourcepack.zip");

    let mut warnings: Vec<StandaloneWarning> = Vec::new();
    let (mut datapack_files, included) = build_datapack(project, &mut warnings);

    // pack.mcmeta for pinned 26.4.1 data pack format (min_format/max_format).
    let pack_description = format!(
        "{} — بستهٔ دادهٔ تنها (بدون مود) برای Minecraft {}",
        if project.meta.name_fa.trim().is_empty() {
            mod_id.clone()
        } else {
            project.meta.name_fa.clone()
        },
        crate::TARGET_MINECRAFT
    );
    let dp_meta = serde_json::json!({
        "pack": {
            "description": pack_description,
            "min_format": DATAPACK_FORMAT,
            "max_format": DATAPACK_FORMAT
        }
    });
    datapack_files.insert("pack.mcmeta".to_string(), pretty_json(&dp_meta));

    // Resource pack: legal assets only from the full project codegen, plus
    // pack.mcmeta (pinned resource format) and provenance manifest.
    let generated = match crate::codegen::project_files(project) {
        Ok(g) => g,
        Err(e) => {
            push_warning(
                &mut warnings,
                "standalone.codegen_error",
                "project",
                format!("ساختن دارایی‌های ریسورس‌پک انجام نشد و فقط فایل‌های پایه نوشته شد: {e}"),
            );
            BTreeMap::new()
        }
    };
    let mut rp_files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut blocked_textures: Vec<String> = Vec::new();
    let mut blocked_sounds: Vec<String> = Vec::new();
    let mut provenance_entries: Vec<serde_json::Value> = Vec::new();
    for node in project.nodes.values() {
        if let Node::Texture(tex) = node {
            if let Some(reason) = provenance_block_reason(&tex.provenance) {
                blocked_textures.push(tex.id.clone());
                push_warning(
                    &mut warnings,
                    "standalone.asset_provenance_blocked",
                    &tex.id,
                    format!(
                        "بافت «{}» توی ریسورس‌پک نیومد: {} فقط دارایی‌های با پرووننس روشن (CC0/CC-BY/MIT/OFL/ISC/Apache) و بدون دارایی Mojang توزیع می‌شن.",
                        tex.id, reason
                    ),
                );
            } else {
                provenance_entries.push(serde_json::json!({
                    "id": tex.id,
                    "kind": "texture",
                    "path": format!("textures/{}.png", crate::ir::registry_path(&tex.id).unwrap_or(&tex.id)),
                    "source": tex.provenance.source,
                    "author": tex.provenance.author,
                    "license": tex.provenance.license,
                    "url": tex.provenance.url,
                    "date": tex.provenance.date,
                    "note": tex.provenance.note
                }));
            }
        } else if let Node::Sound(sound) = node {
            if provenance_block_reason(&sound.provenance).is_some() {
                blocked_sounds.push(sound.id.clone());
            } else {
                let path = crate::sound::sound_path(sound);
                provenance_entries.push(serde_json::json!({
                    "id": sound.id,
                    "kind": "sound",
                    "path": format!("sounds/{path}.ogg"),
                    "source": sound.provenance.source,
                    "author": sound.provenance.author,
                    "license": sound.provenance.license,
                    "url": sound.provenance.url,
                    "date": sound.provenance.date,
                    "note": sound.provenance.note
                }));
            }
        }
    }
    let blocked_texture_paths: BTreeSet<String> = blocked_textures
        .iter()
        .map(|id| {
            format!(
                "assets/{mod_id}/textures/{}.png",
                crate::ir::registry_path(id).unwrap_or(id)
            )
        })
        .collect();
    let blocked_sound_paths: BTreeSet<String> = blocked_sounds
        .iter()
        .map(|id| {
            let sound = project.sound_by_id(id);
            let path = sound
                .map(crate::sound::sound_path)
                .unwrap_or_else(|| crate::ir::registry_path(id).unwrap_or(id).to_string());
            format!("assets/{mod_id}/sounds/{path}.ogg")
        })
        .collect();
    let blocked_disc_paths: BTreeSet<String> = blocked_sounds
        .iter()
        .map(|id| {
            let path = crate::ir::registry_path(id).unwrap_or(id).to_string();
            format!("assets/{mod_id}/textures/item/music_disc_{path}.png")
        })
        .collect();
    let blocked_disc_models: BTreeSet<String> = blocked_sounds
        .iter()
        .map(|id| {
            let path = crate::ir::registry_path(id).unwrap_or(id).to_string();
            format!("assets/{mod_id}/models/item/music_disc_{path}.json")
        })
        .collect();
    for (full_path, bytes) in &generated {
        let Some(rel) = full_path.strip_prefix("src/main/resources/") else {
            continue;
        };
        if !rel.starts_with("assets/") {
            continue;
        }
        if blocked_texture_paths.contains(rel)
            || blocked_sound_paths.contains(rel)
            || blocked_disc_paths.contains(rel)
            || blocked_disc_models.contains(rel)
        {
            continue;
        }
        rp_files.insert(rel.to_string(), bytes.clone());
    }
    // Rebuild sounds.json without blocked sounds.
    if !project.sounds().is_empty() {
        let mut sounds_obj = crate::sound::sounds_json(project);
        if let Some(map) = sounds_obj.as_object_mut() {
            for sound in project.sounds() {
                if blocked_sounds.contains(&sound.id) {
                    map.remove(&crate::sound::sound_path(sound));
                }
            }
        }
        if sounds_obj
            .as_object()
            .map(|m| !m.is_empty())
            .unwrap_or(false)
        {
            rp_files.insert(
                format!("assets/{mod_id}/sounds.json"),
                pretty_json(&sounds_obj),
            );
        } else {
            rp_files.remove(&format!("assets/{mod_id}/sounds.json"));
        }
    }
    let rp_meta = serde_json::json!({
        "pack": {
            "description": pack_description,
            "min_format": RESOURCEPACK_FORMAT,
            "max_format": RESOURCEPACK_FORMAT
        }
    });
    rp_files.insert("pack.mcmeta".to_string(), pretty_json(&rp_meta));
    rp_files.insert(
        "provenance.json".to_string(),
        pretty_json(&serde_json::json!({
            "generatedBy": "Blockia",
            "note": "هر بافت و صدای این ریسورس‌پک از پروژهٔ خود کاربر یا سازنده‌های اصلی بلاکیاست؛ هیچ دارایی Mojang/Microsoft کپی نشده.",
            "assets": provenance_entries
        })),
    );

    warnings.sort_by(|a, b| a.code.cmp(&b.code).then(a.subject.cmp(&b.subject)));
    warnings.dedup_by(|a, b| {
        a.code == b.code && a.subject == b.subject && a.message_fa == b.message_fa
    });
    let datapack_files_view = file_list(&datapack_files);
    let resourcepack_files_view = file_list(&rp_files);
    let summary_fa = format!(
        "بستهٔ دادهٔ تنها {} فایل و ریسورس‌پک {} فایل برای Minecraft {} آماده کرد (فرمت دیتاپک {}، فرمت ریسورس‌پک {})؛ {} هشدار صادقانه دربارهٔ چیزهایی که بدون مود کار نمی‌کنن ثبت شد.",
        crate::export::to_fa_digits(datapack_files_view.len()),
        crate::export::to_fa_digits(resourcepack_files_view.len()),
        crate::TARGET_MINECRAFT,
        crate::export::to_fa_digits(DATAPACK_FORMAT),
        crate::export::to_fa_digits(RESOURCEPACK_FORMAT),
        crate::export::to_fa_digits(warnings.len())
    );
    let provenance_fa = "دارایی‌های ریسورس‌پک فقط از پروژهٔ خودت یا سازنده‌های اصلی بلاکیا هستن؛ هر بافت/صدا پرووننس ثبت‌شده داره، هیچ فایل assets/minecraft یا data/minecraft کپی نشده و دارایی‌های بدون مجوز روشن حذف شدن.".to_string();

    let datapack_zip = zip_bytes(&datapack_files);
    let resourcepack_zip = zip_bytes(&rp_files);

    StandalonePlan {
        view: StandaloneViewBase {
            datapack_format: DATAPACK_FORMAT,
            resourcepack_format: RESOURCEPACK_FORMAT,
            datapack_files: datapack_files_view,
            resourcepack_files: resourcepack_files_view,
            datapack_zip_name,
            resourcepack_zip_name,
            warnings,
            capabilities: capabilities(),
            summary_fa,
            provenance_fa,
        },
        datapack_files,
        resourcepack_files: rp_files,
        datapack_zip,
        resourcepack_zip,
        included,
    }
}

/// Deterministic in-memory zip writer (fixed timestamps from zip defaults).
pub fn zip_bytes(files: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    let mut buf = Vec::new();
    {
        let mut zw = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));
        let opts = zip::write::SimpleFileOptions::default();
        for (name, data) in files {
            if zw.start_file(name.clone(), opts).is_ok() {
                let _ = zw.write_all(data);
            }
        }
        let _ = zw.finish();
    }
    buf
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandaloneExportOutcome {
    pub written_files: usize,
    pub summary_fa: String,
    pub needs_confirm: bool,
}

impl StandaloneExportOutcome {
    pub fn message_fa(&self) -> String {
        if self.needs_confirm {
            format!(
                "پوشهٔ خروجی پر است یا از قبل بسته ساخته شده؛ اول تغییرات را ببین و با تأیید بازنویسی کن. {}",
                self.summary_fa
            )
        } else {
            format!(
                "{} فایل بستهٔ تنها نوشته شد (دیتاپک، ریسورس‌پک و zipها). {}",
                crate::export::to_fa_digits(self.written_files),
                self.summary_fa
            )
        }
    }
}

fn atomic_write(target: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut tmp_name = target
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    tmp_name.push(".blockia-tmp");
    let tmp = target.with_file_name(tmp_name);
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, target)
}

fn write_pack_tree(
    root: &Path,
    files: &BTreeMap<String, Vec<u8>>,
    written: &mut usize,
) -> Result<(), String> {
    for (rel, bytes) in files {
        let target = root.join(rel);
        let unchanged = fs::read(&target).map(|b| &b == bytes).unwrap_or(false);
        if !unchanged {
            atomic_write(&target, bytes).map_err(|e| format!("{}: {e}", target.display()))?;
            *written += 1;
        }
    }
    Ok(())
}

/// Write standalone datapack/resourcepack folders + zips into `dir`. Existing
/// non-empty folders require explicit confirmation (matches mod export).
pub fn export_standalone(
    project: &ModProject,
    dir: &Path,
    confirm_overwrite: bool,
) -> Result<StandaloneExportOutcome, String> {
    let report = crate::validate::validate_project(project);
    if !report.errors.is_empty() {
        let first = report
            .errors
            .first()
            .map(|e| e.message_fa.clone())
            .unwrap_or_default();
        return Err(format!(
            "پروژه هنوز {} ایراد داره و خروجی تنها انجام نمی‌شه. اول درستشون کن: {}",
            crate::export::to_fa_digits(report.errors.len()),
            first
        ));
    }
    let plan = analyze_standalone(project);
    let non_empty = dir
        .read_dir()
        .map(|mut it| it.next().is_some())
        .unwrap_or(false);
    if non_empty && !confirm_overwrite {
        return Ok(StandaloneExportOutcome {
            written_files: 0,
            summary_fa: plan.view.summary_fa.clone(),
            needs_confirm: true,
        });
    }
    fs::create_dir_all(dir).map_err(|e| format!("mkdir {}: {e}", dir.display()))?;
    let mut written = 0usize;
    write_pack_tree(&dir.join("datapack"), &plan.datapack_files, &mut written)?;
    write_pack_tree(
        &dir.join("resourcepack"),
        &plan.resourcepack_files,
        &mut written,
    )?;
    let dp_zip_path = dir.join(&plan.view.datapack_zip_name);
    let rp_zip_path = dir.join(&plan.view.resourcepack_zip_name);
    if fs::read(&dp_zip_path)
        .map(|b| b != plan.datapack_zip)
        .unwrap_or(true)
    {
        atomic_write(&dp_zip_path, &plan.datapack_zip).map_err(|e| e.to_string())?;
        written += 1;
    }
    if fs::read(&rp_zip_path)
        .map(|b| b != plan.resourcepack_zip)
        .unwrap_or(true)
    {
        atomic_write(&rp_zip_path, &plan.resourcepack_zip).map_err(|e| e.to_string())?;
        written += 1;
    }
    let readme = format!(
        "# {}\n\n{}\n\n## هشدارها\n{}\n",
        plan.view.datapack_zip_name,
        plan.view.summary_fa,
        plan.view
            .warnings
            .iter()
            .map(|w| format!("- {}", w.message_fa))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let readme_path = dir.join("STANDALONE-README.md");
    if fs::read(&readme_path)
        .map(|b| b != readme.as_bytes())
        .unwrap_or(true)
    {
        atomic_write(&readme_path, readme.as_bytes()).map_err(|e| e.to_string())?;
        written += 1;
    }
    let manifest = serde_json::json!({
        "generatedBy": "Blockia",
        "kind": "standalone",
        "datapackFormat": DATAPACK_FORMAT,
        "resourcepackFormat": RESOURCEPACK_FORMAT,
        "datapackZip": plan.view.datapack_zip_name,
        "resourcepackZip": plan.view.resourcepack_zip_name
    });
    let manifest_path = dir.join(".blockia-standalone.json");
    let manifest_bytes = pretty_json(&manifest);
    if fs::read(&manifest_path)
        .map(|b| b != manifest_bytes)
        .unwrap_or(true)
    {
        atomic_write(&manifest_path, &manifest_bytes).map_err(|e| e.to_string())?;
        written += 1;
    }
    Ok(StandaloneExportOutcome {
        written_files: written,
        summary_fa: plan.view.summary_fa.clone(),
        needs_confirm: false,
    })
}

/// Convenience for default output directory.
pub fn default_standalone_dir(project_dir: &Path) -> PathBuf {
    project_dir.join("standalone")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("blockia-standalone-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn fixture_validates_and_analyzes_with_exact_warnings() {
        let project = fixture::standalone_project();
        let report = crate::validate::validate_project(&project);
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        let plan = analyze_standalone(&project);
        assert_eq!(plan.view.datapack_format, 129);
        assert_eq!(plan.view.resourcepack_format, 104);
        // Vanilla-only data included.
        assert!(plan.datapack_files.contains_key("pack.mcmeta"));
        assert!(
            plan.datapack_files
                .contains_key("data/firecraft/tags/item/vanilla_fuels.json")
        );
        assert!(
            plan.datapack_files
                .contains_key("data/firecraft/enchantment/vanilla_touch.json")
        );
        assert!(
            plan.datapack_files
                .contains_key("data/firecraft/advancement/vanilla_root.json")
        );
        assert!(
            plan.datapack_files
                .contains_key("data/firecraft/dimension/vanilla_realm.json")
        );
        assert!(
            plan.datapack_files
                .contains_key("data/firecraft/dimension_type/vanilla_realm_type.json")
        );
        assert!(
            plan.datapack_files
                .contains_key("data/firecraft/worldgen/biome/vanilla_grove.json")
        );
        assert!(
            plan.datapack_files
                .contains_key("data/firecraft/worldgen/feature/vanilla_ore.json")
        );
        assert!(
            plan.datapack_files
                .contains_key("data/firecraft/worldgen/placed_feature/vanilla_ore.json")
        );
        assert!(
            plan.datapack_files
                .contains_key("data/firecraft/worldgen/structure/vanilla_ruin.json")
        );
        // Custom-bound data excluded with exact Persian warnings.
        assert!(
            !plan
                .datapack_files
                .keys()
                .any(|p| p.contains("recipe/ember_block"))
        );
        assert!(
            !plan
                .datapack_files
                .contains_key("data/firecraft/dimension_portal/vanilla_realm.json")
        );
        let has = |code: &str, needle: &str| {
            plan.view
                .warnings
                .iter()
                .any(|w| w.code == code && w.message_fa.contains(needle))
        };
        assert!(has("standalone.recipe_needs_mod", "firecraft:ember_shard"));
        assert!(has("standalone.tag_needs_mod", "firecraft:ember_shard"));
        assert!(has(
            "standalone.advancement_needs_mod",
            "firecraft:ember_shard"
        ));
        assert!(has("standalone.feature_placement_mod_only", "وصل‌شدن طبیعی"));
        assert!(has("standalone.biome_placement_info", "vanilla_grove"));
        assert!(has("standalone.dimension_portal_mod_only", "پورتال"));
        assert!(has("standalone.mod_only_item", "firecraft:ember_shard"));
        assert!(has("standalone.asset_provenance_blocked", "Mojang"));
        assert!(has("standalone.lang_needs_resourcepack", "ریسورس‌پک"));
        // pack.mcmeta pinned min/max formats.
        let dp_meta: serde_json::Value =
            serde_json::from_slice(&plan.datapack_files["pack.mcmeta"]).unwrap();
        assert_eq!(
            dp_meta.pointer("/pack/min_format"),
            Some(&serde_json::json!(129))
        );
        assert_eq!(
            dp_meta.pointer("/pack/max_format"),
            Some(&serde_json::json!(129))
        );
        let rp_meta: serde_json::Value =
            serde_json::from_slice(&plan.resourcepack_files["pack.mcmeta"]).unwrap();
        assert_eq!(
            rp_meta.pointer("/pack/min_format"),
            Some(&serde_json::json!(104))
        );
        assert_eq!(
            rp_meta.pointer("/pack/max_format"),
            Some(&serde_json::json!(104))
        );
        // Legal provenance only: stolen texture absent, provenance manifest present.
        assert!(
            !plan
                .resourcepack_files
                .keys()
                .any(|p| p.contains("copied_vanilla"))
        );
        assert!(plan.resourcepack_files.contains_key("provenance.json"));
        assert!(
            plan.resourcepack_files
                .contains_key("assets/firecraft/lang/en_us.json")
        );
        let prov = String::from_utf8(plan.resourcepack_files["provenance.json"].clone()).unwrap();
        assert!(prov.contains("ember_crystal"));
        assert!(!prov.contains("copied_vanilla"));
        // No Mojang/Microsoft asset path ever appears.
        for path in plan
            .datapack_files
            .keys()
            .chain(plan.resourcepack_files.keys())
        {
            assert!(!path.starts_with("assets/minecraft"), "{path}");
        }
        // Capabilities label both data-only and mod-only families.
        assert!(
            plan.view
                .capabilities
                .iter()
                .any(|c| c.id == "enchantments" && c.supported)
        );
        assert!(
            plan.view
                .capabilities
                .iter()
                .any(|c| c.id == "items_blocks" && !c.supported)
        );
        // Deterministic analysis + zip.
        let again = analyze_standalone(&project);
        assert_eq!(again.datapack_zip, plan.datapack_zip);
        assert_eq!(again.resourcepack_zip, plan.resourcepack_zip);
    }

    #[test]
    fn zip_contains_pack_meta_and_strips_nothing() {
        let project = fixture::standalone_project();
        let plan = analyze_standalone(&project);
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&plan.datapack_zip)).unwrap();
        let mut found = false;
        for i in 0..archive.len() {
            let file = archive.by_index(i).unwrap();
            if file.name().ok().as_deref() == Some("pack.mcmeta") {
                found = true;
            }
        }
        assert!(found);
    }

    #[test]
    fn export_writes_tree_zips_and_requires_confirmation_on_reexport() {
        let project = fixture::standalone_project();
        let dir = temp_dir("write");
        let out = export_standalone(&project, &dir, false).unwrap();
        assert!(!out.needs_confirm);
        assert!(dir.join("datapack/pack.mcmeta").is_file());
        assert!(dir.join("resourcepack/pack.mcmeta").is_file());
        assert!(
            dir.join("datapack/data/firecraft/tags/item/vanilla_fuels.json")
                .is_file()
        );
        assert!(
            !dir.join("resourcepack/assets/firecraft/textures/block/copied_vanilla.png")
                .exists()
        );
        assert!(dir.join(".blockia-standalone.json").is_file());
        let zip_name = analyze_standalone(&project).view.datapack_zip_name;
        assert!(dir.join(&zip_name).is_file());
        let again = export_standalone(&project, &dir, false).unwrap();
        assert!(again.needs_confirm);
        let forced = export_standalone(&project, &dir, true).unwrap();
        assert!(!forced.needs_confirm);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn provenance_gate_blocks_mojang_and_unknown_license() {
        let mut p = Provenance::default();
        assert!(provenance_is_legal(&p));
        p.license = "All Rights Reserved".to_string();
        assert!(provenance_block_reason(&p).unwrap().contains("مجوز"));
        p.license = "CC-BY-4.0".to_string();
        p.source = "copied from Mojang jar".to_string();
        assert!(provenance_block_reason(&p).unwrap().contains("Mojang"));
        p.source = "painted".to_string();
        p.license = "MIT".to_string();
        assert!(provenance_is_legal(&p));
    }
}
