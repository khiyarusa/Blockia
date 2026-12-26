//! Deterministic slice fixture: item + block + texture + recipe + lang.
//! Original textures are procedurally generated here; no Mojang assets.

use std::collections::BTreeMap;

use crate::ir::{
    BlockNode, BlockShape, BlockTool, FoodAnimation, FoodEffect, FoodProfileNode, ItemNode,
    LangEntryNode, ModProject, Node, ProjectMeta, Provenance, Rarity, RecipeNode, RecipeType,
    TextureNode, ToolTier,
};

pub fn ember_palette() -> Vec<String> {
    vec![
        "#26120c".to_string(),
        "#3a2b27".to_string(),
        "#5c2212".to_string(),
        "#ff802c".to_string(),
        "#ffd67a".to_string(),
    ]
}

pub fn fixed_item_uuid() -> String {
    "11111111-1111-4111-8111-111111111111".to_string()
}

pub fn fixed_block_uuid() -> String {
    "22222222-2222-4222-8222-222222222222".to_string()
}

pub fn fixed_texture_uuid() -> String {
    "33333333-3333-4333-8333-333333333333".to_string()
}

pub fn fixed_recipe_uuid() -> String {
    "44444444-4444-4444-8444-444444444444".to_string()
}

pub fn fixed_lang_uuid() -> String {
    "55555555-5555-4555-8555-555555555555".to_string()
}

/// Deterministic 16x16 ember palette pixel art (original procedural art).
pub fn ember_pixels(size: u16) -> Vec<u8> {
    let palette: [[u8; 4]; 5] = [
        [38, 18, 12, 255],
        [92, 34, 18, 255],
        [176, 62, 24, 255],
        [255, 128, 44, 255],
        [255, 214, 122, 255],
    ];
    let mut out = Vec::with_capacity((size as usize) * (size as usize) * 4);
    for y in 0..size {
        for x in 0..size {
            let fx = (x as f32 + 0.5) / size as f32 - 0.5;
            let fy = (y as f32 + 0.5) / size as f32 - 0.5;
            let dist = (fx * fx + fy * fy).sqrt();
            let swirl = ((x as f32 * 0.9 + (y as f32 * 0.7).sin() * 2.0).sin() * 0.5 + 0.5) * 0.18;
            let v =
                (1.0 - dist * 1.85 + (x as f32 * 12.9898 + y as f32 * 78.233).sin() * 0.04 + swirl)
                    .clamp(0.0, 1.0);
            let idx = ((v * (palette.len() - 1) as f32).round() as usize).min(palette.len() - 1);
            out.extend_from_slice(&palette[idx]);
        }
    }
    out
}

pub fn slice_project() -> ModProject {
    let mut meta = ProjectMeta::new("firecraft", "آتش‌بازی", "Firecraft");
    meta.description_fa = "آیتم و بلوک اخگر برای گرم کردن شب‌های سرد.".to_string();
    meta.description_en = "Ember items and blocks for warming cold nights.".to_string();
    let mut project = ModProject::new(meta);

    let texture = TextureNode {
        uuid: fixed_texture_uuid(),
        id: "firecraft:block/ember_crystal".to_string(),
        size: 16,
        pixels: ember_pixels(16),
        palette: ember_palette(),
        provenance: Provenance {
            source: "procedural".to_string(),
            author: "سازندهٔ خودکار بلاکیا".to_string(),
            license: "CC0-1.0".to_string(),
            url: None,
            date: "2026-12-25".to_string(),
            note: "تولید قطعی با دانهٔ ثابت در فیکسچر طلایی".to_string(),
        },
    };
    project
        .nodes
        .insert(texture.uuid.clone(), Node::Texture(texture));

    let item = ItemNode {
        uuid: fixed_item_uuid(),
        id: "firecraft:ember_shard".to_string(),
        name_fa: "خردهٔ اخگر".to_string(),
        name_en: "Ember Shard".to_string(),
        max_stack: 64,
        rarity: Rarity::Uncommon,
        glint: true,
        fire_resistant: true,
        lore: vec!["از دل سنگ‌های گرم بیرون میاد.".to_string()],
        tooltip_color: Some("#ffb454".to_string()),
        texture_ref: Some(fixed_texture_uuid()),
        creative_tab: "firecraft".to_string(),
    };
    project.nodes.insert(item.uuid.clone(), Node::Item(item));

    let mut props = BTreeMap::new();
    props.insert("lit".to_string(), "false".to_string());
    let block = BlockNode {
        uuid: fixed_block_uuid(),
        id: "firecraft:ember_block".to_string(),
        name_fa: "بلوک اخگر".to_string(),
        name_en: "Ember Block".to_string(),
        hardness: 3.5,
        resistance: 6.0,
        tool: BlockTool::Pickaxe,
        tool_tier: ToolTier::Iron,
        light: 10,
        sound_group: "stone".to_string(),
        map_color: "orange".to_string(),
        shape: BlockShape::Cube,
        blockstate_props: props,
        loot_ref: None,
        tags: vec![],
        texture_ref: Some(fixed_texture_uuid()),
        creative_tab: "firecraft".to_string(),
    };
    project.nodes.insert(block.uuid.clone(), Node::Block(block));

    let mut grid = RecipeNode::empty_grid();
    grid[0] = Some(fixed_item_uuid());
    grid[1] = Some(fixed_item_uuid());
    grid[3] = Some(fixed_item_uuid());
    grid[4] = Some(fixed_item_uuid());
    let recipe = RecipeNode {
        uuid: fixed_recipe_uuid(),
        id: "firecraft:ember_block_from_shards".to_string(),
        recipe_type: RecipeType::Shaped,
        grid,
        result: Some(fixed_block_uuid()),
        result_count: 1,
        group: Some("ember".to_string()),
    };
    project
        .nodes
        .insert(recipe.uuid.clone(), Node::Recipe(recipe));

    let lang = LangEntryNode {
        uuid: fixed_lang_uuid(),
        key: "item.firecraft.ember_shard.tooltip".to_string(),
        fa: "دستت رو گرم نمی‌کنه، ولی خوشگله!".to_string(),
        en: "Won't warm your hands, but it looks great!".to_string(),
    };
    project
        .nodes
        .insert(lang.uuid.clone(), Node::LangEntry(lang));

    project
}

