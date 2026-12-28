//! Stage 34 fluids: validation, deterministic animated still/flow pixel
//! strips, bucket texture, preview data and 26.4.1 client/server bindings.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::{FluidNode, ModProject};

fn valid_id(value: &str) -> bool {
    crate::ir::validate_registry_id(value.trim()).is_ok()
}

pub const MIN_VISCOSITY: u8 = 1;
pub const MAX_VISCOSITY: u8 = 10;
pub const MIN_FRAMES: u8 = 2;
pub const MAX_FRAMES: u8 = 16;
pub const MIN_FRAME_TICKS: u8 = 1;
pub const MAX_FRAME_TICKS: u8 = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FluidIssue {
    pub severity: &'static str,
    pub code: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

fn fissue(
    code: &'static str,
    field: &str,
    message_fa: impl Into<String>,
    technical: String,
) -> FluidIssue {
    FluidIssue {
        severity: "error",
        code,
        field: field.to_string(),
        message_fa: message_fa.into(),
        technical,
    }
}

fn fwarning(
    code: &'static str,
    field: &str,
    message_fa: impl Into<String>,
    technical: String,
) -> FluidIssue {
    FluidIssue {
        severity: "warning",
        code,
        field: field.to_string(),
        message_fa: message_fa.into(),
        technical,
    }
}

pub fn default_bucket_item(id: &str) -> String {
    let ns = id.split(':').next().unwrap_or("mod");
    let path = crate::ir::registry_path(id).unwrap_or(id);
    let base = path.strip_suffix("_fluid").unwrap_or(path);
    format!("{ns}:{base}_bucket")
}

pub fn default_fluid(uuid: String, id: String, name_fa: String, name_en: String) -> FluidNode {
    let bucket_item = default_bucket_item(&id);
    FluidNode {
        uuid,
        id,
        name_fa,
        name_en,
        color: "#3aa6e0".to_string(),
        viscosity: 4,
        frames: 8,
        frame_ticks: 2,
        bucket_item,
        block_form: true,
    }
}

/// Ticks between flow updates: 2..=20 (water is 5, lava is 30).
pub fn flow_delay_ticks(viscosity: u8) -> u8 {
    viscosity
        .clamp(MIN_VISCOSITY, MAX_VISCOSITY)
        .saturating_mul(2)
}

/// How many fluid levels are lost per block spread: 1 for thin fluids, 2 for thick ones.
pub fn flow_drop_off(viscosity: u8) -> u8 {
    if viscosity <= 5 { 1 } else { 2 }
}

/// How far the fluid searches for a drop/hole when flowing: 4, 3 or 2 blocks.
pub fn flow_slope_find_distance(viscosity: u8) -> u8 {
    if viscosity <= 3 {
        4
    } else if viscosity <= 6 {
        3
    } else {
        2
    }
}

/// Entity drag applied by Fluid.Properties.drag: 0.95 (thin) down to 0.50 (thick).
pub fn fluid_drag(viscosity: u8) -> f32 {
    (1.0 - viscosity.clamp(MIN_VISCOSITY, MAX_VISCOSITY) as f32 * 0.05).clamp(0.5, 0.95)
}

pub fn fluid_issues(project: &ModProject, fluid: &FluidNode) -> Vec<FluidIssue> {
    let mut out = Vec::new();
    if fluid.name_fa.trim().is_empty() && fluid.name_en.trim().is_empty() {
        out.push(fissue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای مایع بنویس.",
            "fluid name fa/en both empty".to_string(),
        ));
    }
    if !valid_id(&fluid.id) {
        out.push(fissue(
            "fluid.bad_id",
            "id",
            "شناسهٔ مایع باید شبیه «اسم‌مود:اسم_مایع» باشه.",
            format!("invalid fluid id {:?}", fluid.id),
        ));
    } else if project.block_by_id(&fluid.id).is_some()
        || project.item_by_id(&fluid.id).is_some()
        || project.machine_by_id(&fluid.id).is_some()
        || project.crop_by_id(&fluid.id).is_some()
    {
        out.push(fissue(
            "fluid.id_conflict",
            "id",
            format!(
                "شناسهٔ «{}» از قبل برای یه بلوک، آیتم، ماشین یا گیاه استفاده شده؛ یه اسم دیگه انتخاب کن.",
                fluid.id
            ),
            format!("fluid id {} conflicts with existing node", fluid.id),
        ));
    }
    if !(MIN_VISCOSITY..=MAX_VISCOSITY).contains(&fluid.viscosity) {
        out.push(fissue(
            "numeric.fluid_viscosity",
            "viscosity",
            "ویسکوزیته باید بین ۱ تا ۱۰ باشه؛ عدد بیشتر یعنی پخش آروم‌تر و کشش بیشتر.",
            format!("fluid viscosity {} outside 1..=10", fluid.viscosity),
        ));
    }
    if !(MIN_FRAMES..=MAX_FRAMES).contains(&fluid.frames) {
        out.push(fissue(
            "numeric.fluid_frames",
            "frames",
            "تعداد فریم‌های انیمیشن باید بین ۲ تا ۱۶ فریم باشه.",
            format!("fluid frames {} outside 2..=16", fluid.frames),
        ));
    }
    if !(MIN_FRAME_TICKS..=MAX_FRAME_TICKS).contains(&fluid.frame_ticks) {
        out.push(fissue(
            "numeric.fluid_frame_ticks",
            "frameTicks",
            "مدت هر فریم باید بین ۱ تا ۱۰ تیک باشه.",
            format!("fluid frame_ticks {} outside 1..=10", fluid.frame_ticks),
        ));
    }
    if !crate::effect::valid_hex_color(&fluid.color) {
        out.push(fissue(
            "numeric.fluid_color",
            "color",
            "رنگ مایع باید شبیه #3aa6e0 باشه (هفت رقم: # و شش رقم hex).",
            format!("invalid fluid color {:?}", fluid.color),
        ));
    }
    if !valid_id(&fluid.bucket_item) {
        out.push(fissue(
            "fluid.bucket_item",
            "bucketItem",
            "شناسهٔ سطل باید شناسهٔ درستی شبیه firecraft:ember_bucket باشه.",
            format!("invalid bucket item id {:?}", fluid.bucket_item),
        ));
    } else {
        let ns = crate::ir::registry_namespace(&fluid.bucket_item).unwrap_or("");
        if ns != project.meta.mod_id {
            out.push(fissue(
                "fluid.bucket_item",
                "bucketItem",
                format!(
                    "شناسهٔ سطل باید با اسم مود تو شروع بشه: «{}:…».",
                    project.meta.mod_id
                ),
                format!(
                    "bucket namespace {ns:?} != mod id {:?}",
                    project.meta.mod_id
                ),
            ));
        }
        if fluid.bucket_item == fluid.id {
            out.push(fissue(
                "fluid.bucket_conflict",
                "bucketItem",
                "شناسهٔ سطل نباید با شناسهٔ خود مایع یکی باشه.",
                "bucket item equals fluid id".to_string(),
            ));
        } else if project.item_by_id(&fluid.bucket_item).is_some()
            || project.block_by_id(&fluid.bucket_item).is_some()
            || project.machine_by_id(&fluid.bucket_item).is_some()
            || project.crop_by_id(&fluid.bucket_item).is_some()
            || project
                .crops()
                .into_iter()
                .any(|c| c.seed_item == fluid.bucket_item)
            || project
                .fluids()
                .into_iter()
                .any(|f| f.uuid != fluid.uuid && f.bucket_item == fluid.bucket_item)
        {
            out.push(fissue(
                "fluid.bucket_conflict",
                "bucketItem",
                format!(
                    "آیتمی با شناسهٔ «{}» از قبل وجود داره؛ یه اسم دیگه برای سطل انتخاب کن.",
                    fluid.bucket_item
                ),
                format!(
                    "bucket item {} conflicts with existing id",
                    fluid.bucket_item
                ),
            ));
        }
    }
    if !fluid.block_form {
        out.push(fwarning(
            "fluid.block_form_off",
            "blockForm",
            "حالت بلوک خاموشه؛ مایع توی ثبت بازی هست ولی توی دنیا گذاشته نمی‌شه و سطل هم جایی برای ریختن نداره.",
            "fluid block_form disabled".to_string(),
        ));
    }
    out
}

