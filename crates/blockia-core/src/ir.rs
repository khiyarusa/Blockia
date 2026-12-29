//! The single Blockia IR (docs/01, docs/03, docs/14). Every node has a stable
//! UUID and a validated registry id. Serialization is canonical JSON.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::IR_VERSION;
use ts_rs::TS;

pub type NodeId = String;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct TargetPins {
    pub loader: String,
    pub minecraft: String,
    pub fabric_api: String,
    pub loom: String,
    pub gradle: String,
    pub java: u32,
}

impl Default for TargetPins {
    fn default() -> Self {
        Self {
            loader: crate::TARGET_LOADER.to_string(),
            minecraft: crate::TARGET_MINECRAFT.to_string(),
            fabric_api: crate::TARGET_FABRIC_API.to_string(),
            loom: crate::TARGET_LOOM.to_string(),
            gradle: crate::TARGET_GRADLE.to_string(),
            java: crate::TARGET_JAVA,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProjectMeta {
    pub mod_id: String,
    pub name_fa: String,
    pub name_en: String,
    pub version: String,
    pub authors: Vec<String>,
    pub license: String,
    pub description_fa: String,
    pub description_en: String,
    pub icon: Option<String>,
    pub accent: String,
    pub target: TargetPins,
}

impl ProjectMeta {
    pub fn new(mod_id: &str, name_fa: &str, name_en: &str) -> Self {
        Self {
            mod_id: mod_id.to_string(),
            name_fa: name_fa.to_string(),
            name_en: name_en.to_string(),
            version: "1.0.0".to_string(),
            authors: vec!["سازندهٔ مود".to_string()],
            license: "All Rights Reserved".to_string(),
            description_fa: "یک مود ساده که با بلاکیا ساخته شده.".to_string(),
            description_en: "A small mod made with Blockia.".to_string(),
            icon: None,
            accent: "#ffb454".to_string(),
            target: TargetPins::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum BlockTool {
    None,
    Pickaxe,
    Axe,
    Shovel,
    Hoe,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum ToolTier {
    Wood,
    Stone,
    Iron,
    Diamond,
    Netherite,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum BlockShape {
    Cube,
    Slab,
    Stair,
    Fence,
    Pane,
    Wall,
    FenceGate,
    Door,
    Trapdoor,
    Button,
    PressurePlate,
    Custom,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum RecipeType {
    Shaped,
    Shapeless,
    Smelting,
    Blasting,
    Smoking,
    Stonecutting,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct Provenance {
    pub source: String,
    pub author: String,
    pub license: String,
    pub url: Option<String>,
    pub date: String,
    pub note: String,
}

impl Default for Provenance {
    fn default() -> Self {
        Self {
            source: "painted".to_string(),
            author: "سازندهٔ مود".to_string(),
            license: "CC-BY-4.0".to_string(),
            url: None,
            date: "2026-12-25".to_string(),
            note: "با قلم‌موی بلاکیا کشیده شده".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ItemNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub max_stack: u8,
    pub rarity: Rarity,
    pub glint: bool,
    pub fire_resistant: bool,
    pub lore: Vec<String>,
    pub tooltip_color: Option<String>,
    pub texture_ref: Option<NodeId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_ref: Option<NodeId>,
    pub creative_tab: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct BlockNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub hardness: f32,
    pub resistance: f32,
    pub tool: BlockTool,
    pub tool_tier: ToolTier,
    pub light: u8,
    pub sound_group: String,
    pub map_color: String,
    pub shape: BlockShape,
    pub blockstate_props: BTreeMap<String, String>,
    pub loot_ref: Option<NodeId>,
    pub tags: Vec<String>,
    pub texture_ref: Option<NodeId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_ref: Option<NodeId>,
    pub creative_tab: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct TextureNode {
    pub uuid: NodeId,
    pub id: String,
    pub size: u16,
    /// RGBA8 rows, length = size * size * 4.
    pub pixels: Vec<u8>,
    pub palette: Vec<String>,
    pub provenance: Provenance,
}

impl TextureNode {
    pub fn pixel_at(&self, x: u16, y: u16) -> Option<[u8; 4]> {
        if x >= self.size || y >= self.size {
            return None;
        }
        let idx = ((y as usize) * (self.size as usize) + (x as usize)) * 4;
        self.pixels
            .get(idx..idx + 4)
            .map(|p| [p[0], p[1], p[2], p[3]])
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct RecipeNode {
    pub uuid: NodeId,
    pub id: String,
    pub recipe_type: RecipeType,
    /// Row-major 3x3 grid of item node UUIDs (empty = null).
    pub grid: Vec<Option<NodeId>>,
    pub result: Option<NodeId>,
    pub result_count: u8,
    pub group: Option<String>,
}

impl RecipeNode {
    pub fn empty_grid() -> Vec<Option<NodeId>> {
        vec![None; 9]
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum FoodAnimation {
    Eat,
    Drink,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct FoodEffect {
    /// Vanilla effect id, e.g. `minecraft:regeneration`.
    pub effect: String,
    pub duration_ticks: u32,
    pub amplifier: u8,
    pub chance: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct FoodProfileNode {
    pub uuid: NodeId,
    pub item_uuid: NodeId,
    /// Hunger points restored, 0..=20 (shown as 10 drumstick icons).
    pub hunger: u8,
    /// Hidden saturation points, 0..=20 (visual bar in the form).
    pub saturation: f32,
    pub eat_ticks: u16,
    pub always_edible: bool,
    pub effects: Vec<FoodEffect>,
    pub container_return: Option<String>,
    pub animation: FoodAnimation,
    pub sound: String,
    pub consume_particles: bool,
}

impl FoodProfileNode {
    pub fn default_for(item_uuid: &str) -> Self {
        Self {
            uuid: uuid::Uuid::new_v4().to_string(),
            item_uuid: item_uuid.to_string(),
            hunger: 6,
            saturation: 6.0,
            eat_ticks: 32,
            always_edible: false,
            effects: Vec::new(),
            container_return: None,
            animation: FoodAnimation::Eat,
            sound: "generic_eat".to_string(),
            consume_particles: true,
        }
    }

    pub fn animation_fa(&self) -> &'static str {
        match self.animation {
            FoodAnimation::Eat => "خوردن",
            FoodAnimation::Drink => "نوشیدن",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum ToolKind {
    Pickaxe,
    Axe,
    Shovel,
    Hoe,
    Sword,
    Bow,
    Crossbow,
}

impl ToolKind {
    pub fn is_projectile(self) -> bool {
        matches!(self, ToolKind::Bow | ToolKind::Crossbow)
    }

    pub fn label_fa(self) -> &'static str {
        match self {
            ToolKind::Pickaxe => "کلنگ",
            ToolKind::Axe => "تبر",
            ToolKind::Shovel => "بیل",
            ToolKind::Hoe => "بیلچه",
            ToolKind::Sword => "شمشیر",
            ToolKind::Bow => "کمان",
            ToolKind::Crossbow => "تیرکمان",
        }
    }
}

/// Tool material + behavior presets on an Item. Material numbers are stored
/// explicitly so custom tiers never get hardcoded in generated Java.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ToolProfileNode {
    pub uuid: NodeId,
    pub item_uuid: NodeId,
    pub tool_kind: ToolKind,
    /// Mining level / preset family; also picks the vanilla incorrect-blocks tag.
    pub tier: ToolTier,
    pub mining_speed: f32,
    pub durability: u32,
    pub enchantability: u8,
    /// Attack damage bonus passed to the vanilla tool/sword property helpers.
    pub attack_damage: f32,
    pub attack_speed: f32,
    /// Item registry id used in the generated repair item tag.
    pub repair_ingredient: String,
}

impl ToolProfileNode {
    pub fn default_for(item_uuid: &str, kind: ToolKind) -> Self {
        let (tier, speed, durability, ench) = match kind {
            ToolKind::Bow => (ToolTier::Wood, 2.0, 384, 1),
            ToolKind::Crossbow => (ToolTier::Wood, 2.0, 465, 1),
            _ => (ToolTier::Iron, 6.0, 250, 14),
        };
        let (damage, attack_speed) = tool_kind_attack_defaults(kind);
        Self {
            uuid: uuid::Uuid::new_v4().to_string(),
            item_uuid: item_uuid.to_string(),
            tool_kind: kind,
            tier,
            mining_speed: speed,
            durability,
            enchantability: ench,
            attack_damage: damage,
            attack_speed,
            repair_ingredient: "minecraft:iron_ingot".to_string(),
        }
    }

    pub fn apply_tier_preset(&mut self, tier: ToolTier) {
        self.tier = tier;
        if !self.tool_kind.is_projectile() {
            let preset = tool_tier_preset(tier);
            self.mining_speed = preset.mining_speed;
            self.durability = preset.durability;
            self.enchantability = preset.enchantability;
        }
    }
}

pub struct ToolTierPreset {
    pub mining_speed: f32,
    pub durability: u32,
    pub enchantability: u8,
    pub attack_bonus: f32,
}

pub fn tool_tier_preset(tier: ToolTier) -> ToolTierPreset {
    match tier {
        ToolTier::Wood => ToolTierPreset {
            mining_speed: 2.0,
            durability: 59,
            enchantability: 15,
            attack_bonus: 0.0,
        },
        ToolTier::Stone => ToolTierPreset {
            mining_speed: 4.0,
            durability: 131,
            enchantability: 5,
            attack_bonus: 1.0,
        },
        ToolTier::Iron => ToolTierPreset {
            mining_speed: 6.0,
            durability: 250,
            enchantability: 14,
            attack_bonus: 2.0,
        },
        ToolTier::Diamond => ToolTierPreset {
            mining_speed: 8.0,
            durability: 1561,
            enchantability: 10,
            attack_bonus: 3.0,
        },
        ToolTier::Netherite => ToolTierPreset {
            mining_speed: 9.0,
            durability: 2031,
            enchantability: 15,
            attack_bonus: 4.0,
        },
    }
}

pub fn tool_kind_attack_defaults(kind: ToolKind) -> (f32, f32) {
    match kind {
        ToolKind::Pickaxe => (1.0, -2.8),
        ToolKind::Axe => (6.0, -3.2),
        ToolKind::Shovel => (1.5, -3.0),
        ToolKind::Hoe => (0.0, -3.0),
        ToolKind::Sword => (3.0, -2.4),
        ToolKind::Bow | ToolKind::Crossbow => (0.0, 0.0),
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum ArmorPiece {
    Helmet,
    Chestplate,
    Leggings,
    Boots,
}

impl ArmorPiece {
    pub const ALL: [ArmorPiece; 4] = [
        ArmorPiece::Helmet,
        ArmorPiece::Chestplate,
        ArmorPiece::Leggings,
        ArmorPiece::Boots,
    ];

    pub fn suffix(self) -> &'static str {
        match self {
            ArmorPiece::Helmet => "helmet",
            ArmorPiece::Chestplate => "chestplate",
            ArmorPiece::Leggings => "leggings",
            ArmorPiece::Boots => "boots",
        }
    }

    pub fn label_fa(self) -> &'static str {
        match self {
            ArmorPiece::Helmet => "کلاهخود",
            ArmorPiece::Chestplate => "زرهٔ سینه",
            ArmorPiece::Leggings => "شلوار زره",
            ArmorPiece::Boots => "چکمه",
        }
    }

    pub fn label_en(self) -> &'static str {
        match self {
            ArmorPiece::Helmet => "Helmet",
            ArmorPiece::Chestplate => "Chestplate",
            ArmorPiece::Leggings => "Leggings",
            ArmorPiece::Boots => "Boots",
        }
    }

    pub fn index(self) -> usize {
        match self {
            ArmorPiece::Helmet => 0,
            ArmorPiece::Chestplate => 1,
            ArmorPiece::Leggings => 2,
            ArmorPiece::Boots => 3,
        }
    }
}

/// A full four-piece armor set. One node generates four registered items,
/// their models/lang, and the 26.4.1 equipment asset + layered humanoid sheets.
/// Each piece keeps its own item texture so a set is never forced onto one
/// repeated texture. No Mojang assets are stored here.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ArmorSetNode {
    pub uuid: NodeId,
    /// Base registry id, e.g. `fireforge:ember_armor`. Piece ids append
    /// `_helmet`, `_chestplate`, `_leggings`, `_boots`.
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    /// Defense points in [helmet, chestplate, leggings, boots] order.
    pub defense: [u8; 4],
    pub toughness: f32,
    pub knockback_resistance: f32,
    /// Equip sound key, e.g. `item.armor.equip_iron`.
    pub equip_sound: String,
    /// Per-piece item icon texture refs (helmet, chestplate, leggings, boots).
    pub textures: [Option<NodeId>; 4],
    /// Optional explicit 64x32 layer sheets (taken from Texture nodes).
    pub layer1_ref: Option<NodeId>,
    pub layer2_ref: Option<NodeId>,
    pub trim_note: String,
    pub creative_tab: String,
}

impl ArmorSetNode {
    pub fn default_defense() -> [u8; 4] {
        [2, 6, 5, 2]
    }

    pub fn piece_id(&self, piece: ArmorPiece) -> String {
        format!("{}_{}", self.id, piece.suffix())
    }

    pub fn piece_ids(&self) -> Vec<(ArmorPiece, String)> {
        ArmorPiece::ALL
            .iter()
            .map(|p| (*p, self.piece_id(*p)))
            .collect()
    }

    pub fn piece_name_fa(&self, piece: ArmorPiece) -> String {
        format!("{} {}", piece.label_fa(), self.name_fa)
    }

    pub fn piece_name_en(&self, piece: ArmorPiece) -> String {
        format!("{} {}", self.name_en, piece.label_en())
    }

    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}

fn is_false(v: &bool) -> bool {
    !*v
}

/// A named bone/group used by entity models (from `.bbmodel` outliner groups
/// or created in the box/bone editor). Boxes attach by `bone` name.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelBone {
    pub name: String,
    pub pivot: [f32; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelElement {
    pub name: String,
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub rotation: Option<[f32; 3]>,
    pub origin: Option<[f32; 3]>,
    /// Per-face UV rectangles keyed by north/east/south/west/up/down.
    pub faces: BTreeMap<String, [f32; 4]>,
    /// Optional bone name for entity box/bone models.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub bone: String,
}

impl ModelElement {
    pub fn default_cube(name: &str, from: [f32; 3], to: [f32; 3]) -> Self {
        let mut faces = BTreeMap::new();
        for face in ["north", "east", "south", "west", "up", "down"] {
            faces.insert(face.to_string(), [0.0, 0.0, 4.0, 4.0]);
        }
        Self {
            name: name.to_string(),
            from,
            to,
            rotation: None,
            origin: None,
            faces,
            bone: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct DisplayTransform {
    pub rotation: [f32; 3],
    pub translation: [f32; 3],
    pub scale: [f32; 3],
}

impl Default for DisplayTransform {
    fn default() -> Self {
        Self {
            rotation: [0.0, 0.0, 0.0],
            translation: [0.0, 0.0, 0.0],
            scale: [1.0, 1.0, 1.0],
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelDisplay {
    pub gui: DisplayTransform,
    pub hand: DisplayTransform,
    pub ground: DisplayTransform,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum AnimationEasing {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
}

impl AnimationEasing {
    pub fn label_fa(self) -> &'static str {
        match self {
            AnimationEasing::Linear => "یکنواخت",
            AnimationEasing::EaseIn => "آرام شروع شود",
            AnimationEasing::EaseOut => "آرام تمام شود",
            AnimationEasing::EaseInOut => "آرام شروع و تمام شود",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct AnimationKeyframe {
    /// Time inside the clip in seconds (0..=clip.length).
    pub time: f32,
    /// Bone rotation in degrees per axis.
    pub rotation: [f32; 3],
    /// Bone offset in model pixels per axis.
    #[serde(default)]
    pub position: [f32; 3],
    pub easing: AnimationEasing,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct AnimationTrack {
    pub bone: String,
    pub keyframes: Vec<AnimationKeyframe>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelAnimation {
    /// Clip name: walk, idle, attack, hurt or death.
    pub name: String,
    /// Clip length in seconds.
    pub length: f32,
    pub looped: bool,
    pub tracks: Vec<AnimationTrack>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    /// Parent model id, e.g. `minecraft:block/cross` or `minecraft:item/handheld`.
    pub parent: String,
    pub texture_ref: Option<NodeId>,
    pub elements: Vec<ModelElement>,
    pub display: ModelDisplay,
    /// Entity box/bone model (mob model editor) rather than item/block JSON.
    #[serde(default, skip_serializing_if = "is_false")]
    pub entity: bool,
    /// Bone/group list for entity models.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bones: Vec<ModelBone>,
    /// Texture atlas resolution used by entity UV guides (e.g. 64x32).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<[u32; 2]>,
    /// Keyframe animation clips for entity models (walk/idle/attack/hurt/death).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub animations: Vec<ModelAnimation>,
}

pub const MODEL_FACES: [&str; 6] = ["north", "east", "south", "west", "up", "down"];

impl ModelNode {
    pub fn parent_preset_fa(&self) -> &'static str {
        if self.parent.contains("item/") {
            "دسته‌ای"
        } else if self.parent.contains("cross") {
            "گل و بوته"
        } else if self.parent.contains("pane") {
            "شیشه"
        } else {
            "مکعب"
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum LootContext {
    Block,
    Mob,
    Chest,
    Fishing,
}

impl LootContext {
    pub fn type_id(self) -> &'static str {
        match self {
            LootContext::Block => "minecraft:block",
            LootContext::Mob => "minecraft:entity",
            LootContext::Chest => "minecraft:chest",
            LootContext::Fishing => "minecraft:fishing",
        }
    }

    pub fn folder(self) -> &'static str {
        match self {
            LootContext::Block => "blocks",
            LootContext::Mob => "entities",
            LootContext::Chest => "chests",
            LootContext::Fishing => "gameplay/fishing",
        }
    }

    pub fn label_fa(self) -> &'static str {
        match self {
            LootContext::Block => "بلوک",
            LootContext::Mob => "موجود",
            LootContext::Chest => "صندوق",
            LootContext::Fishing => "ماهی‌گیری",
        }
    }

    pub fn from_type_id(id: &str) -> Option<Self> {
        match id {
            "minecraft:block" => Some(LootContext::Block),
            "minecraft:entity" => Some(LootContext::Mob),
            "minecraft:chest" => Some(LootContext::Chest),
            "minecraft:fishing" => Some(LootContext::Fishing),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct LootEntry {
    pub item: String,
    /// Relative weight among entries in the pool (1..=1000).
    pub weight: u32,
    pub min: u32,
    pub max: u32,
    /// Adds a fortune bonus (`apply_bonus` ore_drops) to the drop.
    pub fortune_bonus: bool,
    /// Requires silk touch (`tool/can_silk_touch`).
    pub silk_touch: bool,
    /// Only drops when killed by a player.
    pub killed_by_player: bool,
}

impl LootEntry {
    pub fn default_for(item: &str) -> Self {
        Self {
            item: item.to_string(),
            weight: 1,
            min: 1,
            max: 1,
            fortune_bonus: false,
            silk_touch: false,
            killed_by_player: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct LootPool {
    pub rolls_min: u8,
    pub rolls_max: u8,
    pub entries: Vec<LootEntry>,
}

impl LootPool {
    pub fn default_pool() -> Self {
        Self {
            rolls_min: 1,
            rolls_max: 1,
            entries: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct LootTableNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub context: LootContext,
    pub pools: Vec<LootPool>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum TagRegistry {
    Block,
    Item,
    EntityType,
}

impl TagRegistry {
    pub fn folder(self) -> &'static str {
        match self {
            TagRegistry::Block => "block",
            TagRegistry::Item => "item",
            TagRegistry::EntityType => "entity_type",
        }
    }

    pub fn label_fa(self) -> &'static str {
        match self {
            TagRegistry::Block => "بلوک",
            TagRegistry::Item => "آیتم",
            TagRegistry::EntityType => "موجود",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct TagSetNode {
    pub uuid: NodeId,
    /// Full tag id, e.g. `minecraft:mineable/pickaxe` or `firecraft:ember_group`.
    pub id: String,
    pub registry: TagRegistry,
    pub members: Vec<String>,
    /// True wipes the vanilla/other tag file instead of merging (dangerous).
    pub replace: bool,
}

impl TagSetNode {
    pub fn display_name(&self) -> String {
        self.id.clone()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct CreativeTabNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    /// Registry id of the icon item/block (None falls back to first item).
    pub icon: Option<String>,
    /// Ordered registry ids shown in this mod tab.
    pub items: Vec<String>,
}

impl CreativeTabNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
    pub fn icon_id(&self) -> Option<&str> {
        self.icon
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| self.items.first().map(|s| s.as_str()))
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum MobBehavior {
    Passive,
    Neutral,
    Hostile,
}

impl MobBehavior {
    pub fn label_fa(self) -> &'static str {
        match self {
            MobBehavior::Passive => "آروم (بی‌آزار)",
            MobBehavior::Neutral => "خنثی (تا تحریک نشده کاری نداره)",
            MobBehavior::Hostile => "خطرناک (حمله می‌کنه)",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum SpawnGroup {
    Monster,
    Creature,
    Ambient,
}

impl SpawnGroup {
    pub fn label_fa(self) -> &'static str {
        match self {
            SpawnGroup::Monster => "هیولا (شب و تاریکی)",
            SpawnGroup::Creature => "جانور (روز و چمن)",
            SpawnGroup::Ambient => "محیطی (خفاش و ماهی)",
        }
    }
    pub fn mc_const(self) -> &'static str {
        match self {
            SpawnGroup::Monster => "MobCategory.MONSTER",
            SpawnGroup::Creature => "MobCategory.CREATURE",
            SpawnGroup::Ambient => "MobCategory.AMBIENT",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS, Default)]
#[serde(rename_all = "snake_case")]
pub enum SpawnDimension {
    #[default]
    Overworld,
    Nether,
    End,
}

impl SpawnDimension {
    pub fn label_fa(self) -> &'static str {
        match self {
            SpawnDimension::Overworld => "دنیای معمولی (Overworld)",
            SpawnDimension::Nether => "دوزخ (Nether)",
            SpawnDimension::End => "پایان (End)",
        }
    }
    pub fn selector_java(self) -> &'static str {
        match self {
            SpawnDimension::Overworld => "foundInOverworld()",
            SpawnDimension::Nether => "foundInTheNether()",
            SpawnDimension::End => "foundInTheEnd()",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS, Default)]
#[serde(rename_all = "snake_case")]
pub enum SpawnTime {
    #[default]
    Any,
    Day,
    Night,
}

impl SpawnTime {
    pub fn label_fa(self) -> &'static str {
        match self {
            SpawnTime::Any => "هر ساعت",
            SpawnTime::Day => "فقط روز",
            SpawnTime::Night => "فقط شب",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS, Default)]
#[serde(rename_all = "snake_case")]
pub enum SpawnLight {
    #[default]
    Any,
    Bright,
    Dark,
}

impl SpawnLight {
    pub fn label_fa(self) -> &'static str {
        match self {
            SpawnLight::Any => "هر نور",
            SpawnLight::Bright => "روشن (نور ۸+)",
            SpawnLight::Dark => "تاریک (نور کمتر از ۸)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct MobSpawn {
    pub group: SpawnGroup,
    pub weight: u32,
    pub min_group: u32,
    pub max_group: u32,
    pub biomes: Vec<String>,
    #[serde(default)]
    pub dimension: SpawnDimension,
    #[serde(default)]
    pub time: SpawnTime,
    #[serde(default)]
    pub light: SpawnLight,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct MobDrop {
    pub item: String,
    pub min: u32,
    pub max: u32,
    pub chance: f32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum SentenceTrigger {
    PlayerNear,
    Damaged,
    LowHealth,
    Day,
    Night,
    PlayerHoldsItem,
    EverySeconds,
    Death,
    InWater,
    InFire,
    NearBlock,
    Ridden,
}

impl SentenceTrigger {
    pub fn label_fa(self) -> &'static str {
        match self {
            SentenceTrigger::PlayerNear => "وقتی بازیکن نزدیک شد",
            SentenceTrigger::Damaged => "وقتی آسیب دید",
            SentenceTrigger::LowHealth => "اگر سلامتی کم شد",
            SentenceTrigger::Day => "روزها",
            SentenceTrigger::Night => "شب‌ها",
            SentenceTrigger::PlayerHoldsItem => "اگر آیتمی دست بازیکن بود",
            SentenceTrigger::EverySeconds => "هر چند ثانیه",
            SentenceTrigger::Death => "وقتی مرد",
            SentenceTrigger::InWater => "اگر در آب بود",
            SentenceTrigger::InFire => "اگر در آتش بود",
            SentenceTrigger::NearBlock => "نزدیک بلوک شد",
            SentenceTrigger::Ridden => "وقتی بازیکن سوارش شد",
        }
    }
    pub fn allowed_actions(self) -> &'static [SentenceAction] {
        use SentenceAction as A;
        match self {
            SentenceTrigger::PlayerNear => &[A::MoveToward, A::Flee, A::Attack],
            SentenceTrigger::Damaged => &[A::Flee, A::Attack, A::PlaySound, A::SpawnParticle],
            SentenceTrigger::LowHealth => &[A::EatFood, A::DrinkPotion, A::Retreat],
            SentenceTrigger::Day => &[A::Sleep],
            SentenceTrigger::Night => &[A::WakeAndWander],
            SentenceTrigger::PlayerHoldsItem => &[A::FollowItem],
            SentenceTrigger::EverySeconds => &[A::PlaySound, A::SpawnParticle, A::GiveLoot],
            SentenceTrigger::Death => &[A::GiveLoot, A::SmallExplosion, A::ChatMessage],
            SentenceTrigger::InWater => &[A::Swim, A::JumpOut],
            SentenceTrigger::InFire => &[A::Flee],
            SentenceTrigger::NearBlock => &[A::MineBlock, A::StandOnBlock, A::AvoidBlock],
            SentenceTrigger::Ridden => &[A::ControlledRide],
        }
    }
    pub fn needs_item(self) -> bool {
        matches!(
            self,
            SentenceTrigger::PlayerHoldsItem | SentenceTrigger::NearBlock
        )
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum SentenceAction {
    MoveToward,
    Flee,
    Attack,
    PlaySound,
    SpawnParticle,
    EatFood,
    DrinkPotion,
    Retreat,
    Sleep,
    WakeAndWander,
    FollowItem,
    GiveLoot,
    SmallExplosion,
    ChatMessage,
    Swim,
    JumpOut,
    MineBlock,
    StandOnBlock,
    AvoidBlock,
    ControlledRide,
}

impl SentenceAction {
    pub fn label_fa(self) -> &'static str {
        match self {
            SentenceAction::MoveToward => "به سمتش برو",
            SentenceAction::Flee => "فرار کن",
            SentenceAction::Attack => "حمله کن",
            SentenceAction::PlaySound => "صدا دربیار",
            SentenceAction::SpawnParticle => "ذره پخش کن",
            SentenceAction::EatFood => "غذا بخور",
            SentenceAction::DrinkPotion => "معجون بخور",
            SentenceAction::Retreat => "عقب‌نشینی کن",
            SentenceAction::Sleep => "بخواب",
            SentenceAction::WakeAndWander => "بیدار شو و گشت بزن",
            SentenceAction::FollowItem => "دنبالش برو",
            SentenceAction::GiveLoot => "لوت بده",
            SentenceAction::SmallExplosion => "انفجار کوچک کن",
            SentenceAction::ChatMessage => "پیام بده",
            SentenceAction::Swim => "شنا کن",
            SentenceAction::JumpOut => "بیرون بپر",
            SentenceAction::MineBlock => "بکنش",
            SentenceAction::StandOnBlock => "رویش بایست",
            SentenceAction::AvoidBlock => "ازش دوری کن",
            SentenceAction::ControlledRide => "کنترل‌پذیر شو",
        }
    }
    pub fn goal_selector(self) -> &'static str {
        match self {
            SentenceAction::Attack => "MeleeAttackGoal",
            SentenceAction::MoveToward => "MoveTowardGoal",
            SentenceAction::Flee | SentenceAction::Retreat => "PanicGoal",
            SentenceAction::Swim | SentenceAction::JumpOut => "FloatGoal",
            SentenceAction::WakeAndWander => "RandomStrollGoal",
            SentenceAction::Sleep => "SleepGoal",
            SentenceAction::FollowItem => "TemptGoal",
            _ => "SentenceGoal",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum SentenceCondition {
    None,
    HealthBelow,
    NightOnly,
    DayOnly,
}

impl SentenceCondition {
    pub fn label_fa(self) -> &'static str {
        match self {
            SentenceCondition::None => "بدون شرط اضافه",
            SentenceCondition::HealthBelow => "اگر جان کمتر از این مقدار بود",
            SentenceCondition::NightOnly => "فقط شب",
            SentenceCondition::DayOnly => "فقط روز",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct BehaviorSentence {
    pub trigger: SentenceTrigger,
    pub action: SentenceAction,
    #[serde(default = "default_sentence_condition")]
    pub condition: SentenceCondition,
    #[serde(default = "default_condition_value")]
    pub condition_value: f32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub item: String,
    pub radius: f32,
    pub cooldown_secs: f32,
}

fn default_sentence_condition() -> SentenceCondition {
    SentenceCondition::None
}
fn default_condition_value() -> f32 {
    30.0
}

impl BehaviorSentence {
    pub fn describe_fa(&self) -> String {
        let mut text = format!("{} ← {}", self.trigger.label_fa(), self.action.label_fa());
        match self.condition {
            SentenceCondition::None => {}
            SentenceCondition::HealthBelow => {
                text.push_str(&format!(
                    "، {} جان کمتر از {}",
                    self.condition.label_fa(),
                    self.condition_value
                ));
            }
            _ => text.push_str(&format!("، {}", self.condition.label_fa())),
        }
        if !self.item.trim().is_empty() {
            text.push_str(&format!(" ({})", self.item));
        }
        if self.trigger == SentenceTrigger::PlayerNear {
            text.push_str(&format!("، شعاع {}", self.radius));
        }
        if self.cooldown_secs > 0.0 {
            text.push_str(&format!("، هر بار حداقل {} ثانیه صبر", self.cooldown_secs));
        }
        text
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum MobPresetKind {
    Tame,
    Breed,
    Ride,
}

impl MobPresetKind {
    pub fn label_fa(self) -> &'static str {
        match self {
            MobPresetKind::Tame => "رام‌شدنی",
            MobPresetKind::Breed => "تولیدمثل",
            MobPresetKind::Ride => "قابل سواری",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct MobNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub behavior: MobBehavior,
    pub max_health: f32,
    pub attack_damage: f32,
    pub movement_speed: f32,
    pub armor: f32,
    pub knockback_resistance: f32,
    pub width: f32,
    pub height: f32,
    pub eye_height: f32,
    pub ambient_sound: String,
    pub hurt_sound: String,
    pub death_sound: String,
    pub texture_ref: Option<String>,
    pub model_ref: Option<String>,
    pub spawn: MobSpawn,
    pub drops: Vec<MobDrop>,
    /// Ordered behavior sentences (index 0 = highest priority, «اول این، بعد این»).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sentences: Vec<BehaviorSentence>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub tameable: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub breedable: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub rideable: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tame_item: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub breed_item: String,
}

impl MobNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
    pub fn spawn_egg_id(&self) -> String {
        match registry_path(&self.id) {
            Some(path) => format!("{}:{}_spawn_egg", self.meta_ns(), path),
            None => format!("{}_spawn_egg", self.id),
        }
    }
    fn meta_ns(&self) -> String {
        self.id
            .split_once(':')
            .map(|(ns, _)| ns.to_string())
            .unwrap_or_else(|| self.id.clone())
    }
    pub fn spawn_egg_name_fa(&self) -> String {
        format!("تخم اسپاون {}", self.display_name())
    }
    pub fn spawn_egg_name_en(&self) -> String {
        format!("{} Spawn Egg", self.name_en.trim())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum BiomeFeatureStep {
    RawGeneration,
    Lakes,
    LocalModifications,
    UndergroundStructures,
    SurfaceStructures,
    Strongholds,
    UndergroundOres,
    UndergroundDecoration,
    FluidSprings,
    VegetalDecoration,
    TopLayerModification,
}

impl BiomeFeatureStep {
    pub const ALL: [BiomeFeatureStep; 11] = [
        BiomeFeatureStep::RawGeneration,
        BiomeFeatureStep::Lakes,
        BiomeFeatureStep::LocalModifications,
        BiomeFeatureStep::UndergroundStructures,
        BiomeFeatureStep::SurfaceStructures,
        BiomeFeatureStep::Strongholds,
        BiomeFeatureStep::UndergroundOres,
        BiomeFeatureStep::UndergroundDecoration,
        BiomeFeatureStep::FluidSprings,
        BiomeFeatureStep::VegetalDecoration,
        BiomeFeatureStep::TopLayerModification,
    ];
    pub fn index(self) -> usize {
        match self {
            BiomeFeatureStep::RawGeneration => 0,
            BiomeFeatureStep::Lakes => 1,
            BiomeFeatureStep::LocalModifications => 2,
            BiomeFeatureStep::UndergroundStructures => 3,
            BiomeFeatureStep::SurfaceStructures => 4,
            BiomeFeatureStep::Strongholds => 5,
            BiomeFeatureStep::UndergroundOres => 6,
            BiomeFeatureStep::UndergroundDecoration => 7,
            BiomeFeatureStep::FluidSprings => 8,
            BiomeFeatureStep::VegetalDecoration => 9,
            BiomeFeatureStep::TopLayerModification => 10,
        }
    }
    pub fn label_fa(self) -> &'static str {
        match self {
            BiomeFeatureStep::RawGeneration => "تولید خام",
            BiomeFeatureStep::Lakes => "دریاچه‌ها",
            BiomeFeatureStep::LocalModifications => "تغییرات محلی",
            BiomeFeatureStep::UndergroundStructures => "سازه‌های زیرزمینی",
            BiomeFeatureStep::SurfaceStructures => "سازه‌های سطحی",
            BiomeFeatureStep::Strongholds => "قلعه‌ها",
            BiomeFeatureStep::UndergroundOres => "سنگ‌ها و فلزها",
            BiomeFeatureStep::UndergroundDecoration => "تزئین زیرزمین",
            BiomeFeatureStep::FluidSprings => "چشمه‌ها",
            BiomeFeatureStep::VegetalDecoration => "گیاه‌ها و درخت‌ها",
            BiomeFeatureStep::TopLayerModification => "لایهٔ رویی",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct BiomeSpawnEntry {
    /// Entity registry id (vanilla or project mob).
    pub mob: String,
    pub group: SpawnGroup,
    pub weight: u32,
    pub min_count: u32,
    pub max_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct BiomeFeature {
    pub step: BiomeFeatureStep,
    /// Placed feature registry id referenced by the biome JSON.
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct BiomeNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    /// Placement target: end and nether are wired through Fabric biome APIs;
    /// overworld is registry-only because Fabric has no stable overworld insert.
    pub dimension: SpawnDimension,
    pub temperature: f32,
    pub downfall: f32,
    pub has_precipitation: bool,
    pub sky_color: String,
    pub fog_color: String,
    pub water_color: String,
    pub grass_color: String,
    pub foliage_color: String,
    pub music_sound: String,
    pub music_min_delay: u32,
    pub music_max_delay: u32,
    pub ambient_sound: String,
    /// End highlands placement weight (also used for future placement rules).
    pub placement_weight: f32,
    pub spawns: Vec<BiomeSpawnEntry>,
    pub features: Vec<BiomeFeature>,
}

impl BiomeNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum FeatureKind {
    Ore,
    Tree,
    Flower,
}

impl FeatureKind {
    pub fn label_fa(self) -> &'static str {
        match self {
            FeatureKind::Ore => "سنگ معدن (رگه‌ای)",
            FeatureKind::Tree => "درخت",
            FeatureKind::Flower => "گل و گیاه کوتاه",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct FeatureNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub feature_kind: FeatureKind,
    /// Ore block / tree trunk block / flower block.
    pub block: String,
    /// Ore host block to replace (stone, deepslate, netherrack...).
    pub replace: String,
    /// Tree leaves block (tree only).
    pub leaf_block: String,
    /// Ore depth range (inclusive, world Y).
    pub min_y: i32,
    pub max_y: i32,
    /// Ore veins per chunk / tree count per chunk / flower count per chunk.
    pub veins_per_chunk: u32,
    /// Ore vein size / tree trunk base height / flower patch size.
    pub vein_size: u32,
    pub discard_chance: f32,
    pub tree_height: u32,
    pub target_biomes: Vec<String>,
    pub dimension: SpawnDimension,
}

impl FeatureNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct StructureBlock {
    /// Block registry id placed at (x, y, z) in the template.
    pub block: String,
    pub x: u8,
    pub y: u8,
    pub z: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct StructureNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub dimension: SpawnDimension,
    pub biomes: Vec<String>,
    /// Structure set random_spread spacing/separation/salt in chunks.
    pub spacing: u32,
    pub separation: u32,
    pub salt: u32,
    /// Jigsaw size (max depth, 1..=7).
    pub size: u32,
    /// Optional loot table id injected into chest blocks in the template.
    pub loot_table: String,
    pub blocks: Vec<StructureBlock>,
}

impl StructureNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
    pub fn template_size(&self) -> [u8; 3] {
        let sx = self.blocks.iter().map(|b| b.x).max().unwrap_or(0) + 1;
        let sy = self.blocks.iter().map(|b| b.y).max().unwrap_or(0) + 1;
        let sz = self.blocks.iter().map(|b| b.z).max().unwrap_or(0) + 1;
        [sx, sy, sz]
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum EnchantSlot {
    Mainhand,
    Offhand,
    Hand,
    Any,
    Armor,
    Head,
    Chest,
    Legs,
    Feet,
}

impl EnchantSlot {
    pub const ALL: [EnchantSlot; 9] = [
        EnchantSlot::Mainhand,
        EnchantSlot::Offhand,
        EnchantSlot::Hand,
        EnchantSlot::Any,
        EnchantSlot::Armor,
        EnchantSlot::Head,
        EnchantSlot::Chest,
        EnchantSlot::Legs,
        EnchantSlot::Feet,
    ];
    pub fn mc_name(self) -> &'static str {
        match self {
            EnchantSlot::Mainhand => "mainhand",
            EnchantSlot::Offhand => "offhand",
            EnchantSlot::Hand => "hand",
            EnchantSlot::Any => "any",
            EnchantSlot::Armor => "armor",
            EnchantSlot::Head => "head",
            EnchantSlot::Chest => "chest",
            EnchantSlot::Legs => "legs",
            EnchantSlot::Feet => "feet",
        }
    }
    pub fn label_fa(self) -> &'static str {
        match self {
            EnchantSlot::Mainhand => "دست اصلی",
            EnchantSlot::Offhand => "دست دوم",
            EnchantSlot::Hand => "هر دو دست",
            EnchantSlot::Any => "هر جا",
            EnchantSlot::Armor => "زره",
            EnchantSlot::Head => "کلاه",
            EnchantSlot::Chest => "سینه‌پوش",
            EnchantSlot::Legs => "شلوار",
            EnchantSlot::Feet => "چکمه",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum EnchantEffectKind {
    Damage,
    DamageProtection,
    MiningEfficiency,
    RepairWithXp,
}

impl EnchantEffectKind {
    pub fn label_fa(self) -> &'static str {
        match self {
            EnchantEffectKind::Damage => "آسیب بیشتر (damage)",
            EnchantEffectKind::DamageProtection => "کم‌کردن آسیب دریافتی (protection)",
            EnchantEffectKind::MiningEfficiency => "سرعت کندن بیشتر (efficiency)",
            EnchantEffectKind::RepairWithXp => "ترمیم با تجربه (mending-like)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct EnchantmentNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub max_level: u8,
    pub weight: u16,
    pub anvil_cost: u8,
    pub min_cost_base: u16,
    pub min_cost_per_level: u16,
    pub max_cost_base: u16,
    pub max_cost_per_level: u16,
    pub supported_items: String,
    pub primary_items: String,
    pub slots: Vec<EnchantSlot>,
    pub effect_kind: EnchantEffectKind,
    pub effect_base: f32,
    pub effect_per_level: f32,
    pub exclusive_with: Vec<String>,
}

impl EnchantmentNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum EffectCategory {
    Beneficial,
    Harmful,
    Neutral,
}

impl EffectCategory {
    pub fn label_fa(self) -> &'static str {
        match self {
            EffectCategory::Beneficial => "مفید (سبز/آبی)",
            EffectCategory::Harmful => "مضر (قرمز)",
            EffectCategory::Neutral => "خنثی (خاکستری)",
        }
    }
    pub fn mc_const(self) -> &'static str {
        match self {
            EffectCategory::Beneficial => "MobEffectCategory.BENEFICIAL",
            EffectCategory::Harmful => "MobEffectCategory.HARMFUL",
            EffectCategory::Neutral => "MobEffectCategory.NEUTRAL",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum EffectAttribute {
    MaxHealth,
    MovementSpeed,
    AttackDamage,
    AttackSpeed,
    Armor,
    ArmorToughness,
    MiningEfficiency,
    KnockbackResistance,
    JumpStrength,
    SafeFallDistance,
}

impl EffectAttribute {
    pub const ALL: [EffectAttribute; 10] = [
        EffectAttribute::MaxHealth,
        EffectAttribute::MovementSpeed,
        EffectAttribute::AttackDamage,
        EffectAttribute::AttackSpeed,
        EffectAttribute::Armor,
        EffectAttribute::ArmorToughness,
        EffectAttribute::MiningEfficiency,
        EffectAttribute::KnockbackResistance,
        EffectAttribute::JumpStrength,
        EffectAttribute::SafeFallDistance,
    ];
    pub fn label_fa(self) -> &'static str {
        match self {
            EffectAttribute::MaxHealth => "جان بیشتر (max_health)",
            EffectAttribute::MovementSpeed => "سرعت راه رفتن (movement_speed)",
            EffectAttribute::AttackDamage => "قدرت حمله (attack_damage)",
            EffectAttribute::AttackSpeed => "سرعت حمله (attack_speed)",
            EffectAttribute::Armor => "زره (armor)",
            EffectAttribute::ArmorToughness => "سختی زره (armor_toughness)",
            EffectAttribute::MiningEfficiency => "سرعت کندن (mining_efficiency)",
            EffectAttribute::KnockbackResistance => "مقاومت به پرتاب (knockback_resistance)",
            EffectAttribute::JumpStrength => "قدرت پرش (jump_strength)",
            EffectAttribute::SafeFallDistance => "ارتفاع سقوط امن (safe_fall_distance)",
        }
    }
    pub fn mc_const(self) -> &'static str {
        match self {
            EffectAttribute::MaxHealth => "Attributes.MAX_HEALTH",
            EffectAttribute::MovementSpeed => "Attributes.MOVEMENT_SPEED",
            EffectAttribute::AttackDamage => "Attributes.ATTACK_DAMAGE",
            EffectAttribute::AttackSpeed => "Attributes.ATTACK_SPEED",
            EffectAttribute::Armor => "Attributes.ARMOR",
            EffectAttribute::ArmorToughness => "Attributes.ARMOR_TOUGHNESS",
            EffectAttribute::MiningEfficiency => "Attributes.MINING_EFFICIENCY",
            EffectAttribute::KnockbackResistance => "Attributes.KNOCKBACK_RESISTANCE",
            EffectAttribute::JumpStrength => "Attributes.JUMP_STRENGTH",
            EffectAttribute::SafeFallDistance => "Attributes.SAFE_FALL_DISTANCE",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum EffectModifierOperation {
    AddValue,
    AddMultipliedBase,
    AddMultipliedTotal,
}

impl EffectModifierOperation {
    pub fn label_fa(self) -> &'static str {
        match self {
            EffectModifierOperation::AddValue => "اضافه/کم کردن عدد ثابت (add_value)",
            EffectModifierOperation::AddMultipliedBase => {
                "درصدی از مقدار پایه (add_multiplied_base)"
            }
            EffectModifierOperation::AddMultipliedTotal => {
                "درصدی از مقدار نهایی (add_multiplied_total)"
            }
        }
    }
    pub fn explanation_fa(self) -> &'static str {
        match self {
            EffectModifierOperation::AddValue => {
                "مثلاً ۴ یعنی ۴ واحد مستقیم به مقدار اضافه می‌شه (چهار قلب بیشتر برای جان)."
            }
            EffectModifierOperation::AddMultipliedBase => {
                "عدد رو به‌صورت ضریب روی مقدار پایهٔ بازی اعمال می‌کنه؛ ۰٫۲ یعنی ۲۰٪ بیشتر از پایه."
            }
            EffectModifierOperation::AddMultipliedTotal => {
                "عدد رو روی مقدار نهایی (بعد از بقیهٔ تغییرها) اعمال می‌کنه؛ ۰٫۲ یعنی ۲۰٪ بیشتر از کل."
            }
        }
    }
    pub fn mc_const(self) -> &'static str {
        match self {
            EffectModifierOperation::AddValue => "AttributeModifier.Operation.ADD_VALUE",
            EffectModifierOperation::AddMultipliedBase => {
                "AttributeModifier.Operation.ADD_MULTIPLIED_BASE"
            }
            EffectModifierOperation::AddMultipliedTotal => {
                "AttributeModifier.Operation.ADD_MULTIPLIED_TOTAL"
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum EffectTickAction {
    None,
    Heal,
    Harm,
}

impl EffectTickAction {
    pub fn label_fa(self) -> &'static str {
        match self {
            EffectTickAction::None => "بدون کار دوره‌ای",
            EffectTickAction::Heal => "ترمیم جان (مثل بازسازی)",
            EffectTickAction::Harm => "آسیب دوره‌ای (مثل مسمومیت)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct EffectNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub category: EffectCategory,
    pub color: String,
    pub attribute: EffectAttribute,
    pub modifier_amount: f32,
    pub modifier_operation: EffectModifierOperation,
    pub tick_action: EffectTickAction,
    pub tick_amount: f32,
    pub tick_interval_ticks: u32,
    pub duration_seconds: u32,
    pub icon_texture_ref: Option<NodeId>,
    pub brew_base_potion: String,
    pub brew_reagent: String,
}

impl EffectNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum ParticleMotion {
    Rise,
    Fall,
    Spiral,
    Burst,
}

impl ParticleMotion {
    pub const ALL: [ParticleMotion; 4] = [
        ParticleMotion::Rise,
        ParticleMotion::Fall,
        ParticleMotion::Spiral,
        ParticleMotion::Burst,
    ];
    pub fn label_fa(self) -> &'static str {
        match self {
            ParticleMotion::Rise => "بالا رفتن (مثل شعله)",
            ParticleMotion::Fall => "پایین افتادن (مثل برف)",
            ParticleMotion::Spiral => "چرخش مارپیچی",
            ParticleMotion::Burst => "پخش‌شدن از یک نقطه (مثل انفجار)",
        }
    }
    pub fn mc_const(self) -> &'static str {
        match self {
            ParticleMotion::Rise => "0",
            ParticleMotion::Fall => "1",
            ParticleMotion::Spiral => "2",
            ParticleMotion::Burst => "3",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum EmitterTargetKind {
    None,
    Block,
    Item,
    Mob,
}

impl EmitterTargetKind {
    pub fn label_fa(self) -> &'static str {
        match self {
            EmitterTargetKind::None => "بدون اتصال",
            EmitterTargetKind::Block => "بلوک",
            EmitterTargetKind::Item => "آیتم",
            EmitterTargetKind::Mob => "موجود",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ParticleNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub motion: ParticleMotion,
    pub color: String,
    pub frame_count: u8,
    pub frame_ticks: u8,
    pub speed: f32,
    pub emitter_kind: EmitterTargetKind,
    pub emitter_target_uuid: Option<NodeId>,
}

impl ParticleNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
    pub fn total_ticks(&self) -> u16 {
        (self.frame_count.max(1) as u16) * (self.frame_ticks.max(1) as u16)
    }
    pub fn frame_at_age(&self, age: u16) -> u8 {
        let count = self.frame_count.max(1);
        let ticks = self.frame_ticks.max(1) as u32;
        (((age as u32) / ticks) % count as u32) as u8
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum SoundCategory {
    Master,
    Music,
    Record,
    Weather,
    Block,
    Hostile,
    Neutral,
    Player,
    Ambient,
    Voice,
}

impl SoundCategory {
    pub const ALL: [SoundCategory; 10] = [
        SoundCategory::Master,
        SoundCategory::Music,
        SoundCategory::Record,
        SoundCategory::Weather,
        SoundCategory::Block,
        SoundCategory::Hostile,
        SoundCategory::Neutral,
        SoundCategory::Player,
        SoundCategory::Ambient,
        SoundCategory::Voice,
    ];
    pub fn label_fa(self) -> &'static str {
        match self {
            SoundCategory::Master => "کلی (Master)",
            SoundCategory::Music => "موسیقی (Music)",
            SoundCategory::Record => "گرامافون/دیسک (Record)",
            SoundCategory::Weather => "آب‌وهوا (Weather)",
            SoundCategory::Block => "بلوک‌ها (Block)",
            SoundCategory::Hostile => "موجودهای خطرناک (Hostile)",
            SoundCategory::Neutral => "موجودهای آرام (Neutral)",
            SoundCategory::Player => "بازیکن (Player)",
            SoundCategory::Ambient => "محیطی (Ambient)",
            SoundCategory::Voice => "صدا/گفتار (Voice)",
        }
    }
    pub fn mc_name(self) -> &'static str {
        match self {
            SoundCategory::Master => "master",
            SoundCategory::Music => "music",
            SoundCategory::Record => "record",
            SoundCategory::Weather => "weather",
            SoundCategory::Block => "block",
            SoundCategory::Hostile => "hostile",
            SoundCategory::Neutral => "neutral",
            SoundCategory::Player => "player",
            SoundCategory::Ambient => "ambient",
            SoundCategory::Voice => "voice",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct SoundNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub category: SoundCategory,
    pub ogg_file_name: String,
    pub ogg_base64: String,
    pub sample_rate: u32,
    pub channels: u8,
    pub duration_ms: u32,
    pub trim_start_ms: u32,
    pub trim_end_ms: u32,
    pub fade_in_ms: u32,
    pub fade_out_ms: u32,
    pub volume: f32,
    pub pitch: f32,
    pub subtitle_fa: String,
    pub subtitle_en: String,
    pub provenance: Provenance,
    pub music_disc: bool,
    pub disc_comparator_output: u8,
    pub wire_block_uuid: Option<NodeId>,
}

impl SoundNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
    pub fn trimmed_ms(&self) -> u32 {
        self.trim_end_ms.saturating_sub(self.trim_start_ms)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct CropDrop {
    pub stage: u8,
    pub item: String,
    pub min: u8,
    pub max: u8,
    pub chance: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct CropNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub stages: u8,
    pub growth_speed: u8,
    pub light_need: u8,
    pub farmland_required: bool,
    pub farmland_block: String,
    pub bonemeal: bool,
    pub bonemeal_stages: u8,
    pub seed_item: String,
    pub leaf_color: String,
    pub fruit_color: String,
    pub drops: Vec<CropDrop>,
}

impl CropNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
    pub fn max_age(&self) -> u8 {
        self.stages.saturating_sub(1)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct FluidNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub color: String,
    pub viscosity: u8,
    pub frames: u8,
    pub frame_ticks: u8,
    pub bucket_item: String,
    pub block_form: bool,
}

impl FluidNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum CommandPermission {
    All,
    Moderators,
    Gamemasters,
    Admins,
    Owners,
}

impl CommandPermission {
    pub fn as_str(&self) -> &'static str {
        match self {
            CommandPermission::All => "all",
            CommandPermission::Moderators => "moderators",
            CommandPermission::Gamemasters => "gamemasters",
            CommandPermission::Admins => "admins",
            CommandPermission::Owners => "owners",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum CommandArgKind {
    Integer,
    String,
    Player,
    Item,
    BlockPos,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum CommandActionKind {
    Message,
    Sum,
    HealPlayer,
    GiveItem,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct CommandArgument {
    pub name: String,
    pub kind: CommandArgKind,
    pub min: i32,
    pub max: i32,
    pub choices: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct CommandBranch {
    pub literal: String,
    pub arguments: Vec<CommandArgument>,
    pub action: CommandActionKind,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct CommandNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub literal: String,
    pub permission: CommandPermission,
    pub branches: Vec<CommandBranch>,
}

impl CommandNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum AdvancementFrame {
    Task,
    Goal,
    Challenge,
}

impl AdvancementFrame {
    pub fn as_str(&self) -> &'static str {
        match self {
            AdvancementFrame::Task => "task",
            AdvancementFrame::Goal => "goal",
            AdvancementFrame::Challenge => "challenge",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum AdvancementTriggerKind {
    ObtainItem,
    KillMob,
    EnterBiome,
    CraftRecipe,
}

impl AdvancementTriggerKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            AdvancementTriggerKind::ObtainItem => "obtain_item",
            AdvancementTriggerKind::KillMob => "kill_mob",
            AdvancementTriggerKind::EnterBiome => "enter_biome",
            AdvancementTriggerKind::CraftRecipe => "craft_recipe",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct AdvancementNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub description_fa: String,
    pub description_en: String,
    pub icon: String,
    pub frame: AdvancementFrame,
    pub parent: Option<String>,
    pub trigger_kind: AdvancementTriggerKind,
    pub trigger_target: String,
    pub reward_xp: u32,
    pub reward_recipes: Vec<String>,
}

impl AdvancementNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum DimensionGenerator {
    Flat,
    Noise,
}

impl DimensionGenerator {
    pub fn as_str(&self) -> &'static str {
        match self {
            DimensionGenerator::Flat => "flat",
            DimensionGenerator::Noise => "noise",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct DimensionNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub has_skylight: bool,
    pub has_ceiling: bool,
    pub has_fixed_time: bool,
    pub coordinate_scale: f64,
    pub min_y: i32,
    pub height: i32,
    pub logical_height: i32,
    pub ambient_light: f64,
    pub sky_color: String,
    pub fog_color: String,
    pub ambient_color: String,
    pub generator: DimensionGenerator,
    pub top_block: String,
    pub portal_block: String,
}

impl DimensionNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum ConfigValueType {
    Bool,
    Int,
    Float,
    String,
}

impl ConfigValueType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ConfigValueType::Bool => "bool",
            ConfigValueType::Int => "int",
            ConfigValueType::Float => "float",
            ConfigValueType::String => "string",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum ConfigSide {
    Common,
    Client,
}

impl ConfigSide {
    pub fn as_str(&self) -> &'static str {
        match self {
            ConfigSide::Common => "common",
            ConfigSide::Client => "client",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConfigKeyNode {
    pub uuid: NodeId,
    pub key: String,
    pub name_fa: String,
    pub name_en: String,
    pub comment_fa: String,
    pub comment_en: String,
    pub value_type: ConfigValueType,
    pub default_value: String,
    pub min_value: f64,
    pub max_value: f64,
    pub side: ConfigSide,
    pub requires_restart: bool,
}

impl ConfigKeyNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            if self.name_en.trim().is_empty() {
                self.key.clone()
            } else {
                self.name_en.clone()
            }
        } else {
            self.name_fa.clone()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct DirectJavaNode {
    pub uuid: NodeId,
    pub class_name: String,
    pub package_name: String,
    pub source: String,
    pub boundary_marker: String,
}

impl DirectJavaNode {
    pub fn display_name(&self) -> String {
        format!("{}.java", self.class_name)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum MachinePreset {
    Furnace,
    Crusher,
    Chest,
    Tank,
}

impl MachinePreset {
    pub const ALL: [MachinePreset; 4] = [
        MachinePreset::Furnace,
        MachinePreset::Crusher,
        MachinePreset::Chest,
        MachinePreset::Tank,
    ];
    pub fn label_fa(self) -> &'static str {
        match self {
            MachinePreset::Furnace => "کوره (تبدیل با سوخت)",
            MachinePreset::Crusher => "خردکن (آسیاب با سوخت)",
            MachinePreset::Chest => "صندوق (فقط ذخیره‌سازی)",
            MachinePreset::Tank => "مخزن (پردازش بدون سوخت)",
        }
    }
    pub fn mc_name(self) -> &'static str {
        match self {
            MachinePreset::Furnace => "furnace",
            MachinePreset::Crusher => "crusher",
            MachinePreset::Chest => "chest",
            MachinePreset::Tank => "tank",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum MachineRedstoneMode {
    Ignored,
    RequiresSignal,
    Inverted,
}

impl MachineRedstoneMode {
    pub const ALL: [MachineRedstoneMode; 3] = [
        MachineRedstoneMode::Ignored,
        MachineRedstoneMode::RequiresSignal,
        MachineRedstoneMode::Inverted,
    ];
    pub fn label_fa(self) -> &'static str {
        match self {
            MachineRedstoneMode::Ignored => "به سیگنال ردستون کاری نداره",
            MachineRedstoneMode::RequiresSignal => "فقط با سیگنال ردستون کار کنه",
            MachineRedstoneMode::Inverted => "فقط وقتی سیگنال ردستون قطعه کار کنه",
        }
    }
    pub fn mc_name(self) -> &'static str {
        match self {
            MachineRedstoneMode::Ignored => "ignored",
            MachineRedstoneMode::RequiresSignal => "requires_signal",
            MachineRedstoneMode::Inverted => "inverted",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct MachineProcess {
    pub input_item: String,
    pub input_count: u8,
    pub output_item: String,
    pub output_count: u8,
    pub process_ticks: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct MachineNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub preset: MachinePreset,
    pub slot_count: u8,
    pub input_slot: u8,
    pub fuel_slot: Option<u8>,
    pub output_slot: u8,
    pub processes: Vec<MachineProcess>,
    pub fuel_item: String,
    pub fuel_burn_ticks: u32,
    pub redstone_mode: MachineRedstoneMode,
    pub comparator: bool,
    pub persistence: bool,
    pub gui_ref: Option<NodeId>,
}

impl MachineNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum RedstonePreset {
    Lever,
    Button,
    Lamp,
    Observer,
}

impl RedstonePreset {
    pub const ALL: [RedstonePreset; 4] = [
        RedstonePreset::Lever,
        RedstonePreset::Button,
        RedstonePreset::Lamp,
        RedstonePreset::Observer,
    ];
    pub fn label_fa(self) -> &'static str {
        match self {
            RedstonePreset::Lever => "اهرم (کلید روشن/خاموش)",
            RedstonePreset::Button => "دکمه (پالس کوتاه)",
            RedstonePreset::Lamp => "چراغ ردستون (مصرف‌کننده)",
            RedstonePreset::Observer => "ناظر (پالس با تغییر همسایه)",
        }
    }
    pub fn mc_name(self) -> &'static str {
        match self {
            RedstonePreset::Lever => "lever",
            RedstonePreset::Button => "button",
            RedstonePreset::Lamp => "lamp",
            RedstonePreset::Observer => "observer",
        }
    }
    pub fn is_source(self) -> bool {
        matches!(
            self,
            RedstonePreset::Lever | RedstonePreset::Button | RedstonePreset::Observer
        )
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum RedstoneComparatorMode {
    Compare,
    Subtract,
}

impl RedstoneComparatorMode {
    pub const ALL: [RedstoneComparatorMode; 2] = [
        RedstoneComparatorMode::Compare,
        RedstoneComparatorMode::Subtract,
    ];
    pub fn label_fa(self) -> &'static str {
        match self {
            RedstoneComparatorMode::Compare => "مقایسه (compare)",
            RedstoneComparatorMode::Subtract => "تفریق (subtract)",
        }
    }
    pub fn mc_name(self) -> &'static str {
        match self {
            RedstoneComparatorMode::Compare => "compare",
            RedstoneComparatorMode::Subtract => "subtract",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct RedstoneNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub preset: RedstonePreset,
    /// Source output strength 0..=15 (Persian explanation in validation).
    pub power: u8,
    /// Button/observer pulse length in game ticks (1..=200).
    pub pulse_ticks: u16,
    /// Lamp lights when the best neighbor signal reaches this threshold 0..=15.
    pub threshold: u8,
    /// Side input strength 0..=15 used by the wiring preview comparator math.
    pub side_strength: u8,
    pub comparator_mode: RedstoneComparatorMode,
    pub piston_movable: bool,
    /// Human Persian observer-like behavior sentence shown in preview/UI.
    pub behavior_sentence: String,
}

impl RedstoneNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum ProfessionKind {
    Villager,
    WanderingTrader,
}

impl ProfessionKind {
    pub const ALL: [ProfessionKind; 2] =
        [ProfessionKind::Villager, ProfessionKind::WanderingTrader];
    pub fn label_fa(self) -> &'static str {
        match self {
            ProfessionKind::Villager => "شغل روستایی",
            ProfessionKind::WanderingTrader => "معامله‌های مسافر دوره‌گرد",
        }
    }
    pub fn mc_name(self) -> &'static str {
        match self {
            ProfessionKind::Villager => "villager",
            ProfessionKind::WanderingTrader => "wandering_trader",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum TradePool {
    Level1,
    Level2,
    Level3,
    Level4,
    Level5,
    WanderingCommon,
    WanderingUncommon,
    WanderingBuying,
}

impl TradePool {
    pub const ALL: [TradePool; 8] = [
        TradePool::Level1,
        TradePool::Level2,
        TradePool::Level3,
        TradePool::Level4,
        TradePool::Level5,
        TradePool::WanderingCommon,
        TradePool::WanderingUncommon,
        TradePool::WanderingBuying,
    ];
    pub fn label_fa(self) -> &'static str {
        match self {
            TradePool::Level1 => "سطح ۱ (تازه‌کار)",
            TradePool::Level2 => "سطح ۲ (کارآموز)",
            TradePool::Level3 => "سطح ۳ (استاد)",
            TradePool::Level4 => "سطح ۴ (ماهر)",
            TradePool::Level5 => "سطح ۵ (بزرگ)",
            TradePool::WanderingCommon => "مسافر — معمولی",
            TradePool::WanderingUncommon => "مسافر — کمیاب",
            TradePool::WanderingBuying => "مسافر — خرید از بازیکن",
        }
    }
    pub fn level(self) -> Option<u8> {
        match self {
            TradePool::Level1 => Some(1),
            TradePool::Level2 => Some(2),
            TradePool::Level3 => Some(3),
            TradePool::Level4 => Some(4),
            TradePool::Level5 => Some(5),
            _ => None,
        }
    }
    pub fn is_wandering(self) -> bool {
        self.level().is_none()
    }
    pub fn wandering_tag(self) -> &'static str {
        match self {
            TradePool::WanderingCommon => "common",
            TradePool::WanderingUncommon => "uncommon",
            TradePool::WanderingBuying => "buying",
            _ => "",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct VillagerTradeOffer {
    pub id: String,
    pub pool: TradePool,
    pub wants_item: String,
    pub wants_count: u8,
    pub additional_wants_item: String,
    pub additional_wants_count: u8,
    pub gives_item: String,
    pub gives_count: u8,
    pub max_uses: u16,
    pub xp: u16,
    pub reputation_discount: f32,
}

impl VillagerTradeOffer {
    pub fn display_fa(&self) -> String {
        let extra = if self.additional_wants_item.trim().is_empty() {
            String::new()
        } else {
            format!(
                " + {} ×{}",
                self.additional_wants_item.trim(),
                self.additional_wants_count
            )
        };
        format!(
            "{} ×{}{} ← {} ×{}",
            self.wants_item.trim(),
            self.wants_count,
            extra,
            self.gives_item.trim(),
            self.gives_count
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProfessionNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub profession_kind: ProfessionKind,
    /// Project block id used as the job-site workstation (villager kind).
    pub workstation_block: String,
    pub work_sound: String,
    pub trade_set_amount: u8,
    pub trades: Vec<VillagerTradeOffer>,
}

impl ProfessionNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuiSlot {
    pub index: u16,
    pub col: u8,
    pub row: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ShiftClickRule {
    pub from_start: u16,
    pub from_end: u16,
    pub to_start: u16,
    pub to_end: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuiScreenNode {
    pub uuid: NodeId,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
    pub cols: u8,
    pub rows: u8,
    pub background_ref: Option<NodeId>,
    pub player_inventory: bool,
    pub slots: Vec<GuiSlot>,
    pub shift_click_rules: Vec<ShiftClickRule>,
}

impl GuiScreenNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct LangEntryNode {
    pub uuid: NodeId,
    pub key: String,
    pub fa: String,
    pub en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Node {
    Item(ItemNode),
    Block(BlockNode),
    Texture(TextureNode),
    Recipe(RecipeNode),
    LangEntry(LangEntryNode),
    FoodProfile(FoodProfileNode),
    ToolProfile(ToolProfileNode),
    ArmorSet(ArmorSetNode),
    Model(ModelNode),
    LootTable(LootTableNode),
    TagSet(TagSetNode),
    CreativeTab(CreativeTabNode),
    Mob(MobNode),
    Biome(BiomeNode),
    Feature(FeatureNode),
    Structure(StructureNode),
    Enchantment(EnchantmentNode),
    Effect(EffectNode),
    Particle(ParticleNode),
    Sound(SoundNode),
    GuiScreen(GuiScreenNode),
    Machine(MachineNode),
    Redstone(RedstoneNode),
    Profession(ProfessionNode),
    Crop(CropNode),
    Fluid(FluidNode),
    Command(CommandNode),
    Advancement(AdvancementNode),
    Dimension(DimensionNode),
    ConfigKey(ConfigKeyNode),
    DirectJava(DirectJavaNode),
}

impl Node {
    pub fn uuid(&self) -> &str {
        match self {
            Node::Item(n) => &n.uuid,
            Node::Block(n) => &n.uuid,
            Node::Texture(n) => &n.uuid,
            Node::Recipe(n) => &n.uuid,
            Node::LangEntry(n) => &n.uuid,
            Node::FoodProfile(n) => &n.uuid,
            Node::ToolProfile(n) => &n.uuid,
            Node::ArmorSet(n) => &n.uuid,
            Node::Model(n) => &n.uuid,
            Node::LootTable(n) => &n.uuid,
            Node::TagSet(n) => &n.uuid,
            Node::CreativeTab(n) => &n.uuid,
            Node::Mob(n) => &n.uuid,
            Node::Biome(n) => &n.uuid,
            Node::Feature(n) => &n.uuid,
            Node::Structure(n) => &n.uuid,
            Node::Enchantment(n) => &n.uuid,
            Node::Effect(n) => &n.uuid,
            Node::Particle(n) => &n.uuid,
            Node::Sound(n) => &n.uuid,
            Node::GuiScreen(n) => &n.uuid,
            Node::Machine(n) => &n.uuid,
            Node::Redstone(n) => &n.uuid,
            Node::Profession(n) => &n.uuid,
            Node::Crop(n) => &n.uuid,
            Node::Fluid(n) => &n.uuid,
            Node::Command(n) => &n.uuid,
            Node::Advancement(n) => &n.uuid,
            Node::Dimension(n) => &n.uuid,
            Node::ConfigKey(n) => &n.uuid,
            Node::DirectJava(n) => &n.uuid,
        }
    }

    pub fn registry_id(&self) -> &str {
        match self {
            Node::Item(n) => &n.id,
            Node::Block(n) => &n.id,
            Node::Texture(n) => &n.id,
            Node::Recipe(n) => &n.id,
            Node::LangEntry(n) => &n.key,
            Node::FoodProfile(n) => &n.item_uuid,
            Node::ToolProfile(n) => &n.item_uuid,
            Node::ArmorSet(n) => &n.id,
            Node::Model(n) => &n.id,
            Node::LootTable(n) => &n.id,
            Node::TagSet(n) => &n.id,
            Node::CreativeTab(n) => &n.id,
            Node::Mob(n) => &n.id,
            Node::Biome(n) => &n.id,
            Node::Feature(n) => &n.id,
            Node::Structure(n) => &n.id,
            Node::Enchantment(n) => &n.id,
            Node::Effect(n) => &n.id,
            Node::Particle(n) => &n.id,
            Node::Sound(n) => &n.id,
            Node::GuiScreen(n) => &n.id,
            Node::Machine(n) => &n.id,
            Node::Redstone(n) => &n.id,
            Node::Profession(n) => &n.id,
            Node::Crop(n) => &n.id,
            Node::Fluid(n) => &n.id,
            Node::Command(n) => &n.id,
            Node::Advancement(n) => &n.id,
            Node::Dimension(n) => &n.id,
            Node::ConfigKey(n) => &n.key,
            Node::DirectJava(n) => &n.class_name,
        }
    }

    pub fn kind_name(&self) -> &'static str {
        match self {
            Node::Item(_) => "item",
            Node::Block(_) => "block",
            Node::Texture(_) => "texture",
            Node::Recipe(_) => "recipe",
            Node::LangEntry(_) => "lang_entry",
            Node::FoodProfile(_) => "food_profile",
            Node::ToolProfile(_) => "tool_profile",
            Node::ArmorSet(_) => "armor_set",
            Node::Model(_) => "model",
            Node::LootTable(_) => "loot_table",
            Node::TagSet(_) => "tag_set",
            Node::CreativeTab(_) => "creative_tab",
            Node::Mob(_) => "mob",
            Node::Biome(_) => "biome",
            Node::Feature(_) => "feature",
            Node::Structure(_) => "structure",
            Node::Enchantment(_) => "enchantment",
            Node::Effect(_) => "effect",
            Node::Particle(_) => "particle",
            Node::Sound(_) => "sound",
            Node::GuiScreen(_) => "gui_screen",
            Node::Machine(_) => "machine",
            Node::Redstone(_) => "redstone",
            Node::Profession(_) => "profession",
            Node::Crop(_) => "crop",
            Node::Fluid(_) => "fluid",
            Node::Command(_) => "command",
            Node::Advancement(_) => "advancement",
            Node::Dimension(_) => "dimension",
            Node::ConfigKey(_) => "config_key",
            Node::DirectJava(_) => "direct_java",
        }
    }

    pub fn kind_fa(&self) -> &'static str {
        match self {
            Node::Item(_) => "آیتم",
            Node::Block(_) => "بلوک",
            Node::Texture(_) => "بافت",
            Node::Recipe(_) => "دستور ساخت",
            Node::LangEntry(_) => "متن زبان",
            Node::FoodProfile(_) => "غذا",
            Node::ToolProfile(_) => "ابزار",
            Node::ArmorSet(_) => "زره کامل",
            Node::Model(_) => "مدل",
            Node::LootTable(_) => "جدول لوت",
            Node::TagSet(_) => "تگ",
            Node::CreativeTab(_) => "تب کریتیو",
            Node::Mob(_) => "موجود",
            Node::Biome(_) => "بایوم",
            Node::Feature(_) => "فیچر دنیا",
            Node::Structure(_) => "سازه",
            Node::Enchantment(_) => "طلسم",
            Node::Effect(_) => "افکت",
            Node::Particle(_) => "ذره",
            Node::Sound(_) => "صدا",
            Node::GuiScreen(_) => "صفحهٔ رابط",
            Node::Machine(_) => "ماشین",
            Node::Redstone(_) => "قطعهٔ ردستون",
            Node::Profession(_) => "شغل و معامله‌ها",
            Node::Crop(_) => "گیاه",
            Node::Fluid(_) => "مایع",
            Node::Command(_) => "دستور",
            Node::Advancement(_) => "دستاورد",
            Node::Dimension(_) => "بعد",
            Node::ConfigKey(_) => "کلید تنظیمات",
            Node::DirectJava(_) => "فایل جاوا",
        }
    }

    pub fn display_name(&self) -> String {
        match self {
            Node::Item(n) => {
                if n.name_fa.trim().is_empty() {
                    n.name_en.clone()
                } else {
                    n.name_fa.clone()
                }
            }
            Node::Block(n) => {
                if n.name_fa.trim().is_empty() {
                    n.name_en.clone()
                } else {
                    n.name_fa.clone()
                }
            }
            Node::Texture(n) => n.id.clone(),
            Node::Recipe(n) => n.id.clone(),
            Node::LangEntry(n) => n.key.clone(),
            Node::FoodProfile(n) => format!("غذای {}", n.item_uuid),
            Node::ToolProfile(n) => format!("{} {}", n.tool_kind.label_fa(), n.item_uuid),
            Node::ArmorSet(n) => n.display_name(),
            Node::Model(n) => n.name_fa.clone(),
            Node::LootTable(n) => n.name_fa.clone(),
            Node::TagSet(n) => n.id.clone(),
            Node::CreativeTab(n) => n.display_name(),
            Node::Mob(n) => n.display_name(),
            Node::Biome(n) => n.display_name(),
            Node::Feature(n) => n.display_name(),
            Node::Structure(n) => n.display_name(),
            Node::Enchantment(n) => n.display_name(),
            Node::Effect(n) => n.display_name(),
            Node::Particle(n) => n.display_name(),
            Node::Sound(n) => n.display_name(),
            Node::GuiScreen(n) => n.display_name(),
            Node::Machine(n) => n.display_name(),
            Node::Redstone(n) => n.display_name(),
            Node::Profession(n) => n.display_name(),
            Node::Crop(n) => n.display_name(),
            Node::Fluid(n) => n.display_name(),
            Node::Command(n) => n.display_name(),
            Node::Advancement(n) => n.display_name(),
            Node::Dimension(n) => n.display_name(),
            Node::ConfigKey(n) => n.display_name(),
            Node::DirectJava(n) => n.display_name(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModProject {
    pub ir_version: u32,
    pub meta: ProjectMeta,
    pub nodes: BTreeMap<NodeId, Node>,
}

impl ModProject {
    pub fn new(meta: ProjectMeta) -> Self {
        Self {
            ir_version: IR_VERSION,
            meta,
            nodes: BTreeMap::new(),
        }
    }

    pub fn empty_slice() -> Self {
        let meta = ProjectMeta::new("firecraft", "آتش‌بازی", "Firecraft");
        Self::new(meta)
    }

    pub fn item_by_id(&self, id: &str) -> Option<&ItemNode> {
        self.nodes.values().find_map(|n| match n {
            Node::Item(item) if item.id == id => Some(item),
            _ => None,
        })
    }

    pub fn block_by_id(&self, id: &str) -> Option<&BlockNode> {
        self.nodes.values().find_map(|n| match n {
            Node::Block(block) if block.id == id => Some(block),
            _ => None,
        })
    }

    pub fn texture(&self, uuid: &str) -> Option<&TextureNode> {
        match self.nodes.get(uuid) {
            Some(Node::Texture(t)) => Some(t),
            _ => None,
        }
    }

    pub fn item(&self, uuid: &str) -> Option<&ItemNode> {
        match self.nodes.get(uuid) {
            Some(Node::Item(i)) => Some(i),
            _ => None,
        }
    }

    pub fn block(&self, uuid: &str) -> Option<&BlockNode> {
        match self.nodes.get(uuid) {
            Some(Node::Block(b)) => Some(b),
            _ => None,
        }
    }

    pub fn recipe(&self, uuid: &str) -> Option<&RecipeNode> {
        match self.nodes.get(uuid) {
            Some(Node::Recipe(r)) => Some(r),
            _ => None,
        }
    }

    pub fn lang_entry(&self, uuid: &str) -> Option<&LangEntryNode> {
        match self.nodes.get(uuid) {
            Some(Node::LangEntry(l)) => Some(l),
            _ => None,
        }
    }

    pub fn food_profile(&self, uuid: &str) -> Option<&FoodProfileNode> {
        match self.nodes.get(uuid) {
            Some(Node::FoodProfile(f)) => Some(f),
            _ => None,
        }
    }

    pub fn food_for_item(&self, item_uuid: &str) -> Option<&FoodProfileNode> {
        self.nodes.values().find_map(|n| match n {
            Node::FoodProfile(f) if f.item_uuid == item_uuid => Some(f),
            _ => None,
        })
    }

    pub fn tool_profile(&self, uuid: &str) -> Option<&ToolProfileNode> {
        match self.nodes.get(uuid) {
            Some(Node::ToolProfile(t)) => Some(t),
            _ => None,
        }
    }

    pub fn tool_for_item(&self, item_uuid: &str) -> Option<&ToolProfileNode> {
        self.nodes.values().find_map(|n| match n {
            Node::ToolProfile(t) if t.item_uuid == item_uuid => Some(t),
            _ => None,
        })
    }

    pub fn tag_set(&self, uuid: &str) -> Option<&TagSetNode> {
        match self.nodes.get(uuid) {
            Some(Node::TagSet(t)) => Some(t),
            _ => None,
        }
    }

    pub fn tag_sets(&self) -> Vec<&TagSetNode> {
        self.nodes
            .values()
            .filter_map(|n| match n {
                Node::TagSet(t) => Some(t),
                _ => None,
            })
            .collect()
    }

    pub fn mob(&self, uuid: &str) -> Option<&MobNode> {
        match self.nodes.get(uuid) {
            Some(Node::Mob(m)) => Some(m),
            _ => None,
        }
    }

    pub fn mobs(&self) -> Vec<&MobNode> {
        let mut mobs: Vec<&MobNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Mob(m) => Some(m),
                _ => None,
            })
            .collect();
        mobs.sort_by(|a, b| a.id.cmp(&b.id));
        mobs
    }

    pub fn mob_by_id(&self, id: &str) -> Option<&MobNode> {
        self.mobs().into_iter().find(|m| m.id == id)
    }

    pub fn biome(&self, uuid: &str) -> Option<&BiomeNode> {
        match self.nodes.get(uuid) {
            Some(Node::Biome(b)) => Some(b),
            _ => None,
        }
    }

    pub fn biomes(&self) -> Vec<&BiomeNode> {
        let mut biomes: Vec<&BiomeNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Biome(b) => Some(b),
                _ => None,
            })
            .collect();
        biomes.sort_by(|a, b| a.id.cmp(&b.id));
        biomes
    }

    pub fn biome_by_id(&self, id: &str) -> Option<&BiomeNode> {
        self.biomes().into_iter().find(|b| b.id == id)
    }

    pub fn feature(&self, uuid: &str) -> Option<&FeatureNode> {
        match self.nodes.get(uuid) {
            Some(Node::Feature(f)) => Some(f),
            _ => None,
        }
    }

    pub fn features(&self) -> Vec<&FeatureNode> {
        let mut out: Vec<&FeatureNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Feature(f) => Some(f),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    pub fn feature_by_id(&self, id: &str) -> Option<&FeatureNode> {
        self.features().into_iter().find(|f| f.id == id)
    }

    pub fn structure(&self, uuid: &str) -> Option<&StructureNode> {
        match self.nodes.get(uuid) {
            Some(Node::Structure(s)) => Some(s),
            _ => None,
        }
    }

    pub fn structures(&self) -> Vec<&StructureNode> {
        let mut out: Vec<&StructureNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Structure(s) => Some(s),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    pub fn structure_by_id(&self, id: &str) -> Option<&StructureNode> {
        self.structures().into_iter().find(|s| s.id == id)
    }

    pub fn enchantment(&self, uuid: &str) -> Option<&EnchantmentNode> {
        match self.nodes.get(uuid) {
            Some(Node::Enchantment(e)) => Some(e),
            _ => None,
        }
    }

    pub fn enchantments(&self) -> Vec<&EnchantmentNode> {
        let mut out: Vec<&EnchantmentNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Enchantment(e) => Some(e),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    pub fn enchantment_by_id(&self, id: &str) -> Option<&EnchantmentNode> {
        self.enchantments().into_iter().find(|e| e.id == id)
    }

    pub fn effect(&self, uuid: &str) -> Option<&EffectNode> {
        match self.nodes.get(uuid) {
            Some(Node::Effect(e)) => Some(e),
            _ => None,
        }
    }

    pub fn effects(&self) -> Vec<&EffectNode> {
        let mut out: Vec<&EffectNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Effect(e) => Some(e),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    pub fn effect_by_id(&self, id: &str) -> Option<&EffectNode> {
        self.effects().into_iter().find(|e| e.id == id)
    }

    pub fn particle(&self, uuid: &str) -> Option<&ParticleNode> {
        match self.nodes.get(uuid) {
            Some(Node::Particle(p)) => Some(p),
            _ => None,
        }
    }

    pub fn particles(&self) -> Vec<&ParticleNode> {
        let mut out: Vec<&ParticleNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Particle(p) => Some(p),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    pub fn particle_by_id(&self, id: &str) -> Option<&ParticleNode> {
        self.particles().into_iter().find(|p| p.id == id)
    }

    pub fn sound(&self, uuid: &str) -> Option<&SoundNode> {
        match self.nodes.get(uuid) {
            Some(Node::Sound(s)) => Some(s),
            _ => None,
        }
    }

    pub fn sounds(&self) -> Vec<&SoundNode> {
        let mut out: Vec<&SoundNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Sound(s) => Some(s),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    pub fn sound_by_id(&self, id: &str) -> Option<&SoundNode> {
        self.sounds().into_iter().find(|s| s.id == id)
    }

    pub fn gui(&self, uuid: &str) -> Option<&GuiScreenNode> {
        match self.nodes.get(uuid) {
            Some(Node::GuiScreen(g)) => Some(g),
            _ => None,
        }
    }

    pub fn guis(&self) -> Vec<&GuiScreenNode> {
        let mut out: Vec<&GuiScreenNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::GuiScreen(g) => Some(g),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    pub fn gui_by_id(&self, id: &str) -> Option<&GuiScreenNode> {
        self.guis().into_iter().find(|g| g.id == id)
    }

    pub fn profession(&self, uuid: &str) -> Option<&ProfessionNode> {
        match self.nodes.get(uuid) {
            Some(Node::Profession(p)) => Some(p),
            _ => None,
        }
    }

    pub fn professions(&self) -> Vec<&ProfessionNode> {
        let mut out: Vec<&ProfessionNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Profession(p) => Some(p),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    pub fn redstone(&self, uuid: &str) -> Option<&RedstoneNode> {
        match self.nodes.get(uuid) {
            Some(Node::Redstone(r)) => Some(r),
            _ => None,
        }
    }

    pub fn redstones(&self) -> Vec<&RedstoneNode> {
        let mut out: Vec<&RedstoneNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Redstone(r) => Some(r),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    pub fn machine(&self, uuid: &str) -> Option<&MachineNode> {
        match self.nodes.get(uuid) {
            Some(Node::Machine(m)) => Some(m),
            _ => None,
        }
    }

    pub fn machines(&self) -> Vec<&MachineNode> {
        let mut out: Vec<&MachineNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Machine(m) => Some(m),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    pub fn machine_by_id(&self, id: &str) -> Option<&MachineNode> {
        self.machines().into_iter().find(|m| m.id == id)
    }

    pub fn crop(&self, uuid: &str) -> Option<&CropNode> {
        match self.nodes.get(uuid) {
            Some(Node::Crop(c)) => Some(c),
            _ => None,
        }
    }

    pub fn crops(&self) -> Vec<&CropNode> {
        let mut out: Vec<&CropNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Crop(c) => Some(c),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    pub fn crop_by_id(&self, id: &str) -> Option<&CropNode> {
        self.crops().into_iter().find(|c| c.id == id)
    }

    pub fn fluid(&self, uuid: &str) -> Option<&FluidNode> {
        match self.nodes.get(uuid) {
            Some(Node::Fluid(f)) => Some(f),
            _ => None,
        }
    }

    pub fn fluids(&self) -> Vec<&FluidNode> {
        let mut out: Vec<&FluidNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Fluid(f) => Some(f),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    pub fn fluid_by_id(&self, id: &str) -> Option<&FluidNode> {
        self.fluids().into_iter().find(|f| f.id == id)
    }

    pub fn command(&self, uuid: &str) -> Option<&CommandNode> {
        match self.nodes.get(uuid) {
            Some(Node::Command(c)) => Some(c),
            _ => None,
        }
    }

    pub fn commands(&self) -> Vec<&CommandNode> {
        let mut out: Vec<&CommandNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Command(c) => Some(c),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.literal.cmp(&b.literal).then(a.id.cmp(&b.id)));
        out
    }

    pub fn command_by_id(&self, id: &str) -> Option<&CommandNode> {
        self.commands().into_iter().find(|c| c.id == id)
    }

    pub fn advancement(&self, uuid: &str) -> Option<&AdvancementNode> {
        match self.nodes.get(uuid) {
            Some(Node::Advancement(a)) => Some(a),
            _ => None,
        }
    }

    pub fn advancements(&self) -> Vec<&AdvancementNode> {
        let mut out: Vec<&AdvancementNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Advancement(a) => Some(a),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id).then(a.uuid.cmp(&b.uuid)));
        out
    }

    pub fn advancement_by_id(&self, id: &str) -> Option<&AdvancementNode> {
        self.advancements().into_iter().find(|a| a.id == id)
    }

    pub fn dimension(&self, uuid: &str) -> Option<&DimensionNode> {
        match self.nodes.get(uuid) {
            Some(Node::Dimension(d)) => Some(d),
            _ => None,
        }
    }

    pub fn dimensions(&self) -> Vec<&DimensionNode> {
        let mut out: Vec<&DimensionNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::Dimension(d) => Some(d),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id).then(a.uuid.cmp(&b.uuid)));
        out
    }

    pub fn dimension_by_id(&self, id: &str) -> Option<&DimensionNode> {
        self.dimensions().into_iter().find(|d| d.id == id)
    }

    pub fn config_key(&self, uuid: &str) -> Option<&ConfigKeyNode> {
        match self.nodes.get(uuid) {
            Some(Node::ConfigKey(c)) => Some(c),
            _ => None,
        }
    }

    pub fn config_keys(&self) -> Vec<&ConfigKeyNode> {
        let mut out: Vec<&ConfigKeyNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::ConfigKey(c) => Some(c),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.key.cmp(&b.key).then(a.uuid.cmp(&b.uuid)));
        out
    }

    pub fn config_key_by_key(&self, key: &str) -> Option<&ConfigKeyNode> {
        self.config_keys().into_iter().find(|c| c.key == key)
    }

    pub fn direct_java(&self, uuid: &str) -> Option<&DirectJavaNode> {
        match self.nodes.get(uuid) {
            Some(Node::DirectJava(f)) => Some(f),
            _ => None,
        }
    }

    pub fn direct_javas(&self) -> Vec<&DirectJavaNode> {
        let mut out: Vec<&DirectJavaNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::DirectJava(f) => Some(f),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| {
            a.package_name
                .cmp(&b.package_name)
                .then(a.class_name.cmp(&b.class_name))
                .then(a.uuid.cmp(&b.uuid))
        });
        out
    }

    pub fn direct_java_by_class(
        &self,
        package_name: &str,
        class_name: &str,
    ) -> Option<&DirectJavaNode> {
        self.direct_javas()
            .into_iter()
            .find(|f| f.package_name == package_name && f.class_name == class_name)
    }

    /// Block wired to this sound set, if any (view helper for codegen).
    pub fn block_sound_wiring(&self, block_uuid: &str) -> Option<&SoundNode> {
        self.sounds()
            .into_iter()
            .find(|s| s.wire_block_uuid.as_deref() == Some(block_uuid))
    }

    pub fn spawn_egg_item_ids(&self) -> Vec<String> {
        self.mobs().into_iter().map(|m| m.spawn_egg_id()).collect()
    }

    pub fn creative_tab(&self, uuid: &str) -> Option<&CreativeTabNode> {
        match self.nodes.get(uuid) {
            Some(Node::CreativeTab(t)) => Some(t),
            _ => None,
        }
    }

    pub fn creative_tabs(&self) -> Vec<&CreativeTabNode> {
        let mut tabs: Vec<&CreativeTabNode> = self
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::CreativeTab(t) => Some(t),
                _ => None,
            })
            .collect();
        tabs.sort_by(|a, b| a.id.cmp(&b.id));
        tabs
    }

    pub fn creative_tab_by_id(&self, id: &str) -> Option<&CreativeTabNode> {
        self.creative_tabs().into_iter().find(|t| t.id == id)
    }

    pub fn loot_table(&self, uuid: &str) -> Option<&LootTableNode> {
        match self.nodes.get(uuid) {
            Some(Node::LootTable(t)) => Some(t),
            _ => None,
        }
    }

    pub fn loot_tables(&self) -> Vec<&LootTableNode> {
        self.nodes
            .values()
            .filter_map(|n| match n {
                Node::LootTable(t) => Some(t),
                _ => None,
            })
            .collect()
    }

    pub fn model_node(&self, uuid: &str) -> Option<&ModelNode> {
        match self.nodes.get(uuid) {
            Some(Node::Model(m)) => Some(m),
            _ => None,
        }
    }

    pub fn armor_set(&self, uuid: &str) -> Option<&ArmorSetNode> {
        match self.nodes.get(uuid) {
            Some(Node::ArmorSet(a)) => Some(a),
            _ => None,
        }
    }

    pub fn armor_sets(&self) -> Vec<&ArmorSetNode> {
        self.nodes
            .values()
            .filter_map(|n| match n {
                Node::ArmorSet(a) => Some(a),
                _ => None,
            })
            .collect()
    }

    pub fn armor_set_by_id(&self, id: &str) -> Option<&ArmorSetNode> {
        self.nodes.values().find_map(|n| match n {
            Node::ArmorSet(a) if a.id == id => Some(a),
            _ => None,
        })
    }

    /// All item ids produced by armor sets (used by codegen and boot tests).
    pub fn armor_item_ids(&self) -> Vec<(String, ArmorPiece)> {
        let mut out = Vec::new();
        for armor in self.armor_sets() {
            for (piece, id) in armor.piece_ids() {
                out.push((id, piece));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// Derived lang map: item/block names plus explicit LangEntry nodes.
    pub fn derived_lang(&self) -> BTreeMap<String, (String, String)> {
        let mut map = BTreeMap::new();
        for node in self.nodes.values() {
            match node {
                Node::Item(i) => {
                    if let Some(path) = registry_path(&i.id) {
                        map.insert(
                            format!("item.{}.{}", self.meta.mod_id, path.replace('/', ".")),
                            (i.name_fa.clone(), i.name_en.clone()),
                        );
                    }
                }
                Node::Block(b) => {
                    if let Some(path) = registry_path(&b.id) {
                        map.insert(
                            format!("block.{}.{}", self.meta.mod_id, path.replace('/', ".")),
                            (b.name_fa.clone(), b.name_en.clone()),
                        );
                    }
                }
                Node::ArmorSet(a) => {
                    for (piece, id) in a.piece_ids() {
                        if let Some(path) = registry_path(&id) {
                            map.insert(
                                format!("item.{}.{}", self.meta.mod_id, path.replace('/', ".")),
                                (a.piece_name_fa(piece), a.piece_name_en(piece)),
                            );
                        }
                    }
                }
                Node::CreativeTab(t) => {
                    if let Some(path) = registry_path(&t.id) {
                        map.insert(
                            format!("itemGroup.{}.{}", self.meta.mod_id, path.replace('/', ".")),
                            (t.name_fa.clone(), t.name_en.clone()),
                        );
                    }
                }
                Node::Mob(m) => {
                    if let Some(path) = registry_path(&m.id) {
                        map.insert(
                            format!("entity.{}.{}", self.meta.mod_id, path.replace('/', ".")),
                            (m.name_fa.clone(), m.name_en.clone()),
                        );
                        map.insert(
                            format!(
                                "item.{}.{}_spawn_egg",
                                self.meta.mod_id,
                                path.replace('/', ".")
                            ),
                            (m.spawn_egg_name_fa(), m.spawn_egg_name_en()),
                        );
                    }
                }
                Node::Biome(b) => {
                    if let Some(path) = registry_path(&b.id) {
                        map.insert(
                            format!("biome.{}.{}", self.meta.mod_id, path.replace('/', ".")),
                            (b.name_fa.clone(), b.name_en.clone()),
                        );
                    }
                }
                Node::Feature(f) => {
                    if let Some(path) = registry_path(&f.id) {
                        map.insert(
                            format!("feature.{}.{}", self.meta.mod_id, path.replace('/', ".")),
                            (f.name_fa.clone(), f.name_en.clone()),
                        );
                    }
                }
                Node::Structure(s) => {
                    if let Some(path) = registry_path(&s.id) {
                        map.insert(
                            format!("structure.{}.{}", self.meta.mod_id, path.replace('/', ".")),
                            (s.name_fa.clone(), s.name_en.clone()),
                        );
                    }
                }
                Node::Enchantment(e) => {
                    if let Some(path) = registry_path(&e.id) {
                        map.insert(
                            format!(
                                "enchantment.{}.{}",
                                self.meta.mod_id,
                                path.replace('/', ".")
                            ),
                            (e.name_fa.clone(), e.name_en.clone()),
                        );
                    }
                }
                Node::Effect(e) => {
                    if let Some(path) = registry_path(&e.id) {
                        map.insert(
                            format!("effect.{}.{}", self.meta.mod_id, path.replace('/', ".")),
                            (e.name_fa.clone(), e.name_en.clone()),
                        );
                        map.insert(
                            format!("potion.{}.{}", self.meta.mod_id, path.replace('/', ".")),
                            (e.name_fa.clone(), e.name_en.clone()),
                        );
                    }
                }
                Node::Particle(p) => {
                    if let Some(path) = registry_path(&p.id) {
                        map.insert(
                            format!("particle.{}.{}", self.meta.mod_id, path.replace('/', ".")),
                            (p.name_fa.clone(), p.name_en.clone()),
                        );
                    }
                }
                Node::Sound(s) => {
                    if let Some(path) = registry_path(&s.id) {
                        let dot = path.replace('/', ".");
                        map.insert(
                            format!("subtitles.{}.{}", self.meta.mod_id, dot),
                            (
                                if s.subtitle_fa.trim().is_empty() {
                                    s.name_fa.clone()
                                } else {
                                    s.subtitle_fa.clone()
                                },
                                if s.subtitle_en.trim().is_empty() {
                                    s.name_en.clone()
                                } else {
                                    s.subtitle_en.clone()
                                },
                            ),
                        );
                        if s.music_disc {
                            map.insert(
                                format!("jukebox_song.{}.{}", self.meta.mod_id, dot),
                                (
                                    format!("دیسک موسیقی {}", s.name_fa),
                                    format!("{} Disc", s.name_en),
                                ),
                            );
                            map.insert(
                                format!("item.{}.music_disc_{}", self.meta.mod_id, dot),
                                (
                                    format!("دیسک موسیقی {}", s.name_fa),
                                    format!("{} Disc", s.name_en),
                                ),
                            );
                        }
                    }
                }
                Node::GuiScreen(g) => {
                    if let Some(path) = registry_path(&g.id) {
                        map.insert(
                            format!("container.{}.{}", self.meta.mod_id, path.replace('/', ".")),
                            (g.name_fa.clone(), g.name_en.clone()),
                        );
                    }
                }
                Node::Machine(m) => {
                    if let Some(path) = registry_path(&m.id) {
                        let dot = path.replace('/', ".");
                        map.insert(
                            format!("block.{}.{}", self.meta.mod_id, dot),
                            (m.name_fa.clone(), m.name_en.clone()),
                        );
                        map.insert(
                            format!("container.{}.{}", self.meta.mod_id, dot),
                            (m.name_fa.clone(), m.name_en.clone()),
                        );
                    }
                }
                Node::Redstone(r) => {
                    if let Some(path) = registry_path(&r.id) {
                        map.insert(
                            format!("block.{}.{}", self.meta.mod_id, path.replace('/', ".")),
                            (r.name_fa.clone(), r.name_en.clone()),
                        );
                    }
                }
                Node::Profession(p) => {
                    if let Some(path) = registry_path(&p.id) {
                        map.insert(
                            format!(
                                "entity.{}.villager.{}",
                                self.meta.mod_id,
                                path.replace('/', ".")
                            ),
                            (p.name_fa.clone(), p.name_en.clone()),
                        );
                    }
                }
                Node::Crop(c) => {
                    if let Some(path) = registry_path(&c.id) {
                        map.insert(
                            format!("block.{}.{}", self.meta.mod_id, path.replace('/', ".")),
                            (c.name_fa.clone(), c.name_en.clone()),
                        );
                    }
                    if let Some(seed_path) = registry_path(&c.seed_item) {
                        map.insert(
                            format!("item.{}.{}", self.meta.mod_id, seed_path.replace('/', ".")),
                            (
                                format!("دانهٔ {}", c.name_fa),
                                format!("{} Seeds", c.name_en),
                            ),
                        );
                    }
                }
                Node::Fluid(f) => {
                    if let Some(path) = registry_path(&f.id) {
                        let dot = path.replace('/', ".");
                        map.insert(
                            format!("block.{}.{}", self.meta.mod_id, dot),
                            (f.name_fa.clone(), f.name_en.clone()),
                        );
                        map.insert(
                            format!("fluid_type.{}.{}", self.meta.mod_id, dot),
                            (f.name_fa.clone(), f.name_en.clone()),
                        );
                    }
                    if let Some(bucket_path) = registry_path(&f.bucket_item) {
                        map.insert(
                            format!(
                                "item.{}.{}",
                                self.meta.mod_id,
                                bucket_path.replace('/', ".")
                            ),
                            (
                                format!("سطل {}", f.name_fa),
                                format!("{} Bucket", f.name_en),
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
        // Explicit LangEntry nodes act as overrides and are applied last so
        // editing any language key in the wizard always wins.
        for node in self.nodes.values() {
            if let Node::LangEntry(l) = node {
                map.insert(l.key.clone(), (l.fa.clone(), l.en.clone()));
            }
        }
        map
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdError {
    BadNamespace,
    BadPath,
    MissingColon,
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IdError::BadNamespace => write!(f, "namespace must match [a-z][a-z0-9_]{{1,63}}"),
            IdError::BadPath => {
                write!(f, "path must be lowercase letters, digits, _ or / segments")
            }
            IdError::MissingColon => write!(f, "id must be namespace:path"),
        }
    }
}

pub fn valid_namespace(ns: &str) -> bool {
    let bytes = ns.as_bytes();
    if bytes.len() < 2 || bytes.len() > 64 {
        return false;
    }
    if !bytes[0].is_ascii_lowercase() {
        return false;
    }
    bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_')
}

pub fn valid_path(path: &str) -> bool {
    if path.is_empty() || path.len() > 128 || path.starts_with('/') || path.ends_with('/') {
        return false;
    }
    path.split('/').all(|seg| {
        !seg.is_empty()
            && seg.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'.' || b == b'-'
            })
    })
}

pub fn validate_registry_id(id: &str) -> Result<(), IdError> {
    let Some((ns, path)) = id.split_once(':') else {
        return Err(IdError::MissingColon);
    };
    if !valid_namespace(ns) {
        return Err(IdError::BadNamespace);
    }
    if !valid_path(path) {
        return Err(IdError::BadPath);
    }
    Ok(())
}

pub fn registry_path(id: &str) -> Option<&str> {
    id.split_once(':').map(|(_, p)| p)
}

pub fn registry_namespace(id: &str) -> Option<&str> {
    id.split_once(':').map(|(n, _)| n)
}

/// Recursively sort all object keys so output is canonical regardless of
/// struct declaration order. Arrays keep their declared semantic order.
fn canonicalize_value(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for v in map.values_mut() {
                canonicalize_value(v);
            }
        }
        Value::Array(items) => {
            for item in items {
                canonicalize_value(item);
            }
        }
        _ => {}
    }
}

pub fn canonical_value<T: Serialize>(value: &T) -> Value {
    let mut encoded = serde_json::to_value(value).unwrap_or(Value::Null);
    canonicalize_value(&mut encoded);
    encoded
}

pub fn canonical_json<T: Serialize>(value: &T) -> String {
    let mut out = serde_json::to_string_pretty(&canonical_value(value)).unwrap_or_default();
    out.push('\n');
    out
}

pub fn parse_project(json: &str) -> Result<ModProject, serde_json::Error> {
    serde_json::from_str(json)
}
