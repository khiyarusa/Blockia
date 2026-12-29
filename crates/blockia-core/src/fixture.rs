//! Deterministic slice fixture: item + block + texture + recipe + lang.
//! Original textures are procedurally generated here; no Mojang assets.

use std::collections::BTreeMap;

use crate::ir::{
    ArmorSetNode, BlockNode, BlockShape, BlockTool, DisplayTransform, FoodAnimation, FoodEffect,
    FoodProfileNode, ItemNode, LangEntryNode, LootContext, LootEntry, LootPool, LootTableNode,
    ModProject, ModelDisplay, ModelElement, ModelNode, Node, ProjectMeta, Provenance, Rarity,
    RecipeNode, RecipeType, TagRegistry, TagSetNode, TextureNode, ToolKind, ToolProfileNode,
    ToolTier,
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
        model_ref: None,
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
        model_ref: None,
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

pub fn fixed_tab_uuid() -> String {
    "ab111111-1111-4111-8111-111111111111".to_string()
}

/// Stage 19 fixture: slice project plus a custom creative tab with ordered items.
pub fn tab_project() -> ModProject {
    use crate::ir::CreativeTabNode;
    let mut project = slice_project();
    let tab = CreativeTabNode {
        uuid: fixed_tab_uuid(),
        id: "firecraft:ember_tab".to_string(),
        name_fa: "تب اخگر".to_string(),
        name_en: "Ember Tab".to_string(),
        icon: Some("firecraft:ember_shard".to_string()),
        items: vec![
            "firecraft:ember_shard".to_string(),
            "firecraft:ember_block".to_string(),
        ],
    };
    project
        .nodes
        .insert(tab.uuid.clone(), Node::CreativeTab(tab));
    project
}

pub fn fixed_mob_uuid() -> String {
    "ac111111-1111-4111-8111-111111111111".to_string()
}

/// Stage 20 fixture: slice project plus an ember golem mob with spawn egg,
/// attributes, hitbox, sounds, spawn metadata and drops.
pub fn mob_project() -> ModProject {
    use crate::ir::{MobBehavior, MobDrop, MobNode, MobSpawn, SpawnGroup};
    let mut project = slice_project();
    let mob = MobNode {
        uuid: fixed_mob_uuid(),
        id: "firecraft:ember_golem".to_string(),
        name_fa: "گولم اخگر".to_string(),
        name_en: "Ember Golem".to_string(),
        behavior: MobBehavior::Hostile,
        max_health: 30.0,
        attack_damage: 4.5,
        movement_speed: 0.24,
        armor: 2.0,
        knockback_resistance: 0.15,
        width: 0.8,
        height: 2.1,
        eye_height: 1.8,
        ambient_sound: "minecraft:entity.zombie.ambient".to_string(),
        hurt_sound: "minecraft:entity.generic.hurt".to_string(),
        death_sound: "minecraft:entity.generic.death".to_string(),
        texture_ref: Some(fixed_texture_uuid()),
        model_ref: None,
        spawn: MobSpawn {
            group: SpawnGroup::Monster,
            weight: 8,
            min_group: 1,
            max_group: 2,
            biomes: vec![
                "minecraft:plains".to_string(),
                "minecraft:the_nether".to_string(),
            ],
            dimension: crate::ir::SpawnDimension::Overworld,
            time: crate::ir::SpawnTime::Any,
            light: crate::ir::SpawnLight::Any,
        },
        drops: vec![
            MobDrop {
                item: "firecraft:ember_shard".to_string(),
                min: 1,
                max: 2,
                chance: 1.0,
            },
            MobDrop {
                item: "firecraft:ember_block".to_string(),
                min: 1,
                max: 1,
                chance: 0.5,
            },
        ],
        sentences: Vec::new(),
        tameable: false,
        breedable: false,
        rideable: false,
        tame_item: String::new(),
        breed_item: String::new(),
    };
    project.nodes.insert(mob.uuid.clone(), Node::Mob(mob));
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
        model_ref: None,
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

pub fn fixed_tools_texture_uuid() -> String {
    "b1111111-1111-4111-8111-111111111111".to_string()
}
pub fn fixed_tools_shard_uuid() -> String {
    "b2222222-2222-4222-8222-222222222222".to_string()
}
pub fn fixed_tools_pickaxe_uuid() -> String {
    "b3333333-3333-4333-8333-333333333333".to_string()
}
pub fn fixed_tools_sword_uuid() -> String {
    "b4444444-4444-4444-8444-444444444444".to_string()
}
pub fn fixed_tools_bow_uuid() -> String {
    "b5555555-5555-4555-8555-555555555555".to_string()
}
pub fn fixed_tools_crossbow_uuid() -> String {
    "b6666666-6666-4666-8666-666666666666".to_string()
}
pub fn fixed_tools_pickaxe_profile_uuid() -> String {
    "b7777777-7777-4777-8777-777777777777".to_string()
}
pub fn fixed_tools_sword_profile_uuid() -> String {
    "b8888888-8888-4888-8888-888888888888".to_string()
}
pub fn fixed_tools_bow_profile_uuid() -> String {
    "b9999999-9999-4999-8999-999999999999".to_string()
}
pub fn fixed_tools_crossbow_profile_uuid() -> String {
    "baaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa".to_string()
}

/// Golden tools mod: custom-tier pickaxe (repair uses a mod item), sword,
/// bow and crossbow presets. No Mojang assets.
pub fn tools_project() -> ModProject {
    let mut meta = ProjectMeta::new("fireforge", "آهنگری آتش", "Fireforge");
    meta.description_fa = "ابزار و سلاح‌های گرم و تیز برای ماجراجویی.".to_string();
    meta.description_en = "Warm, sharp tools and weapons for adventure.".to_string();
    let mut project = ModProject::new(meta);
    let tex_uuid = fixed_tools_texture_uuid();
    let texture = TextureNode {
        uuid: tex_uuid.clone(),
        id: "fireforge:item/ember_shard".to_string(),
        size: 16,
        pixels: ember_pixels(16),
        palette: ember_palette(),
        provenance: Provenance {
            source: "procedural".to_string(),
            author: "سازندهٔ خودکار بلاکیا".to_string(),
            license: "CC0-1.0".to_string(),
            url: None,
            date: "2026-12-26".to_string(),
            note: "بافت اصلی برای فیکسچر ابزار طلایی".to_string(),
        },
    };
    project
        .nodes
        .insert(texture.uuid.clone(), Node::Texture(texture));
    let shard_uuid = fixed_tools_shard_uuid();
    let shard = ItemNode {
        uuid: shard_uuid.clone(),
        id: "fireforge:ember_shard".to_string(),
        name_fa: "خردهٔ اخگر".to_string(),
        name_en: "Ember Shard".to_string(),
        max_stack: 64,
        rarity: Rarity::Common,
        glint: false,
        fire_resistant: false,
        lore: vec!["با این خرده می‌شه ابزارها رو توی سندان تعمیر کرد.".to_string()],
        tooltip_color: None,
        texture_ref: Some(tex_uuid.clone()),
        model_ref: None,
        creative_tab: "fireforge".to_string(),
    };
    project.nodes.insert(shard.uuid.clone(), Node::Item(shard));

    let make_item = |uuid: &str, id: &str, fa: &str, en: &str| ItemNode {
        uuid: uuid.to_string(),
        id: id.to_string(),
        name_fa: fa.to_string(),
        name_en: en.to_string(),
        max_stack: 1,
        rarity: Rarity::Uncommon,
        glint: false,
        fire_resistant: false,
        lore: Vec::new(),
        tooltip_color: None,
        texture_ref: Some(tex_uuid.clone()),
        model_ref: None,
        creative_tab: "fireforge".to_string(),
    };
    let pickaxe_uuid = fixed_tools_pickaxe_uuid();
    let pickaxe = make_item(
        &pickaxe_uuid,
        "fireforge:ember_pickaxe",
        "کلنگ اخگر",
        "Ember Pickaxe",
    );
    project
        .nodes
        .insert(pickaxe.uuid.clone(), Node::Item(pickaxe));
    let sword_uuid = fixed_tools_sword_uuid();
    let sword = make_item(
        &sword_uuid,
        "fireforge:ember_sword",
        "شمشیر اخگر",
        "Ember Sword",
    );
    project.nodes.insert(sword.uuid.clone(), Node::Item(sword));
    let bow_uuid = fixed_tools_bow_uuid();
    let bow = make_item(&bow_uuid, "fireforge:ember_bow", "کمان اخگر", "Ember Bow");
    project.nodes.insert(bow.uuid.clone(), Node::Item(bow));
    let crossbow_uuid = fixed_tools_crossbow_uuid();
    let crossbow = make_item(
        &crossbow_uuid,
        "fireforge:ember_crossbow",
        "تیرکمان اخگر",
        "Ember Crossbow",
    );
    project
        .nodes
        .insert(crossbow.uuid.clone(), Node::Item(crossbow));

    let profiles = [
        ToolProfileNode {
            uuid: fixed_tools_pickaxe_profile_uuid(),
            item_uuid: pickaxe_uuid,
            tool_kind: ToolKind::Pickaxe,
            tier: ToolTier::Diamond,
            mining_speed: 9.5,
            durability: 1800,
            enchantability: 18,
            attack_damage: 1.5,
            attack_speed: -2.6,
            repair_ingredient: "fireforge:ember_shard".to_string(),
        },
        ToolProfileNode {
            uuid: fixed_tools_sword_profile_uuid(),
            item_uuid: sword_uuid,
            tool_kind: ToolKind::Sword,
            tier: ToolTier::Iron,
            mining_speed: 6.0,
            durability: 250,
            enchantability: 14,
            attack_damage: 3.0,
            attack_speed: -2.4,
            repair_ingredient: "fireforge:ember_shard".to_string(),
        },
        ToolProfileNode {
            uuid: fixed_tools_bow_profile_uuid(),
            item_uuid: bow_uuid,
            tool_kind: ToolKind::Bow,
            tier: ToolTier::Wood,
            mining_speed: 2.0,
            durability: 384,
            enchantability: 1,
            attack_damage: 0.0,
            attack_speed: 0.0,
            repair_ingredient: "fireforge:ember_shard".to_string(),
        },
        ToolProfileNode {
            uuid: fixed_tools_crossbow_profile_uuid(),
            item_uuid: crossbow_uuid,
            tool_kind: ToolKind::Crossbow,
            tier: ToolTier::Wood,
            mining_speed: 2.0,
            durability: 465,
            enchantability: 1,
            attack_damage: 0.0,
            attack_speed: 0.0,
            repair_ingredient: "fireforge:ember_shard".to_string(),
        },
    ];
    for profile in profiles {
        project
            .nodes
            .insert(profile.uuid.clone(), Node::ToolProfile(profile));
    }
    project
}

pub fn fixed_armor_set_uuid() -> String {
    "c1111111-1111-4111-8111-111111111111".to_string()
}
pub fn fixed_armor_helmet_tex_uuid() -> String {
    "c2222222-2222-4222-8222-222222222222".to_string()
}
pub fn fixed_armor_chest_tex_uuid() -> String {
    "c3333333-3333-4333-8333-333333333333".to_string()
}
pub fn fixed_armor_legs_tex_uuid() -> String {
    "c4444444-4444-4444-8444-444444444444".to_string()
}
pub fn fixed_armor_boots_tex_uuid() -> String {
    "c5555555-5555-4555-8555-555555555555".to_string()
}
pub fn fixed_armor_layer1_tex_uuid() -> String {
    "c6666666-6666-4666-8666-666666666666".to_string()
}
pub fn fixed_armor_layer2_tex_uuid() -> String {
    "c7777777-7777-4777-8777-777777777777".to_string()
}

/// Golden armor mod: one four-piece ember armor set with distinct per-piece
/// icon textures and layered sheets (original procedural art, no Mojang data).
pub fn armor_project() -> ModProject {
    let mut meta = ProjectMeta::new("fireguard", "نگهبان آتش", "Fireguard");
    meta.description_fa = "زرهٔ کامل اخگر برای نگهبان‌های شب‌های سرد.".to_string();
    meta.description_en = "A full ember armor set for cold-night guardians.".to_string();
    let mut project = ModProject::new(meta);

    let make_tex = |uuid: &str, id: &str, seed: u64| {
        let mut pixels = ember_pixels(16);
        // Tiny deterministic per-piece tone shift so pieces are visibly distinct.
        let shift = (seed % 5) as u8 * 6;
        for px in pixels.as_chunks_mut::<4>().0 {
            px[0] = px[0].saturating_sub(shift / 2);
            px[1] = px[1].saturating_add(shift);
            px[2] = px[2].saturating_add(shift / 2);
        }
        TextureNode {
            uuid: uuid.to_string(),
            id: id.to_string(),
            size: 16,
            pixels,
            palette: ember_palette(),
            provenance: Provenance {
                source: "procedural".to_string(),
                author: "سازندهٔ خودکار بلاکیا".to_string(),
                license: "CC0-1.0".to_string(),
                url: None,
                date: "2026-12-26".to_string(),
                note: "بافت اصلی برای فیکسچر زرهٔ طلایی".to_string(),
            },
        }
    };
    let textures = [
        make_tex(
            &fixed_armor_helmet_tex_uuid(),
            "fireguard:item/ember_helmet",
            1,
        ),
        make_tex(
            &fixed_armor_chest_tex_uuid(),
            "fireguard:item/ember_chestplate",
            2,
        ),
        make_tex(
            &fixed_armor_legs_tex_uuid(),
            "fireguard:item/ember_leggings",
            3,
        ),
        make_tex(
            &fixed_armor_boots_tex_uuid(),
            "fireguard:item/ember_boots",
            4,
        ),
    ];
    for tex in textures {
        project.nodes.insert(tex.uuid.clone(), Node::Texture(tex));
    }
    let sheet1 = TextureNode {
        uuid: fixed_armor_layer1_tex_uuid(),
        id: "fireguard:armor/ember_layer1".to_string(),
        size: 64,
        pixels: ember_pixels(64),
        palette: ember_palette(),
        provenance: Provenance {
            source: "procedural".to_string(),
            author: "سازندهٔ خودکار بلاکیا".to_string(),
            license: "CC0-1.0".to_string(),
            url: None,
            date: "2026-12-26".to_string(),
            note: "کاغذ لایهٔ یک زره برای راهنمای UV".to_string(),
        },
    };
    let sheet2 = TextureNode {
        uuid: fixed_armor_layer2_tex_uuid(),
        id: "fireguard:armor/ember_layer2".to_string(),
        size: 64,
        pixels: ember_pixels(64),
        palette: ember_palette(),
        provenance: Provenance {
            source: "procedural".to_string(),
            author: "سازندهٔ خودکار بلاکیا".to_string(),
            license: "CC0-1.0".to_string(),
            url: None,
            date: "2026-12-26".to_string(),
            note: "کاغذ لایهٔ دو زره برای راهنمای UV".to_string(),
        },
    };
    project
        .nodes
        .insert(sheet1.uuid.clone(), Node::Texture(sheet1));
    project
        .nodes
        .insert(sheet2.uuid.clone(), Node::Texture(sheet2));

    let armor = ArmorSetNode {
        uuid: fixed_armor_set_uuid(),
        id: "fireguard:ember_armor".to_string(),
        name_fa: "زرهٔ اخگر".to_string(),
        name_en: "Ember Armor".to_string(),
        defense: [3, 8, 6, 3],
        toughness: 2.5,
        knockback_resistance: 0.1,
        equip_sound: "item.armor.equip_diamond".to_string(),
        textures: [
            Some(fixed_armor_helmet_tex_uuid()),
            Some(fixed_armor_chest_tex_uuid()),
            Some(fixed_armor_legs_tex_uuid()),
            Some(fixed_armor_boots_tex_uuid()),
        ],
        layer1_ref: Some(fixed_armor_layer1_tex_uuid()),
        layer2_ref: Some(fixed_armor_layer2_tex_uuid()),
        trim_note: "با الگوهای آهنگری معمولی ماینکرفت سازگاره.".to_string(),
        creative_tab: "fireguard".to_string(),
    };
    project
        .nodes
        .insert(armor.uuid.clone(), Node::ArmorSet(armor));
    project
}

/// Golden family mod: the slice base block expanded into all nine variants
/// with deterministic UUIDs (generated by the same family builder as the bus).
pub fn family_project() -> ModProject {
    let mut project = slice_project();
    let base = match project.nodes.get(&fixed_block_uuid()) {
        Some(Node::Block(b)) => b.clone(),
        _ => unreachable!(),
    };
    for (i, spec) in crate::family::FAMILY_VARIANTS.iter().enumerate() {
        let uuid = format!("d0000000-0000-4000-8000-{i:012}");
        let variant = crate::family::make_variant(&base, spec, uuid.clone());
        project.nodes.insert(uuid, Node::Block(variant));
    }
    project
}

pub fn fixed_model_uuid() -> String {
    "e1111111-1111-4111-8111-111111111111".to_string()
}

/// Golden model mod: the slice item uses a custom two-box handheld model with
/// per-face UV, rotation limits and display transforms (original geometry).
pub fn model_project() -> ModProject {
    let mut project = slice_project();
    let model_uuid = fixed_model_uuid();
    let mut body = ModelElement::default_cube("body", [4.0, 0.0, 4.0], [12.0, 10.0, 12.0]);
    for uv in body.faces.values_mut() {
        *uv = [0.0, 0.0, 8.0, 8.0];
    }
    let mut cap = ModelElement::default_cube("cap", [5.0, 10.0, 5.0], [11.0, 13.0, 11.0]);
    cap.rotation = Some([0.0, 45.0, 0.0]);
    cap.origin = Some([8.0, 10.0, 8.0]);
    for (face, uv) in cap.faces.iter_mut() {
        *uv = if face == "up" || face == "down" {
            [0.0, 0.0, 6.0, 6.0]
        } else {
            [0.0, 0.0, 6.0, 3.0]
        };
    }
    let model = ModelNode {
        uuid: model_uuid.clone(),
        id: "firecraft:ember_lantern_model".to_string(),
        name_fa: "مدل فانوس اخگر".to_string(),
        name_en: "Ember Lantern Model".to_string(),
        parent: "minecraft:item/handheld".to_string(),
        texture_ref: Some(fixed_texture_uuid()),
        elements: vec![body, cap],
        display: ModelDisplay {
            gui: DisplayTransform {
                rotation: [0.0, 45.0, 0.0],
                translation: [0.0, 0.0, 0.0],
                scale: [1.0, 1.0, 1.0],
            },
            hand: DisplayTransform {
                rotation: [0.0, -90.0, 0.0],
                translation: [0.0, 2.0, 0.0],
                scale: [0.85, 0.85, 0.85],
            },
            ground: DisplayTransform {
                rotation: [0.0, 0.0, 0.0],
                translation: [0.0, 1.0, 0.0],
                scale: [0.5, 0.5, 0.5],
            },
        },
        entity: false,
        bones: Vec::new(),
        resolution: None,
        animations: Vec::new(),
    };
    project.nodes.insert(model.uuid.clone(), Node::Model(model));
    if let Some(Node::Item(item)) = project.nodes.get_mut(&fixed_item_uuid()) {
        item.model_ref = Some(model_uuid);
    }
    project
}

pub fn fixed_mob_model_uuid() -> String {
    "e2111111-1111-4111-8111-111111111111".to_string()
}

/// Stage 21 fixture: the stage 20 mob bound to an entity box/bone model with
/// 64x32 texture resolution, head/body/legs bones and UV guides.
pub fn mob_model_project() -> ModProject {
    use crate::ir::{
        AnimationEasing, AnimationKeyframe, AnimationTrack, ModelAnimation, ModelBone,
        ModelDisplay, ModelElement, ModelNode,
    };
    let mut project = mob_project();
    let model_uuid = fixed_mob_model_uuid();
    let make_box = |name: &str, bone: &str, from: [f32; 3], to: [f32; 3], uv: [f32; 4]| {
        let mut el = ModelElement::default_cube(name, from, to);
        el.bone = bone.to_string();
        for rect in el.faces.values_mut() {
            *rect = uv;
        }
        el
    };
    let model = ModelNode {
        uuid: model_uuid.clone(),
        id: "firecraft:ember_golem_model".to_string(),
        name_fa: "مدل گولم اخگر".to_string(),
        name_en: "Ember Golem Model".to_string(),
        parent: "minecraft:entity/entity".to_string(),
        texture_ref: Some(fixed_texture_uuid()),
        elements: vec![
            make_box(
                "head",
                "head",
                [-4.0, 24.0, -4.0],
                [4.0, 32.0, 4.0],
                [0.0, 0.0, 8.0, 8.0],
            ),
            make_box(
                "body",
                "body",
                [-6.0, 12.0, -4.0],
                [6.0, 24.0, 4.0],
                [16.0, 16.0, 28.0, 28.0],
            ),
            make_box(
                "legs",
                "legs",
                [-5.0, 0.0, -3.0],
                [5.0, 12.0, 3.0],
                [0.0, 16.0, 10.0, 28.0],
            ),
        ],
        display: ModelDisplay::default(),
        entity: true,
        bones: vec![
            ModelBone {
                name: "head".to_string(),
                pivot: [0.0, 24.0, 0.0],
                parent: Some("body".to_string()),
            },
            ModelBone {
                name: "body".to_string(),
                pivot: [0.0, 12.0, 0.0],
                parent: None,
            },
            ModelBone {
                name: "legs".to_string(),
                pivot: [0.0, 12.0, 0.0],
                parent: Some("body".to_string()),
            },
        ],
        resolution: Some([64, 32]),
        animations: vec![
            ModelAnimation {
                name: "walk".to_string(),
                length: 1.0,
                looped: true,
                tracks: vec![
                    AnimationTrack {
                        bone: "legs".to_string(),
                        keyframes: vec![
                            AnimationKeyframe {
                                time: 0.0,
                                rotation: [-18.0, 0.0, 0.0],
                                position: [0.0, 0.0, 0.0],
                                easing: AnimationEasing::EaseInOut,
                            },
                            AnimationKeyframe {
                                time: 0.5,
                                rotation: [18.0, 0.0, 0.0],
                                position: [0.0, 0.0, 0.0],
                                easing: AnimationEasing::EaseInOut,
                            },
                            AnimationKeyframe {
                                time: 1.0,
                                rotation: [-18.0, 0.0, 0.0],
                                position: [0.0, 0.0, 0.0],
                                easing: AnimationEasing::EaseInOut,
                            },
                        ],
                    },
                    AnimationTrack {
                        bone: "head".to_string(),
                        keyframes: vec![
                            AnimationKeyframe {
                                time: 0.0,
                                rotation: [4.0, -6.0, 0.0],
                                position: [0.0, 0.0, 0.0],
                                easing: AnimationEasing::Linear,
                            },
                            AnimationKeyframe {
                                time: 0.5,
                                rotation: [4.0, 6.0, 0.0],
                                position: [0.0, 0.0, 0.0],
                                easing: AnimationEasing::Linear,
                            },
                            AnimationKeyframe {
                                time: 1.0,
                                rotation: [4.0, -6.0, 0.0],
                                position: [0.0, 0.0, 0.0],
                                easing: AnimationEasing::Linear,
                            },
                        ],
                    },
                ],
            },
            ModelAnimation {
                name: "idle".to_string(),
                length: 2.0,
                looped: true,
                tracks: vec![AnimationTrack {
                    bone: "head".to_string(),
                    keyframes: vec![
                        AnimationKeyframe {
                            time: 0.0,
                            rotation: [0.0, -4.0, 0.0],
                            position: [0.0, 0.0, 0.0],
                            easing: AnimationEasing::EaseInOut,
                        },
                        AnimationKeyframe {
                            time: 1.0,
                            rotation: [2.0, 4.0, 0.0],
                            position: [0.0, 1.0, 0.0],
                            easing: AnimationEasing::EaseInOut,
                        },
                        AnimationKeyframe {
                            time: 2.0,
                            rotation: [0.0, -4.0, 0.0],
                            position: [0.0, 0.0, 0.0],
                            easing: AnimationEasing::EaseInOut,
                        },
                    ],
                }],
            },
            ModelAnimation {
                name: "attack".to_string(),
                length: 0.5,
                looped: false,
                tracks: vec![AnimationTrack {
                    bone: "body".to_string(),
                    keyframes: vec![
                        AnimationKeyframe {
                            time: 0.0,
                            rotation: [0.0, 0.0, 0.0],
                            position: [0.0, 0.0, 0.0],
                            easing: AnimationEasing::EaseOut,
                        },
                        AnimationKeyframe {
                            time: 0.25,
                            rotation: [12.0, 0.0, 0.0],
                            position: [0.0, 0.0, 2.0],
                            easing: AnimationEasing::EaseOut,
                        },
                        AnimationKeyframe {
                            time: 0.5,
                            rotation: [0.0, 0.0, 0.0],
                            position: [0.0, 0.0, 0.0],
                            easing: AnimationEasing::Linear,
                        },
                    ],
                }],
            },
            ModelAnimation {
                name: "hurt".to_string(),
                length: 0.4,
                looped: false,
                tracks: vec![AnimationTrack {
                    bone: "body".to_string(),
                    keyframes: vec![
                        AnimationKeyframe {
                            time: 0.0,
                            rotation: [0.0, 0.0, 0.0],
                            position: [0.0, 0.0, 0.0],
                            easing: AnimationEasing::EaseOut,
                        },
                        AnimationKeyframe {
                            time: 0.2,
                            rotation: [-10.0, 0.0, 8.0],
                            position: [-1.0, 0.0, 0.0],
                            easing: AnimationEasing::EaseOut,
                        },
                        AnimationKeyframe {
                            time: 0.4,
                            rotation: [0.0, 0.0, 0.0],
                            position: [0.0, 0.0, 0.0],
                            easing: AnimationEasing::Linear,
                        },
                    ],
                }],
            },
            ModelAnimation {
                name: "death".to_string(),
                length: 0.8,
                looped: false,
                tracks: vec![AnimationTrack {
                    bone: "body".to_string(),
                    keyframes: vec![
                        AnimationKeyframe {
                            time: 0.0,
                            rotation: [0.0, 0.0, 0.0],
                            position: [0.0, 0.0, 0.0],
                            easing: AnimationEasing::EaseIn,
                        },
                        AnimationKeyframe {
                            time: 0.8,
                            rotation: [0.0, 0.0, 88.0],
                            position: [0.0, -6.0, 0.0],
                            easing: AnimationEasing::EaseIn,
                        },
                    ],
                }],
            },
        ],
    };
    project.nodes.insert(model.uuid.clone(), Node::Model(model));
    if let Some(Node::Mob(mob)) = project.nodes.get_mut(&fixed_mob_uuid()) {
        mob.model_ref = Some(model_uuid);
    }
    project
}

pub fn fixed_behavior_sheep_uuid() -> String {
    "ac222222-2222-4222-8222-222222222222".to_string()
}
pub fn fixed_behavior_hound_uuid() -> String {
    "ac333333-3333-4333-8333-333333333333".to_string()
}

/// Stage 23 fixture: hostile + passive + tameable/breedable/rideable golden
/// mobs with ordered behavior sentences compiled to goal priorities.
pub fn behavior_project() -> ModProject {
    use crate::ir::{
        BehaviorSentence, MobBehavior, MobDrop, MobNode, MobSpawn, SentenceAction,
        SentenceCondition, SentenceTrigger, SpawnGroup,
    };
    let mut project = mob_project();
    let tex = Some(fixed_texture_uuid());
    let base_drop = vec![MobDrop {
        item: "firecraft:ember_shard".to_string(),
        min: 1,
        max: 1,
        chance: 1.0,
    }];
    if let Some(Node::Mob(golem)) = project.nodes.get_mut(&fixed_mob_uuid()) {
        golem.sentences = vec![
            BehaviorSentence {
                trigger: SentenceTrigger::PlayerNear,
                action: SentenceAction::Attack,
                condition: SentenceCondition::None,
                condition_value: 30.0,
                item: String::new(),
                radius: 16.0,
                cooldown_secs: 1.0,
            },
            BehaviorSentence {
                trigger: SentenceTrigger::Damaged,
                action: SentenceAction::Attack,
                condition: SentenceCondition::None,
                condition_value: 30.0,
                item: String::new(),
                radius: 8.0,
                cooldown_secs: 2.0,
            },
        ];
    }
    let sheep = MobNode {
        uuid: fixed_behavior_sheep_uuid(),
        id: "firecraft:ember_sheep".to_string(),
        name_fa: "گوسفند اخگری".to_string(),
        name_en: "Ember Sheep".to_string(),
        behavior: MobBehavior::Passive,
        max_health: 8.0,
        attack_damage: 0.0,
        movement_speed: 0.2,
        armor: 0.0,
        knockback_resistance: 0.0,
        width: 0.9,
        height: 1.3,
        eye_height: 1.1,
        ambient_sound: "minecraft:entity.sheep.ambient".to_string(),
        hurt_sound: "minecraft:entity.sheep.hurt".to_string(),
        death_sound: "minecraft:entity.sheep.death".to_string(),
        texture_ref: tex.clone(),
        model_ref: None,
        spawn: MobSpawn {
            group: SpawnGroup::Creature,
            weight: 6,
            min_group: 1,
            max_group: 3,
            biomes: vec!["minecraft:plains".to_string()],
            dimension: crate::ir::SpawnDimension::Overworld,
            time: crate::ir::SpawnTime::Any,
            light: crate::ir::SpawnLight::Any,
        },
        drops: base_drop.clone(),
        sentences: vec![
            BehaviorSentence {
                trigger: SentenceTrigger::PlayerNear,
                action: SentenceAction::Flee,
                condition: SentenceCondition::None,
                condition_value: 30.0,
                item: String::new(),
                radius: 6.0,
                cooldown_secs: 3.0,
            },
            BehaviorSentence {
                trigger: SentenceTrigger::Damaged,
                action: SentenceAction::Flee,
                condition: SentenceCondition::HealthBelow,
                condition_value: 50.0,
                item: String::new(),
                radius: 8.0,
                cooldown_secs: 2.0,
            },
        ],
        tameable: false,
        breedable: false,
        rideable: false,
        tame_item: String::new(),
        breed_item: String::new(),
    };
    project.nodes.insert(sheep.uuid.clone(), Node::Mob(sheep));
    let hound = MobNode {
        uuid: fixed_behavior_hound_uuid(),
        id: "firecraft:ember_hound".to_string(),
        name_fa: "سگ اخگری".to_string(),
        name_en: "Ember Hound".to_string(),
        behavior: MobBehavior::Neutral,
        max_health: 18.0,
        attack_damage: 3.0,
        movement_speed: 0.32,
        armor: 1.0,
        knockback_resistance: 0.0,
        width: 0.6,
        height: 0.9,
        eye_height: 0.75,
        ambient_sound: "minecraft:entity.wolf.ambient".to_string(),
        hurt_sound: "minecraft:entity.wolf.hurt".to_string(),
        death_sound: "minecraft:entity.wolf.death".to_string(),
        texture_ref: tex,
        model_ref: None,
        spawn: MobSpawn {
            group: SpawnGroup::Creature,
            weight: 4,
            min_group: 1,
            max_group: 2,
            biomes: vec![
                "minecraft:plains".to_string(),
                "minecraft:forest".to_string(),
            ],
            dimension: crate::ir::SpawnDimension::Overworld,
            time: crate::ir::SpawnTime::Any,
            light: crate::ir::SpawnLight::Any,
        },
        drops: base_drop,
        sentences: vec![
            BehaviorSentence {
                trigger: SentenceTrigger::PlayerNear,
                action: SentenceAction::MoveToward,
                condition: SentenceCondition::None,
                condition_value: 30.0,
                item: String::new(),
                radius: 8.0,
                cooldown_secs: 0.0,
            },
            BehaviorSentence {
                trigger: SentenceTrigger::PlayerHoldsItem,
                action: SentenceAction::FollowItem,
                condition: SentenceCondition::None,
                condition_value: 30.0,
                item: "firecraft:ember_shard".to_string(),
                radius: 12.0,
                cooldown_secs: 1.0,
            },
            BehaviorSentence {
                trigger: SentenceTrigger::Ridden,
                action: SentenceAction::ControlledRide,
                condition: SentenceCondition::None,
                condition_value: 30.0,
                item: String::new(),
                radius: 8.0,
                cooldown_secs: 0.0,
            },
        ],
        tameable: true,
        breedable: true,
        rideable: true,
        tame_item: "firecraft:ember_shard".to_string(),
        breed_item: "firecraft:ember_shard".to_string(),
    };
    project.nodes.insert(hound.uuid.clone(), Node::Mob(hound));
    project
}

pub fn fixed_spawn_wraith_uuid() -> String {
    "ac444444-4444-4444-8444-444444444444".to_string()
}

/// Stage 24 fixture: three overworld mobs with different weights, times and
/// light rules plus one nether-tagged mob so the spawn preview table shows
/// relative chances and dimension selection.
pub fn spawn_project() -> ModProject {
    use crate::ir::{
        MobBehavior, MobNode, MobSpawn, SpawnDimension, SpawnGroup, SpawnLight, SpawnTime,
    };
    let mut project = behavior_project();
    if let Some(Node::Mob(golem)) = project.nodes.get_mut(&fixed_mob_uuid()) {
        golem.spawn = MobSpawn {
            group: SpawnGroup::Monster,
            weight: 8,
            min_group: 1,
            max_group: 2,
            biomes: vec![
                "minecraft:plains".to_string(),
                "#minecraft:is_forest".to_string(),
            ],
            dimension: SpawnDimension::Overworld,
            time: SpawnTime::Night,
            light: SpawnLight::Dark,
        };
    }
    if let Some(Node::Mob(sheep)) = project.nodes.get_mut(&fixed_behavior_sheep_uuid()) {
        sheep.spawn = MobSpawn {
            group: SpawnGroup::Creature,
            weight: 6,
            min_group: 1,
            max_group: 3,
            biomes: vec![
                "minecraft:plains".to_string(),
                "minecraft:meadow".to_string(),
            ],
            dimension: SpawnDimension::Overworld,
            time: SpawnTime::Day,
            light: SpawnLight::Bright,
        };
    }
    if let Some(Node::Mob(hound)) = project.nodes.get_mut(&fixed_behavior_hound_uuid()) {
        hound.spawn = MobSpawn {
            group: SpawnGroup::Creature,
            weight: 4,
            min_group: 1,
            max_group: 2,
            biomes: vec!["minecraft:forest".to_string()],
            dimension: SpawnDimension::Overworld,
            time: SpawnTime::Day,
            light: SpawnLight::Bright,
        };
    }
    let wraith = MobNode {
        uuid: fixed_spawn_wraith_uuid(),
        id: "firecraft:ember_wraith".to_string(),
        name_fa: "روح اخگری".to_string(),
        name_en: "Ember Wraith".to_string(),
        behavior: MobBehavior::Hostile,
        max_health: 24.0,
        attack_damage: 5.0,
        movement_speed: 0.28,
        armor: 1.0,
        knockback_resistance: 0.1,
        width: 0.7,
        height: 2.0,
        eye_height: 1.7,
        ambient_sound: "minecraft:entity.blaze.ambient".to_string(),
        hurt_sound: "minecraft:entity.generic.hurt".to_string(),
        death_sound: "minecraft:entity.generic.death".to_string(),
        texture_ref: Some(fixed_texture_uuid()),
        model_ref: None,
        spawn: MobSpawn {
            group: SpawnGroup::Monster,
            weight: 10,
            min_group: 1,
            max_group: 2,
            biomes: vec!["#minecraft:is_nether".to_string()],
            dimension: SpawnDimension::Nether,
            time: SpawnTime::Any,
            light: SpawnLight::Dark,
        },
        drops: Vec::new(),
        sentences: Vec::new(),
        tameable: false,
        breedable: false,
        rideable: false,
        tame_item: String::new(),
        breed_item: String::new(),
    };
    project.nodes.insert(wraith.uuid.clone(), Node::Mob(wraith));
    project
}

pub fn fixed_biome_grove_uuid() -> String {
    "ad111111-1111-4111-8111-111111111111".to_string()
}
pub fn fixed_biome_wastes_uuid() -> String {
    "ad222222-2222-4222-8222-222222222222".to_string()
}

/// Stage 25 fixture: an End highlands biome and a Nether climate biome with
/// colors, spawns, a placed feature, music and ambient settings.
pub fn biome_project() -> ModProject {
    use crate::ir::{
        BiomeFeature, BiomeFeatureStep, BiomeNode, BiomeSpawnEntry, SpawnDimension, SpawnGroup,
    };
    let mut project = slice_project();
    let grove = BiomeNode {
        uuid: fixed_biome_grove_uuid(),
        id: "firecraft:ember_grove".to_string(),
        name_fa: "بیشهٔ اخگر".to_string(),
        name_en: "Ember Grove".to_string(),
        dimension: SpawnDimension::End,
        temperature: 0.5,
        downfall: 0.5,
        has_precipitation: true,
        sky_color: "#ffb36b".to_string(),
        fog_color: "#7a3418".to_string(),
        water_color: "#ff8a3c".to_string(),
        grass_color: "#ffcf5a".to_string(),
        foliage_color: "#d96a2b".to_string(),
        music_sound: "minecraft:music.overworld.grove".to_string(),
        music_min_delay: 12000,
        music_max_delay: 24000,
        ambient_sound: "minecraft:ambient.cave".to_string(),
        placement_weight: 4.0,
        spawns: vec![BiomeSpawnEntry {
            mob: "minecraft:enderman".to_string(),
            group: SpawnGroup::Monster,
            weight: 10,
            min_count: 1,
            max_count: 2,
        }],
        features: vec![BiomeFeature {
            step: BiomeFeatureStep::VegetalDecoration,
            id: "minecraft:patch_grass_plain".to_string(),
        }],
    };
    let wastes = BiomeNode {
        uuid: fixed_biome_wastes_uuid(),
        id: "firecraft:ember_wastes".to_string(),
        name_fa: "بیابان اخگر".to_string(),
        name_en: "Ember Wastes".to_string(),
        dimension: SpawnDimension::Nether,
        temperature: 1.2,
        downfall: 0.0,
        has_precipitation: false,
        sky_color: "#3b0f0f".to_string(),
        fog_color: "#5a1512".to_string(),
        water_color: "#ff4d1a".to_string(),
        grass_color: "#a33a1f".to_string(),
        foliage_color: "#7a2a14".to_string(),
        music_sound: "minecraft:music.nether.soul_sand_valley".to_string(),
        music_min_delay: 12000,
        music_max_delay: 24000,
        ambient_sound: String::new(),
        placement_weight: 2.0,
        spawns: vec![BiomeSpawnEntry {
            mob: "minecraft:magma_cube".to_string(),
            group: SpawnGroup::Monster,
            weight: 12,
            min_count: 1,
            max_count: 3,
        }],
        features: vec![BiomeFeature {
            step: BiomeFeatureStep::FluidSprings,
            id: "minecraft:spring_lava".to_string(),
        }],
    };
    project.nodes.insert(grove.uuid.clone(), Node::Biome(grove));
    project
        .nodes
        .insert(wastes.uuid.clone(), Node::Biome(wastes));
    project
}

pub fn fixed_feature_ore_uuid() -> String {
    "ae111111-1111-4111-8111-111111111111".to_string()
}
pub fn fixed_feature_tree_uuid() -> String {
    "ae222222-2222-4222-8222-222222222222".to_string()
}
pub fn fixed_feature_flower_uuid() -> String {
    "ae333333-3333-4333-8333-333333333333".to_string()
}
pub fn fixed_structure_ruin_uuid() -> String {
    "af111111-1111-4111-8111-111111111111".to_string()
}

/// Stage 26 fixture: ore/tree/flower features and a 2x2x2 ruin structure with
/// a loot chest. Adds a simple leaf block for the tree.
pub fn feature_project() -> ModProject {
    use crate::ir::{FeatureKind, FeatureNode, SpawnDimension, StructureBlock, StructureNode};
    let mut project = slice_project();
    let ore_block_uuid = "ae888888-8888-4888-8888-888888888888".to_string();
    if let Some(Node::Block(base)) = project.nodes.get(&fixed_block_uuid()).cloned() {
        let mut ore_block = base;
        ore_block.uuid = ore_block_uuid;
        ore_block.id = "firecraft:ember_ore_block".to_string();
        ore_block.name_fa = "سنگ معدن اخگر".to_string();
        ore_block.name_en = "Ember Ore Block".to_string();
        ore_block.blockstate_props.clear();
        project
            .nodes
            .insert(ore_block.uuid.clone(), Node::Block(ore_block));
    }
    let ore = FeatureNode {
        uuid: fixed_feature_ore_uuid(),
        id: "firecraft:ember_ore".to_string(),
        name_fa: "سنگ اخگر".to_string(),
        name_en: "Ember Ore".to_string(),
        feature_kind: FeatureKind::Ore,
        block: "firecraft:ember_ore_block".to_string(),
        replace: "minecraft:stone".to_string(),
        leaf_block: String::new(),
        min_y: 0,
        max_y: 48,
        veins_per_chunk: 4,
        vein_size: 5,
        discard_chance: 0.0,
        tree_height: 4,
        target_biomes: vec!["#minecraft:is_overworld".to_string()],
        dimension: SpawnDimension::Overworld,
    };
    let tree = FeatureNode {
        uuid: fixed_feature_tree_uuid(),
        id: "firecraft:ember_tree".to_string(),
        name_fa: "درخت اخگر".to_string(),
        name_en: "Ember Tree".to_string(),
        feature_kind: FeatureKind::Tree,
        block: "minecraft:oak_log".to_string(),
        replace: "minecraft:grass_block".to_string(),
        leaf_block: "minecraft:oak_leaves".to_string(),
        min_y: 0,
        max_y: 48,
        veins_per_chunk: 1,
        vein_size: 5,
        discard_chance: 0.0,
        tree_height: 4,
        target_biomes: vec!["#minecraft:is_overworld".to_string()],
        dimension: SpawnDimension::Overworld,
    };
    let flower = FeatureNode {
        uuid: fixed_feature_flower_uuid(),
        id: "firecraft:ember_flower".to_string(),
        name_fa: "گل اخگر".to_string(),
        name_en: "Ember Flower".to_string(),
        feature_kind: FeatureKind::Flower,
        block: "minecraft:poppy".to_string(),
        replace: "minecraft:grass_block".to_string(),
        leaf_block: String::new(),
        min_y: 0,
        max_y: 48,
        veins_per_chunk: 6,
        vein_size: 1,
        discard_chance: 0.0,
        tree_height: 4,
        target_biomes: vec!["#minecraft:is_overworld".to_string()],
        dimension: SpawnDimension::Overworld,
    };
    let ruin = StructureNode {
        uuid: fixed_structure_ruin_uuid(),
        id: "firecraft:ember_ruin".to_string(),
        name_fa: "ویرانهٔ اخگر".to_string(),
        name_en: "Ember Ruin".to_string(),
        dimension: SpawnDimension::Overworld,
        biomes: vec!["#minecraft:is_overworld".to_string()],
        spacing: 32,
        separation: 8,
        salt: 1234567,
        size: 1,
        loot_table: "minecraft:chests/simple_dungeon".to_string(),
        blocks: vec![
            StructureBlock {
                block: "firecraft:ember_block".to_string(),
                x: 0,
                y: 0,
                z: 0,
            },
            StructureBlock {
                block: "firecraft:ember_block".to_string(),
                x: 1,
                y: 0,
                z: 0,
            },
            StructureBlock {
                block: "firecraft:ember_block".to_string(),
                x: 0,
                y: 0,
                z: 1,
            },
            StructureBlock {
                block: "minecraft:chest".to_string(),
                x: 0,
                y: 1,
                z: 0,
            },
        ],
    };
    project.nodes.insert(ore.uuid.clone(), Node::Feature(ore));
    project.nodes.insert(tree.uuid.clone(), Node::Feature(tree));
    project
        .nodes
        .insert(flower.uuid.clone(), Node::Feature(flower));
    project
        .nodes
        .insert(ruin.uuid.clone(), Node::Structure(ruin));
    project
}

pub fn fixed_particle_sparkle_uuid() -> String {
    "b2111111-1111-4111-8111-111111111111".to_string()
}
pub fn fixed_particle_snow_uuid() -> String {
    "b2222222-2222-4222-8222-222222222222".to_string()
}

/// Stage 29 fixture: a block-bound rising animated particle + a mob-bound
/// falling particle with no emitter target yet (bound to mob I guess)
pub fn particle_project() -> ModProject {
    use crate::ir::{EmitterTargetKind, ParticleMotion, ParticleNode};
    let mut project = mob_project();
    let sparkle = ParticleNode {
        uuid: fixed_particle_sparkle_uuid(),
        id: "firecraft:ember_sparkle".to_string(),
        name_fa: "جرقهٔ اخگر".to_string(),
        name_en: "Ember Sparkle".to_string(),
        motion: ParticleMotion::Rise,
        color: "#ff8a3c".to_string(),
        frame_count: 4,
        frame_ticks: 4,
        speed: 0.06,
        emitter_kind: EmitterTargetKind::Block,
        emitter_target_uuid: Some(fixed_block_uuid()),
    };
    let snow = ParticleNode {
        uuid: fixed_particle_snow_uuid(),
        id: "firecraft:ember_ash".to_string(),
        name_fa: "خاکستر اخگر".to_string(),
        name_en: "Ember Ash".to_string(),
        motion: ParticleMotion::Spiral,
        color: "#c9a38a".to_string(),
        frame_count: 3,
        frame_ticks: 5,
        speed: 0.04,
        emitter_kind: EmitterTargetKind::Item,
        emitter_target_uuid: Some(fixed_item_uuid()),
    };
    project
        .nodes
        .insert(sparkle.uuid.clone(), Node::Particle(sparkle));
    project
        .nodes
        .insert(snow.uuid.clone(), Node::Particle(snow));
    project
}

pub fn fixed_crop_uuid() -> String {
    "c4444444-4444-4444-8444-444444444444".to_string()
}

/// Stage 33 fixture: a 4-stage crop with farmland rule, deterministic
/// bonemeal (2 stages), procedural stage textures and per-stage drops.
pub fn crop_project() -> ModProject {
    let mut project = slice_project();
    let crop = crate::ir::CropNode {
        uuid: fixed_crop_uuid(),
        id: "firecraft:ember_crop".to_string(),
        name_fa: "گیاه اخگر".to_string(),
        name_en: "Ember Crop".to_string(),
        stages: 4,
        growth_speed: 6,
        light_need: 9,
        farmland_required: true,
        farmland_block: "minecraft:farmland".to_string(),
        bonemeal: true,
        bonemeal_stages: 2,
        seed_item: "firecraft:ember_seeds".to_string(),
        leaf_color: "#4c9a53".to_string(),
        fruit_color: "#ff8a3c".to_string(),
        drops: vec![
            crate::ir::CropDrop {
                stage: 0,
                item: "firecraft:ember_seeds".to_string(),
                min: 1,
                max: 1,
                chance: 1.0,
            },
            crate::ir::CropDrop {
                stage: 3,
                item: "firecraft:ember_shard".to_string(),
                min: 1,
                max: 2,
                chance: 1.0,
            },
            crate::ir::CropDrop {
                stage: 3,
                item: "firecraft:ember_seeds".to_string(),
                min: 1,
                max: 1,
                chance: 1.0,
            },
        ],
    };
    project.nodes.insert(crop.uuid.clone(), Node::Crop(crop));
    project
}

pub fn fixed_fluid_uuid() -> String {
    "c5555555-5555-4555-8555-555555555555".to_string()
}

/// Stage 34 fixture: an animated translucent fluid with bucket item and
/// LiquidBlock form, viscosity 4 (delay 8, drop-off 1, slope 3, drag 0.80).
pub fn fluid_project() -> ModProject {
    let mut project = slice_project();
    let fluid = crate::ir::FluidNode {
        uuid: fixed_fluid_uuid(),
        id: "firecraft:ember_fluid".to_string(),
        name_fa: "آب اخگر".to_string(),
        name_en: "Ember Fluid".to_string(),
        color: "#3aa6e0".to_string(),
        viscosity: 4,
        frames: 8,
        frame_ticks: 2,
        bucket_item: "firecraft:ember_bucket".to_string(),
        block_form: true,
    };
    project.nodes.insert(fluid.uuid.clone(), Node::Fluid(fluid));
    project
}

pub fn fixed_command_uuid() -> String {
    "c6666666-6666-4666-8666-666666666666".to_string()
}

/// Stage 35 fixture: a sentence-built command with five branches covering
/// Message/Sum/Heal/Give actions and Integer/String/Player/Item/BlockPos args.
pub fn command_project() -> ModProject {
    let mut project = slice_project();
    use crate::ir::{
        CommandActionKind, CommandArgKind, CommandArgument, CommandBranch, CommandNode,
        CommandPermission,
    };
    let arg =
        |name: &str, kind: CommandArgKind, min: i32, max: i32, choices: &[&str]| CommandArgument {
            name: name.to_string(),
            kind,
            min,
            max,
            choices: choices.iter().map(|c| c.to_string()).collect(),
        };
    let command = CommandNode {
        uuid: fixed_command_uuid(),
        id: "firecraft:ember_cmd".to_string(),
        name_fa: "دستور اخگر".to_string(),
        name_en: "Ember Command".to_string(),
        literal: "ember_cmd".to_string(),
        permission: CommandPermission::Gamemasters,
        branches: vec![
            CommandBranch {
                literal: "greet".to_string(),
                arguments: vec![
                    arg("count", CommandArgKind::Integer, 1, 9, &[]),
                    arg("word", CommandArgKind::String, 0, 0, &["ember", "spark"]),
                ],
                action: CommandActionKind::Message,
                text: "سلام {word} ×{count}".to_string(),
            },
            CommandBranch {
                literal: "add".to_string(),
                arguments: vec![
                    arg("a", CommandArgKind::Integer, 1, 100, &[]),
                    arg("b", CommandArgKind::Integer, 1, 100, &[]),
                ],
                action: CommandActionKind::Sum,
                text: String::new(),
            },
            CommandBranch {
                literal: "heal".to_string(),
                arguments: vec![arg("target", CommandArgKind::Player, 0, 0, &[])],
                action: CommandActionKind::HealPlayer,
                text: String::new(),
            },
            CommandBranch {
                literal: "give".to_string(),
                arguments: vec![
                    arg("target", CommandArgKind::Player, 0, 0, &[]),
                    arg("stack", CommandArgKind::Item, 0, 0, &[]),
                ],
                action: CommandActionKind::GiveItem,
                text: "firecraft:ember_shard".to_string(),
            },
            CommandBranch {
                literal: "mark".to_string(),
                arguments: vec![arg("pos", CommandArgKind::BlockPos, 0, 0, &[])],
                action: CommandActionKind::Message,
                text: "نقطه {pos} ثبت شد".to_string(),
            },
        ],
    };
    project
        .nodes
        .insert(command.uuid.clone(), Node::Command(command));
    project
}

pub fn fixed_advancement_uuid() -> String {
    "c7777777-7777-4777-8777-777777777777".to_string()
}

pub fn fixed_advancement_child_uuid() -> String {
    "c7777777-7777-4777-8777-777777777778".to_string()
}

/// Stage 36 fixture: a root advancement (obtain item + recipe reward) and a
/// child advancement (craft recipe unlock, goal frame) in the same tree.
pub fn advancement_project() -> ModProject {
    let mut project = slice_project();
    use crate::ir::{AdvancementFrame, AdvancementNode, AdvancementTriggerKind};
    let root = AdvancementNode {
        uuid: fixed_advancement_uuid(),
        id: "firecraft:ember_root".to_string(),
        name_fa: "اولین اخگر".to_string(),
        name_en: "First Ember".to_string(),
        description_fa: "یه خردهٔ اخگر به دست بیار تا راه بلوک اخگر باز بشه.".to_string(),
        description_en: "Get an ember shard to unlock the ember block recipe.".to_string(),
        icon: "firecraft:ember_shard".to_string(),
        frame: AdvancementFrame::Task,
        parent: None,
        trigger_kind: AdvancementTriggerKind::ObtainItem,
        trigger_target: "firecraft:ember_shard".to_string(),
        reward_xp: 10,
        reward_recipes: vec!["firecraft:ember_block_from_shards".to_string()],
    };
    let child = AdvancementNode {
        uuid: fixed_advancement_child_uuid(),
        id: "firecraft:ember_crafter".to_string(),
        name_fa: "سازندهٔ بلوک اخگر".to_string(),
        name_en: "Ember Builder".to_string(),
        description_fa: "دستور ساخت بلوک اخگر رو باز کن و اولین بلوک رو بساز.".to_string(),
        description_en: "Unlock and craft your first ember block.".to_string(),
        icon: "firecraft:ember_block".to_string(),
        frame: AdvancementFrame::Goal,
        parent: Some("firecraft:ember_root".to_string()),
        trigger_kind: AdvancementTriggerKind::CraftRecipe,
        trigger_target: "firecraft:ember_block_from_shards".to_string(),
        reward_xp: 25,
        reward_recipes: vec![],
    };
    project
        .nodes
        .insert(root.uuid.clone(), Node::Advancement(root));
    project
        .nodes
        .insert(child.uuid.clone(), Node::Advancement(child));
    project
}

pub fn fixed_dimension_uuid() -> String {
    "c8888888-8888-4888-8888-888888888888".to_string()
}

/// Stage 37 fixture: a flat ember realm dimension with portal block link.
pub fn dimension_project() -> ModProject {
    let mut project = slice_project();
    let dimension = crate::ir::DimensionNode {
        uuid: fixed_dimension_uuid(),
        id: "firecraft:ember_realm".to_string(),
        name_fa: "قلمرو اخگر".to_string(),
        name_en: "Ember Realm".to_string(),
        has_skylight: true,
        has_ceiling: false,
        has_fixed_time: false,
        coordinate_scale: 1.0,
        min_y: 0,
        height: 256,
        logical_height: 256,
        ambient_light: 0.2,
        sky_color: "#6a8cff".to_string(),
        fog_color: "#b0c8ff".to_string(),
        ambient_color: "#101018".to_string(),
        generator: crate::ir::DimensionGenerator::Flat,
        top_block: "minecraft:grass_block".to_string(),
        portal_block: "firecraft:ember_block".to_string(),
    };
    project
        .nodes
        .insert(dimension.uuid.clone(), Node::Dimension(dimension));
    project
}

pub fn config_project() -> ModProject {
    let mut project = slice_project();
    use crate::ir::{ConfigKeyNode, ConfigSide, ConfigValueType};
    let key = |uuid: &str,
               key: &str,
               name_fa: &str,
               name_en: &str,
               comment_fa: &str,
               comment_en: &str,
               value_type: ConfigValueType,
               default_value: &str,
               min_value: f64,
               max_value: f64,
               side: ConfigSide,
               requires_restart: bool|
     -> ConfigKeyNode {
        ConfigKeyNode {
            uuid: uuid.to_string(),
            key: key.to_string(),
            name_fa: name_fa.to_string(),
            name_en: name_en.to_string(),
            comment_fa: comment_fa.to_string(),
            comment_en: comment_en.to_string(),
            value_type,
            default_value: default_value.to_string(),
            min_value,
            max_value,
            side,
            requires_restart,
        }
    };
    let keys = vec![
        key(
            "c9999999-9999-4999-8999-999999999991",
            "ember_glow",
            "درخشش اخگر",
            "Ember Glow",
            "شدت نور و درخشش وسایل اخگری رو تنظیم می‌کنه.",
            "Controls how bright ember items glow.",
            ConfigValueType::Float,
            "0.5",
            0.0,
            1.0,
            ConfigSide::Common,
            false,
        ),
        key(
            "c9999999-9999-4999-8999-999999999992",
            "greeting",
            "پیام خوش‌آمد",
            "Greeting",
            "پیامی که موقع باز کردن صفحهٔ تنظیمات نشون داده می‌شه.",
            "Message shown at the top of the config screen.",
            ConfigValueType::String,
            "سلام از بلاکیا",
            0.0,
            0.0,
            ConfigSide::Client,
            false,
        ),
        key(
            "c9999999-9999-4999-8999-999999999993",
            "max_ember_blocks",
            "بیشترین بلوک اخگر",
            "Max Ember Blocks",
            "سقف تعداد بلوک‌های اخگری که یک جا ساخته می‌شن.",
            "Upper bound for ember block stacks.",
            ConfigValueType::Int,
            "8",
            1.0,
            64.0,
            ConfigSide::Common,
            true,
        ),
        key(
            "c9999999-9999-4999-8999-999999999994",
            "show_hints",
            "نشون دادن راهنماها",
            "Show Hints",
            "راهنماهای کوتاه توی صفحه‌ها رو نشون بده یا نه.",
            "Show short hints across screens.",
            ConfigValueType::Bool,
            "true",
            0.0,
            1.0,
            ConfigSide::Client,
            false,
        ),
    ];
    for node in keys {
        project
            .nodes
            .insert(node.uuid.clone(), Node::ConfigKey(node));
    }
    project
}

pub fn fixed_direct_java_uuid() -> String {
    "caaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa".to_string()
}

/// Stage 39 fixture: one clean direct Java helper under the custom/ boundary.
pub fn direct_java_project() -> ModProject {
    let mut project = slice_project();
    let node = crate::direct_java::default_direct_java(
        &project,
        fixed_direct_java_uuid(),
        "EmberHelper".to_string(),
        "custom".to_string(),
        None,
    );
    project
        .nodes
        .insert(node.uuid.clone(), Node::DirectJava(node));
    project
}

/// Stage 41 fixture: one direct Java helper seeded with a missing semicolon so
/// the compile-boot-fix loop must detect the real Gradle/javac failure, apply
/// a diff-gated fix and then pass the real Fabric boot assertions.
pub fn fix_loop_project() -> ModProject {
    let mut project = direct_java_project();
    let uuid = fixed_direct_java_uuid();
    if let Some(crate::ir::Node::DirectJava(f)) = project.nodes.get_mut(&uuid) {
        f.source = f
            .source
            .replace("return \"EmberHelper\";", "return \"EmberHelper\"");
    }
    project
}

pub fn fixed_machine_uuid() -> String {
    "c3333333-3333-4333-8333-333333333333".to_string()
}
pub fn fixed_machine_gui_uuid() -> String {
    "c2222222-2222-4222-8222-222222222222".to_string()
}

/// Stage 32 fixture: a bound 3-slot furnace GUI + a furnace machine that
/// processes raw iron into iron ingots in 10 ticks with coal fuel.
pub fn machine_project() -> ModProject {
    let mut project = gui_project();
    let gui_uuid = fixed_machine_gui_uuid();
    let gui = crate::ir::GuiScreenNode {
        uuid: gui_uuid.clone(),
        id: "firecraft:ember_furnace_gui".to_string(),
        name_fa: "صفحهٔ کورهٔ اخگر".to_string(),
        name_en: "Ember Furnace GUI".to_string(),
        cols: 3,
        rows: 1,
        background_ref: None,
        player_inventory: true,
        slots: crate::gui::default_slots(3, 1),
        shift_click_rules: crate::gui::default_rules(3, 1, true),
    };
    project.nodes.insert(gui.uuid.clone(), Node::GuiScreen(gui));
    let machine = crate::ir::MachineNode {
        uuid: fixed_machine_uuid(),
        id: "firecraft:ember_furnace".to_string(),
        name_fa: "کورهٔ اخگر".to_string(),
        name_en: "Ember Furnace".to_string(),
        preset: crate::ir::MachinePreset::Furnace,
        slot_count: 3,
        input_slot: 0,
        fuel_slot: Some(1),
        output_slot: 2,
        processes: vec![crate::ir::MachineProcess {
            input_item: "minecraft:raw_iron".to_string(),
            input_count: 1,
            output_item: "minecraft:iron_ingot".to_string(),
            output_count: 1,
            process_ticks: 10,
        }],
        fuel_item: "minecraft:coal".to_string(),
        fuel_burn_ticks: 200,
        redstone_mode: crate::ir::MachineRedstoneMode::Ignored,
        comparator: true,
        persistence: true,
        gui_ref: Some(gui_uuid),
    };
    project
        .nodes
        .insert(machine.uuid.clone(), Node::Machine(machine));
    project
}

pub fn fixed_gui_uuid() -> String {
    "c1111111-1111-4111-8111-111111111111".to_string()
}

/// Stage 31 fixture: a chest-like 9×3 GUI with player inventory and the two
/// default shift-click rules on top of the slice project.
pub fn gui_project() -> ModProject {
    let mut project = slice_project();
    let gui = crate::ir::GuiScreenNode {
        uuid: fixed_gui_uuid(),
        id: "firecraft:ember_chest".to_string(),
        name_fa: "صندوق اخگر".to_string(),
        name_en: "Ember Chest".to_string(),
        cols: 9,
        rows: 3,
        background_ref: None,
        player_inventory: true,
        slots: crate::gui::default_slots(9, 3),
        shift_click_rules: crate::gui::default_rules(9, 3, true),
    };
    project.nodes.insert(gui.uuid.clone(), Node::GuiScreen(gui));
    project
}

pub fn fixed_sound_chime_uuid() -> String {
    "b3111111-1111-4111-8111-111111111111".to_string()
}
pub fn fixed_sound_whoosh_uuid() -> String {
    "b3222222-2222-4222-8222-222222222222".to_string()
}

/// Stage 30 fixture: a music-disc chime wired nowhere plus a block/mob-wired
/// whoosh. Both OGG files are original CC0 synthesized tones committed under
/// fixtures/ with provenance (no Mojang audio).
pub fn sound_project() -> ModProject {
    let mut project = mob_project();
    let chime_bytes = include_bytes!("../../../fixtures/ember_chime.ogg");
    let whoosh_bytes = include_bytes!("../../../fixtures/ember_whoosh.ogg");
    let chime_prov = crate::ir::Provenance {
        source: "synthesized".to_string(),
        author: "تیم بلاکیا".to_string(),
        license: "CC0-1.0".to_string(),
        url: None,
        date: "2026-12-28".to_string(),
        note: "زنگ ۴۴۰ هرتز ساخته‌شده برای نمونهٔ بلاکیا".to_string(),
    };
    let whoosh_prov = crate::ir::Provenance {
        source: "synthesized".to_string(),
        author: "تیم بلاکیا".to_string(),
        license: "CC0-1.0".to_string(),
        url: None,
        date: "2026-12-28".to_string(),
        note: "خشخش ۳۲۰ تا ۱۸۰ هرتز ساخته‌شده برای نمونهٔ بلاکیا".to_string(),
    };
    let mut chime = crate::sound::default_sound(
        fixed_sound_chime_uuid(),
        "firecraft:ember_chime".to_string(),
        "زنگ اخگر".to_string(),
        "Ember Chime".to_string(),
        crate::ir::SoundCategory::Record,
        chime_bytes,
        "ember_chime.ogg".to_string(),
        chime_prov,
    );
    chime.subtitle_fa = "صدای زنگ اخگر".to_string();
    chime.subtitle_en = "Ember chime rings".to_string();
    chime.music_disc = true;
    chime.disc_comparator_output = 11;
    let mut whoosh = crate::sound::default_sound(
        fixed_sound_whoosh_uuid(),
        "firecraft:ember_whoosh".to_string(),
        "خشخش اخگر".to_string(),
        "Ember Whoosh".to_string(),
        crate::ir::SoundCategory::Block,
        whoosh_bytes,
        "ember_whoosh.ogg".to_string(),
        whoosh_prov,
    );
    whoosh.trim_start_ms = 40;
    whoosh.trim_end_ms = whoosh.duration_ms.saturating_sub(30);
    whoosh.fade_in_ms = 20;
    whoosh.fade_out_ms = 30;
    whoosh.volume = 0.85;
    whoosh.pitch = 0.9;
    whoosh.subtitle_fa = "بلوک اخگر صدا می‌ده".to_string();
    whoosh.subtitle_en = "Ember block whooshes".to_string();
    whoosh.wire_block_uuid = Some(fixed_block_uuid());
    project.nodes.insert(chime.uuid.clone(), Node::Sound(chime));
    project
        .nodes
        .insert(whoosh.uuid.clone(), Node::Sound(whoosh));
    if let Some(Node::Mob(mob)) = project.nodes.get_mut(&fixed_mob_uuid()) {
        mob.ambient_sound = "firecraft:ember_whoosh".to_string();
    }
    project
}

pub fn fixed_effect_warmth_uuid() -> String {
    "b1111111-1111-4111-8111-111111111111".to_string()
}
pub fn fixed_effect_scorch_uuid() -> String {
    "b1222222-2222-4222-8222-222222222222".to_string()
}

/// Stage 28 fixture: beneficial heal/attribute effect with brewing recipe +
/// icon texture reference, and a harmful periodic-damage effect with fallback
/// generated icon.
pub fn effect_project() -> ModProject {
    use crate::ir::EffectAttribute;
    use crate::ir::{EffectCategory, EffectModifierOperation, EffectNode, EffectTickAction};
    let mut project = slice_project();
    let warmth = EffectNode {
        uuid: fixed_effect_warmth_uuid(),
        id: "firecraft:ember_warmth".to_string(),
        name_fa: "گرمای اخگر".to_string(),
        name_en: "Ember Warmth".to_string(),
        category: EffectCategory::Beneficial,
        color: "#ff8a3c".to_string(),
        attribute: EffectAttribute::MaxHealth,
        modifier_amount: 4.0,
        modifier_operation: EffectModifierOperation::AddValue,
        tick_action: EffectTickAction::Heal,
        tick_amount: 1.0,
        tick_interval_ticks: 10,
        duration_seconds: 30,
        icon_texture_ref: Some(fixed_texture_uuid()),
        brew_base_potion: "minecraft:awkward".to_string(),
        brew_reagent: "firecraft:ember_shard".to_string(),
    };
    let scorch = EffectNode {
        uuid: fixed_effect_scorch_uuid(),
        id: "firecraft:ember_scorch".to_string(),
        name_fa: "سوختگی اخگر".to_string(),
        name_en: "Ember Scorch".to_string(),
        category: EffectCategory::Harmful,
        color: "#c22a1a".to_string(),
        attribute: EffectAttribute::MovementSpeed,
        modifier_amount: -0.2,
        modifier_operation: EffectModifierOperation::AddMultipliedBase,
        tick_action: EffectTickAction::Harm,
        tick_amount: 2.0,
        tick_interval_ticks: 20,
        duration_seconds: 10,
        icon_texture_ref: None,
        brew_base_potion: String::new(),
        brew_reagent: String::new(),
    };
    project
        .nodes
        .insert(warmth.uuid.clone(), Node::Effect(warmth));
    project
        .nodes
        .insert(scorch.uuid.clone(), Node::Effect(scorch));
    project
}

pub fn fixed_enchant_touch_uuid() -> String {
    "b0111111-1111-4111-8111-111111111111".to_string()
}
pub fn fixed_enchant_frost_uuid() -> String {
    "b0222222-2222-4222-8222-222222222222".to_string()
}

/// Stage 27 fixture: two mutually exclusive data-driven enchantments with
/// damage / protection effects and linear cost curves.
pub fn enchant_project() -> ModProject {
    use crate::ir::{EnchantEffectKind, EnchantSlot, EnchantmentNode};
    let mut project = slice_project();
    let touch = EnchantmentNode {
        uuid: fixed_enchant_touch_uuid(),
        id: "firecraft:ember_touch".to_string(),
        name_fa: "لمس اخگر".to_string(),
        name_en: "Ember Touch".to_string(),
        max_level: 3,
        weight: 5,
        anvil_cost: 2,
        min_cost_base: 5,
        min_cost_per_level: 10,
        max_cost_base: 25,
        max_cost_per_level: 10,
        supported_items: "#minecraft:enchantable/durability".to_string(),
        primary_items: "#minecraft:enchantable/melee_weapon".to_string(),
        slots: vec![EnchantSlot::Mainhand],
        effect_kind: EnchantEffectKind::Damage,
        effect_base: 1.0,
        effect_per_level: 0.5,
        exclusive_with: vec!["firecraft:ember_frost".to_string()],
    };
    let frost = EnchantmentNode {
        uuid: fixed_enchant_frost_uuid(),
        id: "firecraft:ember_frost".to_string(),
        name_fa: "سرماى اخگر".to_string(),
        name_en: "Ember Frost".to_string(),
        max_level: 4,
        weight: 4,
        anvil_cost: 1,
        min_cost_base: 10,
        min_cost_per_level: 8,
        max_cost_base: 30,
        max_cost_per_level: 8,
        supported_items: "#minecraft:enchantable/armor".to_string(),
        primary_items: String::new(),
        slots: vec![EnchantSlot::Armor],
        effect_kind: EnchantEffectKind::DamageProtection,
        effect_base: 1.0,
        effect_per_level: 1.0,
        exclusive_with: vec!["firecraft:ember_touch".to_string()],
    };
    project
        .nodes
        .insert(touch.uuid.clone(), Node::Enchantment(touch));
    project
        .nodes
        .insert(frost.uuid.clone(), Node::Enchantment(frost));
    project
}

pub fn fixed_loot_uuid() -> String {
    "f1111111-1111-4111-8111-111111111111".to_string()
}

/// Golden loot mod: the ember block uses a custom weighted loot table with a
/// fortune bonus entry and a killed-by-player condition.
pub fn loot_project() -> ModProject {
    let mut project = slice_project();
    let loot_uuid = fixed_loot_uuid();
    let table = LootTableNode {
        uuid: loot_uuid.clone(),
        id: "firecraft:ember_block_loot".to_string(),
        name_fa: "لوت بلوک اخگر".to_string(),
        name_en: "Ember Block Loot".to_string(),
        context: LootContext::Block,
        pools: vec![LootPool {
            rolls_min: 1,
            rolls_max: 1,
            entries: vec![
                LootEntry {
                    item: "firecraft:ember_shard".to_string(),
                    weight: 3,
                    min: 1,
                    max: 2,
                    fortune_bonus: true,
                    silk_touch: false,
                    killed_by_player: false,
                },
                LootEntry {
                    item: "minecraft:coal".to_string(),
                    weight: 1,
                    min: 1,
                    max: 1,
                    fortune_bonus: false,
                    silk_touch: false,
                    killed_by_player: true,
                },
            ],
        }],
    };
    project
        .nodes
        .insert(loot_uuid.clone(), Node::LootTable(table));
    if let Some(Node::Block(block)) = project.nodes.get_mut(&fixed_block_uuid()) {
        block.loot_ref = Some(loot_uuid);
    }
    project
}

pub fn fixed_tag_block_uuid() -> String {
    "aa111111-1111-4111-8111-111111111111".to_string()
}
pub fn fixed_tag_item_uuid() -> String {
    "aa222222-2222-4222-8222-222222222222".to_string()
}

/// Golden tags/datapack mod: explicit vanilla-wired block tag, custom item tag
/// and a merge-safe tag set (replace=false). No Mojang data is copied.
pub fn tag_project() -> ModProject {
    let mut project = slice_project();
    let block_tag = TagSetNode {
        uuid: fixed_tag_block_uuid(),
        id: "minecraft:mineable/pickaxe".to_string(),
        registry: TagRegistry::Block,
        members: vec!["firecraft:ember_block".to_string()],
        replace: false,
    };
    project
        .nodes
        .insert(block_tag.uuid.clone(), Node::TagSet(block_tag));
    let item_tag = TagSetNode {
        uuid: fixed_tag_item_uuid(),
        id: "firecraft:ember_supplies".to_string(),
        registry: TagRegistry::Item,
        members: vec!["firecraft:ember_shard".to_string()],
        replace: false,
    };
    project
        .nodes
        .insert(item_tag.uuid.clone(), Node::TagSet(item_tag));
    project
}

/// Stage 43 fixture: slice project plus vanilla-only data nodes (tag,
/// enchantment, advancement, dimension, biome, feature, structure), a legal
/// sound and one stolen provenance texture to exercise the standalone gate.
pub fn standalone_project() -> ModProject {
    use crate::ir::{
        AdvancementFrame, AdvancementNode, AdvancementTriggerKind, DimensionGenerator,
        DimensionNode, EnchantEffectKind, EnchantSlot, EnchantmentNode, FeatureKind, SoundCategory,
        SpawnDimension,
    };
    let mut project = slice_project();

    let vanilla_tag = TagSetNode {
        uuid: "c4300001-1111-4111-8111-111111111111".to_string(),
        id: "firecraft:vanilla_fuels".to_string(),
        registry: TagRegistry::Item,
        members: vec![
            "minecraft:coal".to_string(),
            "minecraft:charcoal".to_string(),
        ],
        replace: false,
    };
    project
        .nodes
        .insert(vanilla_tag.uuid.clone(), Node::TagSet(vanilla_tag));
    let mod_tag = TagSetNode {
        uuid: "c4300002-1111-4111-8111-111111111111".to_string(),
        id: "firecraft:ember_supplies".to_string(),
        registry: TagRegistry::Item,
        members: vec!["firecraft:ember_shard".to_string()],
        replace: false,
    };
    project
        .nodes
        .insert(mod_tag.uuid.clone(), Node::TagSet(mod_tag));

    let touch = EnchantmentNode {
        uuid: "c4300003-1111-4111-8111-111111111111".to_string(),
        id: "firecraft:vanilla_touch".to_string(),
        name_fa: "لمس وانیلا".to_string(),
        name_en: "Vanilla Touch".to_string(),
        max_level: 2,
        weight: 5,
        anvil_cost: 2,
        min_cost_base: 5,
        min_cost_per_level: 10,
        max_cost_base: 25,
        max_cost_per_level: 10,
        supported_items: "#minecraft:enchantable/durability".to_string(),
        primary_items: "#minecraft:enchantable/melee_weapon".to_string(),
        slots: vec![EnchantSlot::Mainhand],
        effect_kind: EnchantEffectKind::Damage,
        effect_base: 1.0,
        effect_per_level: 0.5,
        exclusive_with: vec![],
    };
    project
        .nodes
        .insert(touch.uuid.clone(), Node::Enchantment(touch));
    let broken_enchant = EnchantmentNode {
        uuid: "c4300004-1111-4111-8111-111111111111".to_string(),
        id: "firecraft:mod_tag_touch".to_string(),
        name_fa: "لمس تگ مود".to_string(),
        name_en: "Mod Tag Touch".to_string(),
        max_level: 2,
        weight: 5,
        anvil_cost: 2,
        min_cost_base: 5,
        min_cost_per_level: 10,
        max_cost_base: 25,
        max_cost_per_level: 10,
        supported_items: "#firecraft:ember_supplies".to_string(),
        primary_items: String::new(),
        slots: vec![EnchantSlot::Mainhand],
        effect_kind: EnchantEffectKind::Damage,
        effect_base: 1.0,
        effect_per_level: 0.5,
        exclusive_with: vec![],
    };
    project.nodes.insert(
        broken_enchant.uuid.clone(),
        Node::Enchantment(broken_enchant),
    );

    let vanilla_adv = AdvancementNode {
        uuid: "c4300005-1111-4111-8111-111111111111".to_string(),
        id: "firecraft:vanilla_root".to_string(),
        name_fa: "اولین الماس".to_string(),
        name_en: "First Diamond".to_string(),
        description_fa: "یه الماس وانیلا پیدا کن.".to_string(),
        description_en: "Find a vanilla diamond.".to_string(),
        icon: "minecraft:emerald".to_string(),
        frame: AdvancementFrame::Task,
        parent: None,
        trigger_kind: AdvancementTriggerKind::ObtainItem,
        trigger_target: "minecraft:diamond".to_string(),
        reward_xp: 5,
        reward_recipes: vec![],
    };
    project
        .nodes
        .insert(vanilla_adv.uuid.clone(), Node::Advancement(vanilla_adv));
    let mod_adv = AdvancementNode {
        uuid: "c4300006-1111-4111-8111-111111111111".to_string(),
        id: "firecraft:mod_root".to_string(),
        name_fa: "اخگر مود".to_string(),
        name_en: "Mod Ember".to_string(),
        description_fa: "خردهٔ اخگر مود را بردار.".to_string(),
        description_en: "Pick up a mod ember shard.".to_string(),
        icon: "firecraft:ember_shard".to_string(),
        frame: AdvancementFrame::Task,
        parent: None,
        trigger_kind: AdvancementTriggerKind::ObtainItem,
        trigger_target: "firecraft:ember_shard".to_string(),
        reward_xp: 5,
        reward_recipes: vec![],
    };
    project
        .nodes
        .insert(mod_adv.uuid.clone(), Node::Advancement(mod_adv));

    let realm = DimensionNode {
        uuid: "c4300007-1111-4111-8111-111111111111".to_string(),
        id: "firecraft:vanilla_realm".to_string(),
        name_fa: "قلمرو وانیلا".to_string(),
        name_en: "Vanilla Realm".to_string(),
        has_skylight: true,
        has_ceiling: false,
        has_fixed_time: false,
        coordinate_scale: 1.0,
        min_y: 0,
        height: 256,
        logical_height: 256,
        ambient_light: 0.2,
        sky_color: "#6a8cff".to_string(),
        fog_color: "#b0c8ff".to_string(),
        ambient_color: "#101018".to_string(),
        generator: DimensionGenerator::Flat,
        top_block: "minecraft:stone".to_string(),
        portal_block: "firecraft:ember_block".to_string(),
    };
    project
        .nodes
        .insert(realm.uuid.clone(), Node::Dimension(realm));

    let grove = crate::biome::default_biome(
        "c4300008-1111-4111-8111-111111111111".to_string(),
        "firecraft:vanilla_grove".to_string(),
        "بیشهٔ وانیلا".to_string(),
        "Vanilla Grove".to_string(),
        SpawnDimension::Overworld,
    );
    project.nodes.insert(grove.uuid.clone(), Node::Biome(grove));

    let ore = crate::worldgen::default_feature(
        "c4300009-1111-4111-8111-111111111111".to_string(),
        "firecraft:vanilla_ore".to_string(),
        "سنگ آهن وانیلا".to_string(),
        "Vanilla Iron Ore".to_string(),
        FeatureKind::Ore,
    );
    project.nodes.insert(ore.uuid.clone(), Node::Feature(ore));

    let mut ruin = crate::worldgen::default_structure(
        "c430000a-1111-4111-8111-111111111111".to_string(),
        "firecraft:vanilla_ruin".to_string(),
        "ویرانهٔ وانیلا".to_string(),
        "Vanilla Ruin".to_string(),
        SpawnDimension::Overworld,
    );
    ruin.loot_table = "minecraft:chests/simple_dungeon".to_string();
    ruin.blocks.push(crate::ir::StructureBlock {
        block: "minecraft:chest".to_string(),
        x: 1,
        y: 0,
        z: 0,
    });
    project
        .nodes
        .insert(ruin.uuid.clone(), Node::Structure(ruin));

    let chime_bytes = include_bytes!("../../../fixtures/ember_chime.ogg");
    let chime_prov = Provenance {
        source: "synthesized".to_string(),
        author: "تیم بلاکیا".to_string(),
        license: "CC0-1.0".to_string(),
        url: None,
        date: "2026-12-29".to_string(),
        note: "زنگ ۴۴۰ هرتز ساخته‌شده برای نمونهٔ بلاکیا".to_string(),
    };
    let chime = crate::sound::default_sound(
        "c430000b-1111-4111-8111-111111111111".to_string(),
        "firecraft:standalone_chime".to_string(),
        "زنگ بستهٔ تنها".to_string(),
        "Standalone Chime".to_string(),
        SoundCategory::Block,
        chime_bytes,
        "standalone_chime.ogg".to_string(),
        chime_prov,
    );
    project.nodes.insert(chime.uuid.clone(), Node::Sound(chime));

    let stolen = TextureNode {
        uuid: "c430000c-1111-4111-8111-111111111111".to_string(),
        id: "firecraft:block/copied_vanilla".to_string(),
        size: 16,
        pixels: vec![0; 16 * 16 * 4],
        palette: vec!["#ff0000".to_string()],
        provenance: Provenance {
            source: "Mojang official client jar".to_string(),
            author: "Mojang".to_string(),
            license: "All Rights Reserved".to_string(),
            url: None,
            date: "2026-12-29".to_string(),
            note: "بافت کپی‌شده برای تست گیت حقوقی".to_string(),
        },
    };
    project
        .nodes
        .insert(stolen.uuid.clone(), Node::Texture(stolen));
    project
}

pub fn fixed_redstone_lever_uuid() -> String {
    "c4400001-1111-4111-8111-111111111111".to_string()
}
pub fn fixed_redstone_lamp_uuid() -> String {
    "c4400002-1111-4111-8111-111111111111".to_string()
}
pub fn fixed_redstone_button_uuid() -> String {
    "c4400003-1111-4111-8111-111111111111".to_string()
}
pub fn fixed_redstone_observer_uuid() -> String {
    "c4400004-1111-4111-8111-111111111111".to_string()
}

/// Stage 44 fixture: slice + machine (comparator re-verification) + lever,
/// lamp, button and observer redstone presets.
pub fn redstone_project() -> ModProject {
    use crate::ir::RedstonePreset;
    let mut project = machine_project();
    let lever = crate::redstone::default_redstone(
        fixed_redstone_lever_uuid(),
        "firecraft:ember_lever".to_string(),
        "اهرم اخگر".to_string(),
        "Ember Lever".to_string(),
        RedstonePreset::Lever,
    );
    project
        .nodes
        .insert(lever.uuid.clone(), Node::Redstone(lever));
    let lamp = crate::redstone::default_redstone(
        fixed_redstone_lamp_uuid(),
        "firecraft:ember_lamp".to_string(),
        "چراغ اخگر".to_string(),
        "Ember Lamp".to_string(),
        RedstonePreset::Lamp,
    );
    project
        .nodes
        .insert(lamp.uuid.clone(), Node::Redstone(lamp));
    let button = crate::redstone::default_redstone(
        fixed_redstone_button_uuid(),
        "firecraft:ember_button".to_string(),
        "دکمهٔ اخگر".to_string(),
        "Ember Button".to_string(),
        RedstonePreset::Button,
    );
    project
        .nodes
        .insert(button.uuid.clone(), Node::Redstone(button));
    let observer = crate::redstone::default_redstone(
        fixed_redstone_observer_uuid(),
        "firecraft:ember_observer".to_string(),
        "ناظر اخگر".to_string(),
        "Ember Observer".to_string(),
        RedstonePreset::Observer,
    );
    project
        .nodes
        .insert(observer.uuid.clone(), Node::Redstone(observer));
    project
}

pub fn fixed_profession_smith_uuid() -> String {
    "c4500001-1111-4111-8111-111111111111".to_string()
}
pub fn fixed_profession_wanderer_uuid() -> String {
    "c4500002-1111-4111-8111-111111111111".to_string()
}

/// Stage 45 fixture: vanilla-safe slice block as workstation plus a custom
/// villager profession with level 1/2 trades and a wandering trader offer set.
pub fn profession_project() -> ModProject {
    use crate::ir::{ProfessionKind, ProfessionNode, TradePool, VillagerTradeOffer};
    let mut project = slice_project();
    let smith = ProfessionNode {
        uuid: fixed_profession_smith_uuid(),
        id: "firecraft:ember_smith".to_string(),
        name_fa: "سازندهٔ اخگر".to_string(),
        name_en: "Ember Smith".to_string(),
        profession_kind: ProfessionKind::Villager,
        workstation_block: "firecraft:ember_block".to_string(),
        work_sound: "minecraft:entity.villager.work_toolsmith".to_string(),
        trade_set_amount: 2,
        trades: vec![
            VillagerTradeOffer {
                id: "shards_for_emerald".to_string(),
                pool: TradePool::Level1,
                wants_item: "firecraft:ember_shard".to_string(),
                wants_count: 4,
                additional_wants_item: String::new(),
                additional_wants_count: 1,
                gives_item: "minecraft:emerald".to_string(),
                gives_count: 1,
                max_uses: 16,
                xp: 2,
                reputation_discount: 0.05,
            },
            VillagerTradeOffer {
                id: "coal_for_emerald".to_string(),
                pool: TradePool::Level1,
                wants_item: "minecraft:coal".to_string(),
                wants_count: 12,
                additional_wants_item: String::new(),
                additional_wants_count: 1,
                gives_item: "minecraft:emerald".to_string(),
                gives_count: 1,
                max_uses: 16,
                xp: 2,
                reputation_discount: 0.05,
            },
            VillagerTradeOffer {
                id: "emerald_for_shards".to_string(),
                pool: TradePool::Level2,
                wants_item: "minecraft:emerald".to_string(),
                wants_count: 1,
                additional_wants_item: String::new(),
                additional_wants_count: 1,
                gives_item: "firecraft:ember_shard".to_string(),
                gives_count: 2,
                max_uses: 12,
                xp: 10,
                reputation_discount: 0.05,
            },
        ],
    };
    project
        .nodes
        .insert(smith.uuid.clone(), Node::Profession(smith));
    let wanderer = ProfessionNode {
        uuid: fixed_profession_wanderer_uuid(),
        id: "firecraft:ember_wanderer".to_string(),
        name_fa: "مسافر اخگر".to_string(),
        name_en: "Ember Wanderer".to_string(),
        profession_kind: ProfessionKind::WanderingTrader,
        workstation_block: String::new(),
        work_sound: String::new(),
        trade_set_amount: 2,
        trades: vec![
            VillagerTradeOffer {
                id: "emerald_for_amber".to_string(),
                pool: TradePool::WanderingCommon,
                wants_item: "minecraft:emerald".to_string(),
                wants_count: 1,
                additional_wants_item: String::new(),
                additional_wants_count: 1,
                gives_item: "firecraft:ember_shard".to_string(),
                gives_count: 1,
                max_uses: 4,
                xp: 1,
                reputation_discount: 0.05,
            },
            VillagerTradeOffer {
                id: "shards_for_emerald".to_string(),
                pool: TradePool::WanderingBuying,
                wants_item: "firecraft:ember_shard".to_string(),
                wants_count: 8,
                additional_wants_item: String::new(),
                additional_wants_count: 1,
                gives_item: "minecraft:emerald".to_string(),
                gives_count: 1,
                max_uses: 2,
                xp: 0,
                reputation_discount: 0.05,
            },
        ],
    };
    project
        .nodes
        .insert(wanderer.uuid.clone(), Node::Profession(wanderer));
    project
}

/// Stage 48 fixture: same golden slice content but pinned to an older target
/// so the migration wizard has a real old-pin project to migrate + boot.
pub fn migration_project() -> ModProject {
    let mut project = slice_project();
    project.meta.target = crate::ir::TargetPins {
        loader: "0.16.0".to_string(),
        minecraft: "1.21.4".to_string(),
        fabric_api: "0.119.0+1.21.4".to_string(),
        loom: "1.7-SNAPSHOT".to_string(),
        gradle: "8.10".to_string(),
        java: 21,
    };
    project
}

/// Stage 51 kitchen-sink fixture: 500+ objects (slice + many valid items +
/// one oversized texture + one large loot table) for perf/lint measurements.
pub fn perf_project() -> ModProject {
    use crate::ir::{
        ItemNode, LootContext, LootEntry, LootPool, LootTableNode, Node, Rarity, TextureNode,
    };
    let mut project = slice_project();
    let texture_uuid = fixed_texture_uuid();
    let existing_provenance = project
        .texture(&texture_uuid)
        .map(|t| t.provenance.clone())
        .unwrap_or_default();
    for i in 0..495u32 {
        let item = ItemNode {
            uuid: format!("pf000000-0000-4000-8000-{i:012}"),
            id: format!("firecraft:perf_item_{i}"),
            name_fa: format!("آیتم تست {i}"),
            name_en: format!("Perf Item {i}"),
            max_stack: 64,
            rarity: Rarity::Common,
            glint: false,
            fire_resistant: false,
            lore: Vec::new(),
            tooltip_color: None,
            texture_ref: Some(texture_uuid.clone()),
            model_ref: None,
            creative_tab: "firecraft".to_string(),
        };
        project.nodes.insert(item.uuid.clone(), Node::Item(item));
    }
    let big = TextureNode {
        uuid: "pf000001-0000-4000-8000-000000000001".to_string(),
        id: "firecraft:perf_big_texture".to_string(),
        size: 128,
        pixels: vec![180; 128 * 128 * 4],
        palette: vec!["#ffb454".to_string()],
        provenance: existing_provenance,
    };
    project.nodes.insert(big.uuid.clone(), Node::Texture(big));
    let mut entries = Vec::new();
    for i in 0..30u32 {
        let mut e = LootEntry::default_for("firecraft:ember_shard");
        e.weight = 1 + (i % 3);
        entries.push(e);
    }
    let loot = LootTableNode {
        uuid: "pf000002-0000-4000-8000-000000000002".to_string(),
        id: "firecraft:perf_loot".to_string(),
        name_fa: "لوت تست".to_string(),
        name_en: "Perf Loot".to_string(),
        context: LootContext::Chest,
        pools: vec![LootPool {
            rolls_min: 1,
            rolls_max: 2,
            entries,
        }],
    };
    project
        .nodes
        .insert(loot.uuid.clone(), Node::LootTable(loot));
    project
}

/// Stage 53 fixture: original Blockia tutorial mod that boots clean and is
/// used by the interactive onboarding tutorial.
pub fn tutorial_project() -> ModProject {
    let mut project = slice_project();
    project.meta.name_fa = "مود آموزشی بلاکیا".to_string();
    project.meta.name_en = "Blockia Tutorial Mod".to_string();
    project.meta.description_fa =
        "یه مود کوچیک آموزشی که آیتم، بلوک، بافت و دستور ساخت آماده داره.".to_string();
    project.meta.description_en =
        "A small tutorial mod with an item, block, texture and recipe ready.".to_string();
    project
}

/// Stage 54 kitchen-sink fixture: block + recipe (slice), GUI + machine,
/// a mob, and a loot table for in-world GameTest-style assertions.
pub fn gametest_project() -> ModProject {
    use crate::ir::{LootContext, LootEntry, LootPool, LootTableNode, Node};
    let mut project = machine_project();
    let mob_project = mob_project();
    if let Some(node) = mob_project.nodes.get(&fixed_mob_uuid()) {
        project.nodes.insert(fixed_mob_uuid(), node.clone());
    }
    let loot = LootTableNode {
        uuid: "g4000001-4444-4444-8444-444444444444".to_string(),
        id: "firecraft:gametest_loot".to_string(),
        name_fa: "لوت تست درون‌دنیایی".to_string(),
        name_en: "GameTest Loot".to_string(),
        context: LootContext::Chest,
        pools: vec![LootPool {
            rolls_min: 1,
            rolls_max: 2,
            entries: vec![LootEntry::default_for("firecraft:ember_shard")],
        }],
    };
    project
        .nodes
        .insert(loot.uuid.clone(), Node::LootTable(loot));
    project
}

/// Stage 55 fixture: golden slice with one invalid block map color so crash
/// analyzer has a real safe validation fix to offer and undo.
pub fn crash_project() -> ModProject {
    let mut project = slice_project();
    if let Some(Node::Block(block)) = project.nodes.get_mut(&fixed_block_uuid()) {
        block.map_color = "weirdcolor".to_string();
    }
    project
}
