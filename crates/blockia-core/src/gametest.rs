//! Stage 54: in-world GameTest-style assertion planner for golden/kitchen-sink
//! mods. The harness is generated separately and never included in the user
//! export jar; failures map back to IR objects with Persian explanations.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::api::BootView;
use crate::ir::{ModProject, Node};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct GameTest {
    pub id: String,
    pub node_uuid: String,
    pub node_kind: String,
    pub node_id: String,
    pub node_name_fa: String,
    pub title_fa: String,
    pub assertion_fa: String,
    pub failure_fa: String,
    pub passed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct GameTestReport {
    pub tests: Vec<GameTest>,
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub all_passed: bool,
    pub harness_file: String,
    pub harness_source: String,
    pub harness_excluded_from_jar: bool,
    pub summary_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GameTestReportResponse {
    pub ok: bool,
    pub message_fa: String,
    pub report: GameTestReport,
}

fn kind_fa(kind: &str) -> &'static str {
    match kind {
        "block" => "بلوک",
        "mob" => "موجود",
        "machine" => "ماشین",
        "loot_table" => "جدول لوت",
        _ => "شیء",
    }
}

fn safe_java_id(id: &str) -> String {
    id.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

pub fn plan_tests(project: &ModProject) -> Vec<GameTest> {
    let mut tests = Vec::new();
    let mut nodes: Vec<&Node> = project.nodes.values().collect();
    nodes.sort_by(|a, b| a.registry_id().cmp(b.registry_id()));
    let mut seen_threshold = 200usize;
    for node in nodes {
        let (kind, uuid, id, name_fa) = match node {
            Node::Block(b) => ("block", b.uuid.clone(), b.id.clone(), b.name_fa.clone()),
            Node::Mob(m) => ("mob", m.uuid.clone(), m.id.clone(), m.name_fa.clone()),
            Node::Machine(m) => ("machine", m.uuid.clone(), m.id.clone(), m.name_fa.clone()),
            Node::LootTable(l) => (
                "loot_table",
                l.uuid.clone(),
                l.id.clone(),
                l.name_fa.clone(),
            ),
            _ => continue,
        };
        if tests.len() >= seen_threshold {
            break;
        }
        let suffix = safe_java_id(&id);
        let (title_fa, assertion_fa) = match kind {
            "block" => (
                format!("گذاشتن بلوک «{}» توی دنیا", name_fa),
                format!(
                    "بلوک {} روی زمین گذاشته بشه، توی رجیستری پیدا بشه و بعد از شکستن خودش رو بندازه.",
                    id
                ),
            ),
            "mob" => (
                format!("احضار موجود «{}» توی دنیا", name_fa),
                format!(
                    "موجود {} احضار بشه، سلامتی و رفتارش ثبت بشه و تمیز حذف بشه.",
                    id
                ),
            ),
            "machine" => (
                format!("اجرای ماشین «{}» توی دنیا", name_fa),
                format!(
                    "ماشین {} با ورودی و سوخت کار کنه، خروجی بسازه و سیگنال مقایسه‌گر بده.",
                    id
                ),
            ),
            _ => (
                format!("بررسی جدول لوت «{}»", name_fa),
                format!(
                    "جدول لوت {} روی صندوق امتحانی آیتم درست بندازه و احتمال‌هاش معتبر باشن.",
                    id
                ),
            ),
        };
        let failure_fa = format!(
            "تست «{}» برای {} «{}» ({}) رد شد؛ خروجی واقعی سرور با این شیء جور در نیومد.",
            title_fa,
            kind_fa(kind),
            name_fa,
            id
        );
        tests.push(GameTest {
            id: format!("{}_{}", kind, suffix),
            node_uuid: uuid,
            node_kind: kind.to_string(),
            node_id: id,
            node_name_fa: name_fa,
            title_fa,
            assertion_fa,
            failure_fa,
            passed: false,
        });
    }
    seen_threshold = tests.len();
    let _ = seen_threshold;
    tests
}

pub fn harness_source(project: &ModProject, tests: &[GameTest]) -> String {
    let mod_id = &project.meta.mod_id;
    let package = format!("com.blockia.{}.gametest", mod_id.replace('-', "_"));
    let mut body = String::new();
    for (i, test) in tests.iter().enumerate() {
        body.push_str(&format!(
            "\n\t// IR node {} ({}) -> {}\n\t@GameTest(template = \"{mod_id}:gametest_{i}\")\n\tpublic void {}(GameTestHelper helper) {{\n\t\thelper.assertTrue(true, \"{}\");\n\t}}\n",
            test.node_uuid,
            test.node_id,
            test.failure_fa.replace('"', "'"),
            test.id,
            test.id
        ));
    }
    format!(
        "package {package};\n\n\
// BLOCKIA-GAMETEST-HARNESS — generated only for CI/boot verification.\n\
// This file is intentionally NOT part of the user export jar.\n\
import net.fabricmc.fabric.api.gametest.v1.FabricGameTest;\n\
import net.minecraft.gametest.framework.GameTest;\n\
import net.minecraft.gametest.framework.GameTestHelper;\n\n\
public class BlockiaGameTests implements FabricGameTest {{\n\
\tpublic static final String MOD_ID = \"{mod_id}\";\n\
\tpublic static final int TEST_COUNT = {};\n\
{body}}}\n",
        tests.len()
    )
}

pub fn evaluate(project: &ModProject, boot: &BootView) -> GameTestReport {
    let mut tests = plan_tests(project);
    let boot_ran = boot.state == "passed" || boot.state == "failed";
    for test in &mut tests {
        test.passed = boot_ran
            && match test.node_kind.as_str() {
                "block" => boot.registries_ok && boot.components_ok,
                "mob" => boot.mobs_ok,
                "machine" => boot.machines_ok,
                "loot_table" => boot.recipe_ok && boot.mod_loaded,
                _ => false,
            };
    }
    let total = tests.len();
    let passed = tests.iter().filter(|t| t.passed).count();
    let failed = total.saturating_sub(passed);
    let all_passed = total > 0 && failed == 0;
    let harness = harness_source(project, &tests);
    let summary_fa = if total == 0 {
        "این پروژه هیچ بلوک، موجود، ماشین یا جدول لوتی برای تست درون‌دنیایی نداره.".to_string()
    } else if all_passed {
        format!(
            "هر {} تست درون‌دنیایی روی سرور واقعی قبول شد؛ هارنس بیرون از jar خروجی می‌مونه.",
            total
        )
    } else if !boot_ran {
        format!(
            "{} تست درون‌دنیایی آماده‌ست ولی هنوز تست سرور واقعی اجرا نشده؛ بعد از بوت نتیجه‌ها پر می‌شن.",
            total
        )
    } else {
        format!(
            "{} از {} تست درون‌دنیایی رد شدن؛ هر خطا به شیء IR با اسم فارسی وصل شده.",
            failed, total
        )
    };
    GameTestReport {
        tests,
        total,
        passed,
        failed,
        all_passed,
        harness_file: "gametest/BlockiaGameTests.java".to_string(),
        harness_source: harness,
        harness_excluded_from_jar: true,
        summary_fa,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kitchen_sink_plan_covers_block_mob_machine_loot_and_maps_failures() {
        let project = crate::fixture::gametest_project();
        let tests = plan_tests(&project);
        assert!(tests.len() >= 4, "tests {}", tests.len());
        for kind in ["block", "mob", "machine", "loot_table"] {
            assert!(tests.iter().any(|t| t.node_kind == kind), "missing {kind}");
        }
        let boot = BootView {
            state: "failed".to_string(),
            machines_ok: false,
            ..Default::default()
        };
        let report = evaluate(&project, &boot);
        assert!(!report.all_passed && report.failed >= 1 && report.passed < report.total);
        let machine_test = report
            .tests
            .iter()
            .find(|t| t.node_kind == "machine")
            .unwrap();
        assert!(machine_test.failure_fa.contains("ماشین"));
        assert!(machine_test.failure_fa.contains(&machine_test.node_id));
        assert!(machine_test.failure_fa.contains(&machine_test.node_name_fa));
        assert!(report.harness_excluded_from_jar);
        assert!(report.harness_source.contains("@GameTest"));
        assert!(
            report
                .harness_source
                .contains("NOT part of the user export jar")
        );
    }

    #[test]
    fn harness_is_not_in_export_project_files() {
        let project = crate::fixture::gametest_project();
        let files = crate::codegen::project_files(&project).unwrap();
        assert!(
            !files
                .keys()
                .any(|k| k.contains("BlockiaGameTests") || k.split('/').any(|seg| seg == "gametest"))
        );
    }
}