fn shade_rgb(color: [u8; 3], factor: f32) -> [u8; 3] {
    [
        ((color[0] as f32) * factor).clamp(0.0, 255.0) as u8,
        ((color[1] as f32) * factor).clamp(0.0, 255.0) as u8,
        ((color[2] as f32) * factor).clamp(0.0, 255.0) as u8,
    ]
}

fn mix_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 * (1.0 - t) + b[0] as f32 * t) as u8,
        (a[1] as f32 * (1.0 - t) + b[1] as f32 * t) as u8,
        (a[2] as f32 * (1.0 - t) + b[2] as f32 * t) as u8,
    ]
}

/// Original 16x16 RGBA still frame; frames form the vertical animated strip.
pub fn fluid_still_frame(fluid: &FluidNode, frame: u8) -> Vec<u8> {
    let base = crate::effect::parse_hex_rgb(&fluid.color);
    let light = mix_rgb(base, [255, 255, 255], 0.42);
    let dark = shade_rgb(base, 0.62);
    let count = fluid.frames.max(1) as f32;
    let phase = (frame as f32 / count) * std::f32::consts::TAU;
    let mut px = Vec::with_capacity(16 * 16 * 4);
    for y in 0..16u32 {
        for x in 0..16u32 {
            let ripple = ((x as f32 * 0.55 + y as f32 * 0.32 + phase).sin() + 1.0) * 0.5;
            let cross = ((x as f32 * 0.24 - y as f32 * 0.61 - phase * 1.3).cos() + 1.0) * 0.5;
            let wave = (ripple * 0.68 + cross * 0.32).clamp(0.0, 1.0);
            let mut rgb = if wave > 0.48 {
                mix_rgb(base, light, (wave - 0.48) * 1.7)
            } else {
                mix_rgb(dark, base, wave * 2.08)
            };
            if wave > 0.86 {
                rgb = mix_rgb(rgb, [235, 250, 255], 0.45);
            }
            let alpha = (190.0 + wave * 55.0).clamp(160.0, 245.0) as u8;
            px.extend_from_slice(&[rgb[0], rgb[1], rgb[2], alpha]);
        }
    }
    px
}

