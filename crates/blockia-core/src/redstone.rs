//! Stage 44 redstone components: validation, preset defaults, wiring preview
//! (signal decay + compare/subtract comparator math) and procedural textures.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::{ModProject, Node, RedstoneComparatorMode, RedstoneNode, RedstonePreset};

pub const MAX_POWER: u8 = 15;
pub const MIN_PULSE: u16 = 1;
pub const MAX_PULSE: u16 = 200;
pub const MAX_SENTENCE_CHARS: usize = 200;

pub struct RedstoneIssue {
    pub code: &'static str,
    pub severity: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

fn issue(
    code: &'static str,
    severity: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> RedstoneIssue {
    RedstoneIssue {
        code,
        severity,
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

fn error(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> RedstoneIssue {
    issue(code, "error", field, message_fa, technical)
}

fn warning(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> RedstoneIssue {
    issue(code, "warning", field, message_fa, technical)
}

pub fn default_power(preset: RedstonePreset) -> u8 {
    match preset {
        RedstonePreset::Lamp => 0,
        _ => 15,
    }
}

pub fn default_pulse_ticks(preset: RedstonePreset) -> u16 {
    match preset {
        RedstonePreset::Button => 20,
        _ => 4,
    }
}

pub fn default_threshold(preset: RedstonePreset) -> u8 {
    match preset {
        RedstonePreset::Lamp => 1,
        _ => 0,
    }
}

pub fn default_sentence(
    preset: RedstonePreset,
    power: u8,
    pulse_ticks: u16,
    threshold: u8,
    comparator_mode: RedstoneComparatorMode,
    side_strength: u8,
) -> String {
    match preset {
        RedstonePreset::Lever => format!(
            "با هر بار راست‌کلیک روشن و خاموش می‌شه و تا وقتی روشنه سیگنال {} به همهٔ طرف‌ها می‌ده.",
            power
        ),
        RedstonePreset::Button => format!(
            "با راست‌کلیک، {} تیک سیگنال {} می‌ده و بعد خودش خاموش می‌شه.",
            pulse_ticks, power
        ),
        RedstonePreset::Lamp => {
            let mode = match comparator_mode {
                RedstoneComparatorMode::Compare => "مقایسه",
                RedstoneComparatorMode::Subtract => "تفریق",
            };
            format!(
                "وقتی بهترین سیگنال همسایه به {} یا بیشتر برسه روشن می‌شه و با افتادنش خاموش؛ توی پیش‌نمایش مقایسه‌گر با ورودی کناری {} و حالت {} حساب می‌شه.",
                threshold, side_strength, mode
            )
        }
        RedstonePreset::Observer => format!(
            "وقتی بلوک جلوش عوض بشه، {} تیک سیگنال {} به پشتش می‌فرسته (پالس واقعی ناظر توی بازی ۴ تیکه).",
            pulse_ticks, power
        ),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn default_redstone(
    uuid: String,
    id: String,
    name_fa: String,
    name_en: String,
    preset: RedstonePreset,
) -> RedstoneNode {
    let power = default_power(preset);
    let pulse_ticks = default_pulse_ticks(preset);
    let threshold = default_threshold(preset);
    let comparator_mode = RedstoneComparatorMode::Compare;
    let side_strength = 0;
    let behavior_sentence = default_sentence(
        preset,
        power,
        pulse_ticks,
        threshold,
        comparator_mode,
        side_strength,
    );
    RedstoneNode {
        uuid,
        id,
        name_fa,
        name_en,
        preset,
        power,
        pulse_ticks,
        threshold,
        side_strength,
        comparator_mode,
        piston_movable: true,
        behavior_sentence,
    }
}

fn valid_id(value: &str) -> bool {
    crate::ir::validate_registry_id(value.trim()).is_ok()
}

pub fn redstone_issues(project: &ModProject, node: &RedstoneNode) -> Vec<RedstoneIssue> {
    let mut out = Vec::new();
    if node.name_fa.trim().is_empty() && node.name_en.trim().is_empty() {
        out.push(error(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای قطعهٔ ردستون بنویس.",
            "redstone name fa/en both empty",
        ));
    }
    if !valid_id(&node.id) {
        out.push(error(
            "redstone.bad_id",
            "id",
            "شناسهٔ قطعهٔ ردستون باید شبیه «اسم‌مود:اسم_قطعه» باشه.",
            format!("invalid redstone id {:?}", node.id),
        ));
    } else if project
        .redstones()
        .into_iter()
        .any(|other| other.uuid != node.uuid && other.id == node.id)
    {
        out.push(error(
            "redstone.id_conflict",
            "id",
            format!(
                "قطعهٔ ردستون دیگه‌ای با شناسهٔ «{}» داری؛ یه اسم دیگه انتخاب کن.",
                node.id
            ),
            format!("duplicate redstone id {}", node.id),
        ));
    } else if let Some(other) = project
        .nodes
        .values()
        .find(|n| !matches!(n, Node::Redstone(_)) && n.registry_id() == node.id)
    {
        out.push(error(
            "redstone.id_conflict",
            "id",
            format!(
                "این شناسه از قبل برای {} «{}» استفاده شده؛ یه شناسهٔ دیگه انتخاب کن.",
                other.kind_fa(),
                node.id
            ),
            format!(
                "redstone id conflicts with {} {}",
                other.kind_name(),
                node.id
            ),
        ));
    }
    if node.power > MAX_POWER {
        out.push(error(
            "numeric.redstone_power",
            "power",
            format!(
                "قدرت سیگنال باید بین ۰ تا ۱۵ باشه؛ الان {} هست. ۱۵ یعنی قوی‌ترین سیگنال و ۰ یعنی خاموش.",
                node.power
            ),
            format!("redstone power {} outside 0..=15", node.power),
        ));
    }
    if !(MIN_PULSE..=MAX_PULSE).contains(&node.pulse_ticks) {
        out.push(error(
            "numeric.redstone_pulse",
            "pulseTicks",
            format!(
                "مدت پالس باید بین ۱ تا ۲۰۰ تیک باشه (۲۰ تیک = یک ثانیه)؛ الان {} تیکه.",
                node.pulse_ticks
            ),
            format!("redstone pulse_ticks {} outside 1..=200", node.pulse_ticks),
        ));
    }
    if node.threshold > MAX_POWER {
        out.push(error(
            "numeric.redstone_threshold",
            "threshold",
            format!(
                "آستانهٔ روشن‌شدن چراغ باید بین ۰ تا ۱۵ باشه؛ الان {} هست. ۰ یعنی همیشه روشن و ۱۵ یعنی فقط با قوی‌ترین سیگنال.",
                node.threshold
            ),
            format!("redstone threshold {} outside 0..=15", node.threshold),
        ));
    }
    if node.side_strength > MAX_POWER {
        out.push(error(
            "numeric.redstone_side",
            "sideStrength",
            format!(
                "سیگنال ورودی کناری مقایسه‌گر باید بین ۰ تا ۱۵ باشه؛ الان {} هست.",
                node.side_strength
            ),
            format!(
                "redstone side_strength {} outside 0..=15",
                node.side_strength
            ),
        ));
    }
    let chars = node.behavior_sentence.trim().chars().count();
    if chars == 0 {
        out.push(warning(
            "redstone.sentence_missing",
            "behaviorSentence",
            "جملهٔ رفتار خالیه؛ یه جملهٔ کوتاه فارسی بنویس که نشون بده این قطعه چطور کار می‌کنه.",
            "redstone behavior sentence empty",
        ));
    } else if chars > MAX_SENTENCE_CHARS {
        out.push(error(
            "redstone.sentence_too_long",
            "behaviorSentence",
            format!(
                "جملهٔ رفتار حداکثر {} حرف باشه؛ الان {} حرف شده.",
                MAX_SENTENCE_CHARS, chars
            ),
            format!("redstone sentence {chars} chars > {MAX_SENTENCE_CHARS}"),
        ));
    }
    if node.preset == RedstonePreset::Observer && node.pulse_ticks != 4 {
        out.push(warning(
            "redstone.observer_pulse_fixed",
            "pulseTicks",
            "ناظر توی ماینکرفت پالس ۴ تیکی می‌ده؛ این عدد فقط توی پیش‌نمایش ثبت می‌شه و خود بلوک همون پالس ۴ تیکی رو می‌ده.",
            format!("observer pulse_ticks {} ignored (vanilla 4)", node.pulse_ticks),
        ));
    }
    if !node.piston_movable && node.preset == RedstonePreset::Lever {
        out.push(warning(
            "redstone.piston_blocked",
            "pistonMovable",
            "این اهرم با پیستون جابه‌جا نمی‌شه؛ اگه لازمه پیستون بلوک رو بکشه این گزینه رو روشن کن.",
            "lever piston push reaction BLOCK",
        ));
    }
    out
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct RedstoneWirePoint {
    pub distance: u8,
    pub strength: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct RedstonePreview {
    pub preset_label_fa: String,
    pub behavior_sentence: String,
    pub source_output: u8,
    pub threshold: u8,
    pub comparator_mode_label_fa: String,
    pub comparator_compare_out: u8,
    pub comparator_subtract_out: u8,
    pub comparator_active_out: u8,
    pub wire_points: Vec<RedstoneWirePoint>,
    pub piston_label_fa: String,
    pub power_label_fa: String,
    pub limits_fa: Vec<String>,
    pub texture_pixels: Vec<u8>,
}

pub fn source_output(node: &RedstoneNode) -> u8 {
    if node.preset.is_source() {
        node.power.min(MAX_POWER)
    } else {
        0
    }
}

pub fn comparator_compare(main: u8, side: u8) -> u8 {
    if side > main { 0 } else { main.min(MAX_POWER) }
}

pub fn comparator_subtract(main: u8, side: u8) -> u8 {
    main.min(MAX_POWER).saturating_sub(side.min(MAX_POWER))
}

pub fn active_comparator_output(node: &RedstoneNode) -> u8 {
    let main = source_output(node);
    let side = node.side_strength.min(MAX_POWER);
    match node.comparator_mode {
        RedstoneComparatorMode::Compare => comparator_compare(main, side),
        RedstoneComparatorMode::Subtract => comparator_subtract(main, side),
    }
}

pub fn redstone_wire_points(node: &RedstoneNode) -> Vec<RedstoneWirePoint> {
    let base = source_output(node);
    (0..=15u8)
        .map(|distance| RedstoneWirePoint {
            distance,
            strength: base.saturating_sub(distance),
        })
        .collect()
}

pub fn redstone_preview(node: &RedstoneNode) -> RedstonePreview {
    let main = source_output(node);
    let side = node.side_strength.min(MAX_POWER);
    let compare_out = comparator_compare(main, side);
    let subtract_out = comparator_subtract(main, side);
    let active = active_comparator_output(node);
    let power_label_fa = if node.preset.is_source() {
        format!("خروجی منبع: {} از ۱۵ (روی سیم هر بلوک ۱ کم می‌شه)", main)
    } else {
        format!(
            "این قطعه مصرف‌کننده‌ست؛ با سیگنال {} یا بیشتر روشن می‌شه",
            node.threshold
        )
    };
    let mut limits_fa = vec!["قدرت سیگنال فقط ۰ تا ۱۵ باشه؛ ۱۵ قوی‌ترین و ۰ خاموشه.".to_string()];
    if node.preset == RedstonePreset::Observer {
        limits_fa.push(
            "ناظر وانیلا همیشه پالس ۴ تیکی می‌ده؛ زمان پالس توی پیش‌نمایشه، نه تنظیم داخل بازی."
                .to_string(),
        );
    }
    if node.preset == RedstonePreset::Button {
        limits_fa
            .push("دکمه با پیستون جابه‌جا می‌شه مگه اینکه جابه‌جایی با پیستون رو ببندی.".to_string());
    }
    RedstonePreview {
        preset_label_fa: node.preset.label_fa().to_string(),
        behavior_sentence: if node.behavior_sentence.trim().is_empty() {
            default_sentence(
                node.preset,
                node.power,
                node.pulse_ticks,
                node.threshold,
                node.comparator_mode,
                node.side_strength,
            )
        } else {
            node.behavior_sentence.clone()
        },
        source_output: main,
        threshold: node.threshold,
        comparator_mode_label_fa: node.comparator_mode.label_fa().to_string(),
        comparator_compare_out: compare_out,
        comparator_subtract_out: subtract_out,
        comparator_active_out: active,
        wire_points: redstone_wire_points(node),
        piston_label_fa: if node.piston_movable {
            "پیستون می‌تونه جابه‌جاش کنه".to_string()
        } else {
            "با پیستون جابه‌جا نمی‌شه".to_string()
        },
        power_label_fa,
        limits_fa,
        texture_pixels: redstone_texture_pixels(node),
    }
}

pub fn redstone_summary(node: &RedstoneNode) -> String {
    format!(
        "{}|{}|power:{}|pulse:{}|threshold:{}|side:{}|comparator:{}|piston:{}",
        node.id,
        node.preset.mc_name(),
        node.power,
        node.pulse_ticks,
        node.threshold,
        node.side_strength,
        node.comparator_mode.mc_name(),
        if node.piston_movable {
            "movable"
        } else {
            "blocked"
        }
    )
}

pub fn redstone_texture_pixels(node: &RedstoneNode) -> Vec<u8> {
    let seed = node
        .id
        .bytes()
        .fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let mut out = Vec::with_capacity(16 * 16 * 4);
    for y in 0..16u32 {
        for x in 0..16u32 {
            let edge = x == 0 || y == 0 || x == 15 || y == 15;
            let g = ((seed.wrapping_add(x * 5 + y * 11)) % 7) as u8;
            let rgb = if edge {
                [24, 22, 20]
            } else {
                match node.preset {
                    RedstonePreset::Lever => {
                        if (6..10).contains(&x) && (4..12).contains(&y) {
                            [206, 190, 150]
                        } else if (5..11).contains(&x) && (10..13).contains(&y) {
                            [96, 70, 44]
                        } else {
                            [64 + g, 56 + g, 48 + g]
                        }
                    }
                    RedstonePreset::Button => {
                        if (4..12).contains(&x) && (5..11).contains(&y) {
                            [196, 48, 42]
                        } else {
                            [86 + g, 74 + g, 66 + g]
                        }
                    }
                    RedstonePreset::Lamp => {
                        let dx = x as i32 - 8;
                        let dy = y as i32 - 8;
                        let d = dx * dx + dy * dy;
                        if d < 16 {
                            [255, 206, 92]
                        } else if d < 30 {
                            [248, 142, 48]
                        } else {
                            [58 + g, 46 + g, 34 + g]
                        }
                    }
                    RedstonePreset::Observer => {
                        if (4..12).contains(&x) && (6..10).contains(&y) {
                            [180, 38, 34]
                        } else if x == 8 || y == 8 {
                            [78 + g, 80 + g, 84 + g]
                        } else {
                            [44 + g, 46 + g, 52 + g]
                        }
                    }
                }
            };
            out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_ranges_have_persian_explanations() {
        let project = crate::fixture::redstone_project();
        let lever = project.redstones()[0].clone();
        let mut bad = lever.clone();
        bad.power = 16;
        let issues = redstone_issues(&project, &bad);
        assert!(issues.iter().any(|i| i.code == "numeric.redstone_power"
            && i.field == "power"
            && i.message_fa.contains("۰ تا ۱۵")));
        bad = lever.clone();
        bad.threshold = 16;
        bad.side_strength = 16;
        bad.pulse_ticks = 0;
        let issues = redstone_issues(&project, &bad);
        for code in [
            "numeric.redstone_threshold",
            "numeric.redstone_side",
            "numeric.redstone_pulse",
        ] {
            assert!(issues.iter().any(|i| i.code == code), "{code}");
        }
    }

    #[test]
    fn comparator_and_wire_preview_math_is_exact() {
        let mut node = default_redstone(
            "u".into(),
            "firecraft:test_lever".into(),
            "اهرم".into(),
            "Lever".into(),
            RedstonePreset::Lever,
        );
        node.power = 11;
        node.side_strength = 4;
        let preview = redstone_preview(&node);
        assert_eq!(preview.comparator_compare_out, 11);
        assert_eq!(preview.comparator_subtract_out, 7);
        assert_eq!(preview.wire_points[0].strength, 11);
        assert_eq!(preview.wire_points[11].strength, 0);
        assert_eq!(preview.wire_points.len(), 16);
        node.comparator_mode = RedstoneComparatorMode::Subtract;
        let preview = redstone_preview(&node);
        assert_eq!(preview.comparator_active_out, 7);
        node.side_strength = 12;
        assert_eq!(comparator_compare(11, 12), 0);
        assert_eq!(comparator_subtract(11, 12), 0);
    }

    #[test]
    fn presets_have_human_default_sentences() {
        for preset in RedstonePreset::ALL {
            let node = default_redstone(
                "u".into(),
                "firecraft:x".into(),
                "اسم".into(),
                "Name".into(),
                preset,
            );
            assert!(!node.behavior_sentence.trim().is_empty());
            assert!(node.power <= MAX_POWER);
            assert!(node.threshold <= MAX_POWER);
        }
    }

    #[test]
    fn bus_redstone_command_updates_validates_persian_and_undoes() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command};
        let project = crate::fixture::redstone_project();
        let report = crate::validate::validate_project(&project);
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        let mut bus = CommandBus::new(project);
        let uuid = crate::fixture::fixed_redstone_lever_uuid();
        bus.apply(
            Command::SetRedstoneField {
                uuid: uuid.clone(),
                update: crate::command::RedstoneFieldUpdate::Power(9),
            },
            Actor::User,
        )
        .expect("power 9 is valid");
        assert_eq!(bus.project().redstone(&uuid).unwrap().power, 9);
        let err = bus
            .apply(
                Command::SetRedstoneField {
                    uuid: uuid.clone(),
                    update: crate::command::RedstoneFieldUpdate::Power(16),
                },
                Actor::User,
            )
            .expect_err("power 16 must be rejected");
        assert!(err.message_fa.contains("۰ تا ۱۵"));
        assert_eq!(err.field.as_deref(), Some("power"));
        bus.undo().expect("undo power change");
        assert_eq!(bus.project().redstone(&uuid).unwrap().power, 15);
        let created = bus
            .apply(
                Command::CreateRedstone {
                    id: "firecraft:test_lamp".into(),
                    name_fa: "چراغ تست".into(),
                    name_en: "Test Lamp".into(),
                    preset: Some(RedstonePreset::Lamp),
                },
                Actor::User,
            )
            .expect("create redstone");
        assert!(
            bus.project()
                .redstones()
                .iter()
                .any(|r| r.id == "firecraft:test_lamp")
        );
        let new_uuid = created.created_nodes[0].clone();
        bus.undo().expect("undo create");
        assert!(bus.project().redstone(&new_uuid).is_none());
    }
}
