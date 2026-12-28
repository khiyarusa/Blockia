//! Stage 29 particles: validation, deterministic texture frame generator,
//! emitter binding checks and preview data for the UI / 3D emitter preview.

use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use crate::ir::{EmitterTargetKind, ModProject, Node, ParticleMotion, ParticleNode};

pub struct ParticleIssue {
    pub code: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

fn pissue(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> ParticleIssue {
    ParticleIssue {
        code,
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ParticlePreview {
    pub frames: Vec<Vec<u8>>,
    pub size: u8,
    pub frame_count: u8,
    pub frame_ticks: u8,
    pub total_ticks: u16,
    pub motion_label_fa: String,
    pub emitter_label_fa: String,
    pub emitter_valid: bool,
}

pub fn default_particle(
    uuid: String,
    id: String,
    name_fa: String,
    name_en: String,
    motion: ParticleMotion,
) -> ParticleNode {
    ParticleNode {
        uuid,
        id,
        name_fa,
        name_en,
        motion,
        color: "#ff8a3c".to_string(),
        frame_count: 4,
        frame_ticks: 4,
        speed: 0.06,
        emitter_kind: EmitterTargetKind::None,
        emitter_target_uuid: None,
    }
}

pub fn emitter_target_id(project: &ModProject, particle: &ParticleNode) -> Option<String> {
    particle
        .emitter_target_uuid
        .as_deref()
        .and_then(|u| project.nodes.get(u))
        .map(|n| n.registry_id().to_string())
}

pub fn emitter_matches_kind(project: &ModProject, particle: &ParticleNode) -> bool {
    let Some(target) = particle.emitter_target_uuid.as_deref() else {
        return particle.emitter_kind == EmitterTargetKind::None;
    };
    let Some(node) = project.nodes.get(target) else {
        return false;
    };
    match particle.emitter_kind {
        EmitterTargetKind::None => false,
        EmitterTargetKind::Block => matches!(node, Node::Block(_)),
        EmitterTargetKind::Item => matches!(node, Node::Item(_)),
        EmitterTargetKind::Mob => matches!(node, Node::Mob(_)),
    }
}

pub fn particle_issues(project: &ModProject, particle: &ParticleNode) -> Vec<ParticleIssue> {
    let mut out = Vec::new();
    if particle.name_fa.trim().is_empty() && particle.name_en.trim().is_empty() {
        out.push(pissue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای ذره بنویس.",
            "particle name fa/en both empty",
        ));
    }
    if !crate::effect::valid_hex_color(&particle.color) {
        out.push(pissue(
            "numeric.particle_color",
            "color",
            "رنگ ذره باید شبیه #ff8a3c باشه (هفت رقم: # و شش رقم hex).",
            format!("invalid particle color {:?}", particle.color),
        ));
    }
    if particle.frame_count < 1 || particle.frame_count > 8 {
        out.push(pissue(
            "numeric.particle_frames",
            "frameCount",
            "تعداد فریم‌های ذره باید بین ۱ تا ۸ باشه؛ بیشتر از این برای سیستم‌های ضعیف سنگین می‌شه.",
            format!(
                "particle frame_count {} outside 1..=8",
                particle.frame_count
            ),
        ));
    }
    if particle.frame_ticks < 1 || particle.frame_ticks > 20 {
        out.push(pissue(
            "numeric.particle_frame_ticks",
            "frameTicks",
            "مدت نمایش هر فریم باید بین ۱ تا ۲۰ تیک باشه (۲۰ تیک = یک ثانیه).",
            format!(
                "particle frame_ticks {} outside 1..=20",
                particle.frame_ticks
            ),
        ));
    }
    if particle.total_ticks() > 120 {
        out.push(pissue(
            "numeric.particle_lifetime",
            "frameTicks",
            "کل عمر ذره (تعداد فریم × مدت هر فریم) نباید از ۱۲۰ تیک (۶ ثانیه) بیشتر باشه.",
            format!("particle total lifetime {} > 120", particle.total_ticks()),
        ));
    }
    if !particle.speed.is_finite() || !(0.0..=2.0).contains(&particle.speed) {
        out.push(pissue(
            "numeric.particle_speed",
            "speed",
            "سرعت حرکت ذره باید بین ۰ تا ۲ باشه (مثل ۰٫۰۶).",
            format!("particle speed {} outside 0..=2", particle.speed),
        ));
    }
    match particle.emitter_kind {
        EmitterTargetKind::None => {
            if particle.emitter_target_uuid.is_some() {
                out.push(pissue(
                    "reference.particle_emitter",
                    "emitterTargetUuid",
                    "اتصال خالیه ولی یه هدف انتخاب شده؛ یا نوع اتصال رو انتخاب کن یا هدف رو بردار.",
                    "emitter kind none but target uuid set",
                ));
            }
        }
        kind => {
            let Some(target) = particle.emitter_target_uuid.as_deref() else {
                return out;
            };
            let Some(node) = project.nodes.get(target) else {
                out.push(pissue(
                    "reference.particle_emitter",
                    "emitterTargetUuid",
                    "هدف اتصال پیدا نشد؛ شاید حذف شده. یه هدف تازه انتخاب کن.",
                    format!("particle emitter target {target} missing"),
                ));
                return out;
            };
            let kind_ok = match kind {
                EmitterTargetKind::Block => matches!(node, Node::Block(_)),
                EmitterTargetKind::Item => matches!(node, Node::Item(_)),
                EmitterTargetKind::Mob => matches!(node, Node::Mob(_)),
                EmitterTargetKind::None => true,
            };
            if !kind_ok {
                out.push(pissue(
                    "reference.particle_emitter",
                    "emitterTargetUuid",
                    format!(
                        "این هدف {} نیست؛ برای اتصال «{}» باید یه {} از پروژه انتخاب کنی.",
                        kind.label_fa(),
                        kind.label_fa(),
                        kind.label_fa()
                    ),
                    format!("particle emitter kind {kind:?} mismatch for target"),
                ));
            }
        }
    }
    out
}

pub fn particle_frame_pixels(particle: &ParticleNode, frame: u8) -> Vec<u8> {
    let [r, g, b] = crate::effect::parse_hex_rgb(&particle.color);
    let count = particle.frame_count.max(1);
    let phase = if count <= 1 {
        0.0f32
    } else {
        frame as f32 / count as f32
    };
    let seed = particle
        .id
        .bytes()
        .fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let mut out = Vec::with_capacity(16 * 16 * 4);
    let angle = phase * std::f32::consts::TAU;
    let pulse = 0.72 + 0.28 * (angle * 2.0).cos();
    for y in 0..16u32 {
        for x in 0..16u32 {
            let dx = x as f32 - 7.5;
            let dy = y as f32 - 7.5;
            let rad = (dx * dx + dy * dy).sqrt();
            let theta = dy.atan2(dx) + angle;
            let star = (theta * 2.0).cos().abs().powf(3.0);
            let radius = 7.0 * pulse * (0.55 + 0.45 * star);
            if rad > radius || rad < 0.5 {
                out.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                let core = (1.0 - rad / radius).clamp(0.0, 1.0);
                let alpha = (120.0 + core * 135.0).clamp(0.0, 255.0) as u8;
                let light = (0.72 + 0.36 * core).clamp(0.0, 1.15);
                let jitter =
                    ((seed.wrapping_add(x * 17 + y * 29 + frame as u32 * 13)) % 5) as f32 / 80.0;
                let f = (light + jitter).clamp(0.2, 1.2);
                let ch = |c: u8| ((c as f32 * f).clamp(0.0, 255.0)) as u8;
                let mix = |c: u8| {
                    ch(c).saturating_add(
                        ((255u16.saturating_sub(c as u16)) as f32 * core * 0.4) as u8,
                    )
                };
                out.extend_from_slice(&[mix(r), mix(g), mix(b), alpha]);
            }
        }
    }
    out
}

pub fn particle_asset_json(particle: &ParticleNode, mod_id: &str) -> serde_json::Value {
    let path = crate::ir::registry_path(&particle.id).unwrap_or(&particle.id);
    let textures: Vec<String> = (0..particle.frame_count.max(1))
        .map(|i| format!("{mod_id}:{path}_{i}"))
        .collect();
    json!({ "textures": textures })
}

pub fn particle_preview(project: &ModProject, particle: &ParticleNode) -> ParticlePreview {
    let frames: Vec<Vec<u8>> = (0..particle.frame_count.max(1))
        .map(|i| particle_frame_pixels(particle, i))
        .collect();
    let emitter_label_fa = match particle.emitter_kind {
        EmitterTargetKind::None => "بدون اتصال به بلوک/آیتم/موجود".to_string(),
        kind => {
            let target = emitter_target_id(project, particle).unwrap_or_else(|| "—".to_string());
            format!("روی {} «{target}»", kind.label_fa())
        }
    };
    ParticlePreview {
        frames,
        size: 16,
        frame_count: particle.frame_count.max(1),
        frame_ticks: particle.frame_ticks.max(1),
        total_ticks: particle.total_ticks(),
        motion_label_fa: particle.motion.label_fa().to_string(),
        emitter_label_fa,
        emitter_valid: emitter_matches_kind(project, particle),
    }
}

pub fn particle_summary(project: &ModProject, particle: &ParticleNode) -> String {
    let motion = match particle.motion {
        ParticleMotion::Rise => "rise",
        ParticleMotion::Fall => "fall",
        ParticleMotion::Spiral => "spiral",
        ParticleMotion::Burst => "burst",
    };
    let emitter = match particle.emitter_kind {
        EmitterTargetKind::None => "none".to_string(),
        kind => format!(
            "{}:{}",
            match kind {
                EmitterTargetKind::Block => "block",
                EmitterTargetKind::Item => "item",
                EmitterTargetKind::Mob => "mob",
                EmitterTargetKind::None => "none",
            },
            emitter_target_id(project, particle).unwrap_or_else(|| "-".to_string())
        ),
    };
    format!(
        "{}|{}|color:{}|frames:{}@{}={}t|speed:{:.2}|emitter:{}",
        particle.id,
        motion,
        particle.color.trim(),
        particle.frame_count,
        particle.frame_ticks,
        particle.total_ticks(),
        particle.speed,
        emitter
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_and_timing_are_deterministic_and_valid() {
        let project = crate::fixture::particle_project();
        let p = project.particle_by_id("firecraft:ember_sparkle").unwrap();
        assert_eq!(p.total_ticks(), 16);
        assert_eq!(p.frame_at_age(0), 0);
        assert_eq!(p.frame_at_age(3), 0);
        assert_eq!(p.frame_at_age(4), 1);
        assert_eq!(p.frame_at_age(8), 2);
        assert_eq!(p.frame_at_age(12), 3);
        assert_eq!(p.frame_at_age(15), 3);
        assert_eq!(p.frame_at_age(16), 0);
        let a = particle_frame_pixels(p, 0);
        let b = particle_frame_pixels(p, 1);
        assert_eq!(a.len(), 16 * 16 * 4);
        assert_eq!(a, particle_frame_pixels(p, 0));
        assert_ne!(a, b);
        let preview = particle_preview(&project, p);
        assert_eq!(preview.frames.len(), 4);
        assert_eq!(preview.total_ticks, 16);
        assert!(preview.emitter_valid);
        assert!(preview.emitter_label_fa.contains("firecraft:ember_block"));
        let json = particle_asset_json(p, "firecraft");
        assert_eq!(json["textures"].as_array().unwrap().len(), 4);
        assert_eq!(json["textures"][0], "firecraft:ember_sparkle_0");
        assert!(particle_summary(&project, p)
            .contains("firecraft:ember_sparkle|rise|color:#ff8a3c|frames:4@4=16t|speed:0.06|emitter:block:firecraft:ember_block"));
    }

    #[test]
    fn particle_issues_catch_frames_timing_color_and_emitter_binding() {
        let project = crate::fixture::particle_project();
        let mut p = project
            .particle_by_id("firecraft:ember_sparkle")
            .unwrap()
            .clone();
        p.color = "orange".to_string();
        p.frame_count = 0;
        p.frame_ticks = 0;
        p.speed = 9.0;
        p.emitter_kind = EmitterTargetKind::Mob;
        p.emitter_target_uuid = Some(crate::fixture::fixed_block_uuid());
        let issues = particle_issues(&project, &p);
        let has =
            |code: &str, field: &str| issues.iter().any(|i| i.code == code && i.field == field);
        assert!(has("numeric.particle_color", "color"));
        assert!(has("numeric.particle_frames", "frameCount"));
        assert!(has("numeric.particle_frame_ticks", "frameTicks"));
        assert!(has("numeric.particle_speed", "speed"));
        assert!(has("reference.particle_emitter", "emitterTargetUuid"));
    }
}