/// Original 32x32 RGBA flowing frame; frames form a 32 x 32*frames strip.
pub fn fluid_flow_frame(fluid: &FluidNode, frame: u8) -> Vec<u8> {
    let base = crate::effect::parse_hex_rgb(&fluid.color);
    let light = mix_rgb(base, [255, 255, 255], 0.5);
    let dark = shade_rgb(base, 0.58);
    let count = fluid.frames.max(1) as f32;
    let phase = (frame as f32 / count) * std::f32::consts::TAU;
    let mut px = Vec::with_capacity(32 * 32 * 4);
    for y in 0..32u32 {
        for x in 0..32u32 {
            let flow = ((x as f32 * 0.5 - phase + (y as f32 * 0.22).sin() * 1.8).sin() + 1.0) * 0.5;
            let stripe =
                ((y as f32 * 0.75 + (x as f32 * 0.15).cos() * 1.2 + phase * 0.6).sin() + 1.0) * 0.5;
            let wave = (flow * 0.72 + stripe * 0.28).clamp(0.0, 1.0);
            let mut rgb = if wave > 0.5 {
                mix_rgb(base, light, (wave - 0.5) * 1.6)
            } else {
                mix_rgb(dark, base, wave * 2.0)
            };
            if flow > 0.88 && y % 4 < 2 {
                rgb = mix_rgb(rgb, [240, 252, 255], 0.42);
            }
            let alpha = (178.0 + wave * 62.0).clamp(150.0, 240.0) as u8;
            px.extend_from_slice(&[rgb[0], rgb[1], rgb[2], alpha]);
        }
    }
    px
}