/// Minimal empty bus for property tests.
pub fn test_bus() -> crate::bus::CommandBus {
    crate::bus::CommandBus::new(ModProject::empty_slice())
}

pub fn fixed_food_item_uuid() -> String {
    "a1111111-1111-4111-8111-111111111111".to_string()
}

pub fn fixed_food_texture_uuid() -> String {
    "a2222222-2222-4222-8222-222222222222".to_string()
}

pub fn fixed_food_profile_uuid() -> String {
    "a3333333-3333-4333-8333-333333333333".to_string()
}

/// Golden food mod: one stew item with a FoodProfile (hunger, saturation,
/// effects with chance/duration, container return bowl). No Mojang assets.
pub fn food_project() -> ModProject {
    let mut meta = ProjectMeta::new("firekitchen", "آشپزخانهٔ آتش", "Firekitchen");
    meta.description_fa = "غذاهای گرم و خوشمزه برای شب‌های سرد.".to_string();
    meta.description_en = "Warm, tasty food for cold nights.".to_string();
    let mut project = ModProject::new(meta);
    let tex_uuid = fixed_food_texture_uuid();
    let texture = TextureNode {
        uuid: tex_uuid.clone(),
        id: "firekitchen:item/ember_stew".to_string(),
        size: 16,
        pixels: ember_pixels(16),
        palette: ember_palette(),
        provenance: Provenance {
            source: "procedural".to_string(),
            author: "سازندهٔ خودکار بلاکیا".to_string(),
            license: "CC0-1.0".to_string(),
            url: None,
            date: "2026-12-26".to_string(),
            note: "بافت اصلی برای فیکسچر غذای طلایی".to_string(),
        },
    };
    project
        .nodes
        .insert(texture.uuid.clone(), Node::Texture(texture));
    let item_uuid = fixed_food_item_uuid();
    let item = ItemNode {
        uuid: item_uuid.clone(),
        id: "firekitchen:ember_stew".to_string(),
        name_fa: "خورش اخگر".to_string(),
        name_en: "Ember Stew".to_string(),
        max_stack: 16,
        rarity: Rarity::Uncommon,
        glint: false,
        fire_resistant: false,
        lore: vec!["یه قاشق بخوری، تا آخر شب گرمتی.".to_string()],
        tooltip_color: Some("#ffb454".to_string()),
        texture_ref: Some(tex_uuid),
        creative_tab: "firekitchen".to_string(),
    };
    project.nodes.insert(item.uuid.clone(), Node::Item(item));
    let profile = FoodProfileNode {
        uuid: fixed_food_profile_uuid(),
        item_uuid: item_uuid.clone(),
        hunger: 6,
        saturation: 12.0,
        eat_ticks: 32,
        always_edible: false,
        effects: vec![
            FoodEffect {
                effect: "minecraft:regeneration".to_string(),
                duration_ticks: 100,
                amplifier: 0,
                chance: 0.5,
            },
            FoodEffect {
                effect: "minecraft:fire_resistance".to_string(),
                duration_ticks: 200,
                amplifier: 0,
                chance: 1.0,
            },
        ],
        container_return: Some("minecraft:bowl".to_string()),
        animation: FoodAnimation::Eat,
        sound: "generic_eat".to_string(),
        consume_particles: true,
    };
    project
        .nodes
        .insert(profile.uuid.clone(), Node::FoodProfile(profile));
    project
}

/// Backwards-compatible alias used by tests/screens.
pub fn slice_project_with_food() -> ModProject {
    food_project()
}
