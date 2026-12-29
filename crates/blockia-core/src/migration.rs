//! Stage 48: version migration wizard core. Detects old target pins, reports
//! breaking changes in Persian, requires an explicit backup before migrating,
//! and lets the shared Command Bus retarget/restore with full undo.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::{ModProject, TargetPins, canonical_json};

pub const BACKUP_NAME: &str = "migration-backup.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ApiChange {
    pub id: String,
    pub title_fa: String,
    pub detail_fa: String,
    /// "breaking" or "warning"
    pub severity: String,
    pub auto_handled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct MigrationPlan {
    pub from: TargetPins,
    pub to: TargetPins,
    pub schema_version: u32,
    pub target_schema_version: u32,
    pub needs_retarget: bool,
    pub needs_schema_migration: bool,
    pub backup_required: bool,
    pub can_apply: bool,
    pub blocked_reason_fa: Option<String>,
    pub backup_file_name: String,
    pub breaking_changes: Vec<ApiChange>,
    pub present_kind_count: usize,
    pub summary_fa: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinIssue {
    pub field: &'static str,
    pub message_fa: String,
    pub technical: String,
}

pub fn current_target_pins() -> TargetPins {
    TargetPins::default()
}

pub fn target_pins_issues(pins: &TargetPins) -> Vec<PinIssue> {
    let target = TargetPins::default();
    let mut out = Vec::new();
    if pins.minecraft.trim() != target.minecraft {
        out.push(PinIssue {
            field: "target.minecraft",
            message_fa: format!(
                "نسخهٔ ماینکرفت مقصد باید {} باشه؛ نسخهٔ «{}» فعلاً پشتیبانی نمی‌شه.",
                target.minecraft,
                pins.minecraft.trim()
            ),
            technical: format!(
                "target.minecraft={} expected={}",
                pins.minecraft, target.minecraft
            ),
        });
    }
    if pins.loader.trim() != target.loader {
        out.push(PinIssue {
            field: "target.loader",
            message_fa: format!(
                "نسخهٔ Fabric Loader باید {} باشه؛ «{}» هنوز توی قفل‌های بلاکیا نیست.",
                target.loader,
                pins.loader.trim()
            ),
            technical: format!("target.loader={} expected={}", pins.loader, target.loader),
        });
    }
    if pins.fabric_api.trim() != target.fabric_api {
        out.push(PinIssue {
            field: "target.fabricApi",
            message_fa: format!("نسخهٔ Fabric API باید {} باشه.", target.fabric_api),
            technical: format!(
                "target.fabricApi={} expected={}",
                pins.fabric_api, target.fabric_api
            ),
        });
    }
    if pins.loom.trim() != target.loom {
        out.push(PinIssue {
            field: "target.loom",
            message_fa: format!("نسخهٔ Loom باید {} باشه.", target.loom),
            technical: format!("target.loom={} expected={}", pins.loom, target.loom),
        });
    }
    if pins.gradle.trim() != target.gradle {
        out.push(PinIssue {
            field: "target.gradle",
            message_fa: format!("نسخهٔ Gradle باید {} باشه.", target.gradle),
            technical: format!("target.gradle={} expected={}", pins.gradle, target.gradle),
        });
    }
    if pins.java != target.java {
        out.push(PinIssue {
            field: "target.java",
            message_fa: format!(
                "نسخهٔ جاوا باید {} باشه؛ الان {} تنظیم شده.",
                target.java, pins.java
            ),
            technical: format!("target.java={} expected={}", pins.java, target.java),
        });
    }
    out
}

pub fn plan_migration(project: &ModProject) -> MigrationPlan {
    let from = project.meta.target.clone();
    let to = TargetPins::default();
    let needs_retarget = from != to;
    let schema_version = project.ir_version;
    let target_schema_version = crate::IR_VERSION;
    let needs_schema_migration = schema_version < target_schema_version;
    let kinds: BTreeSet<String> = project
        .nodes
        .values()
        .map(|n| n.kind_name().to_string())
        .collect();
    let mut breaking_changes = Vec::new();
    if needs_retarget {
        breaking_changes.push(ApiChange {
            id: "migration.minecraft_pins".to_string(),
            title_fa: "نسخهٔ ماینکرفت و لودر عوض می‌شه".to_string(),
            detail_fa: format!(
                "پروژه از ماینکرفت {} / Loader {} / Fabric API {} به ماینکرفت {} / Loader {} / Fabric API {} منتقل می‌شه. شناسه‌ها و آیتم‌ها حفظ می‌شن ولی خروجی قدیمی دیگه ساخته نمی‌شه.",
                from.minecraft, from.loader, from.fabric_api,
                to.minecraft, to.loader, to.fabric_api
            ),
            severity: "breaking".to_string(),
            auto_handled: true,
        });
        breaking_changes.push(ApiChange {
            id: "migration.toolchain_pins".to_string(),
            title_fa: "ابزار ساخت و جاوا عوض می‌شن".to_string(),
            detail_fa: format!(
                "Gradle از {} به {}، Loom از {} به {} و جاوا از {} به {} می‌ره؛ کش قدیمی build ممکنه لازم باشه دوباره ساخته بشه.",
                from.gradle, to.gradle, from.loom, to.loom, from.java, to.java
            ),
            severity: "breaking".to_string(),
            auto_handled: true,
        });
        let data_kinds: Vec<&str> = [
            "recipe",
            "loot_table",
            "tag_set",
            "advancement",
            "biome",
            "feature",
            "structure",
            "dimension",
            "enchantment",
            "profession",
        ]
        .into_iter()
        .filter(|k| kinds.contains(*k))
        .collect();
        if !data_kinds.is_empty() {
            breaking_changes.push(ApiChange {
                id: "migration.data_schema".to_string(),
                title_fa: "قالب داده‌های مود باید با 26.4.1 بازتولید بشه".to_string(),
                detail_fa: format!(
                    "این نوع‌ها توی پروژه‌ت هستن: {}. فایل‌های data/ دوباره با اسکیمای 26.4.1 ساخته می‌شن؛ فایل دستی قدیمی مستقیم کپی نمی‌شه.",
                    data_kinds.join("، ")
                ),
                severity: "breaking".to_string(),
                auto_handled: true,
            });
        }
        if kinds.contains("direct_java") {
            breaking_changes.push(ApiChange {
                id: "migration.direct_java_review".to_string(),
                title_fa: "فایل‌های جاوا مستقیم باید دستی بازبینی بشن".to_string(),
                detail_fa:
                    "جاوا مستقیم داخل پروژه کلمه‌به‌کلمه نگه داشته می‌شه؛ اگه به API قدیمی Fabric وابسته باشه خودکار عوض نمی‌شه و باید بعد از مهاجرت تست سرور بگیری."
                        .to_string(),
                severity: "breaking".to_string(),
                auto_handled: false,
            });
        }
    }
    if needs_schema_migration {
        breaking_changes.push(ApiChange {
            id: "migration.ir_schema".to_string(),
            title_fa: "اسکیمای فایل پروژه ارتقا پیدا می‌کنه".to_string(),
            detail_fa: format!(
                "فایل پروژه از نسخهٔ {schema_version} به نسخهٔ {target_schema_version} ارتقا پیدا می‌کنه؛ قبل از هر تغییری نسخهٔ پشتیبان کنار پروژه ذخیره می‌شه."
            ),
            severity: "breaking".to_string(),
            auto_handled: true,
        });
    }
    if !needs_retarget && !needs_schema_migration {
        return MigrationPlan {
            from,
            to,
            schema_version,
            target_schema_version,
            needs_retarget,
            needs_schema_migration,
            backup_required: false,
            can_apply: false,
            blocked_reason_fa: None,
            backup_file_name: BACKUP_NAME.to_string(),
            breaking_changes,
            present_kind_count: kinds.len(),
            summary_fa: "پروژه از قبل روی هدف قفل‌شدهٔ فعلیه و اسکیماش به‌روزه؛ مهاجرتی لازم نیست."
                .to_string(),
        };
    }
    MigrationPlan {
        from: from.clone(),
        to: to.clone(),
        schema_version,
        target_schema_version,
        needs_retarget,
        needs_schema_migration,
        backup_required: true,
        can_apply: true,
        blocked_reason_fa: None,
        backup_file_name: BACKUP_NAME.to_string(),
        breaking_changes,
        present_kind_count: kinds.len(),
        summary_fa: format!(
            "این پروژه از ماینکرفت {} به هدف فعلی {} مهاجرت می‌کنه. قبل از تغییر، نسخهٔ پشتیبان «{}» ذخیره می‌شه و بعدش باید خروجی و تست سرور واقعی اجرا بشه.",
            from.minecraft, to.minecraft, BACKUP_NAME
        ),
    }
}

pub fn backup_path(project_dir: &Path) -> PathBuf {
    project_dir.join(BACKUP_NAME)
}

pub fn write_backup(project_dir: &Path, project: &ModProject) -> Result<String, String> {
    fs::create_dir_all(project_dir).map_err(|e| format!("backup dir: {e}"))?;
    let path = backup_path(project_dir);
    fs::write(&path, canonical_json(project)).map_err(|e| format!("backup write: {e}"))?;
    Ok(path.to_string_lossy().to_string())
}

pub fn read_backup(project_dir: &Path) -> Result<ModProject, String> {
    let path = backup_path(project_dir);
    let raw = fs::read_to_string(&path).map_err(|e| format!("backup read: {e}"))?;
    let value: serde_json::Value =
        serde_json::from_str(&raw).map_err(|e| format!("backup JSON: {e}"))?;
    crate::project_io::migrate_value(value)
}

pub fn backup_exists(project_dir: &Path) -> bool {
    backup_path(project_dir).is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_pin_fixture_reports_breaking_changes_and_retargets_via_bus() {
        let project = crate::fixture::migration_project();
        assert!(project.meta.target.minecraft != crate::TARGET_MINECRAFT);
        let plan = plan_migration(&project);
        assert!(plan.needs_retarget && plan.can_apply && plan.backup_required);
        assert!(plan.breaking_changes.len() >= 3);
        assert!(
            plan.breaking_changes
                .iter()
                .all(|c| c.title_fa.trim().len() > 5 && c.detail_fa.trim().len() > 10)
        );
        assert!(plan.summary_fa.contains("پشتیبان"));
        let mut bus = crate::bus::CommandBus::new(project.clone());
        let pins = current_target_pins();
        let outcome = bus
            .apply(
                crate::command::Command::RetargetProject { pins: pins.clone() },
                crate::command::Actor::User,
            )
            .unwrap();
        assert_eq!(bus.project().meta.target, pins);
        assert!(bus.project().meta.target.minecraft == crate::TARGET_MINECRAFT);
        let inv = outcome.inverse_steps();
        bus.apply_transaction(inv, crate::command::Actor::User, Default::default())
            .unwrap();
        assert_eq!(bus.project().meta.target, project.meta.target);
        assert!(plan_migration(bus.project()).needs_retarget);
    }

    #[test]
    fn wrong_target_pins_are_rejected_in_persian_at_exact_field() {
        let mut pins = current_target_pins();
        pins.minecraft = "1.20.1".to_string();
        pins.java = 17;
        let issues = target_pins_issues(&pins);
        assert!(
            issues
                .iter()
                .any(|i| i.field == "target.minecraft" && i.message_fa.contains("26.4.1"))
        );
        assert!(
            issues
                .iter()
                .any(|i| i.field == "target.java" && i.message_fa.contains("25"))
        );
        let project = crate::fixture::slice_project();
        let mut bus = crate::bus::CommandBus::new(project);
        let err = bus
            .apply(
                crate::command::Command::RetargetProject { pins },
                crate::command::Actor::User,
            )
            .unwrap_err();
        assert!(err.message_fa.contains("26.4.1"));
        assert!(err.field.as_deref().unwrap_or("").contains("target"));
    }

    #[test]
    fn legacy_v0_json_migrates_to_current_schema() {
        let project = crate::fixture::slice_project();
        let mut value: serde_json::Value = serde_json::from_str(&canonical_json(&project)).unwrap();
        value
            .as_object_mut()
            .unwrap()
            .insert("irVersion".to_string(), serde_json::json!(0));
        let migrated = crate::project_io::migrate_value(value).unwrap();
        assert_eq!(migrated.ir_version, crate::IR_VERSION);
        assert_eq!(migrated.meta.mod_id, project.meta.mod_id);
        assert_eq!(migrated.nodes.len(), project.nodes.len());
    }
}