/// Original 16x16 bucket icon: simple metal bucket rim + colored liquid band.
pub fn bucket_texture_pixels(fluid: &FluidNode) -> Vec<u8> {
    let fluid_rgb = crate::effect::parse_hex_rgb(&fluid.color);
    let metal = [168u8, 178u8, 192u8];
    let metal_dark = [92u8, 102u8, 116u8];
    let metal_light = [224u8, 232u8, 240u8];
    let mut px = vec![0u8; 16 * 16 * 4];
    let set = |px: &mut Vec<u8>, x: usize, y: usize, rgb: [u8; 3], a: u8| {
        let i = (y * 16 + x) * 4;
        px[i] = rgb[0];
        px[i + 1] = rgb[1];
        px[i + 2] = rgb[2];
        px[i + 3] = a;
    };
    // Handle arc.
    for x in 4..12usize {
        set(&mut px, x, 2, metal_light, 255);
        if x > 4 && x < 11 {
            set(&mut px, x, 3, metal_dark, 255);
        }
    }
    set(&mut px, 3, 3, metal, 255);
    set(&mut px, 12, 3, metal, 255);
    // Bucket body rows 4..14.
    for y in 4..15usize {
        let inset = if y == 4 {
            3
        } else if y <= 11 {
            2
        } else if y == 12 {
            3
        } else if y == 13 {
            4
        } else {
            5
        };
        for x in inset..(16 - inset) {
            let rgb = if y == 4 || y == 14 || x == inset || x == 15 - inset {
                metal_dark
            } else if y <= 8 {
                let ripple = ((x + y) % 3) as f32 / 3.0;
                mix_rgb(fluid_rgb, [255, 255, 255], 0.1 + ripple * 0.25)
            } else {
                if (x + y) % 5 == 0 { metal_light } else { metal }
            };
            set(&mut px, x, y, rgb, 255);
        }
    }
    // Highlights on the metal.
    set(&mut px, 4, 5, metal_light, 255);
    set(&mut px, 5, 6, metal_light, 255);
    set(&mut px, 4, 10, metal_light, 255);
    px
}

pub fn fluid_summary(fluid: &FluidNode) -> String {
    format!(
        "{}|color:{}|viscosity:{}|frames:{}|ticks:{}|bucket:{}|block:{}|delay:{}|dropoff:{}|slope:{}",
        fluid.id,
        fluid.color,
        fluid.viscosity,
        fluid.frames,
        fluid.frame_ticks,
        fluid.bucket_item,
        fluid.block_form,
        flow_delay_ticks(fluid.viscosity),
        flow_drop_off(fluid.viscosity),
        flow_slope_find_distance(fluid.viscosity)
    )
}

pub fn fluid_still_texture_path(fluid: &FluidNode) -> String {
    let path = crate::ir::registry_path(&fluid.id).unwrap_or(&fluid.id);
    let ns = fluid.id.split(':').next().unwrap_or("mod");
    format!("assets/{ns}/textures/block/{path}_still.png")
}

pub fn fluid_flow_texture_path(fluid: &FluidNode) -> String {
    let path = crate::ir::registry_path(&fluid.id).unwrap_or(&fluid.id);
    let ns = fluid.id.split(':').next().unwrap_or("mod");
    format!("assets/{ns}/textures/block/{path}_flow.png")
}

pub fn fluid_mcmeta_json(fluid: &FluidNode) -> serde_json::Value {
    serde_json::json!({
        "animation": {
            "frametime": fluid.frame_ticks,
            "interpolate": false
        }
    })
}

pub fn fluid_blockstate_json(fluid: &FluidNode) -> serde_json::Value {
    let mod_id = fluid.id.split(':').next().unwrap_or("mod");
    let path = crate::ir::registry_path(&fluid.id).unwrap_or(&fluid.id);
    let mut variants = serde_json::Map::new();
    for level in 0..=15 {
        variants.insert(
            format!("level={level}"),
            serde_json::json!({ "model": format!("{mod_id}:block/{path}") }),
        );
    }
    serde_json::json!({ "variants": variants })
}

pub fn fluid_block_model_json(fluid: &FluidNode) -> serde_json::Value {
    let mod_id = fluid.id.split(':').next().unwrap_or("mod");
    let path = crate::ir::registry_path(&fluid.id).unwrap_or(&fluid.id);
    serde_json::json!({
        "parent": "minecraft:block/cube_all",
        "textures": { "all": format!("{mod_id}:block/{path}_still") }
    })
}

pub fn bucket_model_json(fluid: &FluidNode) -> serde_json::Value {
    let mod_id = fluid.bucket_item.split(':').next().unwrap_or("mod");
    let path = crate::ir::registry_path(&fluid.bucket_item).unwrap_or(&fluid.bucket_item);
    serde_json::json!({
        "parent": "minecraft:item/generated",
        "textures": { "layer0": format!("{mod_id}:item/{path}") }
    })
}

pub fn bucket_item_path(fluid: &FluidNode) -> String {
    crate::ir::registry_path(&fluid.bucket_item)
        .unwrap_or(&fluid.bucket_item)
        .to_string()
}

