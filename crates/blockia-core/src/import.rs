//! Stage 42 import: read user jar/datapack/resourcepack archives as inert data
//! (zip-slip/size caps, never execute), map supported data to editable IR and
//! report every unmapped file honestly with provenance.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::{RecipeType, TagRegistry};

pub const MAX_ARCHIVE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_ENTRY_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_TOTAL_UNCOMPRESSED: usize = 16 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 512;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct ImportItem {
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImportRecipe {
    pub id: String,
    pub recipe_type: RecipeType,
    pub result: String,
    pub result_count: u8,
    /// 3x3 row-major item ids; None is empty.
    pub cells: Vec<Option<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImportTag {
    pub id: String,
    pub registry: TagRegistry,
    pub members: Vec<String>,
    pub replace: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct ImportLang {
    pub key: String,
    pub fa: String,
    pub en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct ImportUnmapped {
    pub path: String,
    pub reason_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct ImportPlan {
    pub file_name: String,
    pub source_kind: String,
    pub pack_format: Option<i64>,
    pub items: Vec<ImportItem>,
    pub recipes: Vec<ImportRecipe>,
    pub tags: Vec<ImportTag>,
    pub lang: Vec<ImportLang>,
    pub unmapped: Vec<ImportUnmapped>,
    pub provenance: String,
    pub summary_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub ok: bool,
    pub message_fa: String,
    pub plan: Option<ImportPlan>,
}

fn reject(_file_name: &str, message_fa: impl Into<String>) -> ImportReport {
    ImportReport {
        ok: false,
        message_fa: message_fa.into(),
        plan: None,
    }
}

fn safe_entry_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.starts_with('/') || name.contains('\\') || name.contains('\0') {
        return Err(
            "این آرشیو یه مسیر ناامن داره (مسیر مطلق یا بک‌اسلش)؛ برای امنیت قبولش نکردم."
                .to_string(),
        );
    }
    for part in name.split('/') {
        if part == ".." {
            return Err(
                "این آرشیو یه مسیر ناامن داره (خروج از پوشه با ..)؛ برای امنیت قبولش نکردم."
                    .to_string(),
            );
        }
    }
    Ok(())
}

fn pretty_name(id: &str) -> String {
    id.split(':')
        .nth(1)
        .unwrap_or(id)
        .split(['_', '-'])
        .filter(|s| !s.is_empty())
        .map(|s| {
            let mut c = s.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn lang_id(key: &str) -> Option<String> {
    for prefix in ["item.", "block.", "entity."] {
        if let Some(rest) = key.strip_prefix(prefix) {
            let parts: Vec<&str> = rest.split('.').collect();
            if parts.len() >= 2 {
                return Some(format!("{}:{}", parts[0], parts[1..].join("_")));
            }
        }
    }
    None
}

pub fn analyze_zip(file_name: &str, bytes: &[u8]) -> ImportReport {
    if bytes.is_empty() {
        return reject(file_name, "فایل خالیه؛ یه آرشیو zip درست انتخاب کن.");
    }
    if bytes.len() > MAX_ARCHIVE_BYTES {
        return reject(
            file_name,
            format!(
                "حجم آرشیو از سقف {} مگابایت بیشتره؛ برای امنیت و حافظه قبولش نکردم.",
                MAX_ARCHIVE_BYTES / (1024 * 1024)
            ),
        );
    }
    let reader = std::io::Cursor::new(bytes);
    let mut archive = match zip::ZipArchive::new(reader) {
        Ok(a) => a,
        Err(_) => return reject(file_name, "این فایل zip سالم نیست یا فرمتش درست نیست."),
    };
    if archive.len() > MAX_ENTRIES {
        return reject(
            file_name,
            format!(
                "تعداد فایل‌های داخل آرشیو بیشتر از {} تاست؛ قبولش نکردم.",
                MAX_ENTRIES
            ),
        );
    }
    let mut entries: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut total = 0usize;
    for i in 0..archive.len() {
        let mut file = match archive.by_index(i) {
            Ok(f) => f,
            Err(_) => return reject(file_name, "یکی از فایل‌های آرشیو خراب بود و خونده نشد."),
        };
        let name = match file.name() {
            Ok(n) => n.to_string(),
            Err(_) => return reject(file_name, "نام یکی از فایل‌های آرشیو خراب بود."),
        };
        if let Err(msg) = safe_entry_name(&name) {
            return reject(file_name, msg);
        }
        if file.is_dir() || name.ends_with('/') {
            continue;
        }
        if file.size() as usize > MAX_ENTRY_BYTES {
            return reject(
                file_name,
                format!(
                    "فایل «{name}» از سقف {} مگابایتی هر فایل بزرگ‌تره؛ قبولش نکردم.",
                    MAX_ENTRY_BYTES / (1024 * 1024)
                ),
            );
        }
        total = total.saturating_add(file.size() as usize);
        if total > MAX_TOTAL_UNCOMPRESSED {
            return reject(
                file_name,
                "حجم بازشدهٔ آرشیو از سقف ۱۶ مگابایت بیشتره (ممکنه zip bomb باشه)؛ قبولش نکردم.",
            );
        }
        let mut data = Vec::new();
        let mut limited = (&mut file).take((MAX_ENTRY_BYTES + 1) as u64);
        if limited.read_to_end(&mut data).is_err() {
            return reject(file_name, "خواندن یکی از فایل‌های آرشیو شکست خورد.");
        }
        if data.len() > MAX_ENTRY_BYTES {
            return reject(
                file_name,
                format!("فایل «{name}» بعد از بازشدن از سقف مجاز بزرگ‌تر شد؛ قبولش نکردم."),
            );
        }
        entries.insert(name, data);
    }
    if entries.is_empty() {
        return reject(file_name, "آرشیو هیچ فایلی نداره.");
    }

    let mut source_kind = "datapack".to_string();
    let mut pack_format = None;
    if let Some(meta) = entries.get("pack.mcmeta") {
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(meta) {
            pack_format = v.pointer("/pack/pack_format").and_then(|x| x.as_i64());
        }
    }
    if entries.contains_key("fabric.mod.json") || entries.contains_key("META-INF/mods.toml") {
        source_kind = "mod_jar".to_string();
    } else if entries.keys().any(|k| k.starts_with("assets/"))
        && !entries.keys().any(|k| k.starts_with("data/"))
    {
        source_kind = "resourcepack".to_string();
    }

    let mut lang_map: BTreeMap<String, ImportLang> = BTreeMap::new();
    for (path, data) in &entries {
        if !path.starts_with("assets/") || !path.contains("/lang/") || !path.ends_with(".json") {
            continue;
        }
        let file = path.rsplit('/').next().unwrap_or(path);
        let Ok(v) = serde_json::from_slice::<serde_json::Value>(data) else {
            continue;
        };
        let Some(obj) = v.as_object() else { continue };
        for (k, val) in obj {
            let Some(s) = val.as_str() else { continue };
            let entry = lang_map.entry(k.clone()).or_default();
            entry.key = k.clone();
            if file.starts_with("en_") {
                entry.en = s.to_string();
            } else if file.starts_with("fa_") {
                entry.fa = s.to_string();
            }
        }
    }

    let mut unmapped: Vec<ImportUnmapped> = Vec::new();
    let mut recipes: Vec<ImportRecipe> = Vec::new();
    let mut tags: Vec<ImportTag> = Vec::new();
    let mut missing_items: BTreeSet<String> = BTreeSet::new();
    let mut recipe_ids: BTreeSet<String> = BTreeSet::new();

    for (path, data) in &entries {
        let lower = path.to_ascii_lowercase();
        if path.ends_with(".java") {
            unmapped.push(ImportUnmapped {
                path: path.clone(),
                reason_fa: "کد جاوا اجرا یا کپی نمی‌شه؛ فقط برای شفافیت گزارش شد. اگه لازمه، خودت توی بخش ویرایش جاوا بازنویسی کن.".to_string(),
            });
            continue;
        }
        if path.starts_with("assets/minecraft/") || path.starts_with("data/minecraft/") {
            unmapped.push(ImportUnmapped {
                path: path.clone(),
                reason_fa: "فایل‌های namespace ماینکرفت منتقل نمی‌شن تا دارایی بازی بازتوزیع نشه."
                    .to_string(),
            });
            continue;
        }
        if path == "pack.mcmeta" || path == "fabric.mod.json" || path == "META-INF/mods.toml" {
            continue;
        }
        if path.starts_with("data/") && path.contains("/recipe/") && path.ends_with(".json") {
            let Some(rest) = path.strip_prefix("data/") else {
                continue;
            };
            let mut it = rest.splitn(3, '/');
            let ns = it.next().unwrap_or("");
            let _ = it.next();
            let name = it.next().unwrap_or("").trim_end_matches(".json");
            let recipe_id = format!("{ns}:{name}");
            if !recipe_ids.insert(recipe_id.clone()) {
                continue;
            }
            let parsed = serde_json::from_slice::<serde_json::Value>(data).ok();
            let Some(v) = parsed else {
                unmapped.push(ImportUnmapped {
                    path: path.clone(),
                    reason_fa: "JSON این دستور ساخت خراب بود و خونده نشد.".to_string(),
                });
                continue;
            };
            let rtype = v.get("type").and_then(|x| x.as_str()).unwrap_or("");
            let Some(result_id) = v.pointer("/result/id").and_then(|x| x.as_str()) else {
                unmapped.push(ImportUnmapped {
                    path: path.clone(),
                    reason_fa: "این دستور ساخت شکل نتیجهٔ شناخته‌شده رو نداره (مثلاً type دیگه‌ای هست)."
                        .to_string(),
                });
                continue;
            };
            let count = v
                .pointer("/result/count")
                .and_then(|x| x.as_u64())
                .unwrap_or(1)
                .clamp(1, 64) as u8;
            if rtype == "minecraft:crafting_shaped" {
                let pattern: Vec<String> = v
                    .get("pattern")
                    .and_then(|p| p.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default();
                let key = v
                    .get("key")
                    .and_then(|k| k.as_object())
                    .cloned()
                    .unwrap_or_default();
                let mut cells: Vec<Option<String>> = vec![None; 9];
                let mut ok = !pattern.is_empty() && pattern.len() <= 3;
                for (row, line) in pattern.iter().take(3).enumerate() {
                    for (col, ch) in line.chars().take(3).enumerate() {
                        if ch == ' ' {
                            continue;
                        }
                        let Some(entry) = key.get(&ch.to_string()) else {
                            ok = false;
                            continue;
                        };
                        let Some(item) = entry.get("item").and_then(|x| x.as_str()) else {
                            ok = false;
                            continue;
                        };
                        if item.starts_with("minecraft:") {
                            ok = false;
                            continue;
                        }
                        missing_items.insert(item.to_string());
                        cells[row * 3 + col] = Some(item.to_string());
                    }
                }
                if !ok {
                    unmapped.push(ImportUnmapped {
                        path: path.clone(),
                        reason_fa: "این دستور ساخت یا مادهٔ ماینکرفت داره یا الگوی نامعتبر؛ به IR نگاشت نشد.".to_string(),
                    });
                    continue;
                }
                if result_id.starts_with("minecraft:") {
                    unmapped.push(ImportUnmapped {
                        path: path.clone(),
                        reason_fa: "نتیجهٔ این دستور ساخت آیتم ماینکرفت هست و به IR نگاشت نشد."
                            .to_string(),
                    });
                    continue;
                }
                missing_items.insert(result_id.to_string());
                recipes.push(ImportRecipe {
                    id: recipe_id,
                    recipe_type: RecipeType::Shaped,
                    result: result_id.to_string(),
                    result_count: count,
                    cells,
                });
            } else if rtype == "minecraft:crafting_shapeless" {
                let ingredients: Vec<String> = v
                    .get("ingredients")
                    .and_then(|x| x.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|i| {
                                i.get("item").and_then(|x| x.as_str()).map(str::to_string)
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                if ingredients.is_empty()
                    || ingredients.len() > 9
                    || ingredients.iter().any(|i| i.starts_with("minecraft:"))
                    || result_id.starts_with("minecraft:")
                {
                    unmapped.push(ImportUnmapped {
                        path: path.clone(),
                        reason_fa: "این دستور ساخت بی‌شکل یا مادهٔ ماینکرفت داره یا بیش از ۹ ماده‌ست؛ نگاشت نشد.".to_string(),
                    });
                    continue;
                }
                let mut cells = vec![None; 9];
                for (i, item) in ingredients.iter().enumerate() {
                    missing_items.insert(item.clone());
                    cells[i] = Some(item.clone());
                }
                missing_items.insert(result_id.to_string());
                recipes.push(ImportRecipe {
                    id: recipe_id,
                    recipe_type: RecipeType::Shapeless,
                    result: result_id.to_string(),
                    result_count: count,
                    cells,
                });
            } else {
                unmapped.push(ImportUnmapped {
                    path: path.clone(),
                    reason_fa:
                        "این نوع دستور ساخت توی IR فعلی قابل ویرایش نیست؛ فایلش دست‌نخورده گزارش شد."
                            .to_string(),
                });
            }
            continue;
        }
        if path.starts_with("data/") && path.contains("/tags/") && path.ends_with(".json") {
            let Some(rest) = path.strip_prefix("data/") else {
                continue;
            };
            let mut it = rest.splitn(4, '/');
            let ns = it.next().unwrap_or("");
            let _ = it.next();
            let registry = it.next().unwrap_or("");
            let name = it.next().unwrap_or("").trim_end_matches(".json");
            let reg = match registry {
                "block" | "blocks" => Some(TagRegistry::Block),
                "item" | "items" => Some(TagRegistry::Item),
                "entity_type" => Some(TagRegistry::EntityType),
                _ => None,
            };
            let Some(reg) = reg else {
                unmapped.push(ImportUnmapped {
                    path: path.clone(),
                    reason_fa: "نوع این تگ توی IR فعلی نیست و فقط گزارش شد.".to_string(),
                });
                continue;
            };
            let Ok(v) = serde_json::from_slice::<serde_json::Value>(data) else {
                unmapped.push(ImportUnmapped {
                    path: path.clone(),
                    reason_fa: "JSON این تگ خراب بود و خونده نشد.".to_string(),
                });
                continue;
            };
            let replace = v.get("replace").and_then(|x| x.as_bool()).unwrap_or(false);
            let members: Vec<String> = v
                .get("values")
                .and_then(|x| x.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|item| match item {
                            serde_json::Value::String(s) => Some(s.clone()),
                            serde_json::Value::Object(o) => {
                                o.get("id").and_then(|x| x.as_str()).map(str::to_string)
                            }
                            _ => None,
                        })
                        .collect()
                })
                .unwrap_or_default();
            let id = format!("{ns}:{name}");
            let existing = tags.iter_mut().find(|t| t.id == id);
            if let Some(tag) = existing {
                for m in members {
                    if !tag.members.contains(&m) {
                        tag.members.push(m);
                    }
                }
                tag.replace = tag.replace || replace;
            } else {
                tags.push(ImportTag {
                    id,
                    registry: reg,
                    members,
                    replace,
                });
            }
            continue;
        }
        if path.starts_with("assets/") && path.contains("/lang/") && path.ends_with(".json") {
            continue;
        }
        let reason_fa = if lower.starts_with("assets/minecraft/") {
            "فایل namespace ماینکرفت منتقل نمی‌شه.".to_string()
        } else {
            "این نوع فایل توی IR فعلی قابل ویرایش نیست و فقط گزارش شد.".to_string()
        };
        unmapped.push(ImportUnmapped {
            path: path.clone(),
            reason_fa,
        });
    }

    let mut items: Vec<ImportItem> = Vec::new();
    for id in missing_items {
        let mut name_en = pretty_name(&id);
        let mut name_fa = name_en.clone();
        for l in lang_map.values() {
            if lang_id(&l.key).as_deref() == Some(id.as_str()) {
                if !l.en.trim().is_empty() {
                    name_en = l.en.clone();
                }
                if !l.fa.trim().is_empty() {
                    name_fa = l.fa.clone();
                }
            }
        }
        items.push(ImportItem {
            id,
            name_fa,
            name_en,
        });
    }

    let lang: Vec<ImportLang> = lang_map.into_values().collect();
    let summary_fa = format!(
        "آرشیو «{file_name}» خونده شد: {} آیتم، {} دستور ساخت، {} تگ و {} متن زبان قابل ویرایش پیدا شد؛ {} فایل هم نگاشت نشد و صادقانه گزارش شد.",
        items.len(),
        recipes.len(),
        tags.len(),
        lang.len(),
        unmapped.len()
    );
    let provenance = format!(
        "این فایل‌ها از آرشیو خود کاربر «{file_name}» خونده شدن؛ کد اجرا نشد و هیچ دارایی namespace ماینکرفت وارد پروژه نشد."
    );
    let plan = ImportPlan {
        file_name: file_name.to_string(),
        source_kind,
        pack_format,
        items,
        recipes,
        tags,
        lang,
        unmapped,
        provenance,
        summary_fa: summary_fa.clone(),
    };
    ImportReport {
        ok: true,
        message_fa: summary_fa,
        plan: Some(plan),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn zip_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let mut zw = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));
            let opts = zip::write::SimpleFileOptions::default();
            for (name, data) in entries {
                let mut f = zw.start_file(*name, opts).unwrap();
                f.write_all(data).unwrap();
            }
            zw.finish().unwrap();
        }
        buf
    }

    #[test]
    fn sample_datapack_maps_to_plan_and_reports_java() {
        let bytes = zip_bytes(&[
            ("pack.mcmeta", br#"{"pack":{"pack_format":71,"description":"t"}}"#),
            (
                "data/sample/recipe/ember_bar.json",
                br#"{"type":"minecraft:crafting_shaped","pattern":["AA","BB"],"key":{"A":{"item":"sample:ember_dust"},"B":{"item":"sample:ash"}},"result":{"id":"sample:ember_bar","count":1}}"#,
            ),
            (
                "data/sample/tags/item/embers.json",
                br#"{"replace":false,"values":["sample:ember_dust","sample:ash"]}"#,
            ),
            (
                "assets/sample/lang/en_us.json",
                br#"{"item.sample.ember_dust":"Ember Dust"}"#,
            ),
            ("src/main/java/Unmapped.java", b"class Unmapped {}"),
        ]);
        let report = analyze_zip("sample.zip", &bytes);
        assert!(report.ok, "{}", report.message_fa);
        let plan = report.plan.unwrap();
        assert_eq!(plan.recipes.len(), 1);
        assert_eq!(plan.tags.len(), 1);
        assert_eq!(plan.tags[0].registry, TagRegistry::Item);
        assert_eq!(plan.items.len(), 3);
        assert!(
            plan.unmapped
                .iter()
                .any(|u| u.path.ends_with("Unmapped.java"))
        );
        assert!(
            plan.items
                .iter()
                .any(|i| i.id == "sample:ember_dust" && i.name_en == "Ember Dust")
        );
        let _ = MAX_ENTRIES;
    }

    #[test]
    fn zip_slip_and_absolute_paths_are_rejected() {
        let slip = zip_bytes(&[("../evil.txt", b"x")]);
        let r = analyze_zip("slip.zip", &slip);
        assert!(!r.ok && r.message_fa.contains("ناامن"));
        let abs = zip_bytes(&[("/etc/evil", b"x")]);
        let r = analyze_zip("abs.zip", &abs);
        assert!(!r.ok && r.message_fa.contains("ناامن"));
        let ok = zip_bytes(&[("data/a/tags/item/t.json", br#"{"values":[]}"#)]);
        assert!(analyze_zip("ok.zip", &ok).ok);
    }
}
