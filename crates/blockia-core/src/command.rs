//! Typed Command Bus vocabulary (docs/01, docs/14). Every mutation declares a
//! Persian history label plus requires/ensures clauses in its spec.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ir::{
    BlockShape, BlockTool, FoodAnimation, FoodEffect, LootContext, LootPool, Node, Provenance,
    Rarity, RecipeType, TagRegistry, ToolKind, ToolTier,
};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum Actor {
    User,
    Agent,
    Template,
    Import,
    Migration,
}

impl Actor {
    pub fn label_fa(self) -> &'static str {
        match self {
            Actor::User => "تو",
            Actor::Agent => "دستیار",
            Actor::Template => "قالب",
            Actor::Import => "ورود",
            Actor::Migration => "ارتقای پروژه",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Actor::User => "user",
            Actor::Agent => "spark",
            Actor::Template => "template",
            Actor::Import => "import",
            Actor::Migration => "migrate",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct PixelPatch {
    pub x: u16,
    pub y: u16,
    pub rgba: [u8; 4],
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum ItemFieldUpdate {
    NameFa(String),
    NameEn(String),
    MaxStack(u8),
    Rarity(Rarity),
    Glint(bool),
    FireResistant(bool),
    Lore(Vec<String>),
    TooltipColor(Option<String>),
    TextureRef(Option<String>),
    ModelRef(Option<String>),
    CreativeTab(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum BlockFieldUpdate {
    NameFa(String),
    NameEn(String),
    Hardness(f32),
    Resistance(f32),
    Tool(BlockTool),
    ToolTier(ToolTier),
    Light(u8),
    SoundGroup(String),
    MapColor(String),
    Shape(BlockShape),
    BlockstateProps(BTreeMap<String, String>),
    LootRef(Option<String>),
    Tags(Vec<String>),
    TextureRef(Option<String>),
    ModelRef(Option<String>),
    CreativeTab(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum FoodFieldUpdate {
    Hunger(u8),
    Saturation(f32),
    EatTicks(u16),
    AlwaysEdible(bool),
    Effects(Vec<FoodEffect>),
    ContainerReturn(Option<String>),
    Animation(FoodAnimation),
    Sound(String),
    ConsumeParticles(bool),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum ToolFieldUpdate {
    Kind(ToolKind),
    Tier(ToolTier),
    MiningSpeed(f32),
    Durability(u32),
    Enchantability(u8),
    AttackDamage(f32),
    AttackSpeed(f32),
    RepairIngredient(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum ArmorFieldUpdate {
    NameFa(String),
    NameEn(String),
    Defense([u8; 4]),
    Toughness(f32),
    KnockbackResistance(f32),
    EquipSound(String),
    Textures([Option<String>; 4]),
    Layer1(Option<String>),
    Layer2(Option<String>),
    TrimNote(String),
    CreativeTab(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum TagFieldUpdate {
    Registry(TagRegistry),
    Members(Vec<String>),
    Replace(bool),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum LootFieldUpdate {
    NameFa(String),
    NameEn(String),
    Context(LootContext),
    Pools(Vec<LootPool>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum ModelFieldUpdate {
    Parent(String),
    TextureRef(Option<String>),
    Display {
        target: String,
        transform: crate::ir::DisplayTransform,
    },
    SetElement {
        index: usize,
        element: crate::ir::ModelElement,
    },
    RemoveElement {
        index: usize,
    },
    /// Replace the entity bone/group list (validated on the bus).
    Bones(Vec<crate::ir::ModelBone>),
    /// Set/clear the model texture resolution used for entity UV guides.
    Resolution(Option<[u32; 2]>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum CreativeTabFieldUpdate {
    NameFa(String),
    NameEn(String),
    Icon(Option<String>),
    Items(Vec<String>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum MobFieldUpdate {
    NameFa(String),
    NameEn(String),
    Behavior(crate::ir::MobBehavior),
    MaxHealth(f32),
    AttackDamage(f32),
    MovementSpeed(f32),
    Armor(f32),
    KnockbackResistance(f32),
    Width(f32),
    Height(f32),
    EyeHeight(f32),
    AmbientSound(String),
    HurtSound(String),
    DeathSound(String),
    TextureRef(Option<String>),
    ModelRef(Option<String>),
    Spawn(crate::ir::MobSpawn),
    Drops(Vec<crate::ir::MobDrop>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum BiomeFieldUpdate {
    NameFa(String),
    NameEn(String),
    Dimension(crate::ir::SpawnDimension),
    Temperature(f32),
    Downfall(f32),
    HasPrecipitation(bool),
    SkyColor(String),
    FogColor(String),
    WaterColor(String),
    GrassColor(String),
    FoliageColor(String),
    MusicSound(String),
    MusicMinDelay(u32),
    MusicMaxDelay(u32),
    AmbientSound(String),
    PlacementWeight(f32),
    Spawns(Vec<crate::ir::BiomeSpawnEntry>),
    Features(Vec<crate::ir::BiomeFeature>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum FeatureFieldUpdate {
    NameFa(String),
    NameEn(String),
    Kind(crate::ir::FeatureKind),
    Block(String),
    Replace(String),
    LeafBlock(String),
    MinY(i32),
    MaxY(i32),
    VeinsPerChunk(u32),
    VeinSize(u32),
    DiscardChance(f32),
    TreeHeight(u32),
    TargetBiomes(Vec<String>),
    Dimension(crate::ir::SpawnDimension),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum StructureFieldUpdate {
    NameFa(String),
    NameEn(String),
    Dimension(crate::ir::SpawnDimension),
    Biomes(Vec<String>),
    Spacing(u32),
    Separation(u32),
    Salt(u32),
    Size(u32),
    LootTable(String),
    Blocks(Vec<crate::ir::StructureBlock>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum EnchantFieldUpdate {
    NameFa(String),
    NameEn(String),
    MaxLevel(u8),
    Weight(u16),
    AnvilCost(u8),
    MinCostBase(u16),
    MinCostPerLevel(u16),
    MaxCostBase(u16),
    MaxCostPerLevel(u16),
    SupportedItems(String),
    PrimaryItems(String),
    Slots(Vec<crate::ir::EnchantSlot>),
    EffectKind(crate::ir::EnchantEffectKind),
    EffectBase(f32),
    EffectPerLevel(f32),
    ExclusiveWith(Vec<String>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum EffectFieldUpdate {
    NameFa(String),
    NameEn(String),
    Category(crate::ir::EffectCategory),
    Color(String),
    Attribute(crate::ir::EffectAttribute),
    ModifierAmount(f32),
    ModifierOperation(crate::ir::EffectModifierOperation),
    TickAction(crate::ir::EffectTickAction),
    TickAmount(f32),
    TickIntervalTicks(u32),
    DurationSeconds(u32),
    IconTextureRef(Option<String>),
    BrewBasePotion(String),
    BrewReagent(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum ParticleFieldUpdate {
    NameFa(String),
    NameEn(String),
    Motion(crate::ir::ParticleMotion),
    Color(String),
    FrameCount(u8),
    FrameTicks(u8),
    Speed(f32),
    EmitterKind(crate::ir::EmitterTargetKind),
    EmitterTargetUuid(Option<String>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum SoundFieldUpdate {
    NameFa(String),
    NameEn(String),
    Category(crate::ir::SoundCategory),
    SubtitleFa(String),
    SubtitleEn(String),
    Volume(f32),
    Pitch(f32),
    MusicDisc(bool),
    DiscComparatorOutput(u8),
    WireBlockUuid(Option<String>),
    Provenance(crate::ir::Provenance),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum GuiFieldUpdate {
    NameFa(String),
    NameEn(String),
    Cols(u8),
    Rows(u8),
    BackgroundRef(Option<String>),
    PlayerInventory(bool),
    ShiftClickRules(Vec<crate::ir::ShiftClickRule>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum CropFieldUpdate {
    NameFa(String),
    NameEn(String),
    Stages(u8),
    GrowthSpeed(u8),
    LightNeed(u8),
    FarmlandRequired(bool),
    FarmlandBlock(String),
    Bonemeal(bool),
    BonemealStages(u8),
    SeedItem(String),
    LeafColor(String),
    FruitColor(String),
    Drops(Vec<crate::ir::CropDrop>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum FluidFieldUpdate {
    NameFa(String),
    NameEn(String),
    Color(String),
    Viscosity(u8),
    Frames(u8),
    FrameTicks(u8),
    BucketItem(String),
    BlockForm(bool),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum CommandFieldUpdate {
    NameFa(String),
    NameEn(String),
    Literal(String),
    Permission(crate::ir::CommandPermission),
    Branches(Vec<crate::ir::CommandBranch>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum AdvancementFieldUpdate {
    NameFa(String),
    NameEn(String),
    DescriptionFa(String),
    DescriptionEn(String),
    Icon(String),
    Frame(crate::ir::AdvancementFrame),
    Parent(Option<String>),
    TriggerKind(crate::ir::AdvancementTriggerKind),
    TriggerTarget(String),
    RewardXp(u32),
    RewardRecipes(Vec<String>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum DimensionFieldUpdate {
    NameFa(String),
    NameEn(String),
    HasSkylight(bool),
    HasCeiling(bool),
    HasFixedTime(bool),
    CoordinateScale(f64),
    MinY(i32),
    Height(i32),
    LogicalHeight(i32),
    AmbientLight(f64),
    SkyColor(String),
    FogColor(String),
    AmbientColor(String),
    Generator(crate::ir::DimensionGenerator),
    TopBlock(String),
    PortalBlock(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum ConfigKeyFieldUpdate {
    Key(String),
    NameFa(String),
    NameEn(String),
    CommentFa(String),
    CommentEn(String),
    ValueType(crate::ir::ConfigValueType),
    DefaultValue(String),
    MinValue(f64),
    MaxValue(f64),
    Side(crate::ir::ConfigSide),
    RequiresRestart(bool),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum MachineFieldUpdate {
    NameFa(String),
    NameEn(String),
    Preset(crate::ir::MachinePreset),
    SlotCount(u8),
    InputSlot(u8),
    FuelSlot(Option<u8>),
    OutputSlot(u8),
    Processes(Vec<crate::ir::MachineProcess>),
    FuelItem(String),
    FuelBurnTicks(u32),
    RedstoneMode(crate::ir::MachineRedstoneMode),
    Comparator(bool),
    Persistence(bool),
    GuiRef(Option<String>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum RedstoneFieldUpdate {
    NameFa(String),
    NameEn(String),
    Preset(crate::ir::RedstonePreset),
    Power(u8),
    PulseTicks(u16),
    Threshold(u8),
    SideStrength(u8),
    ComparatorMode(crate::ir::RedstoneComparatorMode),
    PistonMovable(bool),
    BehaviorSentence(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum ProfessionFieldUpdate {
    NameFa(String),
    NameEn(String),
    Kind(crate::ir::ProfessionKind),
    WorkstationBlock(String),
    WorkSound(String),
    TradeSetAmount(u8),
    Trades(Vec<crate::ir::VillagerTradeOffer>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum ProjectMetaUpdate {
    ModId(String),
    NameFa(String),
    NameEn(String),
    DescriptionFa(String),
    DescriptionEn(String),
    Version(String),
    Authors(Vec<String>),
    License(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "cmd", rename_all_fields = "camelCase")]
pub enum Command {
    CreateItem {
        id: String,
        name_fa: String,
        name_en: String,
        max_stack: Option<u8>,
    },
    SetItemField {
        uuid: String,
        update: ItemFieldUpdate,
    },
    CreateBlock {
        id: String,
        name_fa: String,
        name_en: String,
        hardness: Option<f32>,
        texture_ref: Option<String>,
    },
    SetBlockField {
        uuid: String,
        update: BlockFieldUpdate,
    },
    /// Expand a base block into the nine-variant block family (stairs, slab,
    /// wall, fence, gate, door, trapdoor, button, pressure plate).
    GenerateBlockFamily {
        base_uuid: String,
        variants: Option<Vec<String>>,
    },
    /// Internal inverse patch: remove generated family variants together.
    RemoveBlockFamily {
        nodes: Vec<crate::ir::BlockNode>,
    },
    /// Internal inverse patch: restore generated family variants together.
    RestoreBlockFamily {
        nodes: Vec<crate::ir::BlockNode>,
    },
    CreateTexture {
        id: String,
        size: u16,
        fill_rgba: [u8; 4],
        provenance: Option<Provenance>,
    },
    PaintTexturePixels {
        uuid: String,
        pixels: Vec<PixelPatch>,
    },
    GenerateTexture {
        uuid: String,
        generator: String,
        seed: u64,
        palette: Vec<String>,
    },
    ShadeTexture {
        uuid: String,
        strength: Option<u8>,
    },
    SetTextureProvenance {
        uuid: String,
        provenance: Provenance,
    },
    /// Internal inverse patch: restore full texture pixels/palette/provenance.
    RestoreTextureState {
        uuid: String,
        pixels: Vec<u8>,
        palette: Vec<String>,
        provenance: Provenance,
    },
    CreateRecipe {
        id: String,
        result: String,
        result_count: Option<u8>,
        recipe_type: Option<RecipeType>,
    },
    SetRecipeCell {
        uuid: String,
        x: u8,
        y: u8,
        value: Option<String>,
    },
    CreateMob {
        id: String,
        name_fa: String,
        name_en: String,
        behavior: Option<crate::ir::MobBehavior>,
        max_health: Option<f32>,
        width: Option<f32>,
        height: Option<f32>,
        texture_ref: Option<String>,
    },
    SetMobField {
        uuid: String,
        update: MobFieldUpdate,
    },
    /// Internal inverse patch: restore a mob verbatim.
    RestoreMobState {
        mob: crate::ir::MobNode,
    },
    /// Add an ordered behavior sentence to a mob (compiles to goal priority).
    AddBehaviorSentence {
        mob_uuid: String,
        trigger: crate::ir::SentenceTrigger,
        action: crate::ir::SentenceAction,
        condition: Option<crate::ir::SentenceCondition>,
        condition_value: Option<f32>,
        item: Option<String>,
        radius: Option<f32>,
        cooldown_secs: Option<f32>,
    },
    /// Move a behavior sentence to another priority position.
    ReorderBehavior {
        mob_uuid: String,
        from: usize,
        to: usize,
    },
    /// Remove one behavior sentence.
    RemoveBehaviorSentence {
        mob_uuid: String,
        index: usize,
    },
    /// Toggle tame/breed/ride preset with its item requirement.
    SetMobPreset {
        uuid: String,
        preset: crate::ir::MobPresetKind,
        enabled: bool,
        item: Option<String>,
    },
    CreateBiome {
        id: String,
        name_fa: String,
        name_en: String,
        dimension: Option<crate::ir::SpawnDimension>,
    },
    SetBiomeField {
        uuid: String,
        update: BiomeFieldUpdate,
    },
    /// Internal inverse patch: restore a biome verbatim.
    RestoreBiomeState {
        biome: crate::ir::BiomeNode,
    },
    CreateFeature {
        id: String,
        name_fa: String,
        name_en: String,
        kind: Option<crate::ir::FeatureKind>,
    },
    SetFeatureField {
        uuid: String,
        update: FeatureFieldUpdate,
    },
    /// Internal inverse patch: restore a feature verbatim.
    RestoreFeatureState {
        feature: crate::ir::FeatureNode,
    },
    CreateStructure {
        id: String,
        name_fa: String,
        name_en: String,
        dimension: Option<crate::ir::SpawnDimension>,
    },
    SetStructureField {
        uuid: String,
        update: StructureFieldUpdate,
    },
    /// Internal inverse patch: restore a structure verbatim.
    RestoreStructureState {
        structure: crate::ir::StructureNode,
    },
    CreateEnchantment {
        id: String,
        name_fa: String,
        name_en: String,
        effect_kind: Option<crate::ir::EnchantEffectKind>,
    },
    SetEnchantField {
        uuid: String,
        update: EnchantFieldUpdate,
    },
    /// Internal inverse patch: restore an enchantment verbatim.
    RestoreEnchantState {
        enchantment: crate::ir::EnchantmentNode,
    },
    CreateEffect {
        id: String,
        name_fa: String,
        name_en: String,
        category: Option<crate::ir::EffectCategory>,
    },
    SetEffectField {
        uuid: String,
        update: EffectFieldUpdate,
    },
    /// Internal inverse patch: restore an effect verbatim.
    RestoreEffectState {
        effect: crate::ir::EffectNode,
    },
    CreateParticle {
        id: String,
        name_fa: String,
        name_en: String,
        motion: Option<crate::ir::ParticleMotion>,
    },
    SetParticleField {
        uuid: String,
        update: ParticleFieldUpdate,
    },
    /// Internal inverse patch: restore a particle verbatim.
    RestoreParticleState {
        particle: crate::ir::ParticleNode,
    },
    /// Import an Ogg Vorbis file (base64) as a sound node with license record.
    ImportSound {
        id: String,
        name_fa: String,
        name_en: String,
        source_base64: String,
        file_name: String,
        category: Option<crate::ir::SoundCategory>,
        license: Option<String>,
        author: Option<String>,
        note: Option<String>,
    },
    /// Set the trim window and fade in/out of a sound in one atomic edit.
    TrimSound {
        uuid: String,
        trim_start_ms: u32,
        trim_end_ms: u32,
        fade_in_ms: u32,
        fade_out_ms: u32,
    },
    SetSoundField {
        uuid: String,
        update: SoundFieldUpdate,
    },
    /// Internal inverse patch: restore a sound verbatim.
    RestoreSoundState {
        sound: crate::ir::SoundNode,
    },
    CreateGui {
        id: String,
        name_fa: String,
        name_en: String,
        rows: Option<u8>,
        cols: Option<u8>,
        background_ref: Option<String>,
    },
    MoveSlot {
        gui_uuid: String,
        slot_index: u16,
        col: u8,
        row: u8,
    },
    SetGuiField {
        uuid: String,
        update: GuiFieldUpdate,
    },
    /// Internal inverse patch: restore a GUI screen verbatim.
    RestoreGuiState {
        gui: crate::ir::GuiScreenNode,
    },
    CreateMachine {
        id: String,
        name_fa: String,
        name_en: String,
        preset: Option<crate::ir::MachinePreset>,
    },
    SetMachineField {
        uuid: String,
        update: MachineFieldUpdate,
    },
    /// Internal inverse patch: restore a machine verbatim.
    RestoreMachineState {
        machine: crate::ir::MachineNode,
    },
    CreateRedstone {
        id: String,
        name_fa: String,
        name_en: String,
        preset: Option<crate::ir::RedstonePreset>,
    },
    SetRedstoneField {
        uuid: String,
        update: RedstoneFieldUpdate,
    },
    /// Internal inverse patch: restore a redstone component verbatim.
    RestoreRedstoneState {
        redstone: crate::ir::RedstoneNode,
    },
    CreateProfession {
        id: String,
        name_fa: String,
        name_en: String,
        kind: Option<crate::ir::ProfessionKind>,
        workstation_block: Option<String>,
    },
    SetProfessionField {
        uuid: String,
        update: ProfessionFieldUpdate,
    },
    /// Internal inverse patch: restore a profession node verbatim.
    RestoreProfessionState {
        profession: crate::ir::ProfessionNode,
    },
    CreateCrop {
        id: String,
        name_fa: String,
        name_en: String,
        stages: Option<u8>,
    },
    SetCropField {
        uuid: String,
        update: CropFieldUpdate,
    },
    /// Internal inverse patch: restore a crop verbatim.
    RestoreCropState {
        crop: crate::ir::CropNode,
    },
    CreateFluid {
        id: String,
        name_fa: String,
        name_en: String,
        color: Option<String>,
        viscosity: Option<u8>,
    },
    SetFluidField {
        uuid: String,
        update: FluidFieldUpdate,
    },
    /// Internal inverse patch: restore a fluid verbatim.
    RestoreFluidState {
        fluid: crate::ir::FluidNode,
    },
    CreateCommand {
        id: String,
        name_fa: String,
        name_en: String,
        literal: Option<String>,
    },
    SetCommandField {
        uuid: String,
        update: CommandFieldUpdate,
    },
    /// Internal inverse patch: restore a command tree verbatim.
    RestoreCommandState {
        command: crate::ir::CommandNode,
    },
    CreateAdvancement {
        id: String,
        name_fa: String,
        name_en: String,
        icon: Option<String>,
    },
    SetAdvancementField {
        uuid: String,
        update: AdvancementFieldUpdate,
    },
    /// Internal inverse patch: restore an advancement verbatim.
    RestoreAdvancementState {
        advancement: crate::ir::AdvancementNode,
    },
    CreateDimension {
        id: String,
        name_fa: String,
        name_en: String,
    },
    SetDimensionField {
        uuid: String,
        update: DimensionFieldUpdate,
    },
    /// Internal inverse patch: restore a dimension verbatim.
    RestoreDimensionState {
        dimension: crate::ir::DimensionNode,
    },
    CreateConfigKey {
        key: String,
        name_fa: String,
        name_en: String,
        value_type: Option<crate::ir::ConfigValueType>,
    },
    SetConfigKeyField {
        uuid: String,
        update: ConfigKeyFieldUpdate,
    },
    /// Internal inverse patch: restore a config key verbatim.
    RestoreConfigKeyState {
        config_key: crate::ir::ConfigKeyNode,
    },
    CreateDirectJava {
        class_name: String,
        package_name: Option<String>,
        source: Option<String>,
    },
    WriteDirectJava {
        uuid: String,
        source: String,
        base_source: String,
    },
    /// Internal inverse patch: restore a user direct-Java file verbatim.
    RestoreDirectJavaState {
        direct_java: crate::ir::DirectJavaNode,
    },
    /// Import mapped nodes (items/recipes/tags/lang) from a user archive plan.
    ImportDatapack {
        plan: crate::import::ImportPlan,
    },
    /// Internal inverse patch for ImportDatapack.
    RestoreImportState {
        created_uuids: Vec<String>,
        old_lang: Vec<crate::ir::LangEntryNode>,
        plan: crate::import::ImportPlan,
    },
    CreateCreativeTab {
        id: String,
        name_fa: String,
        name_en: String,
        icon: Option<String>,
        items: Option<Vec<String>>,
    },
    SetCreativeTabField {
        uuid: String,
        update: CreativeTabFieldUpdate,
    },
    /// Internal inverse patch: restore a creative tab verbatim.
    RestoreCreativeTabState {
        tab: crate::ir::CreativeTabNode,
    },
    SetProjectMeta {
        update: ProjectMetaUpdate,
    },
    /// Stage 48 migration wizard: explicitly retarget the project to a
    /// supported pinned target (current locked target).
    RetargetProject {
        pins: crate::ir::TargetPins,
    },
    /// Internal inverse patch: restore the exact previous target pins.
    RestoreProjectTarget {
        pins: crate::ir::TargetPins,
    },
    /// Restore a full project backup created before a migration.
    RestoreProjectBackup {
        project: crate::ir::ModProject,
    },
    /// Stage 50: apply one original Blockia starter template as a single
    /// undoable transaction.
    ApplyTemplate {
        template_id: String,
    },
    SetLangEntry {
        key: String,
        fa: String,
        en: String,
    },
    /// Attach a FoodProfile node to an existing item (defaults are
    /// beginner-friendly: 6 hunger, 6 saturation, 1.6s eat).
    AttachFood {
        item_uuid: String,
        hunger: Option<u8>,
        saturation: Option<f32>,
        eat_ticks: Option<u16>,
    },
    SetFoodField {
        uuid: String,
        update: FoodFieldUpdate,
    },
    /// Internal inverse patch: restore a food profile verbatim.
    RestoreFoodState {
        food: crate::ir::FoodProfileNode,
    },
    /// Attach a ToolProfile to an existing item. Defaults mirror vanilla iron.
    AttachTool {
        item_uuid: String,
        kind: ToolKind,
    },
    SetToolField {
        uuid: String,
        update: ToolFieldUpdate,
    },
    /// Internal inverse patch: restore a tool profile verbatim.
    RestoreToolState {
        tool: crate::ir::ToolProfileNode,
    },
    /// Create a complete four-piece armor set with generated items/models/lang.
    CreateArmorSet {
        id: String,
        name_fa: String,
        name_en: String,
        defense: Option<[u8; 4]>,
        toughness: Option<f32>,
        knockback_resistance: Option<f32>,
        equip_sound: Option<String>,
        texture_ref: Option<String>,
    },
    SetArmorField {
        uuid: String,
        update: ArmorFieldUpdate,
    },
    /// Internal inverse patch: restore an armor set verbatim.
    RestoreArmorState {
        armor: crate::ir::ArmorSetNode,
    },
    CreateModel {
        id: String,
        name_fa: String,
        name_en: String,
        parent: Option<String>,
        texture_ref: Option<String>,
    },
    /// Import a Blockbench `.bbmodel` JSON text into a new model node
    /// (entity models keep their outliner bones + resolution).
    ImportBbModel {
        id: String,
        name_fa: String,
        name_en: String,
        source: String,
        texture_ref: Option<String>,
    },
    AddModelElement {
        model_uuid: String,
        from: [f32; 3],
        to: [f32; 3],
        uv: Option<[f32; 4]>,
    },
    SetElementUv {
        model_uuid: String,
        index: usize,
        face: String,
        uv: [f32; 4],
    },
    SetModelField {
        uuid: String,
        update: ModelFieldUpdate,
    },
    /// Internal inverse patch: restore a model verbatim.
    RestoreModelState {
        model: crate::ir::ModelNode,
    },
    /// Add an animation clip (walk/idle/attack/hurt/death) to an entity model.
    AddAnimationClip {
        model_uuid: String,
        name: String,
        length: Option<f32>,
        looped: Option<bool>,
    },
    /// Add one keyframe to a bone track inside an animation clip.
    AddKeyframe {
        model_uuid: String,
        clip: String,
        bone: String,
        time: f32,
        rotation: [f32; 3],
        position: Option<[f32; 3]>,
        easing: Option<crate::ir::AnimationEasing>,
    },
    /// Move/edit an existing keyframe (time, rotation, easing) inside a clip.
    MoveKeyframe {
        model_uuid: String,
        clip: String,
        bone: String,
        index: usize,
        time: f32,
        rotation: Option<[f32; 3]>,
        easing: Option<crate::ir::AnimationEasing>,
    },
    /// Remove one keyframe from a bone track.
    RemoveKeyframe {
        model_uuid: String,
        clip: String,
        bone: String,
        index: usize,
    },
    CreateLootTable {
        id: String,
        name_fa: String,
        name_en: String,
        context: Option<LootContext>,
    },
    AddLootEntry {
        table_uuid: String,
        item: String,
        weight: Option<u32>,
        min: Option<u32>,
        max: Option<u32>,
        fortune_bonus: Option<bool>,
        silk_touch: Option<bool>,
        killed_by_player: Option<bool>,
        pool_index: Option<usize>,
    },
    SetLootField {
        uuid: String,
        update: LootFieldUpdate,
    },
    SetLootRawJson {
        uuid: String,
        json: String,
    },
    /// Internal inverse patch: restore a loot table verbatim.
    RestoreLootState {
        table: crate::ir::LootTableNode,
    },
    CreateTagSet {
        id: String,
        registry: Option<TagRegistry>,
        members: Option<Vec<String>>,
        replace: Option<bool>,
    },
    ToggleTagMember {
        uuid: String,
        member: String,
    },
    SetTagField {
        uuid: String,
        update: TagFieldUpdate,
    },
    /// Internal inverse patch: restore a tag set verbatim.
    RestoreTagState {
        tag: crate::ir::TagSetNode,
    },
    RenameRegistryId {
        uuid: String,
        new_id: String,
    },
    DeleteNode {
        uuid: String,
    },
    /// Internal inverse patch: restore a deleted node verbatim.
    RestoreNode {
        node: Node,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct CommandSpec {
    pub name_en: &'static str,
    pub label_fa: &'static str,
    pub requires: Vec<&'static str>,
    pub ensures: Vec<&'static str>,
}

impl Command {
    pub fn spec(&self) -> CommandSpec {
        match self {
            Command::CreateItem { .. } => CommandSpec {
                name_en: "CreateItem",
                label_fa: "آیتم ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique item id",
                    "max stack 1..=99",
                ],
                ensures: vec![
                    "item node exists with stable uuid",
                    "registry id unique among items",
                ],
            },
            Command::SetItemField { .. } => CommandSpec {
                name_en: "SetItemField",
                label_fa: "تنظیم آیتم عوض شد",
                requires: vec![
                    "item exists",
                    "field value valid",
                    "texture ref resolves when set",
                ],
                ensures: vec![
                    "item field has new value",
                    "inverse restores previous value",
                ],
            },
            Command::CreateBlock { .. } => CommandSpec {
                name_en: "CreateBlock",
                label_fa: "بلوک ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique block id",
                    "hardness 0..=100",
                ],
                ensures: vec![
                    "block node exists with stable uuid",
                    "texture ref resolves when set",
                ],
            },
            Command::SetBlockField { .. } => CommandSpec {
                name_en: "SetBlockField",
                label_fa: "تنظیم بلوک عوض شد",
                requires: vec![
                    "block exists",
                    "field value in range",
                    "texture ref resolves when set",
                ],
                ensures: vec![
                    "block field has new value",
                    "inverse restores previous value",
                ],
            },
            Command::GenerateBlockFamily { .. } => CommandSpec {
                name_en: "GenerateBlockFamily",
                label_fa: "خانوادهٔ بلوک ساخته شد",
                requires: vec![
                    "base block exists",
                    "variant list non-empty subset of the nine family kinds",
                    "all derived block ids unique",
                ],
                ensures: vec![
                    "every variant block exists with shape and blockstate props",
                    "inverse removes all generated variants in one step",
                ],
            },
            Command::RemoveBlockFamily { .. } => CommandSpec {
                name_en: "RemoveBlockFamily",
                label_fa: "خانوادهٔ بلوک برداشته شد",
                requires: vec!["every variant exists", "no references to variants"],
                ensures: vec!["all variant blocks absent", "inverse restores them"],
            },
            Command::RestoreBlockFamily { .. } => CommandSpec {
                name_en: "RestoreBlockFamily",
                label_fa: "خانوادهٔ بلوک برگشت",
                requires: vec!["variant uuids absent", "snapshot valid"],
                ensures: vec!["all variants restored verbatim"],
            },
            Command::CreateTexture { .. } => CommandSpec {
                name_en: "CreateTexture",
                label_fa: "بافت ساخته شد",
                requires: vec![
                    "valid texture id",
                    "unique texture id",
                    "size in {16,32,64,128}",
                ],
                ensures: vec!["pixel buffer length = size*size*4", "provenance present"],
            },
            Command::PaintTexturePixels { .. } => CommandSpec {
                name_en: "PaintTexturePixels",
                label_fa: "بافت رنگ شد",
                requires: vec![
                    "texture exists",
                    "stroke has at least one pixel",
                    "all pixels inside bounds",
                ],
                ensures: vec![
                    "pixel buffer unchanged in length",
                    "inverse restores previous pixels",
                ],
            },
            Command::GenerateTexture { .. } => CommandSpec {
                name_en: "GenerateTexture",
                label_fa: "بافت خودکار ساخته شد",
                requires: vec![
                    "texture exists",
                    "known generator",
                    "palette colors valid (or empty for default)",
                ],
                ensures: vec![
                    "pixels length = size*size*4",
                    "provenance records generator + seed",
                ],
            },
            Command::ShadeTexture { .. } => CommandSpec {
                name_en: "ShadeTexture",
                label_fa: "بافت خوشگل‌تر شد",
                requires: vec!["texture exists", "strength in 1..=3"],
                ensures: vec![
                    "pixels length unchanged",
                    "inverse restores exact previous pixels",
                ],
            },
            Command::SetTextureProvenance { .. } => CommandSpec {
                name_en: "SetTextureProvenance",
                label_fa: "منبع بافت ثبت شد",
                requires: vec!["texture exists", "source/author/license non-empty"],
                ensures: vec!["provenance stored", "inverse restores previous provenance"],
            },
            Command::RestoreTextureState { .. } => CommandSpec {
                name_en: "RestoreTextureState",
                label_fa: "بافت برگشت",
                requires: vec!["texture exists", "pixels length matches size"],
                ensures: vec!["texture state restored verbatim"],
            },
            Command::CreateRecipe { .. } => CommandSpec {
                name_en: "CreateRecipe",
                label_fa: "دستور ساخت ساخته شد",
                requires: vec![
                    "valid registry id",
                    "unique recipe id",
                    "result resolves",
                    "result count 1..=64",
                ],
                ensures: vec!["recipe has 3x3 grid and result", "result reference exists"],
            },
            Command::SetRecipeCell { .. } => CommandSpec {
                name_en: "SetRecipeCell",
                label_fa: "خانهٔ دستور ساخت عوض شد",
                requires: vec![
                    "recipe exists",
                    "x,y in 0..3",
                    "cell item resolves when set",
                ],
                ensures: vec!["grid length stays 9", "inverse restores previous cell"],
            },
            Command::CreateMob { .. } => CommandSpec {
                name_en: "CreateMob",
                label_fa: "موجود ساخته شد",
                requires: vec![
                    "valid registry id",
                    "unique mob id",
                    "fa or en name",
                    "health/width/height in range",
                ],
                ensures: vec![
                    "mob node exists with defaults",
                    "spawn egg id derived",
                    "inverse deletes mob",
                ],
            },
            Command::SetMobField { .. } => CommandSpec {
                name_en: "SetMobField",
                label_fa: "تنظیم موجود عوض شد",
                requires: vec!["mob exists", "field valid in engine ranges", "refs resolve"],
                ensures: vec!["mob field updated", "inverse restores previous value"],
            },
            Command::RestoreMobState { .. } => CommandSpec {
                name_en: "RestoreMobState",
                label_fa: "موجود برگشت",
                requires: vec!["mob uuid matches"],
                ensures: vec!["exact previous mob restored"],
            },
            Command::AddBehaviorSentence { .. } => CommandSpec {
                name_en: "AddBehaviorSentence",
                label_fa: "جملهٔ رفتاری اضافه شد",
                requires: vec![
                    "mob exists",
                    "trigger/action combination in catalogue",
                    "radius 1..=32, cooldown 0..=60, condition value valid",
                    "required item id valid",
                ],
                ensures: vec![
                    "ordered sentence appended with goal selector",
                    "inverse restores previous mob",
                ],
            },
            Command::ReorderBehavior { .. } => CommandSpec {
                name_en: "ReorderBehavior",
                label_fa: "اولویت رفتار عوض شد",
                requires: vec!["mob exists", "from/to indices in range"],
                ensures: vec![
                    "sentence order updated (index 0 first priority)",
                    "inverse swaps back",
                ],
            },
            Command::RemoveBehaviorSentence { .. } => CommandSpec {
                name_en: "RemoveBehaviorSentence",
                label_fa: "جملهٔ رفتاری حذف شد",
                requires: vec!["mob exists", "sentence index in range"],
                ensures: vec!["sentence removed", "inverse restores previous mob"],
            },
            Command::SetMobPreset { .. } => CommandSpec {
                name_en: "SetMobPreset",
                label_fa: "پیش‌تنظیم موجود عوض شد",
                requires: vec!["mob exists", "tame/breed item registry id valid"],
                ensures: vec!["preset flag/item updated", "inverse restores previous mob"],
            },
            Command::CreateBiome { .. } => CommandSpec {
                name_en: "CreateBiome",
                label_fa: "بایوم ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique biome id",
                    "fa or en name",
                ],
                ensures: vec![
                    "biome node exists with schema-valid defaults",
                    "inverse deletes biome",
                ],
            },
            Command::SetBiomeField { .. } => CommandSpec {
                name_en: "SetBiomeField",
                label_fa: "تنظیم بایوم عوض شد",
                requires: vec![
                    "biome exists",
                    "climate/color/sound/spawn/feature fields valid",
                    "project mob refs resolve",
                ],
                ensures: vec!["biome field updated", "inverse restores previous value"],
            },
            Command::RestoreBiomeState { .. } => CommandSpec {
                name_en: "RestoreBiomeState",
                label_fa: "بایوم برگشت",
                requires: vec!["biome uuid matches"],
                ensures: vec!["exact previous biome restored"],
            },
            Command::CreateFeature { .. } => CommandSpec {
                name_en: "CreateFeature",
                label_fa: "فیچر دنیا ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique feature id",
                    "fa or en name",
                ],
                ensures: vec![
                    "feature node exists with anti-flooding defaults",
                    "inverse deletes feature",
                ],
            },
            Command::SetFeatureField { .. } => CommandSpec {
                name_en: "SetFeatureField",
                label_fa: "تنظیم فیچر عوض شد",
                requires: vec![
                    "feature exists",
                    "block/leaf/replace ids valid and in project when custom",
                    "depth, veins, size, height and discard chance in range",
                ],
                ensures: vec!["feature field updated", "inverse restores previous value"],
            },
            Command::RestoreFeatureState { .. } => CommandSpec {
                name_en: "RestoreFeatureState",
                label_fa: "فیچر برگشت",
                requires: vec!["feature uuid matches"],
                ensures: vec!["exact previous feature restored"],
            },
            Command::CreateStructure { .. } => CommandSpec {
                name_en: "CreateStructure",
                label_fa: "سازه ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique structure id",
                    "fa or en name",
                ],
                ensures: vec![
                    "structure node exists with 1-block default template",
                    "inverse deletes structure",
                ],
            },
            Command::SetStructureField { .. } => CommandSpec {
                name_en: "SetStructureField",
                label_fa: "تنظیم سازه عوض شد",
                requires: vec![
                    "structure exists",
                    "biomes/loot ids valid",
                    "spacing/separation/size and block coordinates in range",
                ],
                ensures: vec!["structure field updated", "inverse restores previous value"],
            },
            Command::RestoreStructureState { .. } => CommandSpec {
                name_en: "RestoreStructureState",
                label_fa: "سازه برگشت",
                requires: vec!["structure uuid matches"],
                ensures: vec!["exact previous structure restored"],
            },
            Command::CreateEnchantment { .. } => CommandSpec {
                name_en: "CreateEnchantment",
                label_fa: "طلسم ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique enchantment id",
                    "fa or en name",
                ],
                ensures: vec![
                    "data-driven enchantment node exists with valid defaults",
                    "inverse deletes enchantment",
                ],
            },
            Command::SetEnchantField { .. } => CommandSpec {
                name_en: "SetEnchantField",
                label_fa: "تنظیم طلسم عوض شد",
                requires: vec![
                    "enchantment exists",
                    "level/cost/weight/effect fields in range",
                    "exclusive refs resolve and are not self",
                ],
                ensures: vec![
                    "enchantment field updated",
                    "inverse restores previous value",
                ],
            },
            Command::RestoreEnchantState { .. } => CommandSpec {
                name_en: "RestoreEnchantState",
                label_fa: "طلسم برگشت",
                requires: vec!["enchantment uuid matches"],
                ensures: vec!["exact previous enchantment restored"],
            },
            Command::CreateEffect { .. } => CommandSpec {
                name_en: "CreateEffect",
                label_fa: "افکت ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique effect id",
                    "fa or en name",
                ],
                ensures: vec![
                    "effect node exists with valid default modifier",
                    "inverse deletes effect",
                ],
            },
            Command::SetEffectField { .. } => CommandSpec {
                name_en: "SetEffectField",
                label_fa: "تنظیم افکت عوض شد",
                requires: vec![
                    "effect exists",
                    "color/modifier/tick/duration fields in range",
                    "icon texture and brew reagent resolve",
                ],
                ensures: vec!["effect field updated", "inverse restores previous value"],
            },
            Command::RestoreEffectState { .. } => CommandSpec {
                name_en: "RestoreEffectState",
                label_fa: "افکت برگشت",
                requires: vec!["effect uuid matches"],
                ensures: vec!["exact previous effect restored"],
            },
            Command::CreateParticle { .. } => CommandSpec {
                name_en: "CreateParticle",
                label_fa: "ذره ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique particle id",
                    "fa or en name",
                ],
                ensures: vec![
                    "particle node exists with bounded frames",
                    "inverse deletes particle",
                ],
            },
            Command::SetParticleField { .. } => CommandSpec {
                name_en: "SetParticleField",
                label_fa: "تنظیم ذره عوض شد",
                requires: vec![
                    "particle exists",
                    "color/frames/ticks/speed in range",
                    "emitter target resolves with matching kind",
                ],
                ensures: vec!["particle field updated", "inverse restores previous value"],
            },
            Command::RestoreParticleState { .. } => CommandSpec {
                name_en: "RestoreParticleState",
                label_fa: "ذره برگشت",
                requires: vec!["particle uuid matches"],
                ensures: vec!["exact previous particle restored"],
            },
            Command::ImportSound { .. } => CommandSpec {
                name_en: "ImportSound",
                label_fa: "صدا وارد شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique sound id",
                    "valid Ogg Vorbis base64 under 512 KiB, mono/stereo 8-48 kHz, 50ms-30s",
                    "license and author recorded",
                ],
                ensures: vec![
                    "sound node exists with header metadata and trim window",
                    "inverse deletes sound",
                ],
            },
            Command::TrimSound { .. } => CommandSpec {
                name_en: "TrimSound",
                label_fa: "برش و محو صدا عوض شد",
                requires: vec![
                    "sound exists",
                    "trim start < end <= duration, at least 50ms",
                    "fade in + fade out <= trimmed length",
                ],
                ensures: vec![
                    "trim and fade updated",
                    "inverse restores previous trim/fade",
                ],
            },
            Command::SetSoundField { .. } => CommandSpec {
                name_en: "SetSoundField",
                label_fa: "تنظیم صدا عوض شد",
                requires: vec![
                    "sound exists",
                    "volume 0..1, pitch 0.5..2",
                    "disc comparator 1..15, wired block resolves",
                ],
                ensures: vec!["sound field updated", "inverse restores previous value"],
            },
            Command::RestoreSoundState { .. } => CommandSpec {
                name_en: "RestoreSoundState",
                label_fa: "صدا برگشت",
                requires: vec!["sound uuid matches"],
                ensures: vec!["exact previous sound restored"],
            },
            Command::CreateGui { .. } => CommandSpec {
                name_en: "CreateGui",
                label_fa: "صفحهٔ رابط ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique gui_screen id",
                    "fa or en title",
                    "cols 1..=9 and rows 1..=6",
                ],
                ensures: vec![
                    "gui screen node with full slot grid and default shift rules",
                    "inverse deletes gui screen",
                ],
            },
            Command::MoveSlot { .. } => CommandSpec {
                name_en: "MoveSlot",
                label_fa: "خانهٔ صفحه جابه‌جا شد",
                requires: vec![
                    "gui screen exists",
                    "slot index exists",
                    "target cell inside cols*rows and not occupied by another slot",
                ],
                ensures: vec![
                    "slot position updated",
                    "inverse restores previous position",
                ],
            },
            Command::SetGuiField { .. } => CommandSpec {
                name_en: "SetGuiField",
                label_fa: "تنظیم صفحه عوض شد",
                requires: vec![
                    "gui screen exists",
                    "size within 9x6",
                    "background texture resolves when set",
                    "shift-click ranges inside total slots and disjoint",
                ],
                ensures: vec!["gui field updated", "inverse restores previous gui"],
            },
            Command::RestoreGuiState { .. } => CommandSpec {
                name_en: "RestoreGuiState",
                label_fa: "صفحهٔ رابط برگشت",
                requires: vec!["gui uuid matches"],
                ensures: vec!["exact previous gui screen restored"],
            },
            Command::CreateMachine { .. } => CommandSpec {
                name_en: "CreateMachine",
                label_fa: "ماشین ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique machine id and no block/item id conflict",
                    "fa or en name",
                    "preset gives valid slot layout and process defaults",
                ],
                ensures: vec![
                    "machine node exists with container layout and process defaults",
                    "inverse deletes machine",
                ],
            },
            Command::SetMachineField { .. } => CommandSpec {
                name_en: "SetMachineField",
                label_fa: "تنظیم ماشین عوض شد",
                requires: vec![
                    "machine exists",
                    "slot indices in range and distinct",
                    "process items/counts/ticks valid",
                    "bound GUI is a gui_screen with matching slot count",
                ],
                ensures: vec!["machine field updated", "inverse restores previous machine"],
            },
            Command::RestoreMachineState { .. } => CommandSpec {
                name_en: "RestoreMachineState",
                label_fa: "ماشین برگشت",
                requires: vec!["machine uuid matches"],
                ensures: vec!["exact previous machine restored"],
            },
            Command::CreateRedstone { .. } => CommandSpec {
                name_en: "CreateRedstone",
                label_fa: "قطعهٔ ردستون ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique redstone id and no block/item/machine/crop/fluid conflict",
                    "fa or en name",
                    "preset gives valid power/threshold/pulse defaults",
                ],
                ensures: vec![
                    "redstone node exists with power 0..=15, threshold 0..=15, pulse 1..=200",
                    "inverse deletes redstone node",
                ],
            },
            Command::SetRedstoneField { .. } => CommandSpec {
                name_en: "SetRedstoneField",
                label_fa: "تنظیم قطعهٔ ردستون عوض شد",
                requires: vec![
                    "redstone exists",
                    "power/threshold/side strength 0..=15",
                    "pulse ticks 1..=200",
                    "PERSIAN power explanation on rejection",
                ],
                ensures: vec![
                    "redstone field updated",
                    "inverse restores previous redstone",
                ],
            },
            Command::RestoreRedstoneState { .. } => CommandSpec {
                name_en: "RestoreRedstoneState",
                label_fa: "قطعهٔ ردستون برگشت",
                requires: vec!["redstone uuid matches"],
                ensures: vec!["exact previous redstone restored"],
            },
            Command::CreateProfession { .. } => CommandSpec {
                name_en: "CreateProfession",
                label_fa: "شغل و معامله‌ها ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique profession id and no node id conflict",
                    "fa or en name",
                    "villager kind links an existing project workstation block",
                ],
                ensures: vec![
                    "profession node exists with trade table defaults",
                    "inverse deletes profession node",
                ],
            },
            Command::SetProfessionField { .. } => CommandSpec {
                name_en: "SetProfessionField",
                label_fa: "تنظیم شغل عوض شد",
                requires: vec![
                    "profession exists",
                    "trade pool matches kind",
                    "trade item ids valid and counts 1..=64, uses 1..=64, xp 0..=1000, discount 0..=1",
                    "workstation block exists in project when villager kind",
                ],
                ensures: vec![
                    "profession field updated",
                    "inverse restores previous profession",
                ],
            },
            Command::RestoreProfessionState { .. } => CommandSpec {
                name_en: "RestoreProfessionState",
                label_fa: "شغل برگشت",
                requires: vec!["profession uuid matches"],
                ensures: vec!["exact previous profession restored"],
            },
            Command::CreateCrop { .. } => CommandSpec {
                name_en: "CreateCrop",
                label_fa: "گیاه ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique crop id and no block/item/machine conflict",
                    "fa or en name",
                    "stages 2..=8",
                ],
                ensures: vec![
                    "crop node exists with stage textures, seed item and drops defaults",
                    "inverse deletes crop",
                ],
            },
            Command::SetCropField { .. } => CommandSpec {
                name_en: "SetCropField",
                label_fa: "تنظیم گیاه عوض شد",
                requires: vec![
                    "crop exists",
                    "stages 2..=8, growth 1..=10, light 0..=15",
                    "bonemeal stages 1..=4",
                    "colors hex, seed item unique, drops per stage valid",
                ],
                ensures: vec!["crop field updated", "inverse restores previous crop"],
            },
            Command::RestoreCropState { .. } => CommandSpec {
                name_en: "RestoreCropState",
                label_fa: "گیاه برگشت",
                requires: vec!["crop uuid matches"],
                ensures: vec!["exact previous crop restored"],
            },
            Command::CreateFluid { .. } => CommandSpec {
                name_en: "CreateFluid",
                label_fa: "مایع ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique fluid id and no block/item/machine/crop conflict",
                    "fa or en name",
                    "viscosity 1..=10 and hex color",
                ],
                ensures: vec![
                    "fluid node exists with animated still/flow textures and bucket defaults",
                    "inverse deletes fluid",
                ],
            },
            Command::SetFluidField { .. } => CommandSpec {
                name_en: "SetFluidField",
                label_fa: "تنظیم مایع عوض شد",
                requires: vec![
                    "fluid exists",
                    "viscosity 1..=10, frames 2..=16, frame ticks 1..=10",
                    "hex color and unique bucket item id",
                ],
                ensures: vec!["fluid field updated", "inverse restores previous fluid"],
            },
            Command::RestoreFluidState { .. } => CommandSpec {
                name_en: "RestoreFluidState",
                label_fa: "مایع برگشت",
                requires: vec!["fluid uuid matches"],
                ensures: vec!["exact previous fluid restored"],
            },
            Command::CreateCommand { .. } => CommandSpec {
                name_en: "CreateCommand",
                label_fa: "دستور ساخته شد",
                requires: vec![
                    "valid registry-style id (namespace = mod id)",
                    "unique literal without vanilla collision",
                    "fa or en name",
                ],
                ensures: vec![
                    "command node exists with a default message branch",
                    "inverse deletes command",
                ],
            },
            Command::SetCommandField { .. } => CommandSpec {
                name_en: "SetCommandField",
                label_fa: "تنظیم دستور عوض شد",
                requires: vec![
                    "command exists",
                    "literal safe and unique, permission valid",
                    "branches have unique literals, valid args and Persian-safe actions",
                ],
                ensures: vec!["command field updated", "inverse restores previous command"],
            },
            Command::RestoreCommandState { .. } => CommandSpec {
                name_en: "RestoreCommandState",
                label_fa: "دستور برگشت",
                requires: vec!["command uuid matches"],
                ensures: vec!["exact previous command tree restored"],
            },
            Command::CreateAdvancement { .. } => CommandSpec {
                name_en: "CreateAdvancement",
                label_fa: "دستاورد ساخته شد",
                requires: vec![
                    "valid registry-style id (namespace = mod id)",
                    "unique advancement id",
                    "icon and trigger target reference real project objects",
                ],
                ensures: vec![
                    "advancement node exists with safe defaults",
                    "inverse deletes advancement",
                ],
            },
            Command::SetAdvancementField { .. } => CommandSpec {
                name_en: "SetAdvancementField",
                label_fa: "تنظیم دستاورد عوض شد",
                requires: vec![
                    "advancement exists",
                    "id unique and references resolve",
                    "parent chain stays acyclic",
                    "xp within 0..=10000",
                ],
                ensures: vec![
                    "advancement field updated",
                    "inverse restores previous advancement",
                ],
            },
            Command::RestoreAdvancementState { .. } => CommandSpec {
                name_en: "RestoreAdvancementState",
                label_fa: "دستاورد برگشت",
                requires: vec!["advancement uuid matches"],
                ensures: vec!["exact previous advancement restored"],
            },
            Command::CreateDimension { .. } => CommandSpec {
                name_en: "CreateDimension",
                label_fa: "بعد ساخته شد",
                requires: vec![
                    "valid registry-style id (namespace = mod id)",
                    "unique dimension id",
                    "height multiple of 16 within generation limits",
                ],
                ensures: vec![
                    "dimension node exists with safe defaults and honest portal warning",
                    "inverse deletes dimension",
                ],
            },
            Command::SetDimensionField { .. } => CommandSpec {
                name_en: "SetDimensionField",
                label_fa: "تنظیم بعد عوض شد",
                requires: vec![
                    "dimension exists",
                    "colors/ranges valid",
                    "portal/top block references real blocks or valid vanilla ids",
                ],
                ensures: vec![
                    "dimension field updated",
                    "inverse restores previous dimension",
                ],
            },
            Command::RestoreDimensionState { .. } => CommandSpec {
                name_en: "RestoreDimensionState",
                label_fa: "بعد برگشت",
                requires: vec!["dimension uuid matches"],
                ensures: vec!["exact previous dimension restored"],
            },
            Command::CreateConfigKey { .. } => CommandSpec {
                name_en: "CreateConfigKey",
                label_fa: "تنظیم ساخته شد",
                requires: vec![
                    "lowercase snake key unique among config keys",
                    "no secret-like key names (secrets never live in config files)",
                    "type-valid default within range",
                ],
                ensures: vec![
                    "config key node exists with safe defaults",
                    "inverse deletes config key",
                ],
            },
            Command::SetConfigKeyField { .. } => CommandSpec {
                name_en: "SetConfigKeyField",
                label_fa: "تنظیم کانفیگ عوض شد",
                requires: vec![
                    "config key exists",
                    "key valid, unique and not secret-like",
                    "range/default/type consistent",
                ],
                ensures: vec!["config key updated", "inverse restores previous config key"],
            },
            Command::RestoreConfigKeyState { .. } => CommandSpec {
                name_en: "RestoreConfigKeyState",
                label_fa: "تنظیم کانفیگ برگشت",
                requires: vec!["config key uuid matches"],
                ensures: vec!["exact previous config key restored"],
            },
            Command::CreateDirectJava { .. } => CommandSpec {
                name_en: "CreateDirectJava",
                label_fa: "فایل جاوا ساخته شد",
                requires: vec![
                    "valid Java class name and custom package",
                    "boundary marker present in default template",
                    "class name unique within package",
                ],
                ensures: vec![
                    "direct Java file node exists under custom/ boundary",
                    "inverse deletes the file node",
                ],
            },
            Command::WriteDirectJava { .. } => CommandSpec {
                name_en: "WriteDirectJava",
                label_fa: "فایل جاوا ذخیره شد",
                requires: vec![
                    "direct Java file exists",
                    "base_source matches current source (diff gate against stale edits)",
                    "boundary marker present and no client-only imports in common source",
                    "Java diagnostics report no hard errors",
                ],
                ensures: vec![
                    "user source stored verbatim",
                    "inverse restores previous source",
                ],
            },
            Command::RestoreDirectJavaState { .. } => CommandSpec {
                name_en: "RestoreDirectJavaState",
                label_fa: "فایل جاوا برگشت",
                requires: vec!["direct Java uuid matches"],
                ensures: vec!["exact previous file restored"],
            },
            Command::ImportDatapack { .. } => CommandSpec {
                name_en: "ImportDatapack",
                label_fa: "آرشیو وارد شد",
                requires: vec![
                    "import ids and references are valid",
                    "no Mojang assets are copied",
                    "plan only contains mapped inert data",
                ],
                ensures: vec![
                    "items, recipes, tags and lang entries exist as editable IR",
                    "unmapped files stay reported with provenance",
                    "inverse removes created nodes and restores old lang entries",
                ],
            },
            Command::RestoreImportState { .. } => CommandSpec {
                name_en: "RestoreImportState",
                label_fa: "ورود آرشیو برگشت",
                requires: vec!["created uuids match imported nodes"],
                ensures: vec!["created nodes removed and old lang restored"],
            },
            Command::CreateCreativeTab { .. } => CommandSpec {
                name_en: "CreateCreativeTab",
                label_fa: "تب کریتیو ساخته شد",
                requires: vec![
                    "valid registry id",
                    "unique tab id",
                    "fa or en name present",
                ],
                ensures: vec!["creative tab node exists", "items resolve when set"],
            },
            Command::SetCreativeTabField { .. } => CommandSpec {
                name_en: "SetCreativeTabField",
                label_fa: "تب کریتیو عوض شد",
                requires: vec!["tab exists", "field value valid", "items/icon resolve"],
                ensures: vec!["ordered items update", "inverse restores previous tab"],
            },
            Command::RestoreCreativeTabState { .. } => CommandSpec {
                name_en: "RestoreCreativeTabState",
                label_fa: "تب کریتیو برگشت",
                requires: vec!["tab uuid matches"],
                ensures: vec!["exact previous tab restored"],
            },
            Command::RetargetProject { .. } => CommandSpec {
                name_en: "RetargetProject",
                label_fa: "هدف پروژه مهاجرت کرد",
                requires: vec![
                    "all target pins match the locked current target (Minecraft 26.4.1, Loader 0.20.1, Fabric API 0.170.1+26.4.1, Loom 1.20.2, Gradle 9.9.4, Java 25)",
                ],
                ensures: vec![
                    "project.meta.target equals requested pins",
                    "inverse restores previous target pins",
                ],
            },
            Command::RestoreProjectTarget { .. } => CommandSpec {
                name_en: "RestoreProjectTarget",
                label_fa: "هدف قبلی پروژه برگشت",
                requires: vec!["project exists"],
                ensures: vec!["exact previous target pins restored"],
            },
            Command::ApplyTemplate { .. } => CommandSpec {
                name_en: "ApplyTemplate",
                label_fa: "قالب اعمال شد",
                requires: vec![
                    "template id exists in the original Blockia gallery",
                    "template registry ids do not conflict with the project",
                    "template nodes validate after insertion",
                ],
                ensures: vec![
                    "all template nodes added in one undoable transaction",
                    "inverse restores the exact previous project snapshot",
                ],
            },
            Command::RestoreProjectBackup { .. } => CommandSpec {
                name_en: "RestoreProjectBackup",
                label_fa: "نسخهٔ پشتیبان پروژه برگشت",
                requires: vec!["backup project parses and validates"],
                ensures: vec![
                    "whole project restored from backup",
                    "inverse restores pre-restore project",
                ],
            },
            Command::SetProjectMeta { .. } => CommandSpec {
                name_en: "SetProjectMeta",
                label_fa: "مشخصات پروژه عوض شد",
                requires: vec![
                    "name fa or en non-empty",
                    "version like 1.0.0",
                    "license non-empty",
                    "authors has at least one non-empty name",
                ],
                ensures: vec![
                    "project meta field updated",
                    "inverse restores previous meta",
                ],
            },
            Command::SetLangEntry { .. } => CommandSpec {
                name_en: "SetLangEntry",
                label_fa: "متن زبان ذخیره شد",
                requires: vec!["key non-empty", "fa or en text present"],
                ensures: vec![
                    "lang entry exists for key",
                    "inverse restores previous text",
                ],
            },
            Command::RenameRegistryId { .. } => CommandSpec {
                name_en: "RenameRegistryId",
                label_fa: "شناسه عوض شد",
                requires: vec![
                    "node exists (not LangEntry)",
                    "new id valid and unique in its registry",
                ],
                ensures: vec!["all references resolve", "lang keys rewritten"],
            },
            Command::AttachFood { .. } => CommandSpec {
                name_en: "AttachFood",
                label_fa: "غذا به آیتم اضافه شد",
                requires: vec![
                    "item exists",
                    "item has no food profile yet",
                    "hunger 0..=20, saturation 0..=20, eat ticks 1..=200",
                ],
                ensures: vec![
                    "food profile node exists linked to item",
                    "inverse removes the profile exactly",
                ],
            },
            Command::SetFoodField { .. } => CommandSpec {
                name_en: "SetFoodField",
                label_fa: "تنظیم غذای آیتم عوض شد",
                requires: vec![
                    "food profile exists",
                    "field value in range",
                    "effect id known, duration 20..=72000, amplifier 0..=4, chance 0..=1",
                    "container item resolves when set",
                ],
                ensures: vec![
                    "food field has new value",
                    "inverse restores previous value",
                ],
            },
            Command::RestoreFoodState { .. } => CommandSpec {
                name_en: "RestoreFoodState",
                label_fa: "غذای آیتم برگشت",
                requires: vec!["food profile exists"],
                ensures: vec!["food profile restored verbatim"],
            },
            Command::AttachTool { .. } => CommandSpec {
                name_en: "AttachTool",
                label_fa: "ابزار به آیتم اضافه شد",
                requires: vec![
                    "item exists",
                    "item has no tool profile yet",
                    "kind is a supported tool/weapon preset",
                ],
                ensures: vec![
                    "tool profile node exists linked to item",
                    "inverse removes the profile exactly",
                ],
            },
            Command::SetToolField { .. } => CommandSpec {
                name_en: "SetToolField",
                label_fa: "تنظیم ابزار آیتم عوض شد",
                requires: vec![
                    "tool profile exists",
                    "kind/tier known",
                    "mining speed 0.1..=50, durability 1..=10000, enchantability 0..=100",
                    "attack damage -10..=50, attack speed -10..=10",
                    "repair ingredient resolves",
                ],
                ensures: vec![
                    "tool field has new value",
                    "inverse restores previous value",
                ],
            },
            Command::RestoreToolState { .. } => CommandSpec {
                name_en: "RestoreToolState",
                label_fa: "ابزار آیتم برگشت",
                requires: vec!["tool profile exists"],
                ensures: vec!["tool profile restored verbatim"],
            },
            Command::CreateArmorSet { .. } => CommandSpec {
                name_en: "CreateArmorSet",
                label_fa: "زره کامل ساخته شد",
                requires: vec![
                    "valid registry id (namespace = mod id)",
                    "unique armor set id and derived piece item ids",
                    "defense 0..=20 per piece, toughness 0..=20, knockback 0..=1",
                    "equip sound known, texture refs resolve when set",
                ],
                ensures: vec![
                    "armor set node exists with four piece ids",
                    "inverse removes the set exactly",
                ],
            },
            Command::SetArmorField { .. } => CommandSpec {
                name_en: "SetArmorField",
                label_fa: "تنظیم زره عوض شد",
                requires: vec![
                    "armor set exists",
                    "field value valid (ranges, sound, texture refs)",
                ],
                ensures: vec![
                    "armor field has new value",
                    "inverse restores previous value",
                ],
            },
            Command::RestoreArmorState { .. } => CommandSpec {
                name_en: "RestoreArmorState",
                label_fa: "زره برگشت",
                requires: vec!["armor set exists", "snapshot valid"],
                ensures: vec!["armor set restored verbatim"],
            },
            Command::CreateModel { .. } => CommandSpec {
                name_en: "CreateModel",
                label_fa: "مدل ساخته شد",
                requires: vec![
                    "valid unique model id",
                    "parent model id valid",
                    "texture ref resolves when set",
                ],
                ensures: vec![
                    "model node exists with one default cube",
                    "inverse removes model",
                ],
            },
            Command::ImportBbModel { .. } => CommandSpec {
                name_en: "ImportBbModel",
                label_fa: "مدل .bbmodel وارد شد",
                requires: vec![
                    "valid unique model id",
                    "valid .bbmodel JSON under size cap",
                    "boxes/UV/bones valid",
                ],
                ensures: vec![
                    "model node created with imported boxes and bones",
                    "inverse deletes imported model",
                ],
            },
            Command::AddModelElement { .. } => CommandSpec {
                name_en: "AddModelElement",
                label_fa: "جعبه به مدل اضافه شد",
                requires: vec!["model exists", "element bounds valid in model limits"],
                ensures: vec!["element appended", "inverse restores previous elements"],
            },
            Command::SetElementUv { .. } => CommandSpec {
                name_en: "SetElementUv",
                label_fa: "UV ضلع عوض شد",
                requires: vec![
                    "model exists",
                    "element index exists",
                    "known face",
                    "uv in 0..=64",
                ],
                ensures: vec!["face uv updated", "inverse restores previous uv"],
            },
            Command::SetModelField { .. } => CommandSpec {
                name_en: "SetModelField",
                label_fa: "تنظیم مدل عوض شد",
                requires: vec![
                    "model exists",
                    "field value valid (bounds, rotation, transform, refs)",
                ],
                ensures: vec!["model field updated", "inverse restores previous state"],
            },
            Command::RestoreModelState { .. } => CommandSpec {
                name_en: "RestoreModelState",
                label_fa: "مدل برگشت",
                requires: vec!["model exists"],
                ensures: vec!["model restored verbatim"],
            },
            Command::AddAnimationClip { .. } => CommandSpec {
                name_en: "AddAnimationClip",
                label_fa: "انیمیشن تازه به مدل اضافه شد",
                requires: vec![
                    "entity model exists",
                    "clip name non-empty and unique",
                    "length 0.05..=10 seconds",
                ],
                ensures: vec!["animation clip appended", "inverse restores previous model"],
            },
            Command::AddKeyframe { .. } => CommandSpec {
                name_en: "AddKeyframe",
                label_fa: "کی‌فریم اضافه شد",
                requires: vec![
                    "model/clip/bone exist",
                    "time inside 0..=clip length",
                    "rotation -180..=180, position -64..=64",
                ],
                ensures: vec![
                    "keyframe inserted in time order",
                    "inverse restores previous model",
                ],
            },
            Command::MoveKeyframe { .. } => CommandSpec {
                name_en: "MoveKeyframe",
                label_fa: "کی‌فریم جابه‌جا شد",
                requires: vec![
                    "model/clip/bone/keyframe exist",
                    "new time inside 0..=clip length",
                    "rotation/easing valid",
                ],
                ensures: vec!["keyframe updated", "inverse restores previous model"],
            },
            Command::RemoveKeyframe { .. } => CommandSpec {
                name_en: "RemoveKeyframe",
                label_fa: "کی‌فریم حذف شد",
                requires: vec!["model/clip/bone/keyframe exist"],
                ensures: vec!["keyframe removed", "inverse restores previous model"],
            },
            Command::CreateLootTable { .. } => CommandSpec {
                name_en: "CreateLootTable",
                label_fa: "جدول لوت ساخته شد",
                requires: vec!["valid unique loot table id", "context known"],
                ensures: vec![
                    "loot table node exists with one default pool",
                    "inverse removes it",
                ],
            },
            Command::AddLootEntry { .. } => CommandSpec {
                name_en: "AddLootEntry",
                label_fa: "ورودی لوت اضافه شد",
                requires: vec![
                    "loot table exists",
                    "pool index exists",
                    "item id valid, weight 1..=1000, min<=max<=64",
                ],
                ensures: vec!["entry appended to pool", "inverse restores previous state"],
            },
            Command::SetLootField { .. } => CommandSpec {
                name_en: "SetLootField",
                label_fa: "تنظیم جدول لوت عوض شد",
                requires: vec![
                    "loot table exists",
                    "pools/entries valid pinned schema ranges",
                ],
                ensures: vec!["loot field updated", "inverse restores previous state"],
            },
            Command::SetLootRawJson { .. } => CommandSpec {
                name_en: "SetLootRawJson",
                label_fa: "JSON لوت اعمال شد",
                requires: vec![
                    "loot table exists",
                    "raw JSON is valid pinned schema subset",
                    "unsupported constructs explained in Persian",
                ],
                ensures: vec!["cards updated from JSON", "inverse restores previous state"],
            },
            Command::RestoreLootState { .. } => CommandSpec {
                name_en: "RestoreLootState",
                label_fa: "جدول لوت برگشت",
                requires: vec!["loot table exists"],
                ensures: vec!["loot table restored verbatim"],
            },
            Command::CreateTagSet { .. } => CommandSpec {
                name_en: "CreateTagSet",
                label_fa: "تگ ساخته شد",
                requires: vec![
                    "valid tag id namespace:path",
                    "unique tag id per registry kind",
                    "member ids valid registry ids",
                ],
                ensures: vec![
                    "tag set node exists with registry/members/replace",
                    "inverse removes it",
                ],
            },
            Command::ToggleTagMember { .. } => CommandSpec {
                name_en: "ToggleTagMember",
                label_fa: "عضو تگ عوض شد",
                requires: vec!["tag set exists", "member id valid"],
                ensures: vec!["member toggled once", "inverse restores previous state"],
            },
            Command::SetTagField { .. } => CommandSpec {
                name_en: "SetTagField",
                label_fa: "تنظیم تگ عوض شد",
                requires: vec!["tag set exists", "registry/members/replace valid"],
                ensures: vec!["tag field updated", "inverse restores previous state"],
            },
            Command::RestoreTagState { .. } => CommandSpec {
                name_en: "RestoreTagState",
                label_fa: "تگ برگشت",
                requires: vec!["tag set exists"],
                ensures: vec!["tag set restored verbatim"],
            },
            Command::DeleteNode { .. } => CommandSpec {
                name_en: "DeleteNode",
                label_fa: "حذف شد",
                requires: vec!["node exists", "no other node references it"],
                ensures: vec!["node absent", "inverse restores the exact node"],
            },
            Command::RestoreNode { .. } => CommandSpec {
                name_en: "RestoreNode",
                label_fa: "بازگردانی شد",
                requires: vec!["uuid not present", "node snapshot valid"],
                ensures: vec!["node present verbatim"],
            },
        }
    }

    pub fn label_fa(&self, project: &crate::ir::ModProject) -> String {
        match self {
            Command::CreateItem {
                name_fa, name_en, ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    name_en
                } else {
                    name_fa
                };
                format!("آیتم «{name}» ساخته شد")
            }
            Command::SetItemField { uuid, update } => {
                let name = project
                    .item(uuid)
                    .map(|i| i.display_name())
                    .unwrap_or_default();
                let field = match update {
                    ItemFieldUpdate::NameFa(_) => "اسم فارسی",
                    ItemFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    ItemFieldUpdate::MaxStack(_) => "تعداد در دسته",
                    ItemFieldUpdate::Rarity(_) => "کمیابی",
                    ItemFieldUpdate::Glint(_) => "درخشش",
                    ItemFieldUpdate::FireResistant(_) => "مقاوم به آتش",
                    ItemFieldUpdate::Lore(_) => "توضیح آیتم",
                    ItemFieldUpdate::TooltipColor(_) => "رنگ اسم",
                    ItemFieldUpdate::TextureRef(_) => "بافت",
                    ItemFieldUpdate::ModelRef(_) => "مدل",
                    ItemFieldUpdate::CreativeTab(_) => "تب خلاقیت",
                };
                format!("{field} آیتم «{name}» عوض شد")
            }
            Command::CreateBlock {
                name_fa, name_en, ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    name_en
                } else {
                    name_fa
                };
                format!("بلوک «{name}» ساخته شد")
            }
            Command::SetBlockField { uuid, update } => {
                let name = project
                    .block(uuid)
                    .map(|b| b.display_name())
                    .unwrap_or_default();
                let field = match update {
                    BlockFieldUpdate::NameFa(_) => "اسم فارسی",
                    BlockFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    BlockFieldUpdate::Hardness(_) => "سختی",
                    BlockFieldUpdate::Resistance(_) => "مقاومت",
                    BlockFieldUpdate::Tool(_) => "ابزار",
                    BlockFieldUpdate::ToolTier(_) => "جنس ابزار",
                    BlockFieldUpdate::Light(_) => "نور",
                    BlockFieldUpdate::SoundGroup(_) => "صدا",
                    BlockFieldUpdate::MapColor(_) => "رنگ نقشه",
                    BlockFieldUpdate::Shape(_) => "شکل",
                    BlockFieldUpdate::BlockstateProps(_) => "حالت‌ها",
                    BlockFieldUpdate::LootRef(_) => "لوت",
                    BlockFieldUpdate::Tags(_) => "تگ‌ها",
                    BlockFieldUpdate::TextureRef(_) => "بافت",
                    BlockFieldUpdate::ModelRef(_) => "مدل",
                    BlockFieldUpdate::CreativeTab(_) => "تب خلاقیت",
                };
                format!("{field} بلوک «{name}» عوض شد")
            }
            Command::GenerateBlockFamily { base_uuid, .. } => {
                let name = project
                    .block(base_uuid)
                    .map(|b| b.display_name())
                    .unwrap_or_default();
                format!("خانوادهٔ نه‌تکهٔ «{name}» ساخته شد")
            }
            Command::RemoveBlockFamily { nodes } => {
                format!("{} تکه از خانوادهٔ بلوک برداشته شد", nodes.len())
            }
            Command::RestoreBlockFamily { nodes } => {
                format!("{} تکه از خانوادهٔ بلوک برگشت", nodes.len())
            }
            Command::CreateTexture { id, .. } => format!("بافت «{id}» ساخته شد"),
            Command::PaintTexturePixels { uuid, pixels } => {
                let name = project
                    .texture(uuid)
                    .map(|t| t.id.clone())
                    .unwrap_or_default();
                format!("{} پیکسل از بافت «{name}» رنگ شد", pixels.len())
            }
            Command::GenerateTexture {
                uuid, generator, ..
            } => {
                let name = project
                    .texture(uuid)
                    .map(|t| t.id.clone())
                    .unwrap_or_default();
                format!("بافت «{name}» با «{generator}» ساخته شد")
            }
            Command::ShadeTexture { uuid, .. } => {
                let name = project
                    .texture(uuid)
                    .map(|t| t.id.clone())
                    .unwrap_or_default();
                format!("بافت «{name}» خوشگل‌تر شد")
            }
            Command::SetTextureProvenance { uuid, .. } => {
                let name = project
                    .texture(uuid)
                    .map(|t| t.id.clone())
                    .unwrap_or_default();
                format!("منبع بافت «{name}» ثبت شد")
            }
            Command::RestoreTextureState { uuid, .. } => {
                let name = project
                    .texture(uuid)
                    .map(|t| t.id.clone())
                    .unwrap_or_default();
                format!("بافت «{name}» برگشت")
            }
            Command::CreateRecipe { id, .. } => format!("دستور ساخت «{id}» ساخته شد"),
            Command::SetRecipeCell { uuid, .. } => {
                let name = project
                    .recipe(uuid)
                    .map(|r| r.id.clone())
                    .unwrap_or_default();
                format!("جدول دستور ساخت «{name}» عوض شد")
            }
            Command::CreateMob { id, .. } => format!("موجود «{id}» ساخته شد"),
            Command::SetMobField { uuid, update } => {
                let name = project
                    .mob(uuid)
                    .map(|m| m.display_name())
                    .unwrap_or_default();
                let field = match update {
                    MobFieldUpdate::NameFa(_) => "اسم فارسی",
                    MobFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    MobFieldUpdate::Behavior(_) => "رفتار",
                    MobFieldUpdate::MaxHealth(_) => "جان",
                    MobFieldUpdate::AttackDamage(_) => "قدرت حمله",
                    MobFieldUpdate::MovementSpeed(_) => "سرعت راه رفتن",
                    MobFieldUpdate::Armor(_) => "زره",
                    MobFieldUpdate::KnockbackResistance(_) => "مقاومت به پرتاب",
                    MobFieldUpdate::Width(_) => "عرض هیت‌باکس",
                    MobFieldUpdate::Height(_) => "ارتفاع هیت‌باکس",
                    MobFieldUpdate::EyeHeight(_) => "ارتفاع چشم",
                    MobFieldUpdate::AmbientSound(_) => "صدای محیطی",
                    MobFieldUpdate::HurtSound(_) => "صدای آسیب",
                    MobFieldUpdate::DeathSound(_) => "صدای مرگ",
                    MobFieldUpdate::TextureRef(_) => "بافت",
                    MobFieldUpdate::ModelRef(_) => "مدل",
                    MobFieldUpdate::Spawn(_) => "تنظیم اسپاون",
                    MobFieldUpdate::Drops(_) => "لوت و دراپ",
                };
                format!("{field} موجود «{name}» عوض شد")
            }
            Command::RestoreMobState { mob } => format!("موجود «{}» برگشت", mob.display_name()),
            Command::AddBehaviorSentence {
                mob_uuid, trigger, ..
            } => {
                let name = project
                    .mob(mob_uuid)
                    .map(|m| m.display_name())
                    .unwrap_or_default();
                format!("جملهٔ «{}» به «{name}» اضافه شد", trigger.label_fa())
            }
            Command::ReorderBehavior { mob_uuid, from, to } => {
                let name = project
                    .mob(mob_uuid)
                    .map(|m| m.display_name())
                    .unwrap_or_default();
                format!("اولویت رفتار «{name}» عوض شد ({from}→{to})")
            }
            Command::RemoveBehaviorSentence {
                mob_uuid, index, ..
            } => {
                let name = project
                    .mob(mob_uuid)
                    .map(|m| m.display_name())
                    .unwrap_or_default();
                format!("جملهٔ {} «{name}» حذف شد", index + 1)
            }
            Command::SetMobPreset {
                uuid,
                preset,
                enabled,
                ..
            } => {
                let name = project
                    .mob(uuid)
                    .map(|m| m.display_name())
                    .unwrap_or_default();
                format!(
                    "پیش‌تنظیم «{}» «{name}» {} شد",
                    preset.label_fa(),
                    if *enabled { "روشن" } else { "خاموش" }
                )
            }
            Command::CreateBiome { id, .. } => format!("بایوم «{id}» ساخته شد"),
            Command::SetBiomeField { uuid, update } => {
                let name = project
                    .biome(uuid)
                    .map(|b| b.display_name())
                    .unwrap_or_default();
                let field = match update {
                    BiomeFieldUpdate::NameFa(_) => "اسم فارسی",
                    BiomeFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    BiomeFieldUpdate::Dimension(_) => "بُعد جای‌گذاری",
                    BiomeFieldUpdate::Temperature(_) => "دما",
                    BiomeFieldUpdate::Downfall(_) => "بارش",
                    BiomeFieldUpdate::HasPrecipitation(_) => "بارش دارد",
                    BiomeFieldUpdate::SkyColor(_) => "رنگ آسمان",
                    BiomeFieldUpdate::FogColor(_) => "رنگ مه",
                    BiomeFieldUpdate::WaterColor(_) => "رنگ آب",
                    BiomeFieldUpdate::GrassColor(_) => "رنگ چمن",
                    BiomeFieldUpdate::FoliageColor(_) => "رنگ برگ",
                    BiomeFieldUpdate::MusicSound(_) => "موسیقی",
                    BiomeFieldUpdate::MusicMinDelay(_) => "کمترین فاصلهٔ موسیقی",
                    BiomeFieldUpdate::MusicMaxDelay(_) => "بیشترین فاصلهٔ موسیقی",
                    BiomeFieldUpdate::AmbientSound(_) => "صدای محیطی",
                    BiomeFieldUpdate::PlacementWeight(_) => "وزن جای‌گذاری",
                    BiomeFieldUpdate::Spawns(_) => "اسپاون‌ها",
                    BiomeFieldUpdate::Features(_) => "فیچرها",
                };
                format!("{field} بایوم «{name}» عوض شد")
            }
            Command::RestoreBiomeState { biome } => {
                format!("بایوم «{}» برگشت", biome.display_name())
            }
            Command::CreateFeature { id, .. } => format!("فیچر «{id}» ساخته شد"),
            Command::SetFeatureField { uuid, update } => {
                let name = project
                    .feature(uuid)
                    .map(|f| f.display_name())
                    .unwrap_or_default();
                let field = match update {
                    FeatureFieldUpdate::NameFa(_) => "اسم فارسی",
                    FeatureFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    FeatureFieldUpdate::Kind(_) => "نوع فیچر",
                    FeatureFieldUpdate::Block(_) => "بلوک اصلی",
                    FeatureFieldUpdate::Replace(_) => "بلوک میزبان",
                    FeatureFieldUpdate::LeafBlock(_) => "بلوک برگ",
                    FeatureFieldUpdate::MinY(_) => "کمترین عمق",
                    FeatureFieldUpdate::MaxY(_) => "بیشترین عمق",
                    FeatureFieldUpdate::VeinsPerChunk(_) => "تعداد در هر چانک",
                    FeatureFieldUpdate::VeinSize(_) => "اندازهٔ رگه",
                    FeatureFieldUpdate::DiscardChance(_) => "احتمال حذف در هوا",
                    FeatureFieldUpdate::TreeHeight(_) => "ارتفاع درخت",
                    FeatureFieldUpdate::TargetBiomes(_) => "بایوم‌های هدف",
                    FeatureFieldUpdate::Dimension(_) => "بُعد",
                };
                format!("{field} فیچر «{name}» عوض شد")
            }
            Command::RestoreFeatureState { feature } => {
                format!("فیچر «{}» برگشت", feature.display_name())
            }
            Command::CreateStructure { id, .. } => format!("سازهٔ «{id}» ساخته شد"),
            Command::SetStructureField { uuid, update } => {
                let name = project
                    .structure(uuid)
                    .map(|s| s.display_name())
                    .unwrap_or_default();
                let field = match update {
                    StructureFieldUpdate::NameFa(_) => "اسم فارسی",
                    StructureFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    StructureFieldUpdate::Dimension(_) => "بُعد",
                    StructureFieldUpdate::Biomes(_) => "بایوم‌های سازه",
                    StructureFieldUpdate::Spacing(_) => "فاصلهٔ سازه‌ها",
                    StructureFieldUpdate::Separation(_) => "فاصلهٔ جداکننده",
                    StructureFieldUpdate::Salt(_) => "نمک تصادفی",
                    StructureFieldUpdate::Size(_) => "عمق سازه",
                    StructureFieldUpdate::LootTable(_) => "جدول لوت صندوق",
                    StructureFieldUpdate::Blocks(_) => "قالب بلوک‌ها",
                };
                format!("{field} سازهٔ «{name}» عوض شد")
            }
            Command::RestoreStructureState { structure } => {
                format!("سازهٔ «{}» برگشت", structure.display_name())
            }
            Command::CreateEnchantment { id, .. } => format!("طلسم «{id}» ساخته شد"),
            Command::SetEnchantField { uuid, update } => {
                let name = project
                    .enchantment(uuid)
                    .map(|e| e.display_name())
                    .unwrap_or_default();
                let field = match update {
                    EnchantFieldUpdate::NameFa(_) => "اسم فارسی",
                    EnchantFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    EnchantFieldUpdate::MaxLevel(_) => "بیشترین سطح",
                    EnchantFieldUpdate::Weight(_) => "وزن",
                    EnchantFieldUpdate::AnvilCost(_) => "هزینهٔ سندان",
                    EnchantFieldUpdate::MinCostBase(_) => "کمترین هزینه پایه",
                    EnchantFieldUpdate::MinCostPerLevel(_) => "افزایش کمترین هزینه",
                    EnchantFieldUpdate::MaxCostBase(_) => "بیشترین هزینه پایه",
                    EnchantFieldUpdate::MaxCostPerLevel(_) => "افزایش بیشترین هزینه",
                    EnchantFieldUpdate::SupportedItems(_) => "آیتم‌های پشتیبانی‌شده",
                    EnchantFieldUpdate::PrimaryItems(_) => "آیتم‌های اصلی",
                    EnchantFieldUpdate::Slots(_) => "جاهای طلسم",
                    EnchantFieldUpdate::EffectKind(_) => "نوع اثر",
                    EnchantFieldUpdate::EffectBase(_) => "قدرت پایهٔ اثر",
                    EnchantFieldUpdate::EffectPerLevel(_) => "افزایش اثر هر سطح",
                    EnchantFieldUpdate::ExclusiveWith(_) => "ناسازگاری‌ها",
                };
                format!("{field} طلسم «{name}» عوض شد")
            }
            Command::RestoreEnchantState { enchantment } => {
                format!("طلسم «{}» برگشت", enchantment.display_name())
            }
            Command::CreateEffect { id, .. } => format!("افکت «{id}» ساخته شد"),
            Command::SetEffectField { uuid, update } => {
                let name = project
                    .effect(uuid)
                    .map(|e| e.display_name())
                    .unwrap_or_default();
                let field = match update {
                    EffectFieldUpdate::NameFa(_) => "اسم فارسی",
                    EffectFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    EffectFieldUpdate::Category(_) => "دستهٔ افکت",
                    EffectFieldUpdate::Color(_) => "رنگ افکت",
                    EffectFieldUpdate::Attribute(_) => "ویژگی متأثر",
                    EffectFieldUpdate::ModifierAmount(_) => "مقدار تغییر ویژگی",
                    EffectFieldUpdate::ModifierOperation(_) => "روش اعمال تغییر",
                    EffectFieldUpdate::TickAction(_) => "کار دوره‌ای",
                    EffectFieldUpdate::TickAmount(_) => "مقدار کار دوره‌ای",
                    EffectFieldUpdate::TickIntervalTicks(_) => "فاصلهٔ تکرار",
                    EffectFieldUpdate::DurationSeconds(_) => "مدت اثر معجون",
                    EffectFieldUpdate::IconTextureRef(_) => "بافت آیکون",
                    EffectFieldUpdate::BrewBasePotion(_) => "معجون پایه",
                    EffectFieldUpdate::BrewReagent(_) => "آیتم معجون‌ساز",
                };
                format!("{field} افکت «{name}» عوض شد")
            }
            Command::RestoreEffectState { effect } => {
                format!("افکت «{}» برگشت", effect.display_name())
            }
            Command::CreateParticle { id, .. } => format!("ذره «{id}» ساخته شد"),
            Command::SetParticleField { uuid, update } => {
                let name = project
                    .particle(uuid)
                    .map(|p| p.display_name())
                    .unwrap_or_default();
                let field = match update {
                    ParticleFieldUpdate::NameFa(_) => "اسم فارسی",
                    ParticleFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    ParticleFieldUpdate::Motion(_) => "حرکت",
                    ParticleFieldUpdate::Color(_) => "رنگ",
                    ParticleFieldUpdate::FrameCount(_) => "تعداد فریم",
                    ParticleFieldUpdate::FrameTicks(_) => "مدت هر فریم",
                    ParticleFieldUpdate::Speed(_) => "سرعت",
                    ParticleFieldUpdate::EmitterKind(_) => "نوع اتصال",
                    ParticleFieldUpdate::EmitterTargetUuid(_) => "هدف اتصال",
                };
                format!("{field} ذرهٔ «{name}» عوض شد")
            }
            Command::RestoreParticleState { particle } => {
                format!("ذرهٔ «{}» برگشت", particle.display_name())
            }
            Command::ImportSound {
                name_fa,
                name_en,
                id,
                ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    if name_en.trim().is_empty() {
                        id.clone()
                    } else {
                        name_en.clone()
                    }
                } else {
                    name_fa.clone()
                };
                format!("صدا «{name}» وارد شد")
            }
            Command::TrimSound { uuid, .. } => {
                let name = project
                    .sound(uuid)
                    .map(|s| s.display_name())
                    .unwrap_or_default();
                format!("برش و محو صدای «{name}» عوض شد")
            }
            Command::SetSoundField { uuid, update } => {
                let name = project
                    .sound(uuid)
                    .map(|s| s.display_name())
                    .unwrap_or_default();
                let field = match update {
                    SoundFieldUpdate::NameFa(_) => "اسم فارسی",
                    SoundFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    SoundFieldUpdate::Category(_) => "دستهٔ صدا",
                    SoundFieldUpdate::SubtitleFa(_) => "زیرنویس فارسی",
                    SoundFieldUpdate::SubtitleEn(_) => "زیرنویس انگلیسی",
                    SoundFieldUpdate::Volume(_) => "صدای پیش‌فرض",
                    SoundFieldUpdate::Pitch(_) => "زیر و بمی",
                    SoundFieldUpdate::MusicDisc(_) => "دیسک موسیقی",
                    SoundFieldUpdate::DiscComparatorOutput(_) => "خروجی مقایسه‌گر دیسک",
                    SoundFieldUpdate::WireBlockUuid(_) => "اتصال به بلوک",
                    SoundFieldUpdate::Provenance(_) => "مجوز و سازنده",
                };
                format!("{field} صدای «{name}» عوض شد")
            }
            Command::RestoreSoundState { sound } => {
                format!("صدای «{}» برگشت", sound.display_name())
            }
            Command::CreateGui {
                name_fa,
                name_en,
                id,
                ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    if name_en.trim().is_empty() {
                        id.clone()
                    } else {
                        name_en.clone()
                    }
                } else {
                    name_fa.clone()
                };
                format!("صفحهٔ رابط «{name}» ساخته شد")
            }
            Command::MoveSlot {
                gui_uuid,
                slot_index,
                ..
            } => {
                let name = project
                    .gui(gui_uuid)
                    .map(|g| g.display_name())
                    .unwrap_or_default();
                format!("خانهٔ {slot_index} صفحهٔ «{name}» جابه‌جا شد")
            }
            Command::SetGuiField { uuid, update } => {
                let name = project
                    .gui(uuid)
                    .map(|g| g.display_name())
                    .unwrap_or_default();
                let field = match update {
                    GuiFieldUpdate::NameFa(_) => "عنوان فارسی",
                    GuiFieldUpdate::NameEn(_) => "عنوان انگلیسی",
                    GuiFieldUpdate::Cols(_) => "تعداد ستون‌ها",
                    GuiFieldUpdate::Rows(_) => "تعداد ردیف‌ها",
                    GuiFieldUpdate::BackgroundRef(_) => "بافت پس‌زمینه",
                    GuiFieldUpdate::PlayerInventory(_) => "کیف بازیکن",
                    GuiFieldUpdate::ShiftClickRules(_) => "قوانین شیفت‌کلیک",
                };
                format!("{field} صفحهٔ «{name}» عوض شد")
            }
            Command::RestoreGuiState { gui } => {
                format!("صفحهٔ رابط «{}» برگشت", gui.display_name())
            }
            Command::CreateMachine {
                name_fa,
                name_en,
                id,
                ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    if name_en.trim().is_empty() {
                        id.clone()
                    } else {
                        name_en.clone()
                    }
                } else {
                    name_fa.clone()
                };
                format!("ماشین «{name}» ساخته شد")
            }
            Command::CreateRedstone {
                name_fa,
                name_en,
                id,
                ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    if name_en.trim().is_empty() {
                        id.clone()
                    } else {
                        name_en.clone()
                    }
                } else {
                    name_fa.clone()
                };
                format!("قطعهٔ ردستون «{name}» ساخته شد")
            }
            Command::SetRedstoneField { uuid, update } => {
                let name = project
                    .redstone(uuid)
                    .map(|r| r.display_name())
                    .unwrap_or_default();
                let field = match update {
                    RedstoneFieldUpdate::NameFa(_) => "اسم فارسی",
                    RedstoneFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    RedstoneFieldUpdate::Preset(_) => "نوع قطعه",
                    RedstoneFieldUpdate::Power(_) => "قدرت سیگنال",
                    RedstoneFieldUpdate::PulseTicks(_) => "مدت پالس",
                    RedstoneFieldUpdate::Threshold(_) => "آستانهٔ روشن‌شدن",
                    RedstoneFieldUpdate::SideStrength(_) => "سیگنال کنار مقایسه‌گر",
                    RedstoneFieldUpdate::ComparatorMode(_) => "حالت مقایسه‌گر",
                    RedstoneFieldUpdate::PistonMovable(_) => "جابه‌جایی با پیستون",
                    RedstoneFieldUpdate::BehaviorSentence(_) => "جملهٔ رفتار",
                };
                format!("{field} قطعهٔ ردستون «{name}» عوض شد")
            }
            Command::RestoreRedstoneState { redstone } => {
                format!("قطعهٔ ردستون «{}» برگشت", redstone.display_name())
            }
            Command::CreateProfession {
                name_fa,
                name_en,
                id,
                ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    if name_en.trim().is_empty() {
                        id.clone()
                    } else {
                        name_en.clone()
                    }
                } else {
                    name_fa.clone()
                };
                format!("شغل «{name}» ساخته شد")
            }
            Command::SetProfessionField { uuid, update } => {
                let name = project
                    .profession(uuid)
                    .map(|p| p.display_name())
                    .unwrap_or_default();
                let field = match update {
                    ProfessionFieldUpdate::NameFa(_) => "اسم فارسی",
                    ProfessionFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    ProfessionFieldUpdate::Kind(_) => "نوع شغل",
                    ProfessionFieldUpdate::WorkstationBlock(_) => "بلوک ایستگاه کار",
                    ProfessionFieldUpdate::WorkSound(_) => "صدای کار",
                    ProfessionFieldUpdate::TradeSetAmount(_) => "تعداد معامله‌های هر سطح",
                    ProfessionFieldUpdate::Trades(_) => "معامله‌ها",
                };
                format!("{field} شغل «{name}» عوض شد")
            }
            Command::RestoreProfessionState { profession } => {
                format!("شغل «{}» برگشت", profession.display_name())
            }
            Command::SetMachineField { uuid, update } => {
                let name = project
                    .machine(uuid)
                    .map(|m| m.display_name())
                    .unwrap_or_default();
                let field = match update {
                    MachineFieldUpdate::NameFa(_) => "اسم فارسی",
                    MachineFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    MachineFieldUpdate::Preset(_) => "نوع ماشین",
                    MachineFieldUpdate::SlotCount(_) => "تعداد خانه‌ها",
                    MachineFieldUpdate::InputSlot(_) => "خانهٔ ورودی",
                    MachineFieldUpdate::FuelSlot(_) => "خانهٔ سوخت",
                    MachineFieldUpdate::OutputSlot(_) => "خانهٔ خروجی",
                    MachineFieldUpdate::Processes(_) => "دستورهای پردازش",
                    MachineFieldUpdate::FuelItem(_) => "آیتم سوخت",
                    MachineFieldUpdate::FuelBurnTicks(_) => "مدت سوختن",
                    MachineFieldUpdate::RedstoneMode(_) => "حالت ردستون",
                    MachineFieldUpdate::Comparator(_) => "سیگنال مقایسه‌گر",
                    MachineFieldUpdate::Persistence(_) => "ذخیره‌سازی محتویات",
                    MachineFieldUpdate::GuiRef(_) => "صفحهٔ رابط",
                };
                format!("{field} ماشین «{name}» عوض شد")
            }
            Command::RestoreMachineState { machine } => {
                format!("ماشین «{}» برگشت", machine.display_name())
            }
            Command::CreateCrop {
                name_fa,
                name_en,
                id,
                ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    if name_en.trim().is_empty() {
                        id.clone()
                    } else {
                        name_en.clone()
                    }
                } else {
                    name_fa.clone()
                };
                format!("گیاه «{name}» ساخته شد")
            }
            Command::SetCropField { uuid, update } => {
                let name = project
                    .crop(uuid)
                    .map(|c| c.display_name())
                    .unwrap_or_default();
                let field = match update {
                    CropFieldUpdate::NameFa(_) => "اسم فارسی",
                    CropFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    CropFieldUpdate::Stages(_) => "تعداد مراحل رشد",
                    CropFieldUpdate::GrowthSpeed(_) => "سرعت رشد",
                    CropFieldUpdate::LightNeed(_) => "حداقل نور",
                    CropFieldUpdate::FarmlandRequired(_) => "نیاز به farmland",
                    CropFieldUpdate::FarmlandBlock(_) => "بلوک farmland",
                    CropFieldUpdate::Bonemeal(_) => "کود استخوانی",
                    CropFieldUpdate::BonemealStages(_) => "مرحله‌های کود استخوانی",
                    CropFieldUpdate::SeedItem(_) => "آیتم دانه",
                    CropFieldUpdate::LeafColor(_) => "رنگ برگ",
                    CropFieldUpdate::FruitColor(_) => "رنگ میوه",
                    CropFieldUpdate::Drops(_) => "جایزه‌های هر مرحله",
                };
                format!("{field} گیاه «{name}» عوض شد")
            }
            Command::RestoreCropState { crop } => {
                format!("گیاه «{}» برگشت", crop.display_name())
            }
            Command::CreateFluid {
                name_fa,
                name_en,
                id,
                ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    if name_en.trim().is_empty() {
                        id.clone()
                    } else {
                        name_en.clone()
                    }
                } else {
                    name_fa.clone()
                };
                format!("مایع «{name}» ساخته شد")
            }
            Command::SetFluidField { uuid, update } => {
                let name = project
                    .fluid(uuid)
                    .map(|f| f.display_name())
                    .unwrap_or_default();
                let field = match update {
                    FluidFieldUpdate::NameFa(_) => "اسم فارسی",
                    FluidFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    FluidFieldUpdate::Color(_) => "رنگ مایع",
                    FluidFieldUpdate::Viscosity(_) => "ویسکوزیته",
                    FluidFieldUpdate::Frames(_) => "تعداد فریم‌ها",
                    FluidFieldUpdate::FrameTicks(_) => "مدت هر فریم",
                    FluidFieldUpdate::BucketItem(_) => "آیتم سطل",
                    FluidFieldUpdate::BlockForm(_) => "حالت بلوک",
                };
                format!("{field} مایع «{name}» عوض شد")
            }
            Command::RestoreFluidState { fluid } => {
                format!("مایع «{}» برگشت", fluid.display_name())
            }
            Command::CreateCommand {
                name_fa,
                name_en,
                id,
                ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    if name_en.trim().is_empty() {
                        id.clone()
                    } else {
                        name_en.clone()
                    }
                } else {
                    name_fa.clone()
                };
                format!("دستور «{name}» ساخته شد")
            }
            Command::SetCommandField { uuid, update } => {
                let name = project
                    .command(uuid)
                    .map(|c| c.display_name())
                    .unwrap_or_default();
                let field = match update {
                    CommandFieldUpdate::NameFa(_) => "اسم فارسی",
                    CommandFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    CommandFieldUpdate::Literal(_) => "کلمهٔ دستور",
                    CommandFieldUpdate::Permission(_) => "سطح دسترسی",
                    CommandFieldUpdate::Branches(_) => "شاخه‌ها و آرگومان‌ها",
                };
                format!("{field} دستور «{name}» عوض شد")
            }
            Command::RestoreCommandState { command } => {
                format!("دستور «{}» برگشت", command.display_name())
            }
            Command::CreateAdvancement {
                name_fa,
                name_en,
                id,
                ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    if name_en.trim().is_empty() {
                        id.clone()
                    } else {
                        name_en.clone()
                    }
                } else {
                    name_fa.clone()
                };
                format!("دستاورد «{name}» ساخته شد")
            }
            Command::SetAdvancementField { uuid, update } => {
                let name = project
                    .advancement(uuid)
                    .map(|a| a.display_name())
                    .unwrap_or_default();
                let field = match update {
                    AdvancementFieldUpdate::NameFa(_) => "اسم فارسی",
                    AdvancementFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    AdvancementFieldUpdate::DescriptionFa(_) => "توضیح فارسی",
                    AdvancementFieldUpdate::DescriptionEn(_) => "توضیح انگلیسی",
                    AdvancementFieldUpdate::Icon(_) => "آیکون",
                    AdvancementFieldUpdate::Frame(_) => "نوع دستاورد",
                    AdvancementFieldUpdate::Parent(_) => "دستاورد والد",
                    AdvancementFieldUpdate::TriggerKind(_) => "نوع شرط",
                    AdvancementFieldUpdate::TriggerTarget(_) => "هدف شرط",
                    AdvancementFieldUpdate::RewardXp(_) => "تجربهٔ جایزه",
                    AdvancementFieldUpdate::RewardRecipes(_) => "دستورهای ساخت جایزه",
                };
                format!("{field} دستاورد «{name}» عوض شد")
            }
            Command::RestoreAdvancementState { advancement } => {
                format!("دستاورد «{}» برگشت", advancement.display_name())
            }
            Command::CreateDimension {
                name_fa,
                name_en,
                id,
            } => {
                let name = if name_fa.trim().is_empty() {
                    if name_en.trim().is_empty() {
                        id.clone()
                    } else {
                        name_en.clone()
                    }
                } else {
                    name_fa.clone()
                };
                format!("بعد «{name}» ساخته شد")
            }
            Command::SetDimensionField { uuid, update } => {
                let name = project
                    .dimension(uuid)
                    .map(|d| d.display_name())
                    .unwrap_or_default();
                let field = match update {
                    DimensionFieldUpdate::NameFa(_) => "اسم فارسی",
                    DimensionFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    DimensionFieldUpdate::HasSkylight(_) => "آسمان و نور خورشید",
                    DimensionFieldUpdate::HasCeiling(_) => "سقف",
                    DimensionFieldUpdate::HasFixedTime(_) => "زمان ثابت",
                    DimensionFieldUpdate::CoordinateScale(_) => "مقیاس مختصات",
                    DimensionFieldUpdate::MinY(_) => "کمترین ارتفاع",
                    DimensionFieldUpdate::Height(_) => "ارتفاع کل",
                    DimensionFieldUpdate::LogicalHeight(_) => "ارتفاع منطقی",
                    DimensionFieldUpdate::AmbientLight(_) => "نور محیطی",
                    DimensionFieldUpdate::SkyColor(_) => "رنگ آسمان",
                    DimensionFieldUpdate::FogColor(_) => "رنگ مه",
                    DimensionFieldUpdate::AmbientColor(_) => "رنگ نور محیطی",
                    DimensionFieldUpdate::Generator(_) => "نوع تولید زمین",
                    DimensionFieldUpdate::TopBlock(_) => "بلوک رویی",
                    DimensionFieldUpdate::PortalBlock(_) => "بلوک پورتال",
                };
                format!("{field} بعد «{name}» عوض شد")
            }
            Command::RestoreDimensionState { dimension } => {
                format!("بعد «{}» برگشت", dimension.display_name())
            }
            Command::CreateConfigKey {
                name_fa,
                name_en,
                key,
                ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    if name_en.trim().is_empty() {
                        key.clone()
                    } else {
                        name_en.clone()
                    }
                } else {
                    name_fa.clone()
                };
                format!("تنظیم «{name}» ساخته شد")
            }
            Command::SetConfigKeyField { uuid, update } => {
                let name = project
                    .config_key(uuid)
                    .map(|c| c.display_name())
                    .unwrap_or_default();
                let field = match update {
                    ConfigKeyFieldUpdate::Key(_) => "کلید انگلیسی",
                    ConfigKeyFieldUpdate::NameFa(_) => "اسم فارسی",
                    ConfigKeyFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    ConfigKeyFieldUpdate::CommentFa(_) => "توضیح فارسی",
                    ConfigKeyFieldUpdate::CommentEn(_) => "توضیح انگلیسی",
                    ConfigKeyFieldUpdate::ValueType(_) => "نوع مقدار",
                    ConfigKeyFieldUpdate::DefaultValue(_) => "مقدار پیش‌فرض",
                    ConfigKeyFieldUpdate::MinValue(_) => "کمترین مقدار",
                    ConfigKeyFieldUpdate::MaxValue(_) => "بیشترین مقدار",
                    ConfigKeyFieldUpdate::Side(_) => "سمت (مشترک یا بازیکن)",
                    ConfigKeyFieldUpdate::RequiresRestart(_) => "نیاز به ری‌استارت",
                };
                format!("{field} تنظیم «{name}» عوض شد")
            }
            Command::RestoreConfigKeyState { config_key } => {
                format!("تنظیم «{}» برگشت", config_key.display_name())
            }
            Command::CreateDirectJava { class_name, .. } => {
                format!("فایل جاوا «{class_name}.java» ساخته شد")
            }
            Command::WriteDirectJava { uuid, .. } => {
                let name = project
                    .direct_java(uuid)
                    .map(|f| f.display_name())
                    .unwrap_or_default();
                format!("فایل جاوا «{name}» ذخیره شد")
            }
            Command::RestoreDirectJavaState { direct_java } => {
                format!("فایل جاوا «{}» برگشت", direct_java.display_name())
            }
            Command::ImportDatapack { plan } => {
                format!("ورود آرشیو «{}» انجام شد", plan.file_name)
            }
            Command::RestoreImportState { .. } => "ورود آرشیو برگشت".to_string(),
            Command::CreateCreativeTab { id, .. } => format!("تب کریتیو «{id}» ساخته شد"),
            Command::SetCreativeTabField { uuid, update } => {
                let name = project
                    .creative_tab(uuid)
                    .map(|t| t.display_name())
                    .unwrap_or_default();
                let field = match update {
                    CreativeTabFieldUpdate::NameFa(_) => "اسم فارسی",
                    CreativeTabFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    CreativeTabFieldUpdate::Icon(_) => "آیکون",
                    CreativeTabFieldUpdate::Items(_) => "چیدمان آیتم‌ها",
                };
                format!("{field} تب «{name}» عوض شد")
            }
            Command::RestoreCreativeTabState { tab } => {
                format!("تب «{}» برگشت", tab.display_name())
            }
            Command::RetargetProject { pins } => {
                format!("هدف پروژه به ماینکرفت {} مهاجرت کرد", pins.minecraft)
            }
            Command::RestoreProjectTarget { pins } => {
                format!("هدف قبلی پروژه ({}) برگشت", pins.minecraft)
            }
            Command::RestoreProjectBackup { project } => {
                format!("نسخهٔ پشتیبان پروژهٔ «{}» برگشت", project.meta.name_fa)
            }
            Command::ApplyTemplate { template_id } => {
                format!("قالب «{}» اعمال شد", template_id)
            }
            Command::SetProjectMeta { update } => {
                let field = match update {
                    ProjectMetaUpdate::ModId(_) => "شناسهٔ مود",
                    ProjectMetaUpdate::NameFa(_) => "اسم فارسی مود",
                    ProjectMetaUpdate::NameEn(_) => "اسم انگلیسی مود",
                    ProjectMetaUpdate::DescriptionFa(_) => "توضیح فارسی مود",
                    ProjectMetaUpdate::DescriptionEn(_) => "توضیح انگلیسی مود",
                    ProjectMetaUpdate::Version(_) => "نسخهٔ مود",
                    ProjectMetaUpdate::Authors(_) => "سازنده‌های مود",
                    ProjectMetaUpdate::License(_) => "مجوز مود",
                };
                format!("{field} عوض شد")
            }
            Command::SetLangEntry { key, .. } => format!("متن «{key}» ذخیره شد"),
            Command::RenameRegistryId { uuid, new_id } => {
                let old = project
                    .nodes
                    .get(uuid)
                    .map(|n| n.registry_id().to_string())
                    .unwrap_or_default();
                format!("شناسهٔ «{old}» شد «{new_id}»")
            }
            Command::AttachFood { item_uuid, .. } => {
                let name = project
                    .item(item_uuid)
                    .map(|i| i.display_name())
                    .unwrap_or_default();
                format!("آیتم «{name}» غذا شد")
            }
            Command::SetFoodField { uuid, update } => {
                let name = project
                    .food_profile(uuid)
                    .and_then(|f| project.item(&f.item_uuid))
                    .map(|i| i.display_name())
                    .unwrap_or_default();
                let field = match update {
                    FoodFieldUpdate::Hunger(_) => "گرسنگی",
                    FoodFieldUpdate::Saturation(_) => "سیری",
                    FoodFieldUpdate::EatTicks(_) => "مدت خوردن",
                    FoodFieldUpdate::AlwaysEdible(_) => "همیشه قابل خوردن",
                    FoodFieldUpdate::Effects(_) => "افکت‌ها",
                    FoodFieldUpdate::ContainerReturn(_) => "ظرف باقی‌مانده",
                    FoodFieldUpdate::Animation(_) => "حرکت خوردن",
                    FoodFieldUpdate::Sound(_) => "صدای خوردن",
                    FoodFieldUpdate::ConsumeParticles(_) => "ذره‌های خوردن",
                };
                format!("{field} غذای «{name}» عوض شد")
            }
            Command::RestoreFoodState { food } => {
                let name = project
                    .food_profile(&food.uuid)
                    .and_then(|f| project.item(&f.item_uuid))
                    .map(|i| i.display_name())
                    .unwrap_or_default();
                format!("غذای «{name}» برگشت")
            }
            Command::AttachTool { item_uuid, kind } => {
                let name = project
                    .item(item_uuid)
                    .map(|i| i.display_name())
                    .unwrap_or_default();
                format!("آیتم «{name}» شد {}", kind.label_fa())
            }
            Command::SetToolField { uuid, update } => {
                let name = project
                    .tool_profile(uuid)
                    .and_then(|t| project.item(&t.item_uuid))
                    .map(|i| i.display_name())
                    .unwrap_or_default();
                let field = match update {
                    ToolFieldUpdate::Kind(_) => "نوع ابزار",
                    ToolFieldUpdate::Tier(_) => "جنس ابزار",
                    ToolFieldUpdate::MiningSpeed(_) => "سرعت کنده‌کاری",
                    ToolFieldUpdate::Durability(_) => "دوام",
                    ToolFieldUpdate::Enchantability(_) => "شانس جادویی",
                    ToolFieldUpdate::AttackDamage(_) => "آسیب",
                    ToolFieldUpdate::AttackSpeed(_) => "سرعت حمله",
                    ToolFieldUpdate::RepairIngredient(_) => "آیتم تعمیر",
                };
                format!("{field} ابزار «{name}» عوض شد")
            }
            Command::RestoreToolState { tool } => {
                let name = project
                    .tool_profile(&tool.uuid)
                    .and_then(|t| project.item(&t.item_uuid))
                    .map(|i| i.display_name())
                    .unwrap_or_default();
                format!("ابزار «{name}» برگشت")
            }
            Command::CreateArmorSet {
                name_fa, name_en, ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    name_en
                } else {
                    name_fa
                };
                format!("زرهٔ کامل «{name}» ساخته شد")
            }
            Command::SetArmorField { uuid, update } => {
                let name = project
                    .armor_set(uuid)
                    .map(|a| a.display_name())
                    .unwrap_or_default();
                let field = match update {
                    ArmorFieldUpdate::NameFa(_) => "اسم فارسی",
                    ArmorFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    ArmorFieldUpdate::Defense(_) => "دفاع چهار تکه",
                    ArmorFieldUpdate::Toughness(_) => "سختی زره",
                    ArmorFieldUpdate::KnockbackResistance(_) => "مقاومت به پرت شدن",
                    ArmorFieldUpdate::EquipSound(_) => "صدای پوشیدن",
                    ArmorFieldUpdate::Textures(_) => "بافت تکه‌ها",
                    ArmorFieldUpdate::Layer1(_) => "بافت لایهٔ یک",
                    ArmorFieldUpdate::Layer2(_) => "بافت لایهٔ دو",
                    ArmorFieldUpdate::TrimNote(_) => "یادداشت تزئین",
                    ArmorFieldUpdate::CreativeTab(_) => "تب خلاقیت",
                };
                format!("{field} زرهٔ «{name}» عوض شد")
            }
            Command::RestoreArmorState { armor } => {
                format!("زرهٔ «{}» برگشت", armor.display_name())
            }
            Command::CreateModel {
                name_fa, name_en, ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    name_en
                } else {
                    name_fa
                };
                format!("مدل «{name}» ساخته شد")
            }
            Command::ImportBbModel {
                name_fa,
                name_en,
                id,
                ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    if name_en.trim().is_empty() {
                        id.clone()
                    } else {
                        name_en.clone()
                    }
                } else {
                    name_fa.clone()
                };
                format!("مدل «{name}» از .bbmodel وارد شد")
            }
            Command::AddModelElement { model_uuid, .. } => {
                let name = project
                    .model_node(model_uuid)
                    .map(|m| m.name_fa.clone())
                    .unwrap_or_default();
                format!("جعبهٔ تازه به مدل «{name}» اضافه شد")
            }
            Command::SetElementUv {
                model_uuid, face, ..
            } => {
                let name = project
                    .model_node(model_uuid)
                    .map(|m| m.name_fa.clone())
                    .unwrap_or_default();
                format!("UV ضلع {face} مدل «{name}» عوض شد")
            }
            Command::SetModelField { uuid, update } => {
                let name = project
                    .model_node(uuid)
                    .map(|m| m.name_fa.clone())
                    .unwrap_or_default();
                let field = match update {
                    ModelFieldUpdate::Parent(_) => "والد",
                    ModelFieldUpdate::TextureRef(_) => "بافت",
                    ModelFieldUpdate::Display { .. } => "نمایش",
                    ModelFieldUpdate::SetElement { .. } => "جعبه",
                    ModelFieldUpdate::RemoveElement { .. } => "حذف جعبه",
                    ModelFieldUpdate::Bones(_) => "استخوان‌ها",
                    ModelFieldUpdate::Resolution(_) => "اندازهٔ بافت",
                };
                format!("{field} مدل «{name}» عوض شد")
            }
            Command::RestoreModelState { model } => {
                format!("مدل «{}» برگشت", model.name_fa)
            }
            Command::AddAnimationClip {
                model_uuid, name, ..
            } => {
                let model = project
                    .model_node(model_uuid)
                    .map(|m| m.name_fa.clone())
                    .unwrap_or_default();
                format!("انیمیشن «{name}» به مدل «{model}» اضافه شد")
            }
            Command::AddKeyframe {
                model_uuid,
                clip,
                bone,
                ..
            } => {
                let model = project
                    .model_node(model_uuid)
                    .map(|m| m.name_fa.clone())
                    .unwrap_or_default();
                format!("کی‌فریم تازه به «{bone}» در انیمیشن «{clip}» مدل «{model}» اضافه شد")
            }
            Command::MoveKeyframe {
                model_uuid,
                clip,
                bone,
                ..
            } => {
                let model = project
                    .model_node(model_uuid)
                    .map(|m| m.name_fa.clone())
                    .unwrap_or_default();
                format!("کی‌فریم «{bone}» در انیمیشن «{clip}» مدل «{model}» جابه‌جا شد")
            }
            Command::RemoveKeyframe {
                model_uuid,
                clip,
                bone,
                ..
            } => {
                let model = project
                    .model_node(model_uuid)
                    .map(|m| m.name_fa.clone())
                    .unwrap_or_default();
                format!("کی‌فریم «{bone}» از انیمیشن «{clip}» مدل «{model}» حذف شد")
            }
            Command::CreateLootTable {
                name_fa, name_en, ..
            } => {
                let name = if name_fa.trim().is_empty() {
                    name_en
                } else {
                    name_fa
                };
                format!("جدول لوت «{name}» ساخته شد")
            }
            Command::AddLootEntry {
                table_uuid, item, ..
            } => {
                let name = project
                    .loot_table(table_uuid)
                    .map(|t| t.name_fa.clone())
                    .unwrap_or_default();
                format!("ورودی «{item}» به جدول لوت «{name}» اضافه شد")
            }
            Command::SetLootField { uuid, update } => {
                let name = project
                    .loot_table(uuid)
                    .map(|t| t.name_fa.clone())
                    .unwrap_or_default();
                let field = match update {
                    LootFieldUpdate::NameFa(_) => "اسم فارسی",
                    LootFieldUpdate::NameEn(_) => "اسم انگلیسی",
                    LootFieldUpdate::Context(_) => "نوع لوت",
                    LootFieldUpdate::Pools(_) => "استخرها و ورودی‌ها",
                };
                format!("{field} جدول لوت «{name}» عوض شد")
            }
            Command::SetLootRawJson { uuid, .. } => {
                let name = project
                    .loot_table(uuid)
                    .map(|t| t.name_fa.clone())
                    .unwrap_or_default();
                format!("JSON جدول لوت «{name}» اعمال شد")
            }
            Command::RestoreLootState { table } => {
                format!("جدول لوت «{}» برگشت", table.name_fa)
            }
            Command::CreateTagSet { id, .. } => format!("تگ «{id}» ساخته شد"),
            Command::ToggleTagMember { uuid, member } => {
                let id = project
                    .tag_set(uuid)
                    .map(|t| t.id.clone())
                    .unwrap_or_default();
                format!("عضو «{member}» تگ «{id}» عوض شد")
            }
            Command::SetTagField { uuid, update } => {
                let id = project
                    .tag_set(uuid)
                    .map(|t| t.id.clone())
                    .unwrap_or_default();
                let field = match update {
                    TagFieldUpdate::Registry(_) => "نوع تگ",
                    TagFieldUpdate::Members(_) => "اعضای تگ",
                    TagFieldUpdate::Replace(_) => "حالت جایگزینی",
                };
                format!("{field} تگ «{id}» عوض شد")
            }
            Command::RestoreTagState { tag } => format!("تگ «{}» برگشت", tag.id),
            Command::DeleteNode { uuid } => {
                let name = project
                    .nodes
                    .get(uuid)
                    .map(|n| n.display_name())
                    .unwrap_or_default();
                format!("«{name}» حذف شد")
            }
            Command::RestoreNode { node } => format!("«{}» برگشت", node.display_name()),
        }
    }
}

impl crate::ir::ItemNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}

impl crate::ir::BlockNode {
    pub fn display_name(&self) -> String {
        if self.name_fa.trim().is_empty() {
            self.name_en.clone()
        } else {
            self.name_fa.clone()
        }
    }
}
