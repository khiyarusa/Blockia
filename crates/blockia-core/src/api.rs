//! Shared Tauri/devserver request/response DTOs. TypeScript bindings are
//! generated from these Rust types (ts-rs); the UI never hand-duplicates them.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::bus::{ApplyOutcome, BusError, TransactionLabels};
use crate::command::{Actor, Command};
use crate::ir::ModProject;
use crate::spawn::SpawnPreview;
use crate::validate::ValidationReport;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItem {
    pub id: String,
    pub seq: u64,
    pub label_fa: String,
    pub label_en: String,
    pub actor: Actor,
    pub actor_label_fa: String,
    pub actor_icon: String,
    pub step_count: usize,
    pub created_nodes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct AgentView {
    pub available: bool,
    pub key_present: bool,
    pub keyring_ok: bool,
    pub running: bool,
    pub session_cost_cents: f64,
    pub cost_cap_cents: f64,
    pub model: String,
    pub endpoint_host: String,
    pub checklist: Vec<AgentChecklistItem>,
    pub cursor: Option<AgentCursor>,
    pub message: String,
    pub last_error: Option<String>,
    pub tool_log: Vec<AgentToolLog>,
    pub pending_proposal: Option<AgentProposal>,
    #[serde(default)]
    pub fix_loop: AgentFixLoopView,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentFixLoopView {
    pub active: bool,
    pub iteration: usize,
    pub max_iterations: usize,
    pub spend_cents: f64,
    pub max_spend_cents: f64,
    pub phase: String,
    pub phase_label_fa: String,
    pub stop_reason: String,
    pub success: bool,
    pub summary_fa: String,
    pub last_log_lines: Vec<String>,
}

impl Default for AgentFixLoopView {
    fn default() -> Self {
        Self {
            active: false,
            iteration: 0,
            max_iterations: 3,
            spend_cents: 0.0,
            max_spend_cents: 60.0,
            phase: "idle".to_string(),
            phase_label_fa: "آماده برای ساخت، تست سرور و رفع خطا".to_string(),
            stop_reason: String::new(),
            success: false,
            summary_fa: String::new(),
            last_log_lines: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct AgentToolLog {
    pub tool: String,
    pub label_fa: String,
    pub ok: bool,
    pub detail_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct AgentProposal {
    pub action: String,
    pub summary_fa: String,
    pub label_fa: String,
    pub build: bool,
    pub commands: Vec<Command>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct AgentChecklistItem {
    pub id: String,
    pub label_fa: String,
    pub done: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentCursor {
    pub x: f64,
    pub y: f64,
    pub visible: bool,
    pub label_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExportView {
    pub loader_target: String,
    pub last_export_dir: Option<String>,
    pub files_changed: usize,
    pub files_same: usize,
    pub summary_fa: String,
    pub jar_path: Option<String>,
    pub build_status: String,
    pub build_message_fa: String,
    pub log_tail: Vec<String>,
    pub pending_diff: Vec<ExportDiffItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ExportDiffItem {
    pub path: String,
    pub status_fa: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct BootView {
    pub state: String,
    pub message_fa: String,
    pub done_seen: bool,
    pub mod_loaded: bool,
    pub registries_ok: bool,
    pub recipe_ok: bool,
    pub components_ok: bool,
    pub mobs_ok: bool,
    pub worldgen_ok: bool,
    pub enchantments_ok: bool,
    pub effects_ok: bool,
    pub sounds_ok: bool,
    pub guis_ok: bool,
    pub machines_ok: bool,
    pub redstones_ok: bool,
    pub professions_ok: bool,
    pub crops_ok: bool,
    pub fluids_ok: bool,
    pub commands_ok: bool,
    pub advancements_ok: bool,
    pub dimensions_ok: bool,
    pub config_ok: bool,
    pub clean_shutdown: bool,
    pub log_lines: Vec<String>,
    pub log_path: Option<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct LangRow {
    pub key: String,
    pub fa: String,
    pub en: String,
    pub missing_fa: bool,
    pub missing_en: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default, TS)]
#[serde(rename_all = "camelCase")]
pub struct LangReport {
    pub entries: Vec<LangRow>,
    pub missing_fa: Vec<String>,
    pub missing_en: Vec<String>,
    pub complete: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImportAnalyzeRequest {
    pub file_name: String,
    pub data_base64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImportAnalyzeResponse {
    pub ok: bool,
    pub message_fa: String,
    pub report: crate::import::ImportReport,
    pub snapshot: Snapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiagnoseJavaRequest {
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiagnoseJavaResponse {
    pub ok: bool,
    pub diagnostics: Vec<crate::direct_java::JavaDiagnostic>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LangPreviewRequest {
    pub word: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LangPreviewResponse {
    pub fa_plural: String,
    pub fa_count: String,
    pub en_plural: String,
    pub en_count: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct StandaloneFile {
    pub path: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct StandaloneWarning {
    pub code: String,
    pub subject: String,
    pub message_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct StandaloneCapability {
    pub id: String,
    pub label_fa: String,
    pub supported: bool,
    pub detail_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct StandaloneBootView {
    pub state: String,
    pub message_fa: String,
    pub done_seen: bool,
    pub datapack_enabled: bool,
    pub reloaded: bool,
    pub advancements_loaded: bool,
    pub enchantments_ok: bool,
    pub features_ok: bool,
    pub dimensions_ok: bool,
    pub clean_log: bool,
    pub clean_shutdown: bool,
    pub pack_zip_name: String,
    pub log_lines: Vec<String>,
    pub log_path: Option<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct StandaloneView {
    pub datapack_format: i64,
    pub resourcepack_format: i64,
    pub datapack_files: Vec<StandaloneFile>,
    pub resourcepack_files: Vec<StandaloneFile>,
    pub datapack_zip_name: String,
    pub resourcepack_zip_name: String,
    pub warnings: Vec<StandaloneWarning>,
    pub capabilities: Vec<StandaloneCapability>,
    pub summary_fa: String,
    pub provenance_fa: String,
    pub last_dir: Option<String>,
    pub last_message_fa: String,
    pub last_ok: bool,
    pub boot: StandaloneBootView,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct StandaloneExportRequest {
    pub dir: Option<String>,
    pub confirm_overwrite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct StandaloneBootRequest {
    pub timeout_secs: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchRequest {
    pub query: String,
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub uuid: String,
    pub kind: String,
    pub kind_fa: String,
    pub id: String,
    pub name_fa: String,
    pub name_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    pub took_ms: f64,
    pub results: Vec<SearchHit>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub project: ModProject,
    pub revision: u64,
    pub validation: ValidationReport,
    pub history: Vec<HistoryItem>,
    pub redo: Vec<HistoryItem>,
    pub can_undo: bool,
    pub can_redo: bool,
    pub target: String,
    /// Loader target interface + per-kind capability matrix (stage 46).
    pub target_matrix: crate::target::TargetMatrix,
    /// Stage 48 migration wizard plan (old pins -> current pins + breaking changes).
    pub migration_plan: crate::migration::MigrationPlan,
    /// Stage 49 publish flow view (metadata/changelog/payload/token presence only).
    pub publish: crate::publish::PublishView,
    /// Stage 50 sharing inclusion preview + original template gallery.
    pub share: crate::share::ShareView,
    /// Stage 55 last crash/log analysis (sanitized bundle preview).
    #[serde(default)]
    pub crash_analysis: Option<crate::crash::CrashAnalysis>,
    /// Stage 56 client playtest preflight report and isolated world evidence.
    #[serde(default)]
    pub playtest: Option<crate::playtest::PlaytestReport>,
    /// Stage 56 contextual note about next playtest step.
    #[serde(default)]
    pub playtest_note_fa: String,
    pub app_name: String,
    pub agent: AgentView,
    pub export: ExportView,
    pub boot: BootView,
    /// UI navigation hint set by the Rust agent tools (open_screen/focus).
    pub focus: Option<FocusHint>,
    /// Derived effective tags per block uuid (Rust-computed, view only in UI).
    pub block_tags: std::collections::BTreeMap<String, Vec<String>>,
    /// Derived pinned-schema loot JSON per loot table uuid (view only in UI).
    pub loot_json: std::collections::BTreeMap<String, String>,
    /// Derived tag/datapack files (path -> JSON text) for view only in UI.
    pub tag_files: std::collections::BTreeMap<String, String>,
    /// Derived fa/en language table and explicit missing translation list.
    pub lang_report: LangReport,
    /// Derived spawn preview table with relative weight chances (view only).
    pub spawn_preview: SpawnPreview,
    /// Derived pinned-schema biome JSON per biome uuid (view only in UI).
    pub biome_json: std::collections::BTreeMap<String, String>,
    /// Derived feature configured/placed JSON per feature uuid (view only).
    pub feature_json: std::collections::BTreeMap<String, String>,
    /// Derived structure JSON files summary per structure uuid (view only).
    pub structure_json: std::collections::BTreeMap<String, String>,
    /// Derived enchantment JSON per enchantment uuid (view only).
    pub enchant_json: std::collections::BTreeMap<String, String>,
    /// Derived linear cost curve points per enchantment uuid (graph view).
    pub enchant_curves: std::collections::BTreeMap<String, Vec<crate::enchant::EnchantCostPoint>>,
    /// Derived particle frame previews and timing per particle uuid (view only).
    pub particle_preview: std::collections::BTreeMap<String, crate::particle::ParticlePreview>,
    /// Derived sound waveform/trim/disc/wiring preview per sound uuid (view only).
    pub sound_preview: std::collections::BTreeMap<String, crate::sound::SoundPreview>,
    /// Derived GUI layout/background/slot preview per gui_screen uuid (view only).
    pub gui_preview: std::collections::BTreeMap<String, crate::gui::GuiPreview>,
    /// Derived machine slot/process/texture preview per machine uuid (view only).
    pub machine_preview: std::collections::BTreeMap<String, crate::machine::MachinePreview>,
    /// Derived redstone wiring/comparator/texture preview per redstone uuid (view only).
    pub redstone_preview: std::collections::BTreeMap<String, crate::redstone::RedstonePreview>,
    /// Derived profession workstation/trade table preview per profession uuid.
    pub profession_preview:
        std::collections::BTreeMap<String, crate::profession::ProfessionPreview>,
    /// Derived crop stage textures/blockstate/loot preview per crop uuid (view only).
    pub crop_preview: std::collections::BTreeMap<String, crate::crop::CropPreview>,
    /// Derived fluid animation frames/bucket/limits preview per fluid uuid (view only).
    pub fluid_preview: std::collections::BTreeMap<String, crate::fluid::FluidPreview>,
    /// Derived command completion tree/limits preview per command uuid (view only).
    pub command_preview: std::collections::BTreeMap<String, crate::command_tree::CommandPreview>,
    /// Derived advancement trigger/tree/JSON preview per advancement uuid (view only).
    pub advancement_preview:
        std::collections::BTreeMap<String, crate::advancement::AdvancementPreview>,
    /// Derived dimension type/portal/JSON preview per dimension uuid (view only).
    pub dimension_preview: std::collections::BTreeMap<String, crate::dimension::DimensionPreview>,
    /// Derived config key/type/range/screen preview per config key uuid (view only).
    pub config_preview: std::collections::BTreeMap<String, crate::config::ConfigPreview>,
    /// Derived direct-Java boundary/diagnostics preview per file uuid (view only).
    pub direct_java_preview:
        std::collections::BTreeMap<String, crate::direct_java::DirectJavaPreview>,
    #[serde(default)]
    pub import_report: Option<crate::import::ImportReport>,
    #[serde(default)]
    pub standalone: StandaloneView,
    pub last_error: Option<BusError>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FocusHint {
    pub screen: Option<String>,
    pub node_uuid: Option<String>,
    pub camera: Option<String>,
    pub cursor: Option<AgentCursor>,
    pub nonce: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CommandRequest {
    pub command: Command,
    pub actor: Option<Actor>,
    pub labels: Option<TransactionLabels>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TransactionRequest {
    pub commands: Vec<Command>,
    pub actor: Option<Actor>,
    pub labels: Option<TransactionLabels>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ActionResponse {
    pub ok: bool,
    pub outcome: Option<ApplyOutcome>,
    pub error: Option<BusError>,
    pub snapshot: Snapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SuggestIdRequest {
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SuggestIdResponse {
    pub suggestion: String,
    pub reason_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GenerateTextureRequest {
    pub uuid: String,
    pub generator: String,
    pub seed: u64,
    pub palette: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "camelCase")]
pub struct MigrationApplyRequest {
    #[serde(default)]
    pub backup: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MigrationResponse {
    pub ok: bool,
    pub message_fa: String,
    pub plan: crate::migration::MigrationPlan,
    pub backup_path: Option<String>,
    pub snapshot: Snapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ExportRequest {
    pub dir: Option<String>,
    pub build: bool,
    pub confirm_overwrite: bool,
    #[serde(default)]
    pub loader: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ExportResponse {
    pub ok: bool,
    pub message_fa: String,
    pub snapshot: Snapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentRunRequest {
    pub prompt: String,
    pub cost_cap_cents: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentRunResponse {
    pub ok: bool,
    pub message_fa: String,
    pub snapshot: Snapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentFixLoopRequest {
    pub prompt: Option<String>,
    pub max_iterations: Option<usize>,
    pub max_spend_cents: Option<f64>,
    pub export_dir: Option<String>,
    pub timeout_secs: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentFixLoopResponse {
    pub ok: bool,
    pub message_fa: String,
    pub snapshot: Snapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentKeyRequest {
    pub api_key: String,
    pub model: String,
    pub base_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentKeyResponse {
    pub ok: bool,
    pub message_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct BootRunRequest {
    pub dir: Option<String>,
    pub jar: Option<String>,
    pub timeout_secs: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SimpleResponse {
    pub ok: bool,
    pub message_fa: String,
    pub snapshot: Snapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ExportPreview {
    pub summary_fa: String,
    pub files: Vec<ExportDiffItem>,
    pub jar_available: bool,
    pub jar_path: Option<String>,
}

/// Request shared by the Rust dev server; typed helpers keep serde local.
pub fn _assert_ts(_: Option<(&Command, &ActionResponse, &Snapshot)>) {}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LootSimRequest {
    pub uuid: String,
    pub seed: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LootSimEntry {
    pub item: String,
    pub weight: u32,
    pub chance_percent: f32,
    pub min: u32,
    pub max: u32,
    pub fortune_bonus: bool,
    pub silk_touch: bool,
    pub killed_by_player: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LootDrop {
    pub item: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LootSimResponse {
    pub ok: bool,
    pub message_fa: String,
    pub total_weight: u32,
    pub entries: Vec<LootSimEntry>,
    pub sample: Vec<LootDrop>,
}
