//! Block family generator (stage 14): one base block expands into nine
//! schema-valid variants with shared look, correct shapes and blockstate props.

use std::collections::BTreeMap;

use crate::ir::{BlockNode, BlockShape};

pub struct VariantSpec {
    pub key: &'static str,
    pub suffix: &'static str,
    pub shape: BlockShape,
    pub label_fa: &'static str,
    pub label_en: &'static str,
    pub props: &'static [(&'static str, &'static str)],
}

pub const FAMILY_VARIANTS: [VariantSpec; 9] = [
    VariantSpec {
        key: "stairs",
        suffix: "stairs",
        shape: BlockShape::Stair,
        label_fa: "پله",
        label_en: "Stairs",
        props: &[
            ("facing", "north"),
            ("half", "bottom"),
            ("shape", "straight"),
            ("waterlogged", "false"),
        ],
    },
    VariantSpec {
        key: "slab",
        suffix: "slab",
        shape: BlockShape::Slab,
        label_fa: "نیم‌بلوک",
        label_en: "Slab",
        props: &[("type", "bottom"), ("waterlogged", "false")],
    },
    VariantSpec {
        key: "wall",
        suffix: "wall",
        shape: BlockShape::Wall,
        label_fa: "دیوار",
        label_en: "Wall",
        props: &[
            ("up", "true"),
            ("north", "none"),
            ("east", "none"),
            ("south", "none"),
            ("west", "none"),
            ("waterlogged", "false"),
        ],
    },
    VariantSpec {
        key: "fence",
        suffix: "fence",
        shape: BlockShape::Fence,
        label_fa: "نرده",
        label_en: "Fence",
        props: &[
            ("north", "false"),
            ("east", "false"),
            ("south", "false"),
            ("west", "false"),
            ("waterlogged", "false"),
        ],
    },
    VariantSpec {
        key: "fence_gate",
        suffix: "fence_gate",
        shape: BlockShape::FenceGate,
        label_fa: "دروازهٔ نرده",
        label_en: "Fence Gate",
        props: &[
            ("facing", "north"),
            ("in_wall", "false"),
            ("open", "false"),
            ("powered", "false"),
        ],
    },
    VariantSpec {
        key: "door",
        suffix: "door",
        shape: BlockShape::Door,
        label_fa: "در",
        label_en: "Door",
        props: &[
            ("facing", "north"),
            ("half", "lower"),
            ("hinge", "left"),
            ("open", "false"),
            ("powered", "false"),
        ],
    },
    VariantSpec {
        key: "trapdoor",
        suffix: "trapdoor",
        shape: BlockShape::Trapdoor,
        label_fa: "دریچه",
        label_en: "Trapdoor",
        props: &[
            ("facing", "north"),
            ("half", "bottom"),
            ("open", "false"),
            ("powered", "false"),
            ("waterlogged", "false"),
        ],
    },
    VariantSpec {
        key: "button",
        suffix: "button",
        shape: BlockShape::Button,
        label_fa: "دکمه",
        label_en: "Button",
        props: &[("face", "floor"), ("facing", "north"), ("powered", "false")],
    },
    VariantSpec {
        key: "pressure_plate",
        suffix: "pressure_plate",
        shape: BlockShape::PressurePlate,
        label_fa: "صفحهٔ فشار",
        label_en: "Pressure Plate",
        props: &[("powered", "false")],
    },
];

pub fn find_spec(key: &str) -> Option<&'static VariantSpec> {
    FAMILY_VARIANTS.iter().find(|s| s.key == key)
}

pub fn variant_id(base_id: &str, spec: &VariantSpec) -> String {
    format!("{}_{}", base_id, spec.suffix)
}

/// Build one variant block from a base block, copying look/tool/sound data.
pub fn make_variant(base: &BlockNode, spec: &VariantSpec, uuid: String) -> BlockNode {
    let mut props: BTreeMap<String, String> = BTreeMap::new();
    for (k, v) in spec.props {
        props.insert((*k).to_string(), (*v).to_string());
    }
    BlockNode {
        uuid,
        id: variant_id(&base.id, spec),
        name_fa: format!("{} {}", spec.label_fa, base.name_fa),
        name_en: format!("{} {}", base.name_en, spec.label_en),
        hardness: base.hardness,
        resistance: base.resistance,
        tool: base.tool,
        tool_tier: base.tool_tier,
        light: base.light,
        sound_group: base.sound_group.clone(),
        map_color: base.map_color.clone(),
        shape: spec.shape,
        blockstate_props: props,
        loot_ref: None,
        tags: base.tags.clone(),
        texture_ref: base.texture_ref.clone(),
        model_ref: None,
        creative_tab: base.creative_tab.clone(),
    }
}
