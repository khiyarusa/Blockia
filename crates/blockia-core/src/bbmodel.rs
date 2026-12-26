//! Blockbench `.bbmodel` interop (stage 14). Format-only compatibility:
//! no Blockbench code is vendored or linked (GPL-3.0 stays external).
//! Only the box-model subset Blockia can round-trip is imported; unsupported
//! parts are reported honestly instead of silently dropped.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BbVec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BbFace {
    pub uv: [f32; 4],
    pub texture: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BbFaces {
    pub north: BbFace,
    pub east: BbFace,
    pub south: BbFace,
    pub west: BbFace,
    pub up: BbFace,
    pub down: BbFace,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BbElement {
    pub name: String,
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub rotation: Option<[f32; 3]>,
    pub origin: Option<[f32; 3]>,
    pub faces: BbFaces,
    /// Bone/group name resolved from the `.bbmodel` outliner (empty when none).
    pub bone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BbBone {
    pub name: String,
    pub pivot: [f32; 3],
    pub parent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BbModel {
    pub name: String,
    pub resolution: [u32; 2],
    pub elements: Vec<BbElement>,
    pub bones: Vec<BbBone>,
    pub entity: bool,
    pub notes: Vec<String>,
}

/// Hard caps so hostile/large files cannot exhaust memory (docs/11).
pub const MAX_BBMODEL_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_ELEMENTS: usize = 256;

pub fn validate_element(el: &BbElement) -> Result<(), String> {
    for (i, _label) in ["from", "to"].iter().enumerate() {
        let coords = if i == 0 { &el.from } else { &el.to };
        for c in coords {
            if !c.is_finite() || *c < -16.0 || *c > 32.0 {
                return Err(format!(
                    "مختصات {} باید بین -۱۶ تا ۳۲ باشه (عنصر «{}»).",
                    if i == 0 { "شروع" } else { "پایان" },
                    el.name
                ));
            }
        }
    }
    for i in 0..3 {
        if el.from[i] > el.to[i] {
            return Err(format!(
                "عنصر «{}»: نقطهٔ شروع از پایان بزرگ‌تره؛ جعبه باید اندازهٔ مثبت داشته باشه.",
                el.name
            ));
        }
    }
    if let Some(rot) = el.rotation {
        for angle in rot {
            if !angle.is_finite() || !(-45.0..=45.0).contains(&angle) {
                return Err(format!(
                    "چرخش عنصر «{}» باید بین -۴۵ تا ۴۵ درجه باشه (مثل مدل‌های ماینکرفت).",
                    el.name
                ));
            }
        }
    }
    if el.rotation.is_some() && el.origin.is_none() {
        return Err(format!(
            "عنصر چرخیده «{}» نقطهٔ چرخش (origin) نداره.",
            el.name
        ));
    }
    for (face_name, f) in [
        ("north", &el.faces.north),
        ("east", &el.faces.east),
        ("south", &el.faces.south),
        ("west", &el.faces.west),
        ("up", &el.faces.up),
        ("down", &el.faces.down),
    ] {
        if f.uv.iter().any(|v| !v.is_finite() || *v < 0.0 || *v > 64.0) {
            return Err(format!(
                "UV ضلع {} عنصر «{}» باید بین ۰ تا ۶۴ باشه.",
                face_name, el.name
            ));
        }
    }
    Ok(())
}

fn walk_outliner(
    items: &[serde_json::Value],
    parent: Option<&str>,
    bones: &mut Vec<BbBone>,
    assign: &mut std::collections::BTreeMap<String, String>,
) {
    for item in items {
        if let Some(key) = item.as_str() {
            if let Some(p) = parent {
                assign.insert(key.to_string(), p.to_string());
            }
            continue;
        }
        let Some(obj) = item.as_object() else {
            continue;
        };
        let raw_name = obj
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("bone")
            .trim();
        let name = if raw_name.is_empty() {
            format!("bone_{}", bones.len() + 1)
        } else {
            raw_name.to_string()
        };
        let pivot = read_vec3(obj.get("origin")).unwrap_or([0.0, 0.0, 0.0]);
        bones.push(BbBone {
            name: name.clone(),
            pivot,
            parent: parent.map(str::to_string),
        });
        if let Some(children) = obj.get("children").and_then(|c| c.as_array()) {
            walk_outliner(children, Some(&name), bones, assign);
        }
    }
}

/// Import JSON text from Blockbench `.bbmodel` into the box-model IR subset.
pub fn import_bbmodel(text: &str) -> Result<BbModel, String> {
    if text.len() > MAX_BBMODEL_BYTES {
        return Err("فایل مدل خیلی بزرگه؛ حداکثر ۲ مگابایت قبول می‌شه.".to_string());
    }
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("فایل .bbmodel خوانده نشد: {e}"))?;
    let name = value
        .get("meta")
        .and_then(|m| m.get("model_identifier"))
        .and_then(|v| v.as_str())
        .unwrap_or("imported_model")
        .to_string();
    let mut resolution = [16u32, 16u32];
    if let Some(r) = value.get("resolution").and_then(|r| r.as_object()) {
        let w = r.get("width").and_then(|v| v.as_f64()).unwrap_or(16.0);
        let h = r.get("height").and_then(|v| v.as_f64()).unwrap_or(16.0);
        if (1.0..=128.0).contains(&w) && (1.0..=128.0).contains(&h) {
            resolution = [w.round() as u32, h.round() as u32];
        }
    }
    let mut notes = Vec::new();
    let elements_json = value
        .get("elements")
        .and_then(|e| e.as_array())
        .cloned()
        .unwrap_or_default();
    if elements_json.len() > MAX_ELEMENTS {
        return Err(format!(
            "مدل بیشتر از {MAX_ELEMENTS} جعبه داره؛ توی بلاکیا مدل‌ها ساده می‌مونن."
        ));
    }
    let model_format = value
        .get("meta")
        .and_then(|m| m.get("model_format"))
        .and_then(|v| v.as_str())
        .unwrap_or("java_block")
        .to_string();
    let mut bones = Vec::new();
    let mut bone_assign: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    if let Some(outliner) = value.get("outliner").and_then(|o| o.as_array()) {
        let flat: Vec<serde_json::Value> = outliner.clone();
        walk_outliner(&flat, None, &mut bones, &mut bone_assign);
    }
    let mut elements = Vec::new();
    for (idx, raw) in elements_json.iter().enumerate() {
        // Only cube elements are supported; meshes/locators are reported.
        if raw.get("type").and_then(|t| t.as_str()) == Some("mesh") {
            notes.push(format!(
                "مش شمارهٔ {} پشتیبانی نمی‌شه و نادیده گرفته شد؛ جعبه‌ها منتقل شدن.",
                idx + 1
            ));
            continue;
        }
        let from = read_vec3(raw.get("from")).unwrap_or([0.0; 3]);
        let to = read_vec3(raw.get("to")).unwrap_or([0.0; 3]);
        let rotation = read_vec3(raw.get("rotation"));
        let origin = read_vec3(raw.get("origin"));
        let name = raw
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("cube")
            .to_string();
        let faces = parse_faces(raw.get("faces"));
        let uuid = raw.get("uuid").and_then(|v| v.as_str());
        let bone = uuid
            .and_then(|u| bone_assign.get(u))
            .or_else(|| bone_assign.get(&name))
            .or_else(|| bone_assign.get(&format!("cube_{idx}")))
            .cloned()
            .unwrap_or_default();
        let el = BbElement {
            name,
            from,
            to,
            rotation,
            origin,
            faces,
            bone,
        };
        validate_element(&el)?;
        elements.push(el);
    }
    if !bones.is_empty() {
        notes.push(format!(
            "{} استخوان/گروه از فایل خونده شد و جعبه‌ها بهشون وصل شدن.",
            bones.len()
        ));
    }
    let entity = model_format.to_lowercase().contains("entity") || !bones.is_empty();
    Ok(BbModel {
        name,
        resolution,
        elements,
        bones,
        entity,
        notes,
    })
}

fn read_vec3(value: Option<&serde_json::Value>) -> Option<[f32; 3]> {
    let arr = value?.as_array()?;
    if arr.len() < 3 {
        return None;
    }
    Some([
        arr[0].as_f64()? as f32,
        arr[1].as_f64()? as f32,
        arr[2].as_f64()? as f32,
    ])
}

fn parse_faces(value: Option<&serde_json::Value>) -> BbFaces {
    let mut out: [BbFace; 6] = std::array::from_fn(|_| BbFace {
        uv: [0.0, 0.0, 4.0, 4.0],
        texture: None,
    });
    let Some(map) = value.and_then(|v| v.as_object()) else {
        return BbFaces {
            north: out[0].clone(),
            east: out[1].clone(),
            south: out[2].clone(),
            west: out[3].clone(),
            up: out[4].clone(),
            down: out[5].clone(),
        };
    };
    let order = ["north", "east", "south", "west", "up", "down"];
    for (i, key) in order.iter().enumerate() {
        if let Some(face) = map.get(*key) {
            if let Some(uv) = face.get("uv").and_then(|v| v.as_array()) {
                if uv.len() >= 4 {
                    let vals: Vec<f32> = uv
                        .iter()
                        .take(4)
                        .map(|v| v.as_f64().unwrap_or(0.0) as f32)
                        .collect();
                    out[i].uv = [vals[0], vals[1], vals[2], vals[3]];
                }
            }
            out[i].texture = face
                .get("texture")
                .and_then(|v| v.as_u64())
                .map(|v| v as usize);
        }
    }
    BbFaces {
        north: out[0].clone(),
        east: out[1].clone(),
        south: out[2].clone(),
        west: out[3].clone(),
        up: out[4].clone(),
        down: out[5].clone(),
    }
}

/// Export the IR box-model subset back to `.bbmodel` JSON (deterministic).
pub fn export_bbmodel(model: &BbModel) -> Result<String, String> {
    if model.elements.len() > MAX_ELEMENTS {
        return Err("تعداد جعبه‌ها از سقف بلاکیا بیشتره.".to_string());
    }
    for el in &model.elements {
        validate_element(el)?;
    }
    let elements: Vec<serde_json::Value> = model
        .elements
        .iter()
        .map(|el| {
            let face = |f: &BbFace| {
                serde_json::json!({
                    "uv": f.uv,
                    "texture": f.texture
                })
            };
            let mut obj = serde_json::json!({
                "name": el.name,
                "type": "cube",
                "from": el.from,
                "to": el.to,
                "faces": {
                    "north": face(&el.faces.north),
                    "east": face(&el.faces.east),
                    "south": face(&el.faces.south),
                    "west": face(&el.faces.west),
                    "up": face(&el.faces.up),
                    "down": face(&el.faces.down)
                }
            });
            if let Some(rot) = el.rotation {
                obj["rotation"] = serde_json::json!(rot);
            }
            if let Some(origin) = el.origin {
                obj["origin"] = serde_json::json!(origin);
            }
            obj
        })
        .collect();
    let outliner: Vec<serde_json::Value> = if model.bones.is_empty() {
        model
            .elements
            .iter()
            .map(|el| serde_json::json!(el.name))
            .collect()
    } else {
        fn bone_groups(model: &BbModel, parent: Option<&str>) -> Vec<serde_json::Value> {
            let mut out = Vec::new();
            for bone in &model.bones {
                if bone.parent.as_deref() != parent {
                    continue;
                }
                let mut children: Vec<serde_json::Value> = model
                    .elements
                    .iter()
                    .filter(|el| el.bone == bone.name)
                    .map(|el| serde_json::json!(el.name))
                    .collect();
                children.extend(bone_groups(model, Some(&bone.name)));
                out.push(serde_json::json!({
                    "name": bone.name,
                    "origin": bone.pivot,
                    "children": children
                }));
            }
            out
        }
        bone_groups(model, None)
    };
    let value = serde_json::json!({
        "meta": {
            "format_version": "4.10",
            "model_format": if model.entity { "modded_entity" } else { "java_block" },
            "model_identifier": model.name
        },
        "name": model.name,
        "resolution": {
            "width": model.resolution[0],
            "height": model.resolution[1]
        },
        "elements": elements,
        "outliner": outliner
    });
    let mut text = serde_json::to_string_pretty(&value)
        .map_err(|e| format!("نوشتن فایل .bbmodel نشد: {e}"))?;
    text.push('\n');
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../../fixtures/sample.bbmodel");

    #[test]
    fn sample_bbmodel_round_trips_through_canonical_model() {
        let imported = import_bbmodel(SAMPLE).expect("import sample");
        assert_eq!(imported.resolution, [16, 16]);
        assert_eq!(imported.elements.len(), 2);
        assert_eq!(imported.elements[0].name, "body");
        assert_eq!(imported.elements[0].faces.north.uv, [0.0, 0.0, 8.0, 8.0]);
        let exported = export_bbmodel(&imported).expect("export");
        let reimported = import_bbmodel(&exported).expect("reimport");
        assert_eq!(imported, reimported);
        let exported_again = export_bbmodel(&reimported).expect("export twice");
        assert_eq!(exported, exported_again);
    }

    #[test]
    fn invalid_bounds_and_rotations_are_rejected_in_persian() {
        let mut model = import_bbmodel(SAMPLE).unwrap();
        model.elements[0].to = [99.0, 8.0, 8.0];
        let err = export_bbmodel(&model).unwrap_err();
        assert!(err.contains("مختصات"));
        model.elements[0].to = [4.0, 8.0, 8.0];
        model.elements[0].from = [8.0, 0.0, 0.0];
        let err = export_bbmodel(&model).unwrap_err();
        assert!(err.contains("بزرگ‌تر"));
        model.elements[0].from = [0.0, 0.0, 0.0];
        model.elements[0].rotation = Some([70.0, 0.0, 0.0]);
        model.elements[0].origin = Some([4.0, 4.0, 4.0]);
        let err = export_bbmodel(&model).unwrap_err();
        assert!(err.contains("چرخش"));
    }

    #[test]
    fn sample_entity_bbmodel_imports_bones_resolution_and_round_trips() {
        const ENTITY: &str = include_str!("../../../fixtures/sample-entity.bbmodel");
        let imported = import_bbmodel(ENTITY).expect("import entity sample");
        assert_eq!(imported.resolution, [64, 32]);
        assert!(imported.entity);
        assert_eq!(imported.bones.len(), 3);
        assert_eq!(imported.bones[0].name, "head");
        assert_eq!(imported.bones[0].pivot, [0.0, 24.0, 0.0]);
        assert_eq!(imported.elements.len(), 3);
        assert_eq!(imported.elements[0].bone, "head");
        assert_eq!(imported.elements[1].bone, "body");
        assert_eq!(imported.elements[2].bone, "legs");
        let exported = export_bbmodel(&imported).expect("export entity");
        let reimported = import_bbmodel(&exported).expect("reimport entity");
        assert_eq!(imported, reimported);
        assert_eq!(export_bbmodel(&reimported).unwrap(), exported);
    }

    #[test]
    fn unsupported_mesh_is_reported_not_silently_dropped() {
        let text = r#"{"meta":{"model_identifier":"mix"},"elements":[
            {"name":"cube","type":"cube","from":[0,0,0],"to":[4,4,4],"faces":{}},
            {"name":"mesh1","type":"mesh","from":[0,0,0],"to":[4,4,4],"faces":{}}
        ]}"#;
        let model = import_bbmodel(text).unwrap();
        assert_eq!(model.elements.len(), 1);
        assert!(model.notes.iter().any(|n| n.contains("مش")));
    }
}
