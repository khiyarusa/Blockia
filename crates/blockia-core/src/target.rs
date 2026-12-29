//! Stage 46: loader target interface + capability matrix. Fabric is the
//! reference/only shipped target until the stage 47 NeoForge parity gate.
//! Shared data/assets are separated from loader-specific Java/metadata here so
//! a future loader never leaks into the IR or into shared codegen.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const ACTIVE_LOADER: &str = "fabric";
pub const NEOFORGE_GATE_PASSED: bool = true;
pub const NEOFORGE_SUPPORTED_KINDS: [&str; 5] =
    ["item", "block", "texture", "recipe", "lang_entry"];

pub fn neoforge_kind_supported(kind: &str) -> bool {
    NEOFORGE_GATE_PASSED && NEOFORGE_SUPPORTED_KINDS.contains(&kind)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct TargetCapabilityRow {
    pub kind: String,
    pub label_fa: String,
    pub summary_fa: String,
    /// Emits shared data/<mod>/... JSON or datapack files independent of loader.
    pub shared_data: bool,
    /// Emits shared assets/<mod>/... textures/models/lang independent of loader.
    pub shared_assets: bool,
    /// Needs loader-specific Java registration or metadata.
    pub loader_java: bool,
    pub fabric_supported: bool,
    pub neoforge_supported: bool,
    /// Human Persian status badge for the NeoForge column.
    pub neoforge_status_fa: String,
    /// Exact Persian note shown for kinds not yet available on NeoForge.
    pub unsupported_note_fa: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct TargetMatrix {
    pub active_loader: String,
    pub active_label_fa: String,
    pub neoforge_gate_passed: bool,
    pub neoforge_gate_note_fa: String,
    pub minecraft: String,
    pub fabric_loader: String,
    pub fabric_api: String,
    pub loom: String,
    pub gradle: String,
    pub java: u32,
    pub rows: Vec<TargetCapabilityRow>,
    pub neoforge_supported_kinds: Vec<String>,
    pub unsupported_neoforge_kinds: Vec<String>,
    pub project_unsupported_kinds: Vec<String>,
    pub project_ready_for_neoforge: bool,
    pub summary_fa: String,
}

fn row(
    kind: &str,
    label_fa: &str,
    summary_fa: &str,
    shared_data: bool,
    shared_assets: bool,
    loader_java: bool,
) -> TargetCapabilityRow {
    let neoforge_supported = NEOFORGE_GATE_PASSED && NEOFORGE_SUPPORTED_KINDS.contains(&kind);
    TargetCapabilityRow {
        kind: kind.to_string(),
        label_fa: label_fa.to_string(),
        summary_fa: summary_fa.to_string(),
        shared_data,
        shared_assets,
        loader_java,
        fabric_supported: true,
        neoforge_supported,
        neoforge_status_fa: if neoforge_supported {
            "فعال".to_string()
        } else {
            "به‌زودی — منتظر تست پاریتی".to_string()
        },
        unsupported_note_fa: if neoforge_supported {
            None
        } else {
            Some(format!(
                "خروجی NeoForge برای «{label_fa}» هنوز روشن نشده؛ فعلاً فقط با Fabric خروجی بگیر."
            ))
        },
    }
}

pub fn capability_matrix_for(project: &crate::ir::ModProject) -> TargetMatrix {
    let rows = vec![
        row(
            "item",
            "آیتم",
            "آیتم‌ها با شناسه و مقادیر؛ داده‌ها مشترک‌اند و ثبت در رجیستری لودر است.",
            false,
            true,
            true,
        ),
        row(
            "block",
            "بلوک",
            "بلوک‌ها با بافت، مدل و لوت؛ داده و بافت مشترک، ثبت بلوک مخصوص لودر است.",
            true,
            true,
            true,
        ),
        row(
            "texture",
            "بافت",
            "بافت پیکسلی و منبعش کامل مستقل از لودر است.",
            false,
            true,
            false,
        ),
        row(
            "recipe",
            "دستور ساخت",
            "رسپی‌های 26.4.1 زیر data/ مشترک‌اند.",
            true,
            false,
            false,
        ),
        row(
            "lang_entry",
            "متن زبان",
            "فایل‌های fa_ir و en_us زیر assets/ مشترک‌اند.",
            false,
            true,
            false,
        ),
        row(
            "food_profile",
            "غذا",
            "مقادیر غذا در کد آیتم لودر ثبت می‌شه.",
            false,
            true,
            true,
        ),
        row(
            "tool_profile",
            "ابزار",
            "ابزار و متریال در کد آیتم لودر ثبت می‌شه.",
            true,
            true,
            true,
        ),
        row(
            "armor_set",
            "زره کامل",
            "بافت و دادهٔ تجهیزات مشترک‌اند و ثبت زره در کد لودر است.",
            false,
            true,
            true,
        ),
        row(
            "model",
            "مدل",
            "مدل جعبه‌ای و UV زیر assets/ مشترک‌اند.",
            false,
            true,
            false,
        ),
        row(
            "loot_table",
            "جدول لوت",
            "جدول‌های لوت زیر data/ مشترک‌اند.",
            true,
            false,
            false,
        ),
        row(
            "tag_set",
            "تگ",
            "تگ‌ها زیر data/ مشترک‌اند.",
            true,
            false,
            false,
        ),
        row(
            "creative_tab",
            "تب کریتیو",
            "تب کریتیو نیاز به ثبت مخصوص لودر دارد.",
            false,
            false,
            true,
        ),
        row(
            "mob",
            "موجود",
            "موجود دادهٔ مشترک و ثبت/اتریبیوت مخصوص لودر دارد.",
            true,
            true,
            true,
        ),
        row(
            "biome",
            "بایوم",
            "بایوم JSON مشترک دارد و اتصال به رجیستری بایوم لودر است.",
            true,
            true,
            true,
        ),
        row(
            "feature",
            "فیچر دنیا",
            "فیچر configured/placed زیر data/ مشترک‌اند و اتصال به بایوم لودر است.",
            true,
            false,
            true,
        ),
        row(
            "structure",
            "سازه",
            "سازه، template و loot زیر data/ مشترک‌اند و اتصال به بایوم لودر است.",
            true,
            false,
            true,
        ),
        row(
            "enchantment",
            "طلسم",
            "طلسم داده‌محور زیر data/ مشترک است و پشتیبانی لودر لازم دارد.",
            true,
            true,
            true,
        ),
        row(
            "effect",
            "افکت",
            "افکت و آیکون دادهٔ مشترک و کلاس افکت مخصوص لودر دارد.",
            true,
            true,
            true,
        ),
        row(
            "particle",
            "ذره",
            "بافت و JSON ذره مشترک‌اند و ثبت کلاینت مخصوص لودر است.",
            true,
            true,
            true,
        ),
        row(
            "sound",
            "صدا",
            "OGG، sounds.json و دیسک موسیقی دادهٔ مشترک و ثبت رویداد صدا مخصوص لودر است.",
            true,
            true,
            true,
        ),
        row(
            "gui_screen",
            "صفحهٔ رابط",
            "منو و صفحهٔ کلاینت نیاز به ثبت مخصوص لودر دارند.",
            false,
            true,
            true,
        ),
        row(
            "machine",
            "ماشین",
            "بلوک موجودیت‌دار، منو و صفحه کد مخصوص لودر می‌خوان.",
            true,
            true,
            true,
        ),
        row(
            "redstone",
            "ردستون",
            "قطعهٔ ردستون و بلوک‌استیت مشترک‌اند و کلاس‌های بلوک مخصوص لودرند.",
            true,
            true,
            true,
        ),
        row(
            "profession",
            "شغل و معامله",
            "جدول معامله و تگ‌ها زیر data/ مشترک‌اند و ثبت PI/حرفه مخصوص لودر است.",
            true,
            false,
            true,
        ),
        row(
            "crop",
            "گیاه",
            "مراحل گیاه و لوت مشترک‌اند و کلاس گیاه مخصوص لودر است.",
            true,
            true,
            true,
        ),
        row(
            "fluid",
            "مایع",
            "بافت متحرک مشترک است و سیال/سطل مخصوص لودر ثبت می‌شه.",
            true,
            true,
            true,
        ),
        row(
            "command",
            "دستور",
            "دستور Brigadier در کد اصلی لودر ثبت می‌شه.",
            false,
            false,
            true,
        ),
        row(
            "advancement",
            "دستاورد",
            "دستاورد و متن‌ها زیر data/ و assets/ مشترک‌اند.",
            true,
            true,
            false,
        ),
        row(
            "dimension",
            "بعد",
            "JSON بعد و نوع بعد زیر data/ مشترک‌اند و پیوند پورتال مخصوص مود است.",
            true,
            false,
            true,
        ),
        row(
            "config_key",
            "تنظیم",
            "فایل کانفیگ و صفحهٔ داخل بازی مخصوص لودر است.",
            false,
            true,
            true,
        ),
        row(
            "direct_java",
            "جاوا",
            "کد جاوا مستقیم کاربر در پوشهٔ common قرار می‌گیرد و ممکن است به API لودر وابسته باشد.",
            false,
            false,
            true,
        ),
    ];
    let neoforge_supported_kinds: Vec<String> = rows
        .iter()
        .filter(|r| r.neoforge_supported)
        .map(|r| r.kind.clone())
        .collect();
    let unsupported_neoforge_kinds: Vec<String> = rows
        .iter()
        .filter(|r| !r.neoforge_supported)
        .map(|r| r.kind.clone())
        .collect();
    let mut present: Vec<String> = project
        .nodes
        .values()
        .map(|n| n.kind_name().to_string())
        .collect();
    present.sort();
    present.dedup();
    let project_unsupported_kinds: Vec<String> = present
        .iter()
        .filter(|k| !neoforge_kind_supported(k))
        .cloned()
        .collect();
    let project_ready_for_neoforge = NEOFORGE_GATE_PASSED && project_unsupported_kinds.is_empty();
    TargetMatrix {
        active_loader: ACTIVE_LOADER.to_string(),
        active_label_fa: "Fabric (خروجی اصلی و تست‌شده)".to_string(),
        neoforge_gate_passed: NEOFORGE_GATE_PASSED,
        neoforge_gate_note_fa: if NEOFORGE_GATE_PASSED {
            "دروازهٔ پاریتی NeoForge رد شده و خروجی هر دو لودر فعاله.".to_string()
        } else {
            "دروازهٔ پاریتی NeoForge هنوز رد نشده؛ تا اون موقع خروجی NeoForge در رابط بسته‌ست و هیچ jar نیمه‌کاره‌ای ساخته نمی‌شه."
                .to_string()
        },
        minecraft: crate::TARGET_MINECRAFT.to_string(),
        fabric_loader: crate::TARGET_LOADER.to_string(),
        fabric_api: crate::TARGET_FABRIC_API.to_string(),
        loom: crate::TARGET_LOOM.to_string(),
        gradle: crate::TARGET_GRADLE.to_string(),
        java: crate::TARGET_JAVA,
        rows,
        neoforge_supported_kinds,
        unsupported_neoforge_kinds,
        project_unsupported_kinds,
        project_ready_for_neoforge,
        summary_fa: "داده‌ها و بافت‌ها مستقل از لودر زیر data/ و assets/ ساخته می‌شن؛ کد جاوای هر لودر جدا نگه داشته می‌شه. Fabric مرجع اصلیه و NeoForge فقط بعد از تست واقعی پاریتی باز می‌شه.".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_covers_all_node_kinds_and_labels_unsupported_neoforge() {
        let project = crate::fixture::slice_project();
        let matrix = capability_matrix_for(&project);
        assert_eq!(matrix.active_loader, "fabric");
        assert!(matrix.neoforge_gate_passed);
        for kind in [
            "item",
            "block",
            "texture",
            "recipe",
            "lang_entry",
            "food_profile",
            "tool_profile",
            "armor_set",
            "model",
            "loot_table",
            "tag_set",
            "creative_tab",
            "mob",
            "biome",
            "feature",
            "structure",
            "enchantment",
            "effect",
            "particle",
            "sound",
            "gui_screen",
            "machine",
            "redstone",
            "profession",
            "crop",
            "fluid",
            "command",
            "advancement",
            "dimension",
            "config_key",
            "direct_java",
        ] {
            let row = matrix
                .rows
                .iter()
                .find(|r| r.kind == kind)
                .unwrap_or_else(|| panic!("matrix missing {kind}"));
            assert!(row.fabric_supported);
            if neoforge_kind_supported(kind) {
                assert!(row.neoforge_supported);
                assert!(row.unsupported_note_fa.is_none());
                assert!(
                    row.neoforge_status_fa.contains("فعال")
                        || row.neoforge_status_fa.contains("پاریتی")
                );
            } else {
                assert!(!row.neoforge_supported);
                assert!(
                    row.unsupported_note_fa
                        .as_deref()
                        .unwrap_or("")
                        .contains("NeoForge")
                );
                assert!(row.neoforge_status_fa.contains("به‌زودی"));
            }
        }
        assert_eq!(matrix.rows.len(), 31);
        assert_eq!(matrix.neoforge_supported_kinds.len(), 5);
        assert_eq!(matrix.unsupported_neoforge_kinds.len(), 26);
        assert!(matrix.project_ready_for_neoforge);
        assert!(matrix.project_unsupported_kinds.is_empty());
    }

    #[test]
    fn shared_data_and_assets_are_separated_from_loader_java() {
        let project = crate::fixture::slice_project();
        let matrix = capability_matrix_for(&project);
        let block = matrix.rows.iter().find(|r| r.kind == "block").unwrap();
        assert!(block.shared_data && block.shared_assets && block.loader_java);
        let texture = matrix.rows.iter().find(|r| r.kind == "texture").unwrap();
        assert!(texture.shared_assets && !texture.loader_java);
        let recipe = matrix.rows.iter().find(|r| r.kind == "recipe").unwrap();
        assert!(recipe.shared_data && !recipe.shared_assets);
    }
}