pub fn valid_fluid_bucket_id(project: &ModProject, fluid: &FluidNode) -> bool {
    if !valid_id(&fluid.bucket_item) {
        return false;
    }
    if crate::ir::registry_namespace(&fluid.bucket_item) != Some(project.meta.mod_id.as_str()) {
        return false;
    }
    fluid.bucket_item != fluid.id
        && project.item_by_id(&fluid.bucket_item).is_none()
        && project.block_by_id(&fluid.bucket_item).is_none()
        && project.machine_by_id(&fluid.bucket_item).is_none()
        && project.crop_by_id(&fluid.bucket_item).is_none()
        && !project
            .crops()
            .into_iter()
            .any(|c| c.seed_item == fluid.bucket_item)
        && !project
            .fluids()
            .into_iter()
            .any(|f| f.uuid != fluid.uuid && f.bucket_item == fluid.bucket_item)
}

pub fn fluid_limits_fa() -> Vec<String> {
    vec![
        "مایع با موتور پخش خود بازی (FlowingFluid) جاری می‌شه؛ فیزیک و فشار سیال دلخواه توی این مرحله نیست.".to_string(),
        "فقط حالت منبع و پخش معمولی ساخته می‌شه؛ ساخت منبع بی‌نهایت خاموشه و دو مایع سفارشی با هم قاطی نمی‌شن.".to_string(),
        "شنا کردن، غرق شدن و برخورد با آب/گدازه به تگ‌های خود بازی وابسته‌ست؛ این مایع تگ minecraft:water رو عوض نمی‌کنه.".to_string(),
        "ویسکوزیته فقط چهار عدد موتور رو عوض می‌کنه: تأخیر پخش، افت پخش، فاصلهٔ جست‌وجوی شیب و کشش موجودات.".to_string(),
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct FluidPreview {
    pub frames: u8,
    pub frame_ticks: u8,
    pub still_frames: Vec<Vec<u8>>,
    pub flow_frames: Vec<Vec<u8>>,
    pub bucket_pixels: Vec<u8>,
    pub color: String,
    pub viscosity_label_fa: String,
    pub flow_label_fa: String,
    pub bucket_label_fa: String,
    pub block_label_fa: String,
    pub animation_label_fa: String,
    pub limits_fa: Vec<String>,
    pub still_texture_path: String,
    pub flow_texture_path: String,
    pub mcmeta_json: String,
    pub summary: String,
}

pub fn fluid_preview(fluid: &FluidNode) -> FluidPreview {
    let frames = fluid.frames.max(1);
    let still_frames = (0..frames)
        .map(|frame| fluid_still_frame(fluid, frame))
        .collect();
    let flow_frames = (0..frames)
        .map(|frame| fluid_flow_frame(fluid, frame))
        .collect();
    FluidPreview {
        frames,
        frame_ticks: fluid.frame_ticks,
        still_frames,
        flow_frames,
        bucket_pixels: bucket_texture_pixels(fluid),
        color: fluid.color.clone(),
        viscosity_label_fa: format!(
            "ویسکوزیته {} از ۱۰ (تأخیر پخش {} تیک)",
            fluid.viscosity,
            flow_delay_ticks(fluid.viscosity)
        ),
        flow_label_fa: format!(
            "افت پخش {}، فاصلهٔ جست‌وجوی شیب {} بلوک، کشش موجودات {:.2}",
            flow_drop_off(fluid.viscosity),
            flow_slope_find_distance(fluid.viscosity),
            fluid_drag(fluid.viscosity)
        ),
        bucket_label_fa: format!("سطل: {}", fluid.bucket_item),
        block_label_fa: if fluid.block_form {
            format!("بلوک مایع: {} (سطح ۰ تا ۱۵)", fluid.id)
        } else {
            "حالت بلوک خاموشه؛ مایع توی دنیا گذاشته نمی‌شه".to_string()
        },
        animation_label_fa: format!("{} فریم انیمیشن، هر فریم {} تیک", frames, fluid.frame_ticks),
        limits_fa: fluid_limits_fa(),
        still_texture_path: fluid_still_texture_path(fluid),
        flow_texture_path: fluid_flow_texture_path(fluid),
        mcmeta_json: serde_json::to_string_pretty(&fluid_mcmeta_json(fluid)).unwrap_or_default(),
        summary: fluid_summary(fluid),
    }
}

/// Candidate bucket ids suggested for a new fluid id.
pub fn suggest_bucket_id(id: &str) -> String {
    default_bucket_item(id)
}

/// Returns true when the fluid could be used by a vanilla bucket item safely.
pub fn fluid_has_bucket(project: &ModProject, fluid: &FluidNode) -> bool {
    valid_fluid_bucket_id(project, fluid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fluid_fixture_is_clean_and_preview_animates() {
        let project = crate::fixture::fluid_project();
        let fluid = project
            .fluid_by_id("firecraft:ember_fluid")
            .expect("fluid fixture");
        let issues = fluid_issues(&project, fluid);
        assert!(
            issues.is_empty(),
            "fluid issues: {:?}",
            issues
                .iter()
                .map(|i| (i.code, i.field.clone(), i.message_fa.clone()))
                .collect::<Vec<_>>()
        );
        assert_eq!(fluid.viscosity, 4);
        assert_eq!(flow_delay_ticks(fluid.viscosity), 8);
        assert_eq!(flow_drop_off(fluid.viscosity), 1);
        assert_eq!(flow_slope_find_distance(fluid.viscosity), 3);
        assert!((fluid_drag(fluid.viscosity) - 0.80).abs() < 0.001);
        let preview = fluid_preview(fluid);
        assert_eq!(preview.still_frames.len(), 8);
        assert_eq!(preview.flow_frames.len(), 8);
        assert!(preview.still_frames.iter().all(|f| f.len() == 16 * 16 * 4));
        assert!(preview.flow_frames.iter().all(|f| f.len() == 32 * 32 * 4));
        assert_ne!(preview.still_frames[0], preview.still_frames[1]);
        assert_ne!(preview.flow_frames[0], preview.flow_frames[1]);
        assert_eq!(preview.bucket_pixels.len(), 16 * 16 * 4);
        assert!(
            preview
                .still_texture_path
                .ends_with("ember_fluid_still.png")
        );
        assert!(preview.flow_texture_path.ends_with("ember_fluid_flow.png"));
        assert!(preview.mcmeta_json.contains("\"frametime\": 2"));
        assert!(preview.summary.contains(
            "firecraft:ember_fluid|color:#3aa6e0|viscosity:4|frames:8|ticks:2|bucket:firecraft:ember_bucket|block:true|delay:8|dropoff:1|slope:3"
        ));
        assert!(preview.limits_fa.iter().any(|l| l.contains("FlowingFluid")));
    }

    #[test]
    fn fluid_issues_catch_ranges_colors_and_bucket_conflicts() {
        let project = crate::fixture::fluid_project();
        let mut fluid = project
            .fluid_by_id("firecraft:ember_fluid")
            .unwrap()
            .clone();
        fluid.id = "firecraft:ember_block".to_string();
        fluid.viscosity = 0;
        fluid.frames = 1;
        fluid.frame_ticks = 20;
        fluid.color = "blue".to_string();
        fluid.bucket_item = "firecraft:ember_shard".to_string();
        let issues = fluid_issues(&project, &fluid);
        let has =
            |code: &str, field: &str| issues.iter().any(|i| i.code == code && i.field == field);
        assert!(has("fluid.id_conflict", "id"));
        assert!(has("numeric.fluid_viscosity", "viscosity"));
        assert!(has("numeric.fluid_frames", "frames"));
        assert!(has("numeric.fluid_frame_ticks", "frameTicks"));
        assert!(has("numeric.fluid_color", "color"));
        assert!(has("fluid.bucket_conflict", "bucketItem"));
        fluid.id = "firecraft:ember_fluid".to_string();
        fluid.bucket_item = "other:bucket".to_string();
        let issues = fluid_issues(&project, &fluid);
        assert!(
            issues
                .iter()
                .any(|i| i.code == "fluid.bucket_item" && i.field == "bucketItem")
        );
        fluid.bucket_item = "firecraft:ember_bucket".to_string();
        fluid.block_form = false;
        let issues = fluid_issues(&project, &fluid);
        assert!(
            issues
                .iter()
                .any(|i| i.code == "fluid.block_form_off" && i.severity == "warning")
        );
    }
}
