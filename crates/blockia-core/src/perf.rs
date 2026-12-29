//! Stage 51: performance profiler + mod perf lint.
//! Measures real validation/codegen/command latency + generated data/asset
//! sizes against docs/10 budgets and emits Persian lint warnings with fixes.

use std::collections::BTreeMap;
use std::time::Instant;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::command::{Command, FoodFieldUpdate, LootFieldUpdate, ModelFieldUpdate};
use crate::ir::{ModProject, Node};
use crate::validate::{Severity, ValidationFix};

pub const BUDGET_VALIDATION_MS: f64 = 100.0;
pub const BUDGET_CODEGEN_MS: f64 = 2000.0;
pub const BUDGET_COMMAND_MS: f64 = 5.0;
pub const BUDGET_GENERATED_BYTES: f64 = 20.0 * 1024.0 * 1024.0;
pub const BUDGET_BOOT_MS: f64 = 120_000.0;
pub const BUDGET_TEXTURE_PIXELS: usize = 128 * 128;
pub const LINT_MAX_LOOT_ENTRIES: usize = 24;
pub const LINT_MAX_MODEL_ELEMENTS: usize = 24;
pub const LINT_MAX_FOOD_EFFECTS: usize = 8;
pub const LINT_MAX_SOUND_MS: u32 = 15_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct PerfMetric {
    pub id: String,
    pub label_fa: String,
    pub value: f64,
    pub unit: String,
    pub budget: f64,
    pub budget_label_fa: String,
    pub ok: bool,
    pub note_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct LintIssue {
    pub code: String,
    pub severity: Severity,
    pub node_uuid: Option<String>,
    pub title_fa: String,
    pub message_fa: String,
    pub fix_fa: String,
    pub auto_fix: Option<ValidationFix>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct PerfReport {
    pub project_objects: usize,
    pub validation_ms: f64,
    pub codegen_ms: f64,
    pub command_apply_ms: f64,
    pub generated_data_bytes: usize,
    pub generated_asset_bytes: usize,
    pub total_generated_bytes: usize,
    pub boot_duration_ms: Option<u64>,
    pub metrics: Vec<PerfMetric>,
    pub lint: Vec<LintIssue>,
    pub lint_ok: bool,
    pub budget_ok: bool,
    pub summary_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PerfReportRequest {
    #[serde(default)]
    pub project_override: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PerfReportResponse {
    pub ok: bool,
    pub message_fa: String,
    pub report: PerfReport,
}

fn round_ms(d: std::time::Duration) -> f64 {
    (d.as_secs_f64() * 1000.0 * 100.0).round() / 100.0
}

pub fn lint_project(project: &ModProject) -> Vec<LintIssue> {
    let mut out = Vec::new();
    for node in project.nodes.values() {
        match node {
            Node::Texture(tex) if tex.size >= 128 => {
                out.push(LintIssue {
                    code: "perf.lint_oversized_texture".to_string(),
                    severity: Severity::Warning,
                    node_uuid: Some(tex.uuid.clone()),
                    title_fa: "بافت خیلی بزرگ".to_string(),
                    message_fa: format!(
                        "بافت «{}» {}×{} پیکسله؛ روی سیستم‌های ضعیف حافظه و پردازش گرافیکی بیشتری می‌گیره.",
                        tex.id, tex.size, tex.size
                    ),
                    fix_fa: "بافت رو با اندازهٔ ۱۶ یا ۳۲ دوباره بساز یا از قلم‌موی ۱۶×۱۶ استفاده کن؛ برای بلوک‌های معمولی بافت ۳۲ بیشتر از حد لازمه.".to_string(),
                    auto_fix: None,
                });
            }
            Node::LootTable(table) => {
                let total: usize = table.pools.iter().map(|p| p.entries.len()).sum();
                if total > LINT_MAX_LOOT_ENTRIES {
                    let mut kept = 0usize;
                    let mut new_pools = Vec::new();
                    for pool in &table.pools {
                        let remaining = LINT_MAX_LOOT_ENTRIES.saturating_sub(kept);
                        let take = remaining.min(pool.entries.len());
                        let mut p = pool.clone();
                        p.entries.truncate(take);
                        kept += take;
                        new_pools.push(p);
                    }
                    out.push(LintIssue {
                        code: "perf.lint_large_loot_table".to_string(),
                        severity: Severity::Warning,
                        node_uuid: Some(table.uuid.clone()),
                        title_fa: "جدول لوت شلوغ".to_string(),
                        message_fa: format!(
                            "جدول لوت «{}» در کل {} ورودی داره؛ انتخاب تصادفی بین این‌همه ورودی روی سیستم ضعیف کندتر می‌شه.",
                            table.id, total
                        ),
                        fix_fa: format!(
                            "تعداد ورودی‌ها رو کمتر از {} نگه دار یا وزن‌ها رو ساده کن؛ می‌تونی دکمهٔ «کم کردن خودکار» رو بزنی که فقط ورودی‌های اضافه رو با امکان برگشت حذف می‌کنه (قبلش با Ctrl+Z قابل برگشته).",
                            LINT_MAX_LOOT_ENTRIES
                        ),
                        auto_fix: Some(ValidationFix {
                            label_fa: "کم کردن خودکار ورودی‌های اضافه".to_string(),
                            commands: vec![Command::SetLootField {
                                uuid: table.uuid.clone(),
                                update: LootFieldUpdate::Pools(new_pools),
                            }],
                        }),
                    });
                }
            }
            Node::Model(model) if model.elements.len() > LINT_MAX_MODEL_ELEMENTS => {
                let mut commands = Vec::new();
                for index in (LINT_MAX_MODEL_ELEMENTS..model.elements.len()).rev() {
                    commands.push(Command::SetModelField {
                        uuid: model.uuid.clone(),
                        update: ModelFieldUpdate::RemoveElement { index },
                    });
                }
                out.push(LintIssue {
                    code: "perf.lint_model_elements".to_string(),
                    severity: Severity::Warning,
                    node_uuid: Some(model.uuid.clone()),
                    title_fa: "مدل جعبه‌های زیاد داره".to_string(),
                    message_fa: format!(
                        "مدل «{}» {} جعبه داره؛ تعداد جعبه‌های زیاد توی رندر و ذخیره‌سازی روی سیستم ضعیف سنگین می‌شه.",
                        model.id,
                        model.elements.len()
                    ),
                    fix_fa: format!(
                        "جعبه‌ها رو ساده‌تر کن تا کمتر از {} تا بشه؛ دکمهٔ «حذف جعبه‌های اضافه» فقط جعبه‌های آخر رو با امکان برگشت حذف می‌کنه.",
                        LINT_MAX_MODEL_ELEMENTS
                    ),
                    auto_fix: Some(ValidationFix {
                        label_fa: "حذف جعبه‌های اضافه".to_string(),
                        commands,
                    }),
                });
            }
            Node::FoodProfile(food) if food.effects.len() > LINT_MAX_FOOD_EFFECTS => {
                let mut effects = food.effects.clone();
                effects.truncate(LINT_MAX_FOOD_EFFECTS);
                out.push(LintIssue {
                    code: "perf.lint_food_effects".to_string(),
                    severity: Severity::Warning,
                    node_uuid: Some(food.uuid.clone()),
                    title_fa: "افکت‌های غذای زیاد".to_string(),
                    message_fa: format!(
                        "این غذا {} افکت هم‌زمان داره؛ تعداد زیاد افکت هم بازی رو شلوغ می‌کنه هم روی سیستم ضعیف بار اضافه می‌سازه.",
                        food.effects.len()
                    ),
                    fix_fa: format!(
                        "افکت‌ها رو به {} تا یا کمتر کم کن؛ دکمهٔ «کم کردن خودکار» افکت‌های اضافه رو با امکان برگشت حذف می‌کنه.",
                        LINT_MAX_FOOD_EFFECTS
                    ),
                    auto_fix: Some(ValidationFix {
                        label_fa: "کم کردن خودکار افکت‌ها".to_string(),
                        commands: vec![Command::SetFoodField {
                            uuid: food.uuid.clone(),
                            update: FoodFieldUpdate::Effects(effects),
                        }],
                    }),
                });
            }
            Node::Sound(sound) if sound.duration_ms > LINT_MAX_SOUND_MS => {
                let trim_end = sound
                    .trim_end_ms
                    .min(LINT_MAX_SOUND_MS)
                    .max(sound.trim_start_ms.saturating_add(50));
                out.push(LintIssue {
                    code: "perf.lint_long_sound".to_string(),
                    severity: Severity::Warning,
                    node_uuid: Some(sound.uuid.clone()),
                    title_fa: "صدای طولانی".to_string(),
                    message_fa: format!(
                        "صدای «{}» {} میلی‌ثانیه‌ست؛ صداهای طولانی حجم بسته و حافظهٔ پخش رو زیاد می‌کنن.",
                        sound.id, sound.duration_ms
                    ),
                    fix_fa: format!(
                        "صدای بلندتر از {} ثانیه رو کوتاه‌تر کن یا فشرده‌تر بساز؛ دکمهٔ «کوتاه‌سازی خودکار» انتهای برش رو روی ۱۵ ثانیه می‌ذاره و با Undo برمی‌گرده.",
                        LINT_MAX_SOUND_MS / 1000
                    ),
                    auto_fix: Some(ValidationFix {
                        label_fa: "کوتاه‌سازی خودکار صدا".to_string(),
                        commands: vec![Command::TrimSound {
                            uuid: sound.uuid.clone(),
                            trim_start_ms: sound.trim_start_ms,
                            trim_end_ms: trim_end,
                            fade_in_ms: sound.fade_in_ms,
                            fade_out_ms: sound.fade_out_ms,
                        }],
                    }),
                });
            }
            Node::Feature(feature) if feature.veins_per_chunk > 64 => {
                out.push(LintIssue {
                    code: "perf.lint_feature_density".to_string(),
                    severity: Severity::Warning,
                    node_uuid: Some(feature.uuid.clone()),
                    title_fa: "تراکم فیچر خیلی زیاده".to_string(),
                    message_fa: format!(
                        "فیچر «{}» توی هر چانک {} بار تولید می‌شه؛ این تعداد تولید دنیا رو روی سیستم ضعیف کند می‌کنه.",
                        feature.id, feature.veins_per_chunk
                    ),
                    fix_fa: "تعداد در هر چانک رو کمتر از ۶۴ کن؛ دکمهٔ «کم کردن خودکار» مقدار رو روی ۶۴ می‌ذاره و با Undo برمی‌گرده.".to_string(),
                    auto_fix: Some(ValidationFix {
                        label_fa: "کم کردن خودکار تراکم".to_string(),
                        commands: vec![Command::SetFeatureField {
                            uuid: feature.uuid.clone(),
                            update: crate::command::FeatureFieldUpdate::VeinsPerChunk(64),
                        }],
                    }),
                });
            }
            _ => {}
        }
    }
    out
}

pub fn report(project: &ModProject, boot_duration_ms: Option<u64>) -> PerfReport {
    let start = Instant::now();
    let validation = crate::validate::validate_project(project);
    let validation_ms = round_ms(start.elapsed());
    let _ = validation;

    let start = Instant::now();
    let files = crate::codegen::project_files(project).unwrap_or_default();
    let codegen_ms = round_ms(start.elapsed());

    let mut bus = crate::bus::CommandBus::new(project.clone());
    let command_start = Instant::now();
    let mut rounds = 0u32;
    for _ in 0..20u32 {
        let cmd = Command::SetProjectMeta {
            update: crate::command::ProjectMetaUpdate::NameEn(project.meta.name_en.clone()),
        };
        if bus.apply(cmd, crate::command::Actor::User).is_ok() {
            rounds += 1;
        }
    }
    let command_apply_ms = if rounds == 0 {
        0.0
    } else {
        ((command_start.elapsed().as_secs_f64() * 1000.0 / rounds as f64) * 100.0).round() / 100.0
    };

    let mut data_bytes = 0usize;
    let mut asset_bytes = 0usize;
    for (path, bytes) in &files {
        if path.starts_with("src/main/resources/data/") {
            data_bytes += bytes.len();
        } else if path.starts_with("src/main/resources/assets/") {
            asset_bytes += bytes.len();
        }
    }
    let total_bytes = data_bytes + asset_bytes;
    let objects = project.nodes.len();
    let boot = boot_duration_ms.unwrap_or(0) as f64;
    let metrics = vec![
        PerfMetric {
            id: "validation".to_string(),
            label_fa: "اعتبارسنجی کل پروژه".to_string(),
            value: validation_ms,
            unit: "ms".to_string(),
            budget: BUDGET_VALIDATION_MS,
            budget_label_fa: "کمتر از ۱۰۰ میلی‌ثانیه".to_string(),
            ok: validation_ms < BUDGET_VALIDATION_MS,
            note_fa: "همهٔ قواعد روی پروژهٔ واقعی اجرا شد.".to_string(),
        },
        PerfMetric {
            id: "codegen".to_string(),
            label_fa: "تولید کد و فایل‌های مود".to_string(),
            value: codegen_ms,
            unit: "ms".to_string(),
            budget: BUDGET_CODEGEN_MS,
            budget_label_fa: "کمتر از ۲ ثانیه".to_string(),
            ok: codegen_ms < BUDGET_CODEGEN_MS,
            note_fa: "ساخت همهٔ فایل‌های Java/data/assets از IR.".to_string(),
        },
        PerfMetric {
            id: "command".to_string(),
            label_fa: "میانگین اجرای یک فرمان".to_string(),
            value: command_apply_ms,
            unit: "ms".to_string(),
            budget: BUDGET_COMMAND_MS,
            budget_label_fa: "کمتر از ۵ میلی‌ثانیه".to_string(),
            ok: command_apply_ms < BUDGET_COMMAND_MS,
            note_fa: "۲۰ بار تنظیم متادیتا از مسیر Command Bus.".to_string(),
        },
        PerfMetric {
            id: "generated".to_string(),
            label_fa: "حجم فایل‌های داده و بافت تولیدشده".to_string(),
            value: total_bytes as f64,
            unit: "KB".to_string(),
            budget: BUDGET_GENERATED_BYTES,
            budget_label_fa: "کمتر از ۲۰ مگابایت".to_string(),
            ok: (total_bytes as f64) < BUDGET_GENERATED_BYTES,
            note_fa: format!(
                "data: {} KB · assets: {} KB",
                (data_bytes as f64 / 1024.0).round(),
                (asset_bytes as f64 / 1024.0).round()
            ),
        },
        PerfMetric {
            id: "boot".to_string(),
            label_fa: "زمان تست سرور واقعی".to_string(),
            value: boot,
            unit: "ms".to_string(),
            budget: BUDGET_BOOT_MS,
            budget_label_fa: "کمتر از ۱۲۰ ثانیه".to_string(),
            ok: boot == 0.0 || boot < BUDGET_BOOT_MS,
            note_fa: if boot == 0.0 {
                "هنوز تست سرور واقعی اجرا نشده؛ این ردیف فقط بعد از تست پر می‌شه.".to_string()
            } else {
                "آخرین بوت واقعی سرور Fabric از همین نشست.".to_string()
            },
        },
    ];
    let budget_ok = metrics.iter().all(|m| m.ok);
    let lint = lint_project(project);
    let lint_ok = lint.is_empty();
    let failed: Vec<&PerfMetric> = metrics.iter().filter(|m| !m.ok).collect();
    let summary_fa = if budget_ok && lint_ok {
        format!(
            "همهٔ {} بودجهٔ کارایی رد شدن و هیچ هشدار lint نیست.",
            metrics.len()
        )
    } else if budget_ok {
        format!(
            "بودجه‌های کارایی رد شدن ولی {} هشدار lint فارسی با پیشنهاد رفع هست.",
            lint.len()
        )
    } else {
        format!(
            "{} بودجه از حد رد شده: {}",
            failed.len(),
            failed
                .iter()
                .map(|m| format!("{} ({} {})", m.label_fa, m.value, m.unit))
                .collect::<Vec<_>>()
                .join("، ")
        )
    };
    let _ = BTreeMap::<String, String>::new();
    PerfReport {
        project_objects: objects,
        validation_ms,
        codegen_ms,
        command_apply_ms,
        generated_data_bytes: data_bytes,
        generated_asset_bytes: asset_bytes,
        total_generated_bytes: total_bytes,
        boot_duration_ms,
        metrics,
        lint,
        lint_ok,
        budget_ok,
        summary_fa,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kitchen_sink_report_has_budgets_lint_and_auto_fixes() {
        let project = crate::fixture::perf_project();
        assert!(project.nodes.len() >= 500);
        let report = report(&project, Some(12000));
        assert!(report.budget_ok, "{}", report.summary_fa);
        assert!(report.project_objects >= 500);
        assert!(report.validation_ms < BUDGET_VALIDATION_MS);
        assert!(report.codegen_ms < BUDGET_CODEGEN_MS);
        assert!(report.command_apply_ms < BUDGET_COMMAND_MS);
        assert!(report.lint.len() >= 2);
        assert!(
            report
                .lint
                .iter()
                .any(|l| l.code == "perf.lint_oversized_texture" && l.fix_fa.contains("۱۶"))
        );
        let loot_lint = report
            .lint
            .iter()
            .find(|l| l.code == "perf.lint_large_loot_table")
            .expect("large loot lint");
        assert!(loot_lint.message_fa.contains("ورودی"));
        assert!(loot_lint.auto_fix.is_some());
        assert!(report.metrics.iter().all(|m| !m.label_fa.is_empty()));
    }

    #[test]
    fn auto_fix_commands_reduce_lint_and_undo_restores() {
        let project = crate::fixture::perf_project();
        let lint = lint_project(&project);
        let loot = lint
            .iter()
            .find(|l| l.code == "perf.lint_large_loot_table")
            .unwrap();
        let fix = loot.auto_fix.as_ref().unwrap();
        let mut bus = crate::bus::CommandBus::new(project.clone());
        bus.apply_transaction(
            fix.commands.clone(),
            crate::command::Actor::User,
            crate::bus::TransactionLabels::default(),
        )
        .unwrap();
        let after = lint_project(bus.project());
        assert!(!after.iter().any(|l| l.code == "perf.lint_large_loot_table"));
        bus.undo().unwrap();
        assert!(
            lint_project(bus.project())
                .iter()
                .any(|l| l.code == "perf.lint_large_loot_table")
        );
    }
}
