//! Command Bus: the only write path into the IR. Transactions are atomic,
//! every step records its inverse patch, and history/undo/redo live in Rust.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::command::{
    Actor, AdvancementFieldUpdate, ArmorFieldUpdate, BiomeFieldUpdate, BlockFieldUpdate, Command,
    CommandFieldUpdate, ConfigKeyFieldUpdate, CreativeTabFieldUpdate, CropFieldUpdate,
    DimensionFieldUpdate, EffectFieldUpdate, EnchantFieldUpdate, FeatureFieldUpdate,
    FluidFieldUpdate, FoodFieldUpdate, GuiFieldUpdate, ItemFieldUpdate, LootFieldUpdate,
    MachineFieldUpdate, MobFieldUpdate, ModelFieldUpdate, ParticleFieldUpdate, PixelPatch,
    ProfessionFieldUpdate, ProjectMetaUpdate, RedstoneFieldUpdate, SoundFieldUpdate,
    StructureFieldUpdate, TagFieldUpdate, ToolFieldUpdate,
};
use crate::ir::{
    AdvancementNode, ArmorSetNode, BiomeFeature, BiomeNode, BiomeSpawnEntry, BlockNode, BlockShape,
    BlockTool, CommandNode, ConfigKeyNode, CreativeTabNode, CropNode, DimensionNode,
    DirectJavaNode, EffectNode, EnchantSlot, EnchantmentNode, FeatureNode, FluidNode, FoodEffect,
    FoodProfileNode, GuiScreenNode, ItemNode, LangEntryNode, LootContext, LootEntry, LootPool,
    LootTableNode, MachineNode, MobBehavior, MobNode, MobSpawn, ModProject, ModelElement,
    ModelNode, Node, ParticleNode, Rarity, RecipeNode, RecipeType, SoundCategory, SoundNode,
    SpawnGroup, StructureBlock, StructureNode, TagRegistry, TagSetNode, TextureNode,
    ToolProfileNode, ToolTier, canonical_json, registry_path, validate_registry_id,
};
use crate::validate::{
    effect_path, referrers_of, valid_armor_equip_sound, valid_food_sound, valid_hex_color,
    validate_container_return, validate_project, validate_tool_repair,
};
use ts_rs::TS;

#[derive(Debug, Clone, Error, Serialize, Deserialize, PartialEq, TS)]
#[error("{message_fa}")]
#[serde(rename_all = "camelCase")]
pub struct BusError {
    pub code: String,
    pub message_fa: String,
    pub field: Option<String>,
    pub node_uuid: Option<String>,
    pub detail: String,
}

impl BusError {
    fn requires(
        message_fa: impl Into<String>,
        field: Option<&str>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            code: "requires".to_string(),
            message_fa: message_fa.into(),
            field: field.map(str::to_string),
            node_uuid: None,
            detail: detail.into(),
        }
    }

    fn ensures(
        message_fa: impl Into<String>,
        field: Option<&str>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            code: "ensures".to_string(),
            message_fa: message_fa.into(),
            field: field.map(str::to_string),
            node_uuid: None,
            detail: detail.into(),
        }
    }

    fn with_node(mut self, uuid: &str) -> Self {
        self.node_uuid = Some(uuid.to_string());
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct AppliedStep {
    pub command: Command,
    pub inverse: Command,
    pub label_fa: String,
    pub label_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct TransactionRecord {
    pub id: String,
    pub seq: u64,
    pub label_fa: String,
    pub label_en: String,
    pub actor: Actor,
    pub steps: Vec<AppliedStep>,
    pub created_nodes: Vec<String>,
    /// Exact commands to replay on redo (captured from inverse-of-inverse), so
    /// Create* commands keep the same UUID on redo.
    #[serde(default)]
    pub redo_commands: Vec<Command>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct AuditEntry {
    pub seq: u64,
    pub action: String,
    pub transaction_id: Option<String>,
    pub actor: Actor,
    pub label_fa: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ApplyOutcome {
    pub transaction_id: String,
    pub revision: u64,
    pub label_fa: String,
    pub label_en: String,
    pub created_nodes: Vec<String>,
    pub step_count: usize,
    /// Reverse-ordered inverse commands for this transaction, ready to pass
    /// back into `apply_transaction` to roll the change back. Kept out of
    /// serialized wire/TS shapes since undo normally lives on the bus.
    #[serde(skip)]
    #[ts(skip)]
    pub inverse_steps: Vec<Command>,
}

impl ApplyOutcome {
    pub fn inverse_steps(&self) -> Vec<Command> {
        self.inverse_steps.clone()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default, TS)]
#[serde(rename_all = "camelCase")]
pub struct TransactionLabels {
    pub label_fa: Option<String>,
    pub label_en: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CommandBus {
    project: ModProject,
    applied: Vec<TransactionRecord>,
    redo_stack: Vec<TransactionRecord>,
    audit: Vec<AuditEntry>,
    next_seq: u64,
    revision: u64,
}

impl CommandBus {
    pub fn new(project: ModProject) -> Self {
        Self {
            project,
            applied: Vec::new(),
            redo_stack: Vec::new(),
            audit: Vec::new(),
            next_seq: 1,
            revision: 0,
        }
    }

    pub fn project(&self) -> &ModProject {
        &self.project
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn history(&self) -> &[TransactionRecord] {
        &self.applied
    }

    pub fn redo_stack(&self) -> &[TransactionRecord] {
        &self.redo_stack
    }

    pub fn audit(&self) -> &[AuditEntry] {
        &self.audit
    }

    pub fn can_undo(&self) -> bool {
        !self.applied.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn restore_history(
        &mut self,
        history: Vec<TransactionRecord>,
        redo: Vec<TransactionRecord>,
    ) {
        let max_seq = history
            .iter()
            .chain(redo.iter())
            .map(|r| r.seq)
            .max()
            .unwrap_or(0);
        self.applied = history;
        self.redo_stack = redo;
        self.next_seq = max_seq + 1;
    }

    /// Apply one command as a single-command transaction.
    pub fn apply(&mut self, command: Command, actor: Actor) -> Result<ApplyOutcome, BusError> {
        self.apply_transaction(vec![command], actor, TransactionLabels::default())
    }

    /// Apply a group of commands all-or-nothing as one undoable transaction.
    pub fn apply_transaction(
        &mut self,
        commands: Vec<Command>,
        actor: Actor,
        labels: TransactionLabels,
    ) -> Result<ApplyOutcome, BusError> {
        if commands.is_empty() {
            return Err(BusError::requires(
                "هیچ کاری برای انجام دادن نیست.",
                None,
                "empty transaction",
            ));
        }
        let before_uuids: HashSet<String> = self.project.nodes.keys().cloned().collect();
        let structural_check = commands.iter().any(needs_structural_validation);
        let mut working = self.project.clone();
        let mut steps = Vec::with_capacity(commands.len());
        for command in commands {
            let step = apply_step(&mut working, command)?;
            steps.push(step);
        }

        // Project-level contract: validation must never find structural errors
        // on a state that left the bus through a successful transaction. Most
        // field commands cannot alter pixels/grid, so skip the full re-scan for
        // them to stay inside the docs/10 single-command budget on 500-object
        // projects; pixel/grid/restore commands still validate every time.
        if structural_check {
            let report = validate_project(&working);
            let structural: Vec<String> = report
                .errors
                .iter()
                .filter(|e| e.field == "pixels" || e.field == "grid")
                .map(|e| format!("{}: {}", e.path, e.field))
                .collect();
            if !structural.is_empty() && validate_project(&self.project).errors.is_empty() {
                return Err(BusError::ensures(
                    "یه چیزی توی پروژه به‌هم ریخته؛ تغییر برنگشت.",
                    None,
                    structural.join("; "),
                ));
            }
        }

        let created_nodes: Vec<String> = working
            .nodes
            .keys()
            .filter(|u| !before_uuids.contains(*u))
            .cloned()
            .collect();
        let single_label_fa = steps
            .first()
            .map(|s| s.label_fa.clone())
            .unwrap_or_else(|| "تغییر".to_string());
        let label_fa = labels.label_fa.unwrap_or_else(|| {
            if steps.len() == 1 {
                single_label_fa
            } else {
                format!("{} کار با هم انجام شد", steps.len())
            }
        });
        let label_en = labels.label_en.unwrap_or_else(|| {
            if steps.len() == 1 {
                steps[0].label_en.clone()
            } else {
                format!("{} commands", steps.len())
            }
        });

        let seq = self.next_seq;
        self.next_seq += 1;
        let inverse_steps: Vec<Command> = steps
            .iter()
            .rev()
            .map(|step| step.inverse.clone())
            .collect();
        let record = TransactionRecord {
            id: format!("tx-{seq}"),
            seq,
            label_fa: label_fa.clone(),
            label_en: label_en.clone(),
            actor,
            steps,
            created_nodes: created_nodes.clone(),
            redo_commands: Vec::new(),
        };
        if !self.redo_stack.is_empty() {
            let cleared = self.redo_stack.len();
            self.redo_stack.clear();
            self.audit.push(AuditEntry {
                seq,
                action: "redo_cleared".to_string(),
                transaction_id: Some(record.id.clone()),
                actor,
                label_fa: "شاخهٔ دوباره‌کاری پاک شد".to_string(),
                detail: format!("{cleared} redo transactions cleared"),
            });
        }
        self.project = working;
        self.applied.push(record.clone());
        if self.applied.len() > 500 {
            self.applied.remove(0);
        }
        self.audit.push(AuditEntry {
            seq,
            action: "applied".to_string(),
            transaction_id: Some(record.id.clone()),
            actor,
            label_fa: record.label_fa.clone(),
            detail: format!("{} steps", record.steps.len()),
        });
        self.revision += 1;

        Ok(ApplyOutcome {
            transaction_id: record.id,
            revision: self.revision,
            label_fa,
            label_en,
            created_nodes,
            step_count: record.steps.len(),
            inverse_steps,
        })
    }

    pub fn undo(&mut self) -> Result<Option<TransactionRecord>, BusError> {
        let Some(record) = self.applied.pop() else {
            return Ok(None);
        };
        let mut working = self.project.clone();
        let mut redo_commands = Vec::with_capacity(record.steps.len());
        for step in record.steps.iter().rev() {
            match apply_step(&mut working, step.inverse.clone()) {
                Ok(applied) => redo_commands.push(applied.inverse),
                Err(err) => {
                    self.applied.push(record);
                    return Err(BusError::ensures(
                        "نتونستم این کار رو برگردونم. یه بار دیگه امتحان کن.",
                        None,
                        format!("undo failed: {}", err.detail),
                    ));
                }
            }
        }
        redo_commands.reverse();
        let mut record = record;
        record.redo_commands = redo_commands;
        self.project = working;
        self.redo_stack.push(record.clone());
        self.revision += 1;
        self.audit.push(AuditEntry {
            seq: record.seq,
            action: "undone".to_string(),
            transaction_id: Some(record.id.clone()),
            actor: Actor::User,
            label_fa: format!("برگشت: {}", record.label_fa),
            detail: "undo applied inverse steps".to_string(),
        });
        Ok(Some(record))
    }

    pub fn redo(&mut self) -> Result<Option<TransactionRecord>, BusError> {
        let Some(record) = self.redo_stack.pop() else {
            return Ok(None);
        };
        let mut working = self.project.clone();
        let replay: Vec<Command> = if record.redo_commands.is_empty() {
            record.steps.iter().map(|s| s.command.clone()).collect()
        } else {
            record.redo_commands.clone()
        };
        for command in replay {
            if let Err(err) = apply_step(&mut working, command) {
                self.redo_stack.push(record);
                return Err(BusError::ensures(
                    "این کار دوباره اجرا نشد؛ شاید چیزی عوض شده.",
                    None,
                    format!("redo failed: {}", err.detail),
                ));
            }
        }
        let mut record = record;
        record.redo_commands.clear();
        self.project = working;
        self.applied.push(record.clone());
        self.revision += 1;
        self.audit.push(AuditEntry {
            seq: record.seq,
            action: "redone".to_string(),
            transaction_id: Some(record.id.clone()),
            actor: Actor::User,
            label_fa: format!("دوباره: {}", record.label_fa),
            detail: "redo re-applied commands".to_string(),
        });
        Ok(Some(record))
    }
}

fn needs_structural_validation(command: &Command) -> bool {
    matches!(
        command,
        Command::PaintTexturePixels { .. }
            | Command::GenerateTexture { .. }
            | Command::ShadeTexture { .. }
            | Command::RestoreTextureState { .. }
            | Command::SetRecipeCell { .. }
            | Command::CreateRecipe { .. }
            | Command::ImportDatapack { .. }
            | Command::RestoreImportState { .. }
            | Command::RestoreProjectBackup { .. }
            | Command::ApplyTemplate { .. }
            | Command::RestoreNode { .. }
            | Command::DeleteNode { .. }
            | Command::GenerateBlockFamily { .. }
            | Command::RemoveBlockFamily { .. }
            | Command::RestoreBlockFamily { .. }
    )
}

fn create_uuid() -> String {
    Uuid::new_v4().to_string()
}

fn require_mod_namespace(project: &ModProject, id: &str, kind_fa: &str) -> Result<(), BusError> {
    validate_registry_id(id).map_err(|err| {
        BusError::requires(
            "این شناسه درست نیست. شناسه باید شبیه «اسم‌مود:اسم‌شیء» باشه؛ فقط حرف کوچک انگلیسی، عدد و _.",
            Some("id"),
            format!("invalid {kind_fa} id {id:?}: {err}"),
        )
    })?;
    let ns = crate::ir::registry_namespace(id).unwrap_or("");
    if ns != project.meta.mod_id {
        return Err(BusError::requires(
            format!(
                "شناسه باید با اسم مود تو شروع بشه: «{}:…».",
                project.meta.mod_id
            ),
            Some("id"),
            format!("namespace {ns:?} != mod id {:?}", project.meta.mod_id),
        ));
    }
    Ok(())
}

fn unique_registry_id(
    project: &ModProject,
    kind: &str,
    id: &str,
    ignore_uuid: Option<&str>,
) -> Result<(), BusError> {
    let collision = project
        .nodes
        .values()
        .any(|n| n.kind_name() == kind && n.registry_id() == id && Some(n.uuid()) != ignore_uuid);
    if collision {
        return Err(BusError::requires(
            format!(
                "این شناسه قبلاً برای یه {} دیگه استفاده شده. یه اسم دیگه انتخاب کن.",
                kind_fa(kind)
            ),
            Some("id"),
            format!("duplicate {kind} id {id}"),
        ));
    }
    Ok(())
}

fn kind_fa(kind: &str) -> &'static str {
    match kind {
        "item" => "آیتم",
        "block" => "بلوک",
        "texture" => "بافت",
        "recipe" => "دستور ساخت",
        "armor_set" => "زره کامل",
        "model" => "مدل",
        "loot_table" => "جدول لوت",
        "tag_set" => "تگ",
        "creative_tab" => "تب کریتیو",
        "mob" => "موجود",
        "machine" => "ماشین",
        "crop" => "گیاه",
        "fluid" => "مایع",
        "command" => "دستور",
        "advancement" => "دستاورد",
        "dimension" => "بعد",
        "config_key" => "تنظیمات",
        "direct_java" => "فایل جاوا",
        _ => "شیء",
    }
}

fn require_valid_provenance(provenance: &crate::ir::Provenance) -> Result<(), BusError> {
    if provenance.source.trim().is_empty()
        || provenance.author.trim().is_empty()
        || provenance.license.trim().is_empty()
    {
        return Err(BusError::requires(
            "مشخص کن این بافت از کجاست و مال کیه؛ بدون این اطلاعات export انجام نمی‌شه.",
            Some("provenance"),
            "provenance source/author/license must be non-empty",
        ));
    }
    Ok(())
}

fn require_texture_ref(
    project: &ModProject,
    value: &Option<String>,
    uuid: &str,
) -> Result<(), BusError> {
    if let Some(t) = value {
        if !matches!(project.nodes.get(t), Some(Node::Texture(_))) {
            return Err(BusError::requires(
                "بافت انتخاب‌شده پیدا نشد. یه بافت دیگه انتخاب کن.",
                Some("textureRef"),
                format!("texture ref {t} missing"),
            )
            .with_node(uuid));
        }
    }
    Ok(())
}

fn require_food_effect(effect: &FoodEffect, index: usize) -> Result<(), BusError> {
    if effect_path(&effect.effect).is_none() {
        return Err(BusError::requires(
            "این افکت رو نمی‌شناسیم. از لیست افکت‌های آماده یکی انتخاب کن.",
            Some("effects"),
            format!("effects[{index}]: unknown mob effect {:?}", effect.effect),
        ));
    }
    if !(20..=72_000).contains(&effect.duration_ticks) {
        return Err(BusError::requires(
            "مدت افکت باید بین ۱ تا ۳۶۰۰ ثانیه باشه.",
            Some("effects"),
            format!(
                "effects[{index}]: duration {} outside 20..=72000",
                effect.duration_ticks
            ),
        ));
    }
    if effect.amplifier > 4 {
        return Err(BusError::requires(
            "سطح افکت باید بین ۰ تا ۴ باشه.",
            Some("effects"),
            format!("effects[{index}]: amplifier {} > 4", effect.amplifier),
        ));
    }
    if !(0.0..=1.0).contains(&effect.chance) || effect.chance.is_nan() {
        return Err(BusError::requires(
            "شانس افکت باید بین ۰ تا ۱ باشه (۰٪ تا ۱۰۰٪).",
            Some("effects"),
            format!("effects[{index}]: chance {} outside 0..=1", effect.chance),
        ));
    }
    Ok(())
}

fn tab_item_resolves(project: &ModProject, id: &str) -> bool {
    project.item_by_id(id).is_some()
        || project.block_by_id(id).is_some()
        || project.armor_item_ids().iter().any(|(aid, _)| aid == id)
}

fn validate_tab_refs(
    project: &ModProject,
    icon: Option<&str>,
    items: &[String],
) -> Result<(), BusError> {
    if let Some(icon) = icon.filter(|s| !s.trim().is_empty()) {
        if !tab_item_resolves(project, icon) {
            return Err(BusError::requires(
                "آیکون تب باید یکی از آیتم‌ها یا بلوک‌های پروژه باشه.",
                Some("icon"),
                format!("tab icon {icon} does not resolve"),
            ));
        }
    }
    let mut seen = HashSet::new();
    for (i, item) in items.iter().enumerate() {
        if !tab_item_resolves(project, item) {
            return Err(BusError::requires(
                format!("آیتم «{item}» توی تب پیدا نشد؛ از آیتم‌ها یا بلوک‌های پروژه انتخاب کن."),
                Some(&format!("items[{i}]")),
                format!("tab item {item} does not resolve"),
            ));
        }
        if !seen.insert(item.as_str()) {
            return Err(BusError::requires(
                format!("آیتم «{item}» دو بار توی تب اومده؛ یه بار کافیه."),
                Some(&format!("items[{i}]")),
                format!("duplicate tab item {item}"),
            ));
        }
    }
    Ok(())
}

fn valid_sound_id(value: &str) -> bool {
    let Some((ns, path)) = value.split_once(':') else {
        return false;
    };
    !ns.is_empty()
        && !path.is_empty()
        && ns
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && path
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '.' | '/'))
}

fn valid_biome_id(value: &str) -> bool {
    let v = value.trim();
    if v.is_empty() {
        return false;
    }
    let body = v.strip_prefix('#').unwrap_or(v);
    match body.split_once(':') {
        Some((ns, path)) => {
            !ns.is_empty()
                && !path.is_empty()
                && ns
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                && path
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '/')
        }
        None => false,
    }
}

fn mob_drop_resolves(project: &ModProject, id: &str) -> bool {
    project.item_by_id(id).is_some()
        || project.block_by_id(id).is_some()
        || project.armor_item_ids().iter().any(|(aid, _)| aid == id)
}

fn validate_behavior_sentence(
    sentence: &crate::ir::BehaviorSentence,
    index: usize,
) -> Result<(), BusError> {
    let allowed = sentence.trigger.allowed_actions();
    if !allowed.contains(&sentence.action) {
        return Err(BusError::requires(
            format!(
                "«{}» با «{}» جور درنمی‌آد؛ برای این حالت یکی از این کارها رو انتخاب کن: {}.",
                sentence.trigger.label_fa(),
                sentence.action.label_fa(),
                allowed
                    .iter()
                    .map(|a| a.label_fa())
                    .collect::<Vec<_>>()
                    .join("، ")
            ),
            Some(&format!("sentences[{index}].action")),
            format!(
                "action {:?} not allowed for trigger {:?}",
                sentence.action, sentence.trigger
            ),
        ));
    }
    if sentence.trigger.needs_item() && sentence.item.trim().is_empty() {
        return Err(BusError::requires(
            "این جمله به یه آیتم یا بلوک نیاز داره؛ شناسه‌ش رو بنویس (مثل firecraft:ember_shard).",
            Some(&format!("sentences[{index}].item")),
            "sentence trigger requires item",
        ));
    }
    if !sentence.item.trim().is_empty() && validate_registry_id(sentence.item.trim()).is_err() {
        return Err(BusError::requires(
            "شناسهٔ آیتم جمله باید شبیه firecraft:ember_shard یا minecraft:wheat باشه.",
            Some(&format!("sentences[{index}].item")),
            format!("invalid sentence item {:?}", sentence.item),
        ));
    }
    if !sentence.radius.is_finite() || !(1.0..=32.0).contains(&sentence.radius) {
        return Err(BusError::requires(
            "شعاع نزدیک‌شدن باید بین ۱ تا ۳۲ بلوک باشه.",
            Some(&format!("sentences[{index}].radius")),
            format!("sentence radius {} outside 1..=32", sentence.radius),
        ));
    }
    if !sentence.cooldown_secs.is_finite() || !(0.0..=60.0).contains(&sentence.cooldown_secs) {
        return Err(BusError::requires(
            "فاصلهٔ تکرار جمله باید بین ۰ تا ۶۰ ثانیه باشه.",
            Some(&format!("sentences[{index}].cooldownSecs")),
            format!(
                "sentence cooldown {} outside 0..=60",
                sentence.cooldown_secs
            ),
        ));
    }
    if sentence.condition == crate::ir::SentenceCondition::HealthBelow
        && (!sentence.condition_value.is_finite()
            || !(1.0..=100.0).contains(&sentence.condition_value))
    {
        return Err(BusError::requires(
            "شرط سلامتی باید بین ۱ تا ۱۰۰ درصد باشه.",
            Some(&format!("sentences[{index}].conditionValue")),
            format!(
                "sentence condition value {} outside 1..=100",
                sentence.condition_value
            ),
        ));
    }
    Ok(())
}

fn validate_mob_core(project: &ModProject, mob: &MobNode) -> Result<(), BusError> {
    if mob.name_fa.trim().is_empty() && mob.name_en.trim().is_empty() {
        return Err(BusError::requires(
            "یه اسم فارسی یا انگلیسی برای موجود بنویس.",
            Some("nameFa"),
            "mob name fa/en both empty",
        ));
    }
    if !(1.0..=2048.0).contains(&mob.max_health) || mob.max_health.is_nan() {
        return Err(BusError::requires(
            "جان موجود باید بین ۱ تا ۲۰۴۸ باشه.",
            Some("maxHealth"),
            format!("mob max_health {} outside 1..=2048", mob.max_health),
        ));
    }
    if !(0.0..=2048.0).contains(&mob.attack_damage) || mob.attack_damage.is_nan() {
        return Err(BusError::requires(
            "قدرت حمله باید بین ۰ تا ۲۰۴۸ باشه.",
            Some("attackDamage"),
            format!("mob attack_damage {} outside 0..=2048", mob.attack_damage),
        ));
    }
    if !(0.0..=5.0).contains(&mob.movement_speed) || mob.movement_speed.is_nan() {
        return Err(BusError::requires(
            "سرعت راه رفتن باید بین ۰ تا ۵ باشه (مثل ۰٫۲۵).",
            Some("movementSpeed"),
            format!("mob movement_speed {} outside 0..=5", mob.movement_speed),
        ));
    }
    if !(0.0..=100.0).contains(&mob.armor) || mob.armor.is_nan() {
        return Err(BusError::requires(
            "زره موجود باید بین ۰ تا ۱۰۰ باشه.",
            Some("armor"),
            format!("mob armor {} outside 0..=100", mob.armor),
        ));
    }
    if !(0.0..=1.0).contains(&mob.knockback_resistance) || mob.knockback_resistance.is_nan() {
        return Err(BusError::requires(
            "مقاومت به پرتاب باید بین ۰ تا ۱ باشه (۰٪ تا ۱۰۰٪).",
            Some("knockbackResistance"),
            format!(
                "mob knockback_resistance {} outside 0..=1",
                mob.knockback_resistance
            ),
        ));
    }
    if !(0.1..=8.0).contains(&mob.width) || mob.width.is_nan() {
        return Err(BusError::requires(
            "عرض هیت‌باکس باید بین ۰٫۱ تا ۸ باشه.",
            Some("width"),
            format!("mob width {} outside 0.1..=8", mob.width),
        ));
    }
    if !(0.1..=8.0).contains(&mob.height) || mob.height.is_nan() {
        return Err(BusError::requires(
            "ارتفاع هیت‌باکس باید بین ۰٫۱ تا ۸ باشه.",
            Some("height"),
            format!("mob height {} outside 0.1..=8", mob.height),
        ));
    }
    if mob.eye_height <= 0.0 || mob.eye_height > mob.height || mob.eye_height.is_nan() {
        return Err(BusError::requires(
            "ارتفاع چشم باید بیشتر از ۰ و کمتر یا مساوی ارتفاع بدن باشه.",
            Some("eyeHeight"),
            format!(
                "mob eye_height {} invalid for height {}",
                mob.eye_height, mob.height
            ),
        ));
    }
    for (field, sound) in [
        ("ambientSound", &mob.ambient_sound),
        ("hurtSound", &mob.hurt_sound),
        ("deathSound", &mob.death_sound),
    ] {
        if !valid_sound_id(sound) {
            return Err(BusError::requires(
                "صدای موجود باید شبیه «minecraft:entity.generic.hurt» باشه (namespace:path).",
                Some(field),
                format!("invalid sound id {sound:?}"),
            ));
        }
    }
    if let Some(tex) = &mob.texture_ref {
        if !matches!(project.nodes.get(tex), Some(Node::Texture(_))) {
            return Err(BusError::requires(
                "بافت موجود پیدا نشد؛ یه بافت از پروژه انتخاب کن.",
                Some("textureRef"),
                format!("mob texture {tex} missing"),
            ));
        }
    }
    if let Some(model) = &mob.model_ref {
        if !matches!(project.nodes.get(model), Some(Node::Model(_))) {
            return Err(BusError::requires(
                "مدل موجود پیدا نشد؛ از مدل‌های پروژه انتخاب کن.",
                Some("modelRef"),
                format!("mob model {model} missing"),
            ));
        }
    }
    if mob.spawn.weight < 1 || mob.spawn.weight > 1000 {
        return Err(BusError::requires(
            "وزن اسپاون باید بین ۱ تا ۱۰۰۰ باشه.",
            Some("spawn.weight"),
            format!("spawn weight {} outside 1..=1000", mob.spawn.weight),
        ));
    }
    if mob.spawn.min_group < 1 || mob.spawn.min_group > 64 {
        return Err(BusError::requires(
            "حداقل تعداد گروه اسپاون باید بین ۱ تا ۶۴ باشه.",
            Some("spawn.minGroup"),
            format!("spawn min_group {} outside 1..=64", mob.spawn.min_group),
        ));
    }
    if mob.spawn.max_group < mob.spawn.min_group || mob.spawn.max_group > 64 {
        return Err(BusError::requires(
            "حداکثر تعداد گروه اسپاون باید از حداقل بیشتر یا مساوی و حداکثر ۶۴ باشه.",
            Some("spawn.maxGroup"),
            format!("spawn max_group {} invalid", mob.spawn.max_group),
        ));
    }
    for (i, biome) in mob.spawn.biomes.iter().enumerate() {
        if !valid_biome_id(biome) {
            return Err(BusError::requires(
                format!(
                    "بایوم «{biome}» درست نیست؛ شبیه minecraft:plains یا #minecraft:is_forest بنویس."
                ),
                Some(&format!("spawn.biomes[{i}]")),
                format!("invalid biome id {biome:?}"),
            ));
        }
    }
    for (i, drop) in mob.drops.iter().enumerate() {
        if !mob_drop_resolves(project, &drop.item) {
            return Err(BusError::requires(
                format!("آیتم دراپ «{}» توی پروژه پیدا نشد.", drop.item),
                Some(&format!("drops[{i}].item")),
                format!("mob drop item {} missing", drop.item),
            ));
        }
        if drop.min < 1 || drop.max < drop.min || drop.max > 9999 {
            return Err(BusError::requires(
                "تعداد دراپ باید بین ۱ تا ۹۹۹۹ باشه و حداکثر از حداقل کمتر نباشه.",
                Some(&format!("drops[{i}].min")),
                format!("drop count {}..{} invalid", drop.min, drop.max),
            ));
        }
        if !(0.0..=1.0).contains(&drop.chance) || drop.chance.is_nan() {
            return Err(BusError::requires(
                "شانس دراپ باید بین ۰ تا ۱ باشه (۰٪ تا ۱۰۰٪).",
                Some(&format!("drops[{i}].chance")),
                format!("drop chance {} outside 0..=1", drop.chance),
            ));
        }
    }
    Ok(())
}

fn apply_mob_update(
    _project: &ModProject,
    mob: &mut MobNode,
    update: &MobFieldUpdate,
) -> Result<(), BusError> {
    match update {
        MobFieldUpdate::NameFa(v) => mob.name_fa = v.trim().to_string(),
        MobFieldUpdate::NameEn(v) => mob.name_en = v.trim().to_string(),
        MobFieldUpdate::Behavior(v) => mob.behavior = *v,
        MobFieldUpdate::MaxHealth(v) => mob.max_health = *v,
        MobFieldUpdate::AttackDamage(v) => mob.attack_damage = *v,
        MobFieldUpdate::MovementSpeed(v) => mob.movement_speed = *v,
        MobFieldUpdate::Armor(v) => mob.armor = *v,
        MobFieldUpdate::KnockbackResistance(v) => mob.knockback_resistance = *v,
        MobFieldUpdate::Width(v) => mob.width = *v,
        MobFieldUpdate::Height(v) => {
            mob.height = *v;
            if mob.eye_height > mob.height {
                mob.eye_height = (mob.height * 0.85 * 100.0).round() / 100.0;
            }
            if mob.eye_height <= 0.0 {
                mob.eye_height = 0.1;
            }
        }
        MobFieldUpdate::EyeHeight(v) => mob.eye_height = *v,
        MobFieldUpdate::AmbientSound(v) => mob.ambient_sound = v.trim().to_string(),
        MobFieldUpdate::HurtSound(v) => mob.hurt_sound = v.trim().to_string(),
        MobFieldUpdate::DeathSound(v) => mob.death_sound = v.trim().to_string(),
        MobFieldUpdate::TextureRef(v) => mob.texture_ref = v.clone(),
        MobFieldUpdate::ModelRef(v) => mob.model_ref = v.clone(),
        MobFieldUpdate::Spawn(v) => mob.spawn = v.clone(),
        MobFieldUpdate::Drops(v) => mob.drops = v.clone(),
    }
    let _ = _project;
    Ok(())
}

fn validate_biome_core(project: &ModProject, biome: &BiomeNode) -> Result<(), BusError> {
    if let Some(issue) = crate::biome::biome_issues(project, biome)
        .into_iter()
        .next()
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn validate_feature_core(project: &ModProject, feature: &FeatureNode) -> Result<(), BusError> {
    if let Some(issue) = crate::worldgen::feature_issues(project, feature)
        .into_iter()
        .next()
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn apply_feature_update(feature: &mut FeatureNode, update: &FeatureFieldUpdate) {
    match update {
        FeatureFieldUpdate::NameFa(v) => feature.name_fa = v.trim().to_string(),
        FeatureFieldUpdate::NameEn(v) => feature.name_en = v.trim().to_string(),
        FeatureFieldUpdate::Kind(v) => feature.feature_kind = *v,
        FeatureFieldUpdate::Block(v) => feature.block = v.trim().to_string(),
        FeatureFieldUpdate::Replace(v) => feature.replace = v.trim().to_string(),
        FeatureFieldUpdate::LeafBlock(v) => feature.leaf_block = v.trim().to_string(),
        FeatureFieldUpdate::MinY(v) => feature.min_y = *v,
        FeatureFieldUpdate::MaxY(v) => feature.max_y = *v,
        FeatureFieldUpdate::VeinsPerChunk(v) => feature.veins_per_chunk = *v,
        FeatureFieldUpdate::VeinSize(v) => feature.vein_size = *v,
        FeatureFieldUpdate::DiscardChance(v) => feature.discard_chance = *v,
        FeatureFieldUpdate::TreeHeight(v) => feature.tree_height = *v,
        FeatureFieldUpdate::TargetBiomes(v) => {
            feature.target_biomes = v.iter().map(|b| b.trim().to_string()).collect();
        }
        FeatureFieldUpdate::Dimension(v) => feature.dimension = *v,
    }
}

fn validate_structure_core(
    project: &ModProject,
    structure: &StructureNode,
) -> Result<(), BusError> {
    if let Some(issue) = crate::worldgen::structure_issues(project, structure)
        .into_iter()
        .next()
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn validate_enchant_core(
    project: &ModProject,
    enchantment: &EnchantmentNode,
) -> Result<(), BusError> {
    if let Some(issue) = crate::enchant::enchantment_issues(project, enchantment)
        .into_iter()
        .next()
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn validate_effect_core(project: &ModProject, effect: &EffectNode) -> Result<(), BusError> {
    if let Some(issue) = crate::effect::effect_issues(project, effect)
        .into_iter()
        .next()
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn validate_particle_core(project: &ModProject, particle: &ParticleNode) -> Result<(), BusError> {
    if let Some(issue) = crate::particle::particle_issues(project, particle)
        .into_iter()
        .next()
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn validate_crop_core(project: &ModProject, crop: &CropNode) -> Result<(), BusError> {
    if let Some(issue) = crate::crop::crop_issues(project, crop)
        .into_iter()
        .find(|i| i.severity == "error")
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn apply_crop_update(crop: &mut CropNode, update: &CropFieldUpdate) {
    match update {
        CropFieldUpdate::NameFa(v) => crop.name_fa = v.trim().to_string(),
        CropFieldUpdate::NameEn(v) => crop.name_en = v.trim().to_string(),
        CropFieldUpdate::Stages(v) => crop.stages = *v,
        CropFieldUpdate::GrowthSpeed(v) => crop.growth_speed = *v,
        CropFieldUpdate::LightNeed(v) => crop.light_need = *v,
        CropFieldUpdate::FarmlandRequired(v) => crop.farmland_required = *v,
        CropFieldUpdate::FarmlandBlock(v) => crop.farmland_block = v.trim().to_string(),
        CropFieldUpdate::Bonemeal(v) => crop.bonemeal = *v,
        CropFieldUpdate::BonemealStages(v) => crop.bonemeal_stages = *v,
        CropFieldUpdate::SeedItem(v) => crop.seed_item = v.trim().to_string(),
        CropFieldUpdate::LeafColor(v) => crop.leaf_color = v.trim().to_string(),
        CropFieldUpdate::FruitColor(v) => crop.fruit_color = v.trim().to_string(),
        CropFieldUpdate::Drops(v) => crop.drops = v.clone(),
    }
}

fn validate_fluid_core(project: &ModProject, fluid: &FluidNode) -> Result<(), BusError> {
    if let Some(issue) = crate::fluid::fluid_issues(project, fluid)
        .into_iter()
        .find(|i| i.severity == "error")
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn apply_fluid_update(fluid: &mut FluidNode, update: &FluidFieldUpdate) {
    match update {
        FluidFieldUpdate::NameFa(v) => fluid.name_fa = v.trim().to_string(),
        FluidFieldUpdate::NameEn(v) => fluid.name_en = v.trim().to_string(),
        FluidFieldUpdate::Color(v) => fluid.color = v.trim().to_string(),
        FluidFieldUpdate::Viscosity(v) => fluid.viscosity = *v,
        FluidFieldUpdate::Frames(v) => fluid.frames = *v,
        FluidFieldUpdate::FrameTicks(v) => fluid.frame_ticks = *v,
        FluidFieldUpdate::BucketItem(v) => fluid.bucket_item = v.trim().to_string(),
        FluidFieldUpdate::BlockForm(v) => fluid.block_form = *v,
    }
}

fn validate_direct_java_core(project: &ModProject, file: &DirectJavaNode) -> Result<(), BusError> {
    if let Some(issue) = crate::direct_java::direct_java_issues(project, file)
        .into_iter()
        .find(|i| i.severity == "error")
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    if let Some(diag) = crate::direct_java::diagnose_java(&file.source)
        .into_iter()
        .find(|d| d.severity == "error")
    {
        return Err(BusError::requires(
            diag.message_fa.clone(),
            Some("source"),
            format!("java line {}: {}", diag.line, diag.technical),
        ));
    }
    Ok(())
}

fn validate_config_key_core(
    project: &ModProject,
    config_key: &ConfigKeyNode,
) -> Result<(), BusError> {
    if let Some(issue) = crate::config::config_issues(project, config_key)
        .into_iter()
        .find(|i| i.severity == "error")
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn apply_config_key_update(config_key: &mut ConfigKeyNode, update: &ConfigKeyFieldUpdate) {
    match update {
        ConfigKeyFieldUpdate::Key(v) => config_key.key = v.trim().to_string(),
        ConfigKeyFieldUpdate::NameFa(v) => config_key.name_fa = v.trim().to_string(),
        ConfigKeyFieldUpdate::NameEn(v) => config_key.name_en = v.trim().to_string(),
        ConfigKeyFieldUpdate::CommentFa(v) => config_key.comment_fa = v.trim().to_string(),
        ConfigKeyFieldUpdate::CommentEn(v) => config_key.comment_en = v.trim().to_string(),
        ConfigKeyFieldUpdate::ValueType(v) => config_key.value_type = *v,
        ConfigKeyFieldUpdate::DefaultValue(v) => config_key.default_value = v.trim().to_string(),
        ConfigKeyFieldUpdate::MinValue(v) => config_key.min_value = *v,
        ConfigKeyFieldUpdate::MaxValue(v) => config_key.max_value = *v,
        ConfigKeyFieldUpdate::Side(v) => config_key.side = *v,
        ConfigKeyFieldUpdate::RequiresRestart(v) => config_key.requires_restart = *v,
    }
}

fn validate_dimension_core(
    project: &ModProject,
    dimension: &DimensionNode,
) -> Result<(), BusError> {
    if let Some(issue) = crate::dimension::dimension_issues(project, dimension)
        .into_iter()
        .find(|i| i.severity == "error")
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn apply_dimension_update(dimension: &mut DimensionNode, update: &DimensionFieldUpdate) {
    match update {
        DimensionFieldUpdate::NameFa(v) => dimension.name_fa = v.trim().to_string(),
        DimensionFieldUpdate::NameEn(v) => dimension.name_en = v.trim().to_string(),
        DimensionFieldUpdate::HasSkylight(v) => dimension.has_skylight = *v,
        DimensionFieldUpdate::HasCeiling(v) => dimension.has_ceiling = *v,
        DimensionFieldUpdate::HasFixedTime(v) => dimension.has_fixed_time = *v,
        DimensionFieldUpdate::CoordinateScale(v) => dimension.coordinate_scale = *v,
        DimensionFieldUpdate::MinY(v) => dimension.min_y = *v,
        DimensionFieldUpdate::Height(v) => dimension.height = *v,
        DimensionFieldUpdate::LogicalHeight(v) => dimension.logical_height = *v,
        DimensionFieldUpdate::AmbientLight(v) => dimension.ambient_light = *v,
        DimensionFieldUpdate::SkyColor(v) => dimension.sky_color = v.trim().to_string(),
        DimensionFieldUpdate::FogColor(v) => dimension.fog_color = v.trim().to_string(),
        DimensionFieldUpdate::AmbientColor(v) => dimension.ambient_color = v.trim().to_string(),
        DimensionFieldUpdate::Generator(v) => dimension.generator = *v,
        DimensionFieldUpdate::TopBlock(v) => dimension.top_block = v.trim().to_string(),
        DimensionFieldUpdate::PortalBlock(v) => dimension.portal_block = v.trim().to_string(),
    }
}

fn validate_advancement_core(
    project: &ModProject,
    advancement: &AdvancementNode,
) -> Result<(), BusError> {
    if let Some(issue) = crate::advancement::advancement_issues(project, advancement)
        .into_iter()
        .find(|i| i.severity == "error")
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn apply_advancement_update(advancement: &mut AdvancementNode, update: &AdvancementFieldUpdate) {
    match update {
        AdvancementFieldUpdate::NameFa(v) => advancement.name_fa = v.trim().to_string(),
        AdvancementFieldUpdate::NameEn(v) => advancement.name_en = v.trim().to_string(),
        AdvancementFieldUpdate::DescriptionFa(v) => {
            advancement.description_fa = v.trim().to_string()
        }
        AdvancementFieldUpdate::DescriptionEn(v) => {
            advancement.description_en = v.trim().to_string()
        }
        AdvancementFieldUpdate::Icon(v) => advancement.icon = v.trim().to_string(),
        AdvancementFieldUpdate::Frame(v) => advancement.frame = *v,
        AdvancementFieldUpdate::Parent(v) => {
            advancement.parent = v
                .as_deref()
                .map(str::trim)
                .filter(|p| !p.is_empty())
                .map(|p| p.to_string())
        }
        AdvancementFieldUpdate::TriggerKind(v) => advancement.trigger_kind = *v,
        AdvancementFieldUpdate::TriggerTarget(v) => {
            advancement.trigger_target = v.trim().to_string()
        }
        AdvancementFieldUpdate::RewardXp(v) => advancement.reward_xp = *v,
        AdvancementFieldUpdate::RewardRecipes(v) => {
            advancement.reward_recipes = v.iter().map(|r| r.trim().to_string()).collect()
        }
    }
}

fn validate_command_core(project: &ModProject, command: &CommandNode) -> Result<(), BusError> {
    if let Some(issue) = crate::command_tree::command_issues(project, command)
        .into_iter()
        .find(|i| i.severity == "error")
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn apply_command_update(command: &mut CommandNode, update: &CommandFieldUpdate) {
    match update {
        CommandFieldUpdate::NameFa(v) => command.name_fa = v.trim().to_string(),
        CommandFieldUpdate::NameEn(v) => command.name_en = v.trim().to_string(),
        CommandFieldUpdate::Literal(v) => command.literal = v.trim().to_ascii_lowercase(),
        CommandFieldUpdate::Permission(v) => command.permission = *v,
        CommandFieldUpdate::Branches(v) => command.branches = v.clone(),
    }
}

fn validate_profession_core(
    project: &ModProject,
    node: &crate::ir::ProfessionNode,
) -> Result<(), BusError> {
    let issues = crate::profession::profession_issues(project, node);
    for problem in issues {
        if problem.severity == "error" {
            let detail = problem.technical.clone();
            let msg = problem.message_fa.clone();
            let field = problem.field.clone();
            return Err(BusError::requires(msg, Some(&field), detail).with_node(&node.uuid));
        }
    }
    Ok(())
}

fn apply_profession_update(node: &mut crate::ir::ProfessionNode, update: &ProfessionFieldUpdate) {
    match update {
        ProfessionFieldUpdate::NameFa(v) => node.name_fa = v.trim().to_string(),
        ProfessionFieldUpdate::NameEn(v) => node.name_en = v.trim().to_string(),
        ProfessionFieldUpdate::Kind(v) => {
            node.profession_kind = *v;
            if *v == crate::ir::ProfessionKind::WanderingTrader {
                node.workstation_block.clear();
                node.work_sound.clear();
            } else if node.work_sound.trim().is_empty() {
                node.work_sound = "minecraft:entity.villager.work_toolsmith".to_string();
            }
        }
        ProfessionFieldUpdate::WorkstationBlock(v) => node.workstation_block = v.trim().to_string(),
        ProfessionFieldUpdate::WorkSound(v) => node.work_sound = v.trim().to_string(),
        ProfessionFieldUpdate::TradeSetAmount(v) => node.trade_set_amount = *v,
        ProfessionFieldUpdate::Trades(v) => node.trades = v.clone(),
    }
}

fn validate_redstone_core(
    project: &ModProject,
    node: &crate::ir::RedstoneNode,
) -> Result<(), BusError> {
    let issues = crate::redstone::redstone_issues(project, node);
    for problem in issues {
        if problem.severity == "error" {
            let detail = problem.technical.clone();
            let msg = problem.message_fa.clone();
            let field = problem.field.clone();
            return Err(BusError::requires(msg, Some(&field), detail).with_node(&node.uuid));
        }
    }
    Ok(())
}

fn apply_redstone_update(node: &mut crate::ir::RedstoneNode, update: &RedstoneFieldUpdate) {
    match update {
        RedstoneFieldUpdate::NameFa(v) => node.name_fa = v.trim().to_string(),
        RedstoneFieldUpdate::NameEn(v) => node.name_en = v.trim().to_string(),
        RedstoneFieldUpdate::Preset(v) => {
            node.preset = *v;
            node.power = crate::redstone::default_power(*v);
            node.pulse_ticks = crate::redstone::default_pulse_ticks(*v);
            node.threshold = crate::redstone::default_threshold(*v);
            node.behavior_sentence = crate::redstone::default_sentence(
                node.preset,
                node.power,
                node.pulse_ticks,
                node.threshold,
                node.comparator_mode,
                node.side_strength,
            );
        }
        RedstoneFieldUpdate::Power(v) => node.power = *v,
        RedstoneFieldUpdate::PulseTicks(v) => node.pulse_ticks = *v,
        RedstoneFieldUpdate::Threshold(v) => node.threshold = *v,
        RedstoneFieldUpdate::SideStrength(v) => node.side_strength = *v,
        RedstoneFieldUpdate::ComparatorMode(v) => node.comparator_mode = *v,
        RedstoneFieldUpdate::PistonMovable(v) => node.piston_movable = *v,
        RedstoneFieldUpdate::BehaviorSentence(v) => node.behavior_sentence = v.trim().to_string(),
    }
}

fn validate_machine_core(project: &ModProject, machine: &MachineNode) -> Result<(), BusError> {
    if let Some(issue) = crate::machine::machine_issues(project, machine)
        .into_iter()
        .find(|i| i.severity == "error")
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn apply_machine_update(machine: &mut MachineNode, update: &MachineFieldUpdate) {
    match update {
        MachineFieldUpdate::NameFa(v) => machine.name_fa = v.trim().to_string(),
        MachineFieldUpdate::NameEn(v) => machine.name_en = v.trim().to_string(),
        MachineFieldUpdate::Preset(v) => {
            machine.preset = *v;
            let (slot_count, input_slot, fuel_slot, output_slot, fuel_item, fuel_burn_ticks) =
                crate::machine::default_machine_fields(*v);
            machine.slot_count = slot_count;
            machine.input_slot = input_slot;
            machine.fuel_slot = fuel_slot;
            machine.output_slot = output_slot;
            machine.fuel_item = fuel_item;
            machine.fuel_burn_ticks = fuel_burn_ticks;
            machine.processes = crate::machine::default_processes(*v);
        }
        MachineFieldUpdate::SlotCount(v) => machine.slot_count = *v,
        MachineFieldUpdate::InputSlot(v) => machine.input_slot = *v,
        MachineFieldUpdate::FuelSlot(v) => machine.fuel_slot = *v,
        MachineFieldUpdate::OutputSlot(v) => machine.output_slot = *v,
        MachineFieldUpdate::Processes(v) => machine.processes = v.clone(),
        MachineFieldUpdate::FuelItem(v) => machine.fuel_item = v.trim().to_string(),
        MachineFieldUpdate::FuelBurnTicks(v) => machine.fuel_burn_ticks = *v,
        MachineFieldUpdate::RedstoneMode(v) => machine.redstone_mode = *v,
        MachineFieldUpdate::Comparator(v) => machine.comparator = *v,
        MachineFieldUpdate::Persistence(v) => machine.persistence = *v,
        MachineFieldUpdate::GuiRef(v) => machine.gui_ref = v.clone(),
    }
}

fn validate_gui_core(project: &ModProject, gui: &GuiScreenNode) -> Result<(), BusError> {
    if let Some(issue) = crate::gui::gui_issues(project, gui)
        .into_iter()
        .find(|i| i.severity == "error")
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn apply_gui_update(gui: &mut GuiScreenNode, update: &GuiFieldUpdate) {
    match update {
        GuiFieldUpdate::NameFa(v) => gui.name_fa = v.trim().to_string(),
        GuiFieldUpdate::NameEn(v) => gui.name_en = v.trim().to_string(),
        GuiFieldUpdate::Cols(v) => {
            gui.cols = *v;
            if (1..=crate::gui::MAX_COLS).contains(v)
                && (1..=crate::gui::MAX_ROWS).contains(&gui.rows)
            {
                gui.slots = crate::gui::default_slots(gui.cols, gui.rows);
                gui.shift_click_rules =
                    crate::gui::default_rules(gui.cols, gui.rows, gui.player_inventory);
            }
        }
        GuiFieldUpdate::Rows(v) => {
            gui.rows = *v;
            if (1..=crate::gui::MAX_COLS).contains(&gui.cols)
                && (1..=crate::gui::MAX_ROWS).contains(v)
            {
                gui.slots = crate::gui::default_slots(gui.cols, gui.rows);
                gui.shift_click_rules =
                    crate::gui::default_rules(gui.cols, gui.rows, gui.player_inventory);
            }
        }
        GuiFieldUpdate::BackgroundRef(v) => gui.background_ref = v.clone(),
        GuiFieldUpdate::PlayerInventory(v) => {
            gui.player_inventory = *v;
            if (1..=crate::gui::MAX_COLS).contains(&gui.cols)
                && (1..=crate::gui::MAX_ROWS).contains(&gui.rows)
            {
                gui.shift_click_rules =
                    crate::gui::default_rules(gui.cols, gui.rows, gui.player_inventory);
            }
        }
        GuiFieldUpdate::ShiftClickRules(v) => gui.shift_click_rules = v.clone(),
    }
}

fn validate_sound_core(project: &ModProject, sound: &SoundNode) -> Result<(), BusError> {
    if let Some(issue) = crate::sound::sound_issues(project, sound)
        .into_iter()
        .find(|i| i.severity == "error")
    {
        return Err(BusError::requires(
            issue.message_fa,
            Some(issue.field.as_str()),
            issue.technical,
        ));
    }
    Ok(())
}

fn apply_sound_update(sound: &mut SoundNode, update: &SoundFieldUpdate) {
    match update {
        SoundFieldUpdate::NameFa(v) => sound.name_fa = v.trim().to_string(),
        SoundFieldUpdate::NameEn(v) => sound.name_en = v.trim().to_string(),
        SoundFieldUpdate::Category(v) => sound.category = *v,
        SoundFieldUpdate::SubtitleFa(v) => sound.subtitle_fa = v.trim().to_string(),
        SoundFieldUpdate::SubtitleEn(v) => sound.subtitle_en = v.trim().to_string(),
        SoundFieldUpdate::Volume(v) => sound.volume = *v,
        SoundFieldUpdate::Pitch(v) => sound.pitch = *v,
        SoundFieldUpdate::MusicDisc(v) => sound.music_disc = *v,
        SoundFieldUpdate::DiscComparatorOutput(v) => sound.disc_comparator_output = *v,
        SoundFieldUpdate::WireBlockUuid(v) => sound.wire_block_uuid = v.clone(),
        SoundFieldUpdate::Provenance(v) => sound.provenance = v.clone(),
    }
}

fn apply_particle_update(particle: &mut ParticleNode, update: &ParticleFieldUpdate) {
    match update {
        ParticleFieldUpdate::NameFa(v) => particle.name_fa = v.trim().to_string(),
        ParticleFieldUpdate::NameEn(v) => particle.name_en = v.trim().to_string(),
        ParticleFieldUpdate::Motion(v) => particle.motion = *v,
        ParticleFieldUpdate::Color(v) => particle.color = v.trim().to_string(),
        ParticleFieldUpdate::FrameCount(v) => particle.frame_count = *v,
        ParticleFieldUpdate::FrameTicks(v) => particle.frame_ticks = *v,
        ParticleFieldUpdate::Speed(v) => particle.speed = *v,
        ParticleFieldUpdate::EmitterKind(v) => particle.emitter_kind = *v,
        ParticleFieldUpdate::EmitterTargetUuid(v) => particle.emitter_target_uuid = v.clone(),
    }
}

fn apply_effect_update(effect: &mut EffectNode, update: &EffectFieldUpdate) {
    match update {
        EffectFieldUpdate::NameFa(v) => effect.name_fa = v.trim().to_string(),
        EffectFieldUpdate::NameEn(v) => effect.name_en = v.trim().to_string(),
        EffectFieldUpdate::Category(v) => effect.category = *v,
        EffectFieldUpdate::Color(v) => effect.color = v.trim().to_string(),
        EffectFieldUpdate::Attribute(v) => effect.attribute = *v,
        EffectFieldUpdate::ModifierAmount(v) => effect.modifier_amount = *v,
        EffectFieldUpdate::ModifierOperation(v) => effect.modifier_operation = *v,
        EffectFieldUpdate::TickAction(v) => effect.tick_action = *v,
        EffectFieldUpdate::TickAmount(v) => effect.tick_amount = *v,
        EffectFieldUpdate::TickIntervalTicks(v) => effect.tick_interval_ticks = *v,
        EffectFieldUpdate::DurationSeconds(v) => effect.duration_seconds = *v,
        EffectFieldUpdate::IconTextureRef(v) => effect.icon_texture_ref = v.clone(),
        EffectFieldUpdate::BrewBasePotion(v) => effect.brew_base_potion = v.trim().to_string(),
        EffectFieldUpdate::BrewReagent(v) => effect.brew_reagent = v.trim().to_string(),
    }
}

fn apply_enchant_update(enchantment: &mut EnchantmentNode, update: &EnchantFieldUpdate) {
    match update {
        EnchantFieldUpdate::NameFa(v) => enchantment.name_fa = v.trim().to_string(),
        EnchantFieldUpdate::NameEn(v) => enchantment.name_en = v.trim().to_string(),
        EnchantFieldUpdate::MaxLevel(v) => enchantment.max_level = *v,
        EnchantFieldUpdate::Weight(v) => enchantment.weight = *v,
        EnchantFieldUpdate::AnvilCost(v) => enchantment.anvil_cost = *v,
        EnchantFieldUpdate::MinCostBase(v) => enchantment.min_cost_base = *v,
        EnchantFieldUpdate::MinCostPerLevel(v) => enchantment.min_cost_per_level = *v,
        EnchantFieldUpdate::MaxCostBase(v) => enchantment.max_cost_base = *v,
        EnchantFieldUpdate::MaxCostPerLevel(v) => enchantment.max_cost_per_level = *v,
        EnchantFieldUpdate::SupportedItems(v) => enchantment.supported_items = v.trim().to_string(),
        EnchantFieldUpdate::PrimaryItems(v) => enchantment.primary_items = v.trim().to_string(),
        EnchantFieldUpdate::Slots(v) => {
            let mut slots: Vec<EnchantSlot> = v.to_vec();
            slots.sort_by_key(|s| s.mc_name());
            slots.dedup();
            enchantment.slots = slots;
        }
        EnchantFieldUpdate::EffectKind(v) => enchantment.effect_kind = *v,
        EnchantFieldUpdate::EffectBase(v) => enchantment.effect_base = *v,
        EnchantFieldUpdate::EffectPerLevel(v) => enchantment.effect_per_level = *v,
        EnchantFieldUpdate::ExclusiveWith(v) => {
            enchantment.exclusive_with = v.iter().map(|s| s.trim().to_string()).collect();
        }
    }
}

fn apply_structure_update(structure: &mut StructureNode, update: &StructureFieldUpdate) {
    match update {
        StructureFieldUpdate::NameFa(v) => structure.name_fa = v.trim().to_string(),
        StructureFieldUpdate::NameEn(v) => structure.name_en = v.trim().to_string(),
        StructureFieldUpdate::Dimension(v) => structure.dimension = *v,
        StructureFieldUpdate::Biomes(v) => {
            structure.biomes = v.iter().map(|b| b.trim().to_string()).collect();
        }
        StructureFieldUpdate::Spacing(v) => structure.spacing = *v,
        StructureFieldUpdate::Separation(v) => structure.separation = *v,
        StructureFieldUpdate::Salt(v) => structure.salt = *v,
        StructureFieldUpdate::Size(v) => structure.size = *v,
        StructureFieldUpdate::LootTable(v) => structure.loot_table = v.trim().to_string(),
        StructureFieldUpdate::Blocks(v) => {
            structure.blocks = v
                .iter()
                .map(|b| StructureBlock {
                    block: b.block.trim().to_string(),
                    x: b.x,
                    y: b.y,
                    z: b.z,
                })
                .collect();
        }
    }
}

fn apply_biome_update(biome: &mut BiomeNode, update: &BiomeFieldUpdate) {
    match update {
        BiomeFieldUpdate::NameFa(v) => biome.name_fa = v.trim().to_string(),
        BiomeFieldUpdate::NameEn(v) => biome.name_en = v.trim().to_string(),
        BiomeFieldUpdate::Dimension(v) => biome.dimension = *v,
        BiomeFieldUpdate::Temperature(v) => biome.temperature = *v,
        BiomeFieldUpdate::Downfall(v) => biome.downfall = *v,
        BiomeFieldUpdate::HasPrecipitation(v) => biome.has_precipitation = *v,
        BiomeFieldUpdate::SkyColor(v) => biome.sky_color = v.trim().to_string(),
        BiomeFieldUpdate::FogColor(v) => biome.fog_color = v.trim().to_string(),
        BiomeFieldUpdate::WaterColor(v) => biome.water_color = v.trim().to_string(),
        BiomeFieldUpdate::GrassColor(v) => biome.grass_color = v.trim().to_string(),
        BiomeFieldUpdate::FoliageColor(v) => biome.foliage_color = v.trim().to_string(),
        BiomeFieldUpdate::MusicSound(v) => biome.music_sound = v.trim().to_string(),
        BiomeFieldUpdate::MusicMinDelay(v) => biome.music_min_delay = *v,
        BiomeFieldUpdate::MusicMaxDelay(v) => biome.music_max_delay = *v,
        BiomeFieldUpdate::AmbientSound(v) => biome.ambient_sound = v.trim().to_string(),
        BiomeFieldUpdate::PlacementWeight(v) => biome.placement_weight = *v,
        BiomeFieldUpdate::Spawns(v) => {
            biome.spawns = v
                .iter()
                .map(|entry| BiomeSpawnEntry {
                    mob: entry.mob.trim().to_string(),
                    group: entry.group,
                    weight: entry.weight,
                    min_count: entry.min_count,
                    max_count: entry.max_count,
                })
                .collect();
        }
        BiomeFieldUpdate::Features(v) => {
            biome.features = v
                .iter()
                .map(|feature| BiomeFeature {
                    step: feature.step,
                    id: feature.id.trim().to_string(),
                })
                .collect();
        }
    }
}

fn valid_version(value: &str) -> bool {
    let parts: Vec<&str> = value.trim().split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

fn apply_step(project: &mut ModProject, command: Command) -> Result<AppliedStep, BusError> {
    let spec = command.spec();
    let forward = command.clone();
    let result = apply_step_inner(project, command, &spec, &forward)?;
    Ok(result)
}

fn apply_step_inner(
    project: &mut ModProject,
    command: Command,
    spec: &crate::command::CommandSpec,
    forward: &Command,
) -> Result<AppliedStep, BusError> {
    match command {
        Command::CreateItem {
            id,
            name_fa,
            name_en,
            max_stack,
        } => {
            unique_registry_id(project, "item", &id, None)?;
            require_mod_namespace(project, &id, "item")?;
            if name_fa.trim().is_empty() && name_en.trim().is_empty() {
                return Err(BusError::requires(
                    "یه اسم فارسی یا انگلیسی برای آیتم بنویس.",
                    Some("nameFa"),
                    "nameFa and nameEn are both empty",
                ));
            }
            let max_stack = max_stack.unwrap_or(64);
            if max_stack == 0 || max_stack > 99 {
                return Err(BusError::requires(
                    "تعداد توی هر دسته باید بین ۱ تا ۹۹ باشه.",
                    Some("maxStack"),
                    "max_stack outside 1..=99",
                ));
            }
            let uuid = create_uuid();
            let node = ItemNode {
                uuid: uuid.clone(),
                id,
                name_fa,
                name_en,
                max_stack,
                rarity: Rarity::Common,
                glint: false,
                fire_resistant: false,
                lore: Vec::new(),
                tooltip_color: None,
                texture_ref: None,
                model_ref: None,
                creative_tab: project.meta.mod_id.clone(),
            };
            let label_fa = format!("آیتم «{}» ساخته شد", node.display_name());
            project.nodes.insert(uuid.clone(), Node::Item(node));
            if !matches!(project.nodes.get(&uuid), Some(Node::Item(_))) {
                return Err(BusError::ensures(
                    "آیتم ساخته‌شده توی پروژه نیست.",
                    None,
                    "insert failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid: uuid.clone() },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetItemField { uuid, update } => {
            let Some(existing) = project.item(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این آیتم پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("item {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let inverse_update = item_inverse(&existing, &update);
            let mut updated = existing.clone();
            match &update {
                ItemFieldUpdate::NameFa(v) => {
                    if v.trim().is_empty() && updated.name_en.trim().is_empty() {
                        return Err(BusError::requires(
                            "اسم آیتم نمی‌تونه خالی باشه.",
                            Some("nameFa"),
                            "nameFa empty while nameEn empty",
                        ));
                    }
                    updated.name_fa = v.clone();
                }
                ItemFieldUpdate::NameEn(v) => {
                    if v.trim().is_empty() && updated.name_fa.trim().is_empty() {
                        return Err(BusError::requires(
                            "اسم انگلیسی آیتم نمی‌تونه خالی باشه.",
                            Some("nameEn"),
                            "nameEn empty while nameFa empty",
                        ));
                    }
                    updated.name_en = v.clone();
                }
                ItemFieldUpdate::MaxStack(v) => {
                    if *v == 0 || *v > 99 {
                        return Err(BusError::requires(
                            "تعداد توی هر دسته باید بین ۱ تا ۹۹ باشه.",
                            Some("maxStack"),
                            "maxStack outside 1..=99",
                        ));
                    }
                    updated.max_stack = *v;
                }
                ItemFieldUpdate::Rarity(v) => updated.rarity = *v,
                ItemFieldUpdate::Glint(v) => updated.glint = *v,
                ItemFieldUpdate::FireResistant(v) => updated.fire_resistant = *v,
                ItemFieldUpdate::Lore(v) => updated.lore = v.clone(),
                ItemFieldUpdate::TooltipColor(v) => {
                    if let Some(color) = v {
                        if !valid_hex_color(color) {
                            return Err(BusError::requires(
                                "رنگ باید شبیه #ffb454 باشه (علامت # و شش رقم انگلیسی).",
                                Some("tooltipColor"),
                                "invalid hex color",
                            ));
                        }
                    }
                    updated.tooltip_color = v.clone();
                }
                ItemFieldUpdate::TextureRef(v) => {
                    require_texture_ref(project, v, &uuid)?;
                    updated.texture_ref = v.clone();
                }
                ItemFieldUpdate::ModelRef(v) => {
                    require_model_ref(project, v, &uuid)?;
                    updated.model_ref = v.clone();
                }
                ItemFieldUpdate::CreativeTab(v) => {
                    if v.trim().is_empty() {
                        return Err(BusError::requires(
                            "تبِ بخش خلاقیت نمی‌تونه خالی باشه.",
                            Some("creativeTab"),
                            "creativeTab empty",
                        ));
                    }
                    updated.creative_tab = v.clone();
                }
            }
            let label_fa = format!(
                "{} آیتم «{}» عوض شد",
                item_field_fa(&update),
                existing.display_name()
            );
            project.nodes.insert(uuid.clone(), Node::Item(updated));
            if !matches!(project.nodes.get(&uuid), Some(Node::Item(_))) {
                return Err(BusError::ensures(
                    "تغییر آیتم اعمال نشد.",
                    None,
                    "postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::SetItemField {
                    uuid,
                    update: inverse_update,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateBlock {
            id,
            name_fa,
            name_en,
            hardness,
            texture_ref,
        } => {
            unique_registry_id(project, "block", &id, None)?;
            require_mod_namespace(project, &id, "block")?;
            if name_fa.trim().is_empty() && name_en.trim().is_empty() {
                return Err(BusError::requires(
                    "یه اسم فارسی یا انگلیسی برای بلوک بنویس.",
                    Some("nameFa"),
                    "nameFa and nameEn are both empty",
                ));
            }
            let hardness = hardness.unwrap_or(3.0);
            if !(0.0..=100.0).contains(&hardness) || hardness.is_nan() {
                return Err(BusError::requires(
                    "سختی بلوک باید بین ۰ تا ۱۰۰ باشه.",
                    Some("hardness"),
                    "hardness outside 0..=100",
                ));
            }
            require_texture_ref(project, &texture_ref, "")?;
            let uuid = create_uuid();
            let node = BlockNode {
                uuid: uuid.clone(),
                id,
                name_fa,
                name_en,
                hardness,
                resistance: hardness.max(1.0),
                tool: BlockTool::None,
                tool_tier: ToolTier::Wood,
                light: 0,
                sound_group: "stone".to_string(),
                map_color: "stone".to_string(),
                shape: BlockShape::Cube,
                blockstate_props: Default::default(),
                loot_ref: None,
                tags: Vec::new(),
                texture_ref,
                model_ref: None,
                creative_tab: project.meta.mod_id.clone(),
            };
            let label_fa = format!("بلوک «{}» ساخته شد", node.display_name());
            project.nodes.insert(uuid.clone(), Node::Block(node));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid: uuid.clone() },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetBlockField { uuid, update } => {
            let Some(existing) = project.block(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این بلوک پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("block {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let inverse_update = block_inverse(&existing, &update);
            let mut updated = existing.clone();
            match &update {
                BlockFieldUpdate::NameFa(v) => {
                    if v.trim().is_empty() && updated.name_en.trim().is_empty() {
                        return Err(BusError::requires(
                            "اسم بلوک نمی‌تونه خالی باشه.",
                            Some("nameFa"),
                            "nameFa empty while nameEn empty",
                        ));
                    }
                    updated.name_fa = v.clone();
                }
                BlockFieldUpdate::NameEn(v) => {
                    if v.trim().is_empty() && updated.name_fa.trim().is_empty() {
                        return Err(BusError::requires(
                            "اسم انگلیسی بلوک نمی‌تونه خالی باشه.",
                            Some("nameEn"),
                            "nameEn empty while nameFa empty",
                        ));
                    }
                    updated.name_en = v.clone();
                }
                BlockFieldUpdate::Hardness(v) => {
                    if !(0.0..=100.0).contains(v) || v.is_nan() {
                        return Err(BusError::requires(
                            "سختی بلوک باید بین ۰ تا ۱۰۰ باشه.",
                            Some("hardness"),
                            "hardness outside 0..=100",
                        ));
                    }
                    updated.hardness = *v;
                }
                BlockFieldUpdate::Resistance(v) => {
                    if !(0.0..=100.0).contains(v) || v.is_nan() {
                        return Err(BusError::requires(
                            "مقاومت بلوک در برابر انفجار باید بین ۰ تا ۱۰۰ باشه.",
                            Some("resistance"),
                            "resistance outside 0..=100",
                        ));
                    }
                    updated.resistance = *v;
                }
                BlockFieldUpdate::Tool(v) => updated.tool = *v,
                BlockFieldUpdate::ToolTier(v) => updated.tool_tier = *v,
                BlockFieldUpdate::Light(v) => {
                    if *v > 15 {
                        return Err(BusError::requires(
                            "نور بلوک باید بین ۰ تا ۱۵ باشه.",
                            Some("light"),
                            "light > 15",
                        ));
                    }
                    updated.light = *v;
                }
                BlockFieldUpdate::SoundGroup(v) => updated.sound_group = v.clone(),
                BlockFieldUpdate::MapColor(v) => updated.map_color = v.clone(),
                BlockFieldUpdate::Shape(v) => updated.shape = *v,
                BlockFieldUpdate::BlockstateProps(v) => updated.blockstate_props = v.clone(),
                BlockFieldUpdate::LootRef(v) => {
                    if let Some(l) = v {
                        if !matches!(project.nodes.get(l), Some(Node::LootTable(_))) {
                            return Err(BusError::requires(
                                "جدول لوت انتخاب‌شده پیدا نشد.",
                                Some("lootRef"),
                                format!("loot ref {l} missing or not a LootTable"),
                            ));
                        }
                    }
                    updated.loot_ref = v.clone();
                }
                BlockFieldUpdate::Tags(v) => {
                    if v.iter().any(|t| t.trim().is_empty()) {
                        return Err(BusError::requires(
                            "اسم تگ نمی‌تونه خالی باشه.",
                            Some("tags"),
                            "empty tag",
                        ));
                    }
                    updated.tags = v.clone();
                }
                BlockFieldUpdate::TextureRef(v) => {
                    require_texture_ref(project, v, &uuid)?;
                    updated.texture_ref = v.clone();
                }
                BlockFieldUpdate::ModelRef(v) => {
                    require_model_ref(project, v, &uuid)?;
                    updated.model_ref = v.clone();
                }
                BlockFieldUpdate::CreativeTab(v) => {
                    if v.trim().is_empty() {
                        return Err(BusError::requires(
                            "تبِ بخش خلاقیت نمی‌تونه خالی باشه.",
                            Some("creativeTab"),
                            "creativeTab empty",
                        ));
                    }
                    updated.creative_tab = v.clone();
                }
            }
            let label_fa = format!(
                "{} بلوک «{}» عوض شد",
                block_field_fa(&update),
                existing.display_name()
            );
            project.nodes.insert(uuid.clone(), Node::Block(updated));
            if !matches!(project.nodes.get(&uuid), Some(Node::Block(_))) {
                return Err(BusError::ensures(
                    "تغییر بلوک اعمال نشد.",
                    None,
                    "postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::SetBlockField {
                    uuid,
                    update: inverse_update,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::GenerateBlockFamily {
            base_uuid,
            variants,
        } => {
            let Some(base) = project.block(&base_uuid).cloned() else {
                return Err(BusError::requires(
                    "بلوک پایه پیدا نشد؛ شاید حذف شده.",
                    Some("baseUuid"),
                    format!("base block {base_uuid} not found"),
                ));
            };
            let keys: Vec<String> = match variants {
                Some(list) => list,
                None => crate::family::FAMILY_VARIANTS
                    .iter()
                    .map(|s| s.key.to_string())
                    .collect(),
            };
            if keys.is_empty() {
                return Err(BusError::requires(
                    "حداقل یکی از تکه‌های خانواده رو انتخاب کن.",
                    Some("variants"),
                    "empty family variant list",
                ));
            }
            let mut specs = Vec::new();
            let mut seen = std::collections::BTreeSet::new();
            for key in &keys {
                let Some(spec) = crate::family::find_spec(key) else {
                    return Err(BusError::requires(
                        format!("تکهٔ «{key}» توی خانوادهٔ بلوک‌ها نیست."),
                        Some("variants"),
                        format!("unknown family variant {key:?}"),
                    ));
                };
                if !seen.insert(spec.key) {
                    return Err(BusError::requires(
                        "یه تکه دو بار انتخاب شده.",
                        Some("variants"),
                        format!("duplicate family variant {}", spec.key),
                    ));
                }
                specs.push(spec);
            }
            let mut created = Vec::new();
            for spec in &specs {
                let id = crate::family::variant_id(&base.id, spec);
                unique_registry_id(project, "block", &id, None)?;
                let uuid = create_uuid();
                let node = crate::family::make_variant(&base, spec, uuid);
                project
                    .nodes
                    .insert(node.uuid.clone(), Node::Block(node.clone()));
                created.push(node);
            }
            let all_ok = created.iter().all(|b| {
                project
                    .block(&b.uuid)
                    .map(|stored| stored == b)
                    .unwrap_or(false)
            });
            if !all_ok {
                return Err(BusError::ensures(
                    "ساختن خانوادهٔ بلوک کامل نشد.",
                    None,
                    "family postcondition failed",
                ));
            }
            let label_fa = format!(
                "خانوادهٔ {}-تکهٔ «{}» ساخته شد",
                created.len(),
                base.display_name()
            );
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RemoveBlockFamily { nodes: created },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RemoveBlockFamily { nodes } => {
            for node in &nodes {
                let Some(existing) = project.nodes.get(&node.uuid) else {
                    return Err(BusError::requires(
                        "یکی از تکه‌های خانواده پیدا نشد.",
                        None,
                        format!("family block {} missing", node.uuid),
                    ));
                };
                if existing != &Node::Block(node.clone()) {
                    return Err(BusError::requires(
                        "یکی از تکه‌های خانواده عوض شده؛ نمی‌شه یک‌جا برداشتش.",
                        None,
                        format!("family block {} changed", node.uuid),
                    ));
                }
                let refs = referrers_of(project, &node.uuid);
                if !refs.is_empty() {
                    return Err(BusError::requires(
                        "اول استفاده‌های این تکهٔ خانواده رو از پروژه بردار.",
                        None,
                        format!("family block {} is referenced", node.uuid),
                    ));
                }
            }
            for node in &nodes {
                project.nodes.remove(&node.uuid);
            }
            if nodes.iter().any(|b| project.nodes.contains_key(&b.uuid)) {
                return Err(BusError::ensures(
                    "برداشتن خانوادهٔ بلوک کامل نشد.",
                    None,
                    "remove family postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreBlockFamily {
                    nodes: nodes.clone(),
                },
                label_fa: format!("{} تکه از خانوادهٔ بلوک برداشته شد", nodes.len()),
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreBlockFamily { nodes } => {
            for node in &nodes {
                if project.nodes.contains_key(&node.uuid) {
                    return Err(BusError::requires(
                        "یکی از تکه‌های خانواده از قبل توی پروژه هست.",
                        None,
                        format!("family block {} already present", node.uuid),
                    ));
                }
            }
            for node in &nodes {
                project
                    .nodes
                    .insert(node.uuid.clone(), Node::Block(node.clone()));
            }
            if nodes.iter().any(|b| project.block(&b.uuid) != Some(b)) {
                return Err(BusError::ensures(
                    "برگرداندن خانوادهٔ بلوک انجام نشد.",
                    None,
                    "restore family postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RemoveBlockFamily {
                    nodes: nodes.clone(),
                },
                label_fa: format!("{} تکه از خانوادهٔ بلوک برگشت", nodes.len()),
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateTexture {
            id,
            size,
            fill_rgba,
            provenance,
        } => {
            unique_registry_id(project, "texture", &id, None)?;
            require_mod_namespace(project, &id, "texture")?;
            if !matches!(size, 16 | 32 | 64 | 128) {
                return Err(BusError::requires(
                    "اندازهٔ بافت باید ۱۶، ۳۲، ۶۴ یا ۱۲۸ پیکسل باشه.",
                    Some("size"),
                    "texture size not in {16,32,64,128}",
                ));
            }
            let count = (size as usize) * (size as usize);
            let mut pixels = Vec::with_capacity(count * 4);
            for _ in 0..count {
                pixels.extend_from_slice(&fill_rgba);
            }
            let uuid = create_uuid();
            let palette = vec![format!(
                "#{:02x}{:02x}{:02x}",
                fill_rgba[0], fill_rgba[1], fill_rgba[2]
            )];
            let provenance = provenance.unwrap_or_default();
            require_valid_provenance(&provenance)?;
            let node = TextureNode {
                uuid: uuid.clone(),
                id: id.clone(),
                size,
                pixels,
                palette,
                provenance,
            };
            project.nodes.insert(uuid.clone(), Node::Texture(node));
            let check = project
                .texture(&uuid)
                .map(|t| t.pixels.len() == count * 4)
                .unwrap_or(false);
            if !check {
                return Err(BusError::ensures(
                    "بافت ساخته شد ولی تعداد پیکسل‌هاش درست نیست.",
                    Some("pixels"),
                    "pixel buffer length mismatch",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid: uuid.clone() },
                label_fa: format!("بافت «{id}» ساخته شد"),
                label_en: spec.name_en.to_string(),
            })
        }
        Command::PaintTexturePixels { uuid, pixels } => {
            let Some(existing) = project.texture(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این بافت پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("texture {uuid} not found"),
                )
                .with_node(&uuid));
            };
            if pixels.is_empty() {
                return Err(BusError::requires(
                    "هیچ پیکسلی برای رنگ کردن نیست.",
                    Some("pixels"),
                    "empty pixel batch",
                ));
            }
            let mut updated = existing.clone();
            let mut inverse_patches: Vec<PixelPatch> = Vec::with_capacity(pixels.len());
            for patch in &pixels {
                if patch.x >= existing.size || patch.y >= existing.size {
                    return Err(BusError::requires(
                        "این پیکسل بیرون از بافت افتاده.",
                        Some("pixels"),
                        format!("pixel ({},{}) outside {}", patch.x, patch.y, existing.size),
                    ));
                }
                let idx = ((patch.y as usize) * (existing.size as usize) + (patch.x as usize)) * 4;
                let old = [
                    updated.pixels[idx],
                    updated.pixels[idx + 1],
                    updated.pixels[idx + 2],
                    updated.pixels[idx + 3],
                ];
                inverse_patches.push(PixelPatch {
                    x: patch.x,
                    y: patch.y,
                    rgba: old,
                });
                updated.pixels[idx..idx + 4].copy_from_slice(&patch.rgba);
            }
            inverse_patches.reverse();
            let label_fa = format!("{} پیکسل از بافت «{}» رنگ شد", pixels.len(), existing.id);
            project.nodes.insert(uuid.clone(), Node::Texture(updated));
            let after = project.texture(&uuid).map(|t| t.pixels.len()).unwrap_or(0);
            if after != existing.pixels.len() {
                return Err(BusError::ensures(
                    "اندازهٔ بافت بعد از رنگ کردن عوض شد.",
                    Some("pixels"),
                    "pixel len changed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::PaintTexturePixels {
                    uuid,
                    pixels: inverse_patches,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::GenerateTexture {
            uuid,
            generator,
            seed,
            palette,
        } => {
            let Some(existing) = project.texture(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این بافت پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("texture {uuid} not found"),
                )
                .with_node(&uuid));
            };
            if !crate::texture::GENERATORS.contains(&generator.as_str()) {
                return Err(BusError::requires(
                    "این نوع بافت خودکار رو نمی‌شناسم؛ یکی از گزینه‌های خودمون رو انتخاب کن.",
                    Some("generator"),
                    format!("unknown generator {generator}"),
                ));
            }
            if !palette.is_empty() && !crate::texture::valid_palette(&palette) {
                return Err(BusError::requires(
                    "یکی از رنگ‌های پالت درست نیست. رنگ‌ها باید شبیه #ffb454 باشن.",
                    Some("palette"),
                    "invalid palette hex color",
                ));
            }
            let (pixels, palette_used, note) =
                crate::texture::generate_texture(existing.size, &generator, seed, &palette)
                    .map_err(|e| {
                        BusError::requires("ساختن بافت خودکار نشد.", Some("generator"), e)
                    })?;
            let provenance = crate::ir::Provenance {
                source: format!("procedural:{generator}"),
                author: "سازندهٔ خودکار بلاکیا".to_string(),
                license: "CC0-1.0".to_string(),
                url: None,
                date: "2026-12-25".to_string(),
                note,
            };
            let mut updated = existing.clone();
            updated.pixels = pixels;
            updated.palette = palette_used;
            updated.provenance = provenance;
            if updated.pixels.len() != (updated.size as usize) * (updated.size as usize) * 4 {
                return Err(BusError::ensures(
                    "تعداد پیکسل‌های بافت خودکار با اندازه‌اش جور نشد.",
                    Some("pixels"),
                    "generated pixel length mismatch",
                ));
            }
            let inverse = Command::RestoreTextureState {
                uuid: uuid.clone(),
                pixels: existing.pixels.clone(),
                palette: existing.palette.clone(),
                provenance: existing.provenance.clone(),
            };
            let label_fa = format!("بافت «{}» با «{generator}» ساخته شد", existing.id);
            project.nodes.insert(uuid, Node::Texture(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::ShadeTexture { uuid, strength } => {
            let Some(existing) = project.texture(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این بافت پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("texture {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let strength = strength.unwrap_or(1);
            if !(1..=3).contains(&strength) {
                return Err(BusError::requires(
                    "شدت سایه‌دار کردن باید بین ۱ تا ۳ باشه.",
                    Some("strength"),
                    "strength outside 1..=3",
                ));
            }
            let new_pixels =
                crate::texture::shade_texture(existing.size, &existing.pixels, strength);
            let mut updated = existing.clone();
            updated.pixels = new_pixels;
            if updated.pixels.len() != existing.pixels.len() {
                return Err(BusError::ensures(
                    "اندازهٔ بافت بعد از سایه‌دار کردن عوض شد.",
                    Some("pixels"),
                    "shade changed pixel length",
                ));
            }
            let inverse = Command::RestoreTextureState {
                uuid: uuid.clone(),
                pixels: existing.pixels.clone(),
                palette: existing.palette.clone(),
                provenance: existing.provenance.clone(),
            };
            let label_fa = format!("بافت «{}» خوشگل‌تر شد", existing.id);
            project.nodes.insert(uuid, Node::Texture(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetTextureProvenance { uuid, provenance } => {
            let Some(existing) = project.texture(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این بافت پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("texture {uuid} not found"),
                )
                .with_node(&uuid));
            };
            require_valid_provenance(&provenance)?;
            let inverse = Command::SetTextureProvenance {
                uuid: uuid.clone(),
                provenance: existing.provenance.clone(),
            };
            let mut updated = existing.clone();
            updated.provenance = provenance;
            let label_fa = format!("منبع بافت «{}» ثبت شد", existing.id);
            project.nodes.insert(uuid, Node::Texture(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreTextureState {
            uuid,
            pixels,
            palette,
            provenance,
        } => {
            let Some(existing) = project.texture(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این بافت پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("texture {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let expected = (existing.size as usize) * (existing.size as usize) * 4;
            if pixels.len() != expected {
                return Err(BusError::requires(
                    "تعداد پیکسل‌های ذخیره‌شده با اندازهٔ بافت جور نیست.",
                    Some("pixels"),
                    "restore pixel length mismatch",
                ));
            }
            require_valid_provenance(&provenance)?;
            if !crate::texture::valid_palette(&palette) {
                return Err(BusError::requires(
                    "پالت ذخیره‌شده درست نیست.",
                    Some("palette"),
                    "invalid palette",
                ));
            }
            let mut updated = existing.clone();
            updated.pixels = pixels;
            updated.palette = palette;
            updated.provenance = provenance;
            let inverse = Command::RestoreTextureState {
                uuid: uuid.clone(),
                pixels: existing.pixels.clone(),
                palette: existing.palette.clone(),
                provenance: existing.provenance.clone(),
            };
            let label_fa = format!("بافت «{}» برگشت", existing.id);
            project.nodes.insert(uuid, Node::Texture(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateRecipe {
            id,
            result,
            result_count,
            recipe_type,
        } => {
            unique_registry_id(project, "recipe", &id, None)?;
            require_mod_namespace(project, &id, "recipe")?;
            if !matches!(
                project.nodes.get(&result),
                Some(Node::Item(_)) | Some(Node::Block(_))
            ) {
                return Err(BusError::requires(
                    "نتیجهٔ دستور ساخت پیدا نشد. یه آیتم یا بلوک انتخاب کن.",
                    Some("result"),
                    format!("recipe result {result} missing"),
                ));
            }
            let result_count = result_count.unwrap_or(1);
            if result_count == 0 || result_count > 64 {
                return Err(BusError::requires(
                    "تعداد خروجی باید بین ۱ تا ۶۴ باشه.",
                    Some("resultCount"),
                    "result_count outside 1..=64",
                ));
            }
            let uuid = create_uuid();
            let node = RecipeNode {
                uuid: uuid.clone(),
                id: id.clone(),
                recipe_type: recipe_type.unwrap_or(RecipeType::Shaped),
                grid: RecipeNode::empty_grid(),
                result: Some(result),
                result_count,
                group: None,
            };
            let grid_ok = node.grid.len() == 9;
            project.nodes.insert(uuid.clone(), Node::Recipe(node));
            if !grid_ok {
                return Err(BusError::ensures(
                    "جدول دستور ساخت ۹ خانه‌ای نشد.",
                    None,
                    "grid != 9",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid: uuid.clone() },
                label_fa: format!("دستور ساخت «{id}» ساخته شد"),
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetRecipeCell { uuid, x, y, value } => {
            let Some(existing) = project.recipe(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این دستور ساخت پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("recipe {uuid} not found"),
                )
                .with_node(&uuid));
            };
            if x >= 3 || y >= 3 {
                return Err(BusError::requires(
                    "خانهٔ جدول فقط ۳ در ۳ هست.",
                    Some("grid"),
                    format!("cell ({x},{y}) outside 3x3"),
                ));
            }
            if let Some(item_uuid) = &value {
                if !matches!(project.nodes.get(item_uuid), Some(Node::Item(_))) {
                    return Err(BusError::requires(
                        "برای دستور ساخت فقط می‌تونی آیتم بذاری.",
                        Some("grid"),
                        format!("cell ref {item_uuid} is not an item"),
                    ));
                }
            }
            let idx = (y as usize) * 3 + (x as usize);
            let old_value = existing.grid.get(idx).cloned().flatten();
            let mut updated = existing.clone();
            if updated.grid.len() != 9 {
                updated.grid.resize(9, None);
            }
            updated.grid[idx] = value;
            project.nodes.insert(uuid.clone(), Node::Recipe(updated));
            let after = project.recipe(&uuid).map(|r| r.grid.len()).unwrap_or(0);
            if after != 9 {
                return Err(BusError::ensures(
                    "جدول دستور ساخت ۹ خانه‌ای نشد.",
                    None,
                    "grid != 9",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::SetRecipeCell {
                    uuid,
                    x,
                    y,
                    value: old_value,
                },
                label_fa: format!("خانهٔ ({},{}) دستور ساخت عوض شد", x + 1, y + 1),
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateMob {
            id,
            name_fa,
            name_en,
            behavior,
            max_health,
            width,
            height,
            texture_ref,
        } => {
            unique_registry_id(project, "mob", &id, None)?;
            require_mod_namespace(project, &id, "mob")?;
            if name_fa.trim().is_empty() && name_en.trim().is_empty() {
                return Err(BusError::requires(
                    "یه اسم فارسی یا انگلیسی برای موجود بنویس.",
                    Some("nameFa"),
                    "mob name fa/en both empty",
                ));
            }
            let behavior = behavior.unwrap_or(MobBehavior::Neutral);
            let default_group = match behavior {
                MobBehavior::Hostile => SpawnGroup::Monster,
                MobBehavior::Neutral | MobBehavior::Passive => SpawnGroup::Creature,
            };
            // Anti-flooding defaults: hostile mobs only at night/dark, passive
            // creatures only by day/bright, ambient mobs in the dark any time.
            let (default_time, default_light) = match default_group {
                SpawnGroup::Monster => (crate::ir::SpawnTime::Night, crate::ir::SpawnLight::Dark),
                SpawnGroup::Creature => (crate::ir::SpawnTime::Day, crate::ir::SpawnLight::Bright),
                SpawnGroup::Ambient => (crate::ir::SpawnTime::Any, crate::ir::SpawnLight::Dark),
            };
            let node = MobNode {
                uuid: create_uuid(),
                id: id.clone(),
                name_fa: name_fa.trim().to_string(),
                name_en: name_en.trim().to_string(),
                behavior,
                max_health: max_health.unwrap_or(20.0),
                attack_damage: 2.0,
                movement_speed: 0.25,
                armor: 0.0,
                knockback_resistance: 0.0,
                width: width.unwrap_or(0.6),
                height: height.unwrap_or(1.8),
                eye_height: 1.53,
                ambient_sound: "minecraft:entity.zombie.ambient".to_string(),
                hurt_sound: "minecraft:entity.generic.hurt".to_string(),
                death_sound: "minecraft:entity.generic.death".to_string(),
                texture_ref,
                model_ref: None,
                spawn: MobSpawn {
                    group: default_group,
                    weight: 10,
                    min_group: 1,
                    max_group: 3,
                    biomes: vec!["minecraft:plains".to_string()],
                    dimension: crate::ir::SpawnDimension::Overworld,
                    time: default_time,
                    light: default_light,
                },
                drops: Vec::new(),
                sentences: Vec::new(),
                tameable: false,
                breedable: false,
                rideable: false,
                tame_item: String::new(),
                breed_item: String::new(),
            };
            validate_mob_core(project, &node)?;
            project
                .nodes
                .insert(node.uuid.clone(), Node::Mob(node.clone()));
            let label_fa = format!("موجود «{}» ساخته شد", node.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode {
                    uuid: node.uuid.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetMobField { uuid, update } => {
            let Some(existing) = project.mob(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این موجود پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("mob {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let inverse_update = match &update {
                MobFieldUpdate::NameFa(_) => MobFieldUpdate::NameFa(existing.name_fa.clone()),
                MobFieldUpdate::NameEn(_) => MobFieldUpdate::NameEn(existing.name_en.clone()),
                MobFieldUpdate::Behavior(_) => MobFieldUpdate::Behavior(existing.behavior),
                MobFieldUpdate::MaxHealth(_) => MobFieldUpdate::MaxHealth(existing.max_health),
                MobFieldUpdate::AttackDamage(_) => {
                    MobFieldUpdate::AttackDamage(existing.attack_damage)
                }
                MobFieldUpdate::MovementSpeed(_) => {
                    MobFieldUpdate::MovementSpeed(existing.movement_speed)
                }
                MobFieldUpdate::Armor(_) => MobFieldUpdate::Armor(existing.armor),
                MobFieldUpdate::KnockbackResistance(_) => {
                    MobFieldUpdate::KnockbackResistance(existing.knockback_resistance)
                }
                MobFieldUpdate::Width(_) => MobFieldUpdate::Width(existing.width),
                MobFieldUpdate::Height(_) => MobFieldUpdate::Height(existing.height),
                MobFieldUpdate::EyeHeight(_) => MobFieldUpdate::EyeHeight(existing.eye_height),
                MobFieldUpdate::AmbientSound(_) => {
                    MobFieldUpdate::AmbientSound(existing.ambient_sound.clone())
                }
                MobFieldUpdate::HurtSound(_) => {
                    MobFieldUpdate::HurtSound(existing.hurt_sound.clone())
                }
                MobFieldUpdate::DeathSound(_) => {
                    MobFieldUpdate::DeathSound(existing.death_sound.clone())
                }
                MobFieldUpdate::TextureRef(_) => {
                    MobFieldUpdate::TextureRef(existing.texture_ref.clone())
                }
                MobFieldUpdate::ModelRef(_) => MobFieldUpdate::ModelRef(existing.model_ref.clone()),
                MobFieldUpdate::Spawn(_) => MobFieldUpdate::Spawn(existing.spawn.clone()),
                MobFieldUpdate::Drops(_) => MobFieldUpdate::Drops(existing.drops.clone()),
            };
            let mut next = existing.clone();
            apply_mob_update(project, &mut next, &update)?;
            validate_mob_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Mob(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::SetMobField {
                    uuid,
                    update: inverse_update,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreMobState { mob } => {
            let existing = project.mob(&mob.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreMobState { mob: old },
                None => Command::DeleteNode {
                    uuid: mob.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(mob.uuid.clone(), Node::Mob(mob.clone()));
            let label_fa = format!("موجود «{}» برگشت", mob.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::AddBehaviorSentence {
            mob_uuid,
            trigger,
            action,
            condition,
            condition_value,
            item,
            radius,
            cooldown_secs,
        } => {
            let Some(existing) = project.mob(&mob_uuid).cloned() else {
                return Err(BusError::requires(
                    "این موجود پیدا نشد؛ شاید حذف شده.",
                    Some("mobUuid"),
                    format!("mob {mob_uuid} not found"),
                ));
            };
            let sentence = crate::ir::BehaviorSentence {
                trigger,
                action,
                condition: condition.unwrap_or(crate::ir::SentenceCondition::None),
                condition_value: condition_value.unwrap_or(30.0),
                item: item.unwrap_or_default().trim().to_string(),
                radius: radius.unwrap_or(8.0),
                cooldown_secs: cooldown_secs.unwrap_or(1.0),
            };
            validate_behavior_sentence(&sentence, existing.sentences.len())?;
            let mut next = existing.clone();
            next.sentences.push(sentence.clone());
            validate_mob_core(project, &next)?;
            let name = existing.display_name();
            project.nodes.insert(mob_uuid, Node::Mob(next));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreMobState { mob: existing },
                label_fa: format!(
                    "جملهٔ «{}» به «{name}» اضافه شد",
                    sentence.trigger.label_fa()
                ),
                label_en: spec.name_en.to_string(),
            })
        }
        Command::ReorderBehavior { mob_uuid, from, to } => {
            let Some(existing) = project.mob(&mob_uuid).cloned() else {
                return Err(BusError::requires(
                    "این موجود پیدا نشد؛ شاید حذف شده.",
                    Some("mobUuid"),
                    format!("mob {mob_uuid} not found"),
                ));
            };
            let len = existing.sentences.len();
            if from >= len || to >= len || len == 0 {
                return Err(BusError::requires(
                    "جای جمله‌ها درست نیست؛ دوباره انتخاب کن.",
                    Some("to"),
                    format!("reorder indices {from}->{to} out of range 0..{len}"),
                ));
            }
            let mut next = existing.clone();
            let moved = next.sentences.remove(from);
            next.sentences.insert(to, moved);
            let name = existing.display_name();
            project.nodes.insert(mob_uuid.clone(), Node::Mob(next));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::ReorderBehavior {
                    mob_uuid: mob_uuid.clone(),
                    from: to,
                    to: from,
                },
                label_fa: format!("اولویت رفتار «{name}» عوض شد"),
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RemoveBehaviorSentence { mob_uuid, index } => {
            let Some(existing) = project.mob(&mob_uuid).cloned() else {
                return Err(BusError::requires(
                    "این موجود پیدا نشد؛ شاید حذف شده.",
                    Some("mobUuid"),
                    format!("mob {mob_uuid} not found"),
                ));
            };
            if index >= existing.sentences.len() {
                return Err(BusError::requires(
                    "این جمله توی لیست موجود نیست.",
                    Some("index"),
                    format!("sentence index {index} out of range"),
                ));
            }
            let mut next = existing.clone();
            next.sentences.remove(index);
            let name = existing.display_name();
            project.nodes.insert(mob_uuid.clone(), Node::Mob(next));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreMobState { mob: existing },
                label_fa: format!("جملهٔ {} «{name}» حذف شد", index + 1),
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetMobPreset {
            uuid,
            preset,
            enabled,
            item,
        } => {
            let Some(existing) = project.mob(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این موجود پیدا نشد؛ شاید حذف شده.",
                    Some("uuid"),
                    format!("mob {uuid} not found"),
                ));
            };
            let mut next = existing.clone();
            let cleaned = item
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            match preset {
                crate::ir::MobPresetKind::Tame => {
                    if enabled {
                        let Some(id) = cleaned.as_deref() else {
                            return Err(BusError::requires(
                                "برای رام‌شدن باید آیتمی که بازیکن دستش می‌گیره رو انتخاب کنی.",
                                Some("item"),
                                "tame preset requires item",
                            ));
                        };
                        if validate_registry_id(id).is_err() {
                            return Err(BusError::requires(
                                "شناسهٔ آیتم رام‌شدن باید شبیه firecraft:ember_shard باشه.",
                                Some("item"),
                                format!("invalid tame item {id:?}"),
                            ));
                        }
                        next.tame_item = id.to_string();
                    } else if let Some(id) = cleaned {
                        if validate_registry_id(&id).is_err() {
                            return Err(BusError::requires(
                                "شناسهٔ آیتم رام‌شدن باید شبیه firecraft:ember_shard باشه.",
                                Some("item"),
                                format!("invalid tame item {id:?}"),
                            ));
                        }
                        next.tame_item = id;
                    }
                    next.tameable = enabled;
                }
                crate::ir::MobPresetKind::Breed => {
                    if enabled {
                        let Some(id) = cleaned.as_deref() else {
                            return Err(BusError::requires(
                                "برای تولیدمثل باید آیتم غذا رو انتخاب کنی.",
                                Some("item"),
                                "breed preset requires item",
                            ));
                        };
                        if validate_registry_id(id).is_err() {
                            return Err(BusError::requires(
                                "شناسهٔ آیتم تولیدمثل باید شبیه firecraft:ember_shard باشه.",
                                Some("item"),
                                format!("invalid breed item {id:?}"),
                            ));
                        }
                        next.breed_item = id.to_string();
                    } else if let Some(id) = cleaned {
                        if validate_registry_id(&id).is_err() {
                            return Err(BusError::requires(
                                "شناسهٔ آیتم تولیدمثل باید شبیه firecraft:ember_shard باشه.",
                                Some("item"),
                                format!("invalid breed item {id:?}"),
                            ));
                        }
                        next.breed_item = id;
                    }
                    next.breedable = enabled;
                }
                crate::ir::MobPresetKind::Ride => {
                    next.rideable = enabled;
                }
            }
            validate_mob_core(project, &next)?;
            let name = existing.display_name();
            project.nodes.insert(uuid, Node::Mob(next));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreMobState { mob: existing },
                label_fa: format!(
                    "پیش‌تنظیم «{}» «{name}» {} شد",
                    preset.label_fa(),
                    if enabled { "روشن" } else { "خاموش" }
                ),
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateBiome {
            id,
            name_fa,
            name_en,
            dimension,
        } => {
            unique_registry_id(project, "biome", &id, None)?;
            require_mod_namespace(project, &id, "biome")?;
            let node = crate::biome::default_biome(
                create_uuid(),
                id.clone(),
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
                dimension.unwrap_or(crate::ir::SpawnDimension::Overworld),
            );
            validate_biome_core(project, &node)?;
            project
                .nodes
                .insert(node.uuid.clone(), Node::Biome(node.clone()));
            let label_fa = format!("بایوم «{}» ساخته شد", node.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode {
                    uuid: node.uuid.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetBiomeField { uuid, update } => {
            let Some(existing) = project.biome(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این بایوم پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("biome {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let inverse_update = match &update {
                BiomeFieldUpdate::NameFa(_) => BiomeFieldUpdate::NameFa(existing.name_fa.clone()),
                BiomeFieldUpdate::NameEn(_) => BiomeFieldUpdate::NameEn(existing.name_en.clone()),
                BiomeFieldUpdate::Dimension(_) => BiomeFieldUpdate::Dimension(existing.dimension),
                BiomeFieldUpdate::Temperature(_) => {
                    BiomeFieldUpdate::Temperature(existing.temperature)
                }
                BiomeFieldUpdate::Downfall(_) => BiomeFieldUpdate::Downfall(existing.downfall),
                BiomeFieldUpdate::HasPrecipitation(_) => {
                    BiomeFieldUpdate::HasPrecipitation(existing.has_precipitation)
                }
                BiomeFieldUpdate::SkyColor(_) => {
                    BiomeFieldUpdate::SkyColor(existing.sky_color.clone())
                }
                BiomeFieldUpdate::FogColor(_) => {
                    BiomeFieldUpdate::FogColor(existing.fog_color.clone())
                }
                BiomeFieldUpdate::WaterColor(_) => {
                    BiomeFieldUpdate::WaterColor(existing.water_color.clone())
                }
                BiomeFieldUpdate::GrassColor(_) => {
                    BiomeFieldUpdate::GrassColor(existing.grass_color.clone())
                }
                BiomeFieldUpdate::FoliageColor(_) => {
                    BiomeFieldUpdate::FoliageColor(existing.foliage_color.clone())
                }
                BiomeFieldUpdate::MusicSound(_) => {
                    BiomeFieldUpdate::MusicSound(existing.music_sound.clone())
                }
                BiomeFieldUpdate::MusicMinDelay(_) => {
                    BiomeFieldUpdate::MusicMinDelay(existing.music_min_delay)
                }
                BiomeFieldUpdate::MusicMaxDelay(_) => {
                    BiomeFieldUpdate::MusicMaxDelay(existing.music_max_delay)
                }
                BiomeFieldUpdate::AmbientSound(_) => {
                    BiomeFieldUpdate::AmbientSound(existing.ambient_sound.clone())
                }
                BiomeFieldUpdate::PlacementWeight(_) => {
                    BiomeFieldUpdate::PlacementWeight(existing.placement_weight)
                }
                BiomeFieldUpdate::Spawns(_) => BiomeFieldUpdate::Spawns(existing.spawns.clone()),
                BiomeFieldUpdate::Features(_) => {
                    BiomeFieldUpdate::Features(existing.features.clone())
                }
            };
            let mut next = existing.clone();
            apply_biome_update(&mut next, &update);
            validate_biome_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Biome(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::SetBiomeField {
                    uuid,
                    update: inverse_update,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreBiomeState { biome } => {
            let existing = project.biome(&biome.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreBiomeState { biome: old },
                None => Command::DeleteNode {
                    uuid: biome.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(biome.uuid.clone(), Node::Biome(biome.clone()));
            let label_fa = format!("بایوم «{}» برگشت", biome.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateFeature {
            id,
            name_fa,
            name_en,
            kind,
        } => {
            unique_registry_id(project, "feature", &id, None)?;
            require_mod_namespace(project, &id, "feature")?;
            let node = crate::worldgen::default_feature(
                create_uuid(),
                id.clone(),
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
                kind.unwrap_or(crate::ir::FeatureKind::Ore),
            );
            validate_feature_core(project, &node)?;
            project
                .nodes
                .insert(node.uuid.clone(), Node::Feature(node.clone()));
            let label_fa = format!("فیچر «{}» ساخته شد", node.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode {
                    uuid: node.uuid.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetFeatureField { uuid, update } => {
            let Some(existing) = project.feature(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این فیچر پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("feature {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let inverse_update = match &update {
                FeatureFieldUpdate::NameFa(_) => {
                    FeatureFieldUpdate::NameFa(existing.name_fa.clone())
                }
                FeatureFieldUpdate::NameEn(_) => {
                    FeatureFieldUpdate::NameEn(existing.name_en.clone())
                }
                FeatureFieldUpdate::Kind(_) => FeatureFieldUpdate::Kind(existing.feature_kind),
                FeatureFieldUpdate::Block(_) => FeatureFieldUpdate::Block(existing.block.clone()),
                FeatureFieldUpdate::Replace(_) => {
                    FeatureFieldUpdate::Replace(existing.replace.clone())
                }
                FeatureFieldUpdate::LeafBlock(_) => {
                    FeatureFieldUpdate::LeafBlock(existing.leaf_block.clone())
                }
                FeatureFieldUpdate::MinY(_) => FeatureFieldUpdate::MinY(existing.min_y),
                FeatureFieldUpdate::MaxY(_) => FeatureFieldUpdate::MaxY(existing.max_y),
                FeatureFieldUpdate::VeinsPerChunk(_) => {
                    FeatureFieldUpdate::VeinsPerChunk(existing.veins_per_chunk)
                }
                FeatureFieldUpdate::VeinSize(_) => FeatureFieldUpdate::VeinSize(existing.vein_size),
                FeatureFieldUpdate::DiscardChance(_) => {
                    FeatureFieldUpdate::DiscardChance(existing.discard_chance)
                }
                FeatureFieldUpdate::TreeHeight(_) => {
                    FeatureFieldUpdate::TreeHeight(existing.tree_height)
                }
                FeatureFieldUpdate::TargetBiomes(_) => {
                    FeatureFieldUpdate::TargetBiomes(existing.target_biomes.clone())
                }
                FeatureFieldUpdate::Dimension(_) => {
                    FeatureFieldUpdate::Dimension(existing.dimension)
                }
            };
            let mut next = existing.clone();
            apply_feature_update(&mut next, &update);
            validate_feature_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Feature(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::SetFeatureField {
                    uuid,
                    update: inverse_update,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreFeatureState { feature } => {
            let existing = project.feature(&feature.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreFeatureState { feature: old },
                None => Command::DeleteNode {
                    uuid: feature.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(feature.uuid.clone(), Node::Feature(feature.clone()));
            let label_fa = format!("فیچر «{}» برگشت", feature.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateStructure {
            id,
            name_fa,
            name_en,
            dimension,
        } => {
            unique_registry_id(project, "structure", &id, None)?;
            require_mod_namespace(project, &id, "structure")?;
            let node = crate::worldgen::default_structure(
                create_uuid(),
                id.clone(),
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
                dimension.unwrap_or(crate::ir::SpawnDimension::Overworld),
            );
            validate_structure_core(project, &node)?;
            project
                .nodes
                .insert(node.uuid.clone(), Node::Structure(node.clone()));
            let label_fa = format!("سازهٔ «{}» ساخته شد", node.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode {
                    uuid: node.uuid.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetStructureField { uuid, update } => {
            let Some(existing) = project.structure(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این سازه پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("structure {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let inverse_update = match &update {
                StructureFieldUpdate::NameFa(_) => {
                    StructureFieldUpdate::NameFa(existing.name_fa.clone())
                }
                StructureFieldUpdate::NameEn(_) => {
                    StructureFieldUpdate::NameEn(existing.name_en.clone())
                }
                StructureFieldUpdate::Dimension(_) => {
                    StructureFieldUpdate::Dimension(existing.dimension)
                }
                StructureFieldUpdate::Biomes(_) => {
                    StructureFieldUpdate::Biomes(existing.biomes.clone())
                }
                StructureFieldUpdate::Spacing(_) => StructureFieldUpdate::Spacing(existing.spacing),
                StructureFieldUpdate::Separation(_) => {
                    StructureFieldUpdate::Separation(existing.separation)
                }
                StructureFieldUpdate::Salt(_) => StructureFieldUpdate::Salt(existing.salt),
                StructureFieldUpdate::Size(_) => StructureFieldUpdate::Size(existing.size),
                StructureFieldUpdate::LootTable(_) => {
                    StructureFieldUpdate::LootTable(existing.loot_table.clone())
                }
                StructureFieldUpdate::Blocks(_) => {
                    StructureFieldUpdate::Blocks(existing.blocks.clone())
                }
            };
            let mut next = existing.clone();
            apply_structure_update(&mut next, &update);
            validate_structure_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Structure(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::SetStructureField {
                    uuid,
                    update: inverse_update,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreStructureState { structure } => {
            let existing = project.structure(&structure.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreStructureState { structure: old },
                None => Command::DeleteNode {
                    uuid: structure.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(structure.uuid.clone(), Node::Structure(structure.clone()));
            let label_fa = format!("سازهٔ «{}» برگشت", structure.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateEnchantment {
            id,
            name_fa,
            name_en,
            effect_kind,
        } => {
            unique_registry_id(project, "enchantment", &id, None)?;
            require_mod_namespace(project, &id, "enchantment")?;
            let node = crate::enchant::default_enchantment(
                create_uuid(),
                id.clone(),
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
                effect_kind.unwrap_or(crate::ir::EnchantEffectKind::Damage),
            );
            validate_enchant_core(project, &node)?;
            project
                .nodes
                .insert(node.uuid.clone(), Node::Enchantment(node.clone()));
            let label_fa = format!("طلسم «{}» ساخته شد", node.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode {
                    uuid: node.uuid.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetEnchantField { uuid, update } => {
            let Some(existing) = project.enchantment(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این طلسم پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("enchantment {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let inverse_update = match &update {
                EnchantFieldUpdate::NameFa(_) => {
                    EnchantFieldUpdate::NameFa(existing.name_fa.clone())
                }
                EnchantFieldUpdate::NameEn(_) => {
                    EnchantFieldUpdate::NameEn(existing.name_en.clone())
                }
                EnchantFieldUpdate::MaxLevel(_) => EnchantFieldUpdate::MaxLevel(existing.max_level),
                EnchantFieldUpdate::Weight(_) => EnchantFieldUpdate::Weight(existing.weight),
                EnchantFieldUpdate::AnvilCost(_) => {
                    EnchantFieldUpdate::AnvilCost(existing.anvil_cost)
                }
                EnchantFieldUpdate::MinCostBase(_) => {
                    EnchantFieldUpdate::MinCostBase(existing.min_cost_base)
                }
                EnchantFieldUpdate::MinCostPerLevel(_) => {
                    EnchantFieldUpdate::MinCostPerLevel(existing.min_cost_per_level)
                }
                EnchantFieldUpdate::MaxCostBase(_) => {
                    EnchantFieldUpdate::MaxCostBase(existing.max_cost_base)
                }
                EnchantFieldUpdate::MaxCostPerLevel(_) => {
                    EnchantFieldUpdate::MaxCostPerLevel(existing.max_cost_per_level)
                }
                EnchantFieldUpdate::SupportedItems(_) => {
                    EnchantFieldUpdate::SupportedItems(existing.supported_items.clone())
                }
                EnchantFieldUpdate::PrimaryItems(_) => {
                    EnchantFieldUpdate::PrimaryItems(existing.primary_items.clone())
                }
                EnchantFieldUpdate::Slots(_) => EnchantFieldUpdate::Slots(existing.slots.clone()),
                EnchantFieldUpdate::EffectKind(_) => {
                    EnchantFieldUpdate::EffectKind(existing.effect_kind)
                }
                EnchantFieldUpdate::EffectBase(_) => {
                    EnchantFieldUpdate::EffectBase(existing.effect_base)
                }
                EnchantFieldUpdate::EffectPerLevel(_) => {
                    EnchantFieldUpdate::EffectPerLevel(existing.effect_per_level)
                }
                EnchantFieldUpdate::ExclusiveWith(_) => {
                    EnchantFieldUpdate::ExclusiveWith(existing.exclusive_with.clone())
                }
            };
            let mut next = existing.clone();
            apply_enchant_update(&mut next, &update);
            validate_enchant_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Enchantment(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::SetEnchantField {
                    uuid,
                    update: inverse_update,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreEnchantState { enchantment } => {
            let existing = project.enchantment(&enchantment.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreEnchantState { enchantment: old },
                None => Command::DeleteNode {
                    uuid: enchantment.uuid.clone(),
                },
            };
            project.nodes.insert(
                enchantment.uuid.clone(),
                Node::Enchantment(enchantment.clone()),
            );
            let label_fa = format!("طلسم «{}» برگشت", enchantment.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateEffect {
            id,
            name_fa,
            name_en,
            category,
        } => {
            unique_registry_id(project, "effect", &id, None)?;
            require_mod_namespace(project, &id, "effect")?;
            let node = crate::effect::default_effect(
                create_uuid(),
                id.clone(),
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
                category.unwrap_or(crate::ir::EffectCategory::Beneficial),
            );
            validate_effect_core(project, &node)?;
            project
                .nodes
                .insert(node.uuid.clone(), Node::Effect(node.clone()));
            let label_fa = format!("افکت «{}» ساخته شد", node.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode {
                    uuid: node.uuid.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetEffectField { uuid, update } => {
            let Some(existing) = project.effect(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این افکت پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("effect {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let inverse_update = match &update {
                EffectFieldUpdate::NameFa(_) => EffectFieldUpdate::NameFa(existing.name_fa.clone()),
                EffectFieldUpdate::NameEn(_) => EffectFieldUpdate::NameEn(existing.name_en.clone()),
                EffectFieldUpdate::Category(_) => EffectFieldUpdate::Category(existing.category),
                EffectFieldUpdate::Color(_) => EffectFieldUpdate::Color(existing.color.clone()),
                EffectFieldUpdate::Attribute(_) => EffectFieldUpdate::Attribute(existing.attribute),
                EffectFieldUpdate::ModifierAmount(_) => {
                    EffectFieldUpdate::ModifierAmount(existing.modifier_amount)
                }
                EffectFieldUpdate::ModifierOperation(_) => {
                    EffectFieldUpdate::ModifierOperation(existing.modifier_operation)
                }
                EffectFieldUpdate::TickAction(_) => {
                    EffectFieldUpdate::TickAction(existing.tick_action)
                }
                EffectFieldUpdate::TickAmount(_) => {
                    EffectFieldUpdate::TickAmount(existing.tick_amount)
                }
                EffectFieldUpdate::TickIntervalTicks(_) => {
                    EffectFieldUpdate::TickIntervalTicks(existing.tick_interval_ticks)
                }
                EffectFieldUpdate::DurationSeconds(_) => {
                    EffectFieldUpdate::DurationSeconds(existing.duration_seconds)
                }
                EffectFieldUpdate::IconTextureRef(_) => {
                    EffectFieldUpdate::IconTextureRef(existing.icon_texture_ref.clone())
                }
                EffectFieldUpdate::BrewBasePotion(_) => {
                    EffectFieldUpdate::BrewBasePotion(existing.brew_base_potion.clone())
                }
                EffectFieldUpdate::BrewReagent(_) => {
                    EffectFieldUpdate::BrewReagent(existing.brew_reagent.clone())
                }
            };
            let mut next = existing.clone();
            apply_effect_update(&mut next, &update);
            validate_effect_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Effect(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::SetEffectField {
                    uuid,
                    update: inverse_update,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreEffectState { effect } => {
            let existing = project.effect(&effect.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreEffectState { effect: old },
                None => Command::DeleteNode {
                    uuid: effect.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(effect.uuid.clone(), Node::Effect(effect.clone()));
            let label_fa = format!("افکت «{}» برگشت", effect.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateParticle {
            id,
            name_fa,
            name_en,
            motion,
        } => {
            unique_registry_id(project, "particle", &id, None)?;
            require_mod_namespace(project, &id, "particle")?;
            let node = crate::particle::default_particle(
                create_uuid(),
                id.clone(),
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
                motion.unwrap_or(crate::ir::ParticleMotion::Rise),
            );
            validate_particle_core(project, &node)?;
            project
                .nodes
                .insert(node.uuid.clone(), Node::Particle(node.clone()));
            let label_fa = format!("ذرهٔ «{}» ساخته شد", node.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode {
                    uuid: node.uuid.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetParticleField { uuid, update } => {
            let Some(existing) = project.particle(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این ذره پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("particle {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let inverse_update = match &update {
                ParticleFieldUpdate::NameFa(_) => {
                    ParticleFieldUpdate::NameFa(existing.name_fa.clone())
                }
                ParticleFieldUpdate::NameEn(_) => {
                    ParticleFieldUpdate::NameEn(existing.name_en.clone())
                }
                ParticleFieldUpdate::Motion(_) => ParticleFieldUpdate::Motion(existing.motion),
                ParticleFieldUpdate::Color(_) => ParticleFieldUpdate::Color(existing.color.clone()),
                ParticleFieldUpdate::FrameCount(_) => {
                    ParticleFieldUpdate::FrameCount(existing.frame_count)
                }
                ParticleFieldUpdate::FrameTicks(_) => {
                    ParticleFieldUpdate::FrameTicks(existing.frame_ticks)
                }
                ParticleFieldUpdate::Speed(_) => ParticleFieldUpdate::Speed(existing.speed),
                ParticleFieldUpdate::EmitterKind(_) => {
                    ParticleFieldUpdate::EmitterKind(existing.emitter_kind)
                }
                ParticleFieldUpdate::EmitterTargetUuid(_) => {
                    ParticleFieldUpdate::EmitterTargetUuid(existing.emitter_target_uuid.clone())
                }
            };
            let mut next = existing.clone();
            apply_particle_update(&mut next, &update);
            validate_particle_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Particle(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::SetParticleField {
                    uuid,
                    update: inverse_update,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreParticleState { particle } => {
            let existing = project.particle(&particle.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreParticleState { particle: old },
                None => Command::DeleteNode {
                    uuid: particle.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(particle.uuid.clone(), Node::Particle(particle.clone()));
            let label_fa = format!("ذرهٔ «{}» برگشت", particle.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::ImportSound {
            id,
            name_fa,
            name_en,
            source_base64,
            file_name,
            category,
            license,
            author,
            note,
        } => {
            unique_registry_id(project, "sound", &id, None)?;
            require_mod_namespace(project, &id, "sound")?;
            let bytes = crate::sound::decode_base64(&source_base64).map_err(|e| {
                BusError::requires(
                    "فایل صدا خونده نشد؛ دوباره انتخابش کن.",
                    Some("sourceBase64"),
                    format!("base64 decode failed: {e}"),
                )
            })?;
            if bytes.len() > crate::sound::MAX_OGG_BYTES {
                return Err(BusError::requires(
                    "حجم فایل صدا از ۵۱۲ کیلوبایت بیشتره؛ یه فایل کوتاه‌تر وارد کن.",
                    Some("sourceBase64"),
                    format!("sound {} bytes exceeds cap", bytes.len()),
                ));
            }
            if let Err(detail) = crate::sound::parse_ogg_vorbis(&bytes) {
                return Err(BusError::requires(
                    "فایل باید OGG وربیس باشه (مونو یا استریو، ۸ تا ۴۸ کیلوهرتز). WAV یا MP3 رو اول با Audacity یا ابزار دلخواهت به OGG تبدیل کن و بعد وارد کن.",
                    Some("sourceBase64"),
                    format!("not a valid ogg vorbis: {detail}"),
                ));
            }
            let license = license
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "CC0-1.0".to_string());
            let author = author
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "سازندهٔ مود".to_string());
            let provenance = crate::ir::Provenance {
                source: "imported".to_string(),
                author,
                license,
                url: None,
                date: "2026-12-28".to_string(),
                note: note
                    .map(|v| v.trim().to_string())
                    .filter(|v| !v.is_empty())
                    .unwrap_or_else(|| "فایل واردشده؛ مجوز توسط کاربر ثبت شد.".to_string()),
            };
            let file_name = if file_name.trim().is_empty() {
                format!("{}.ogg", registry_path(&id).unwrap_or(&id))
            } else {
                file_name.trim().to_string()
            };
            let node = crate::sound::default_sound(
                create_uuid(),
                id.clone(),
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
                category.unwrap_or(SoundCategory::Master),
                &bytes,
                file_name,
                provenance,
            );
            validate_sound_core(project, &node)?;
            let label_fa = forward.label_fa(project);
            project
                .nodes
                .insert(node.uuid.clone(), Node::Sound(node.clone()));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode {
                    uuid: node.uuid.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::TrimSound {
            uuid,
            trim_start_ms,
            trim_end_ms,
            fade_in_ms,
            fade_out_ms,
        } => {
            let Some(existing) = project.sound(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این صدا پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("sound {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let mut next = existing.clone();
            next.trim_start_ms = trim_start_ms;
            next.trim_end_ms = trim_end_ms;
            next.fade_in_ms = fade_in_ms;
            next.fade_out_ms = fade_out_ms;
            validate_sound_core(project, &next)?;
            project
                .nodes
                .insert(uuid.clone(), Node::Sound(next.clone()));
            let label_fa = format!("برش و محو صدای «{}» عوض شد", next.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::TrimSound {
                    uuid,
                    trim_start_ms: existing.trim_start_ms,
                    trim_end_ms: existing.trim_end_ms,
                    fade_in_ms: existing.fade_in_ms,
                    fade_out_ms: existing.fade_out_ms,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetSoundField { uuid, update } => {
            let Some(existing) = project.sound(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این صدا پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("sound {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let inverse_update = match &update {
                SoundFieldUpdate::NameFa(_) => SoundFieldUpdate::NameFa(existing.name_fa.clone()),
                SoundFieldUpdate::NameEn(_) => SoundFieldUpdate::NameEn(existing.name_en.clone()),
                SoundFieldUpdate::Category(_) => SoundFieldUpdate::Category(existing.category),
                SoundFieldUpdate::SubtitleFa(_) => {
                    SoundFieldUpdate::SubtitleFa(existing.subtitle_fa.clone())
                }
                SoundFieldUpdate::SubtitleEn(_) => {
                    SoundFieldUpdate::SubtitleEn(existing.subtitle_en.clone())
                }
                SoundFieldUpdate::Volume(_) => SoundFieldUpdate::Volume(existing.volume),
                SoundFieldUpdate::Pitch(_) => SoundFieldUpdate::Pitch(existing.pitch),
                SoundFieldUpdate::MusicDisc(_) => SoundFieldUpdate::MusicDisc(existing.music_disc),
                SoundFieldUpdate::DiscComparatorOutput(_) => {
                    SoundFieldUpdate::DiscComparatorOutput(existing.disc_comparator_output)
                }
                SoundFieldUpdate::WireBlockUuid(_) => {
                    SoundFieldUpdate::WireBlockUuid(existing.wire_block_uuid.clone())
                }
                SoundFieldUpdate::Provenance(_) => {
                    SoundFieldUpdate::Provenance(existing.provenance.clone())
                }
            };
            let mut next = existing.clone();
            apply_sound_update(&mut next, &update);
            validate_sound_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Sound(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::SetSoundField {
                    uuid,
                    update: inverse_update,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreSoundState { sound } => {
            let existing = project.sound(&sound.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreSoundState { sound: old },
                None => Command::DeleteNode {
                    uuid: sound.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(sound.uuid.clone(), Node::Sound(sound.clone()));
            let label_fa = format!("صدای «{}» برگشت", sound.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateGui {
            id,
            name_fa,
            name_en,
            rows,
            cols,
            background_ref,
        } => {
            unique_registry_id(project, "gui_screen", &id, None)?;
            require_mod_namespace(project, &id, "gui_screen")?;
            let cols = cols.unwrap_or(9);
            let rows = rows.unwrap_or(3);
            let node = GuiScreenNode {
                uuid: create_uuid(),
                id: id.clone(),
                name_fa: name_fa.trim().to_string(),
                name_en: name_en.trim().to_string(),
                cols,
                rows,
                background_ref: background_ref.clone(),
                player_inventory: true,
                slots: crate::gui::default_slots(cols, rows),
                shift_click_rules: crate::gui::default_rules(cols, rows, true),
            };
            validate_gui_core(project, &node)?;
            let label_fa = forward.label_fa(project);
            project
                .nodes
                .insert(node.uuid.clone(), Node::GuiScreen(node.clone()));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode {
                    uuid: node.uuid.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::MoveSlot {
            gui_uuid,
            slot_index,
            col,
            row,
        } => {
            let Some(existing) = project.gui(&gui_uuid).cloned() else {
                return Err(BusError::requires(
                    "این صفحهٔ رابط پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("gui {gui_uuid} not found"),
                )
                .with_node(&gui_uuid));
            };
            let Some(pos) = existing.slots.iter().position(|s| s.index == slot_index) else {
                return Err(BusError::requires(
                    format!("خانهٔ شمارهٔ {slot_index} توی این صفحه نیست."),
                    Some("slotIndex"),
                    format!("slot index {slot_index} not found"),
                ));
            };
            if col >= existing.cols {
                return Err(BusError::requires(
                    format!(
                        "ستون {col} بیرون از صفحه‌ست؛ این صفحه {} ستون داره (۰ تا {}).",
                        existing.cols,
                        existing.cols.saturating_sub(1)
                    ),
                    Some("col"),
                    format!("slot col {col} >= cols {}", existing.cols),
                ));
            }
            if row >= existing.rows {
                return Err(BusError::requires(
                    format!(
                        "ردیف {row} بیرون از صفحه‌ست؛ این صفحه {} ردیف داره (۰ تا {}).",
                        existing.rows,
                        existing.rows.saturating_sub(1)
                    ),
                    Some("row"),
                    format!("slot row {row} >= rows {}", existing.rows),
                ));
            }
            let swap_pos = existing
                .slots
                .iter()
                .position(|s| s.index != slot_index && s.col == col && s.row == row);
            let old = existing.slots[pos].clone();
            let mut next = existing.clone();
            next.slots[pos].col = col;
            next.slots[pos].row = row;
            if let Some(other_pos) = swap_pos {
                next.slots[other_pos].col = old.col;
                next.slots[other_pos].row = old.row;
            }
            validate_gui_core(project, &next)?;
            project
                .nodes
                .insert(gui_uuid.clone(), Node::GuiScreen(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::MoveSlot {
                    gui_uuid,
                    slot_index,
                    col: old.col,
                    row: old.row,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetGuiField { uuid, update } => {
            let Some(existing) = project.gui(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این صفحهٔ رابط پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("gui {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let mut next = existing.clone();
            apply_gui_update(&mut next, &update);
            validate_gui_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::GuiScreen(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreGuiState { gui: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreGuiState { gui } => {
            let existing = project.gui(&gui.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreGuiState { gui: old },
                None => Command::DeleteNode {
                    uuid: gui.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(gui.uuid.clone(), Node::GuiScreen(gui.clone()));
            let label_fa = format!("صفحهٔ رابط «{}» برگشت", gui.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateMachine {
            id,
            name_fa,
            name_en,
            preset,
        } => {
            unique_registry_id(project, "machine", &id, None)?;
            require_mod_namespace(project, &id, "machine")?;
            let preset = preset.unwrap_or(crate::ir::MachinePreset::Furnace);
            let (slot_count, input_slot, fuel_slot, output_slot, fuel_item, fuel_burn_ticks) =
                crate::machine::default_machine_fields(preset);
            let node = MachineNode {
                uuid: create_uuid(),
                id: id.clone(),
                name_fa: name_fa.trim().to_string(),
                name_en: name_en.trim().to_string(),
                preset,
                slot_count,
                input_slot,
                fuel_slot,
                output_slot,
                processes: crate::machine::default_processes(preset),
                fuel_item,
                fuel_burn_ticks,
                redstone_mode: crate::ir::MachineRedstoneMode::Ignored,
                comparator: true,
                persistence: true,
                gui_ref: None,
            };
            validate_machine_core(project, &node)?;
            let label_fa = forward.label_fa(project);
            project
                .nodes
                .insert(node.uuid.clone(), Node::Machine(node.clone()));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode {
                    uuid: node.uuid.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetMachineField { uuid, update } => {
            let Some(existing) = project.machine(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این ماشین پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("machine {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let mut next = existing.clone();
            apply_machine_update(&mut next, &update);
            validate_machine_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Machine(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreMachineState { machine: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreMachineState { machine } => {
            let existing = project.machine(&machine.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreMachineState { machine: old },
                None => Command::DeleteNode {
                    uuid: machine.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(machine.uuid.clone(), Node::Machine(machine.clone()));
            let label_fa = format!("ماشین «{}» برگشت", machine.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateRedstone {
            id,
            name_fa,
            name_en,
            preset,
        } => {
            unique_registry_id(project, "redstone", &id, None)?;
            require_mod_namespace(project, &id, "redstone")?;
            let preset = preset.unwrap_or(crate::ir::RedstonePreset::Lever);
            let node = crate::redstone::default_redstone(
                create_uuid(),
                id.clone(),
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
                preset,
            );
            validate_redstone_core(project, &node)?;
            let label_fa = forward.label_fa(project);
            project
                .nodes
                .insert(node.uuid.clone(), Node::Redstone(node.clone()));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode {
                    uuid: node.uuid.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetRedstoneField { uuid, update } => {
            let Some(existing) = project.redstone(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این قطعهٔ ردستون پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("redstone {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let mut next = existing.clone();
            apply_redstone_update(&mut next, &update);
            validate_redstone_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Redstone(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreRedstoneState { redstone: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreRedstoneState { redstone } => {
            let existing = project.redstone(&redstone.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreRedstoneState { redstone: old },
                None => Command::DeleteNode {
                    uuid: redstone.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(redstone.uuid.clone(), Node::Redstone(redstone.clone()));
            let label_fa = format!("قطعهٔ ردستون «{}» برگشت", redstone.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateProfession {
            id,
            name_fa,
            name_en,
            kind,
            workstation_block,
        } => {
            unique_registry_id(project, "profession", &id, None)?;
            require_mod_namespace(project, &id, "profession")?;
            let kind = kind.unwrap_or(crate::ir::ProfessionKind::Villager);
            let workstation = workstation_block.unwrap_or_default().trim().to_string();
            let node = crate::profession::default_profession(
                create_uuid(),
                id.clone(),
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
                kind,
                workstation,
            );
            validate_profession_core(project, &node)?;
            let label_fa = forward.label_fa(project);
            project
                .nodes
                .insert(node.uuid.clone(), Node::Profession(node.clone()));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode {
                    uuid: node.uuid.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetProfessionField { uuid, update } => {
            let Some(existing) = project.profession(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این شغل پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("profession {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let mut next = existing.clone();
            apply_profession_update(&mut next, &update);
            validate_profession_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Profession(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreProfessionState {
                    profession: existing,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreProfessionState { profession } => {
            let existing = project.profession(&profession.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreProfessionState { profession: old },
                None => Command::DeleteNode {
                    uuid: profession.uuid.clone(),
                },
            };
            project.nodes.insert(
                profession.uuid.clone(),
                Node::Profession(profession.clone()),
            );
            let label_fa = format!("شغل «{}» برگشت", profession.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateCrop {
            id,
            name_fa,
            name_en,
            stages,
        } => {
            unique_registry_id(project, "crop", &id, None)?;
            require_mod_namespace(project, &id, "crop")?;
            let node = crate::crop::default_crop(
                create_uuid(),
                id.clone(),
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
                stages.unwrap_or(4),
            );
            validate_crop_core(project, &node)?;
            let label_fa = forward.label_fa(project);
            project
                .nodes
                .insert(node.uuid.clone(), Node::Crop(node.clone()));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode {
                    uuid: node.uuid.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetCropField { uuid, update } => {
            let Some(existing) = project.crop(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این گیاه پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("crop {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let mut next = existing.clone();
            apply_crop_update(&mut next, &update);
            validate_crop_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Crop(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreCropState { crop: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreCropState { crop } => {
            let existing = project.crop(&crop.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreCropState { crop: old },
                None => Command::DeleteNode {
                    uuid: crop.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(crop.uuid.clone(), Node::Crop(crop.clone()));
            let label_fa = format!("گیاه «{}» برگشت", crop.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateFluid {
            id,
            name_fa,
            name_en,
            color,
            viscosity,
        } => {
            unique_registry_id(project, "fluid", &id, None)?;
            require_mod_namespace(project, &id, "مایع")?;
            let mut node = crate::fluid::default_fluid(
                create_uuid(),
                id.clone(),
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
            );
            if let Some(value) = color {
                node.color = value.trim().to_string();
            }
            if let Some(value) = viscosity {
                node.viscosity = value;
            }
            validate_fluid_core(project, &node)?;
            let label_fa = forward.label_fa(project);
            project
                .nodes
                .insert(node.uuid.clone(), Node::Fluid(node.clone()));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid: node.uuid },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetFluidField { uuid, update } => {
            let Some(existing) = project.fluid(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این مایع پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("fluid {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let mut next = existing.clone();
            apply_fluid_update(&mut next, &update);
            validate_fluid_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Fluid(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreFluidState { fluid: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreFluidState { fluid } => {
            let existing = project.fluid(&fluid.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreFluidState { fluid: old },
                None => Command::DeleteNode {
                    uuid: fluid.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(fluid.uuid.clone(), Node::Fluid(fluid.clone()));
            let label_fa = format!("مایع «{}» برگشت", fluid.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateCommand {
            id,
            name_fa,
            name_en,
            literal,
        } => {
            unique_registry_id(project, "command", &id, None)?;
            require_mod_namespace(project, &id, "دستور")?;
            let node = crate::command_tree::default_command(
                create_uuid(),
                id.clone(),
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
                literal.clone(),
            );
            validate_command_core(project, &node)?;
            let label_fa = forward.label_fa(project);
            project
                .nodes
                .insert(node.uuid.clone(), Node::Command(node.clone()));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid: node.uuid },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetCommandField { uuid, update } => {
            let Some(existing) = project.command(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این دستور پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("command {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let mut next = existing.clone();
            apply_command_update(&mut next, &update);
            validate_command_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Command(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreCommandState { command: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreCommandState { command } => {
            let existing = project.command(&command.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreCommandState { command: old },
                None => Command::DeleteNode {
                    uuid: command.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(command.uuid.clone(), Node::Command(command.clone()));
            let label_fa = format!("دستور «{}» برگشت", command.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateAdvancement {
            id,
            name_fa,
            name_en,
            icon,
        } => {
            unique_registry_id(project, "advancement", &id, None)?;
            require_mod_namespace(project, &id, "دستاورد")?;
            let mut node = crate::advancement::default_advancement(
                project,
                create_uuid(),
                id.clone(),
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
            );
            if let Some(icon) = icon {
                if !icon.trim().is_empty() {
                    node.icon = icon.trim().to_string();
                }
            }
            validate_advancement_core(project, &node)?;
            let label_fa = forward.label_fa(project);
            project
                .nodes
                .insert(node.uuid.clone(), Node::Advancement(node.clone()));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid: node.uuid },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetAdvancementField { uuid, update } => {
            let Some(existing) = project.advancement(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این دستاورد پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("advancement {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let mut next = existing.clone();
            apply_advancement_update(&mut next, &update);
            validate_advancement_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Advancement(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreAdvancementState {
                    advancement: existing,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreAdvancementState { advancement } => {
            let existing = project.advancement(&advancement.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreAdvancementState { advancement: old },
                None => Command::DeleteNode {
                    uuid: advancement.uuid.clone(),
                },
            };
            project.nodes.insert(
                advancement.uuid.clone(),
                Node::Advancement(advancement.clone()),
            );
            let label_fa = format!("دستاورد «{}» برگشت", advancement.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateDimension {
            id,
            name_fa,
            name_en,
        } => {
            unique_registry_id(project, "dimension", &id, None)?;
            require_mod_namespace(project, &id, "بعد")?;
            let node = crate::dimension::default_dimension(
                create_uuid(),
                id.clone(),
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
            );
            validate_dimension_core(project, &node)?;
            let label_fa = forward.label_fa(project);
            project
                .nodes
                .insert(node.uuid.clone(), Node::Dimension(node.clone()));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid: node.uuid },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetDimensionField { uuid, update } => {
            let Some(existing) = project.dimension(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این بعد پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("dimension {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let mut next = existing.clone();
            apply_dimension_update(&mut next, &update);
            validate_dimension_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::Dimension(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreDimensionState {
                    dimension: existing,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreDimensionState { dimension } => {
            let existing = project.dimension(&dimension.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreDimensionState { dimension: old },
                None => Command::DeleteNode {
                    uuid: dimension.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(dimension.uuid.clone(), Node::Dimension(dimension.clone()));
            let label_fa = format!("بعد «{}» برگشت", dimension.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateConfigKey {
            key,
            name_fa,
            name_en,
            value_type,
        } => {
            let key = key.trim().to_string();
            if project.config_key_by_key(&key).is_some() {
                return Err(BusError::requires(
                    format!("کلید تنظیم «{key}» از قبل هست؛ یه اسم دیگه انتخاب کن."),
                    Some("key"),
                    format!("duplicate config key {key}"),
                ));
            }
            let node = crate::config::default_config_key(
                create_uuid(),
                key,
                name_fa.trim().to_string(),
                name_en.trim().to_string(),
                value_type,
            );
            validate_config_key_core(project, &node)?;
            let label_fa = forward.label_fa(project);
            project
                .nodes
                .insert(node.uuid.clone(), Node::ConfigKey(node.clone()));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid: node.uuid },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetConfigKeyField { uuid, update } => {
            let Some(existing) = project.config_key(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این تنظیم پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("config key {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let mut next = existing.clone();
            apply_config_key_update(&mut next, &update);
            validate_config_key_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::ConfigKey(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreConfigKeyState {
                    config_key: existing,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreConfigKeyState { config_key } => {
            let existing = project.config_key(&config_key.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreConfigKeyState { config_key: old },
                None => Command::DeleteNode {
                    uuid: config_key.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(config_key.uuid.clone(), Node::ConfigKey(config_key.clone()));
            let label_fa = format!("تنظیم «{}» برگشت", config_key.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateDirectJava {
            class_name,
            package_name,
            source,
        } => {
            let class_name = class_name.trim().to_string();
            let package_name = package_name
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty())
                .unwrap_or_else(|| "custom".to_string());
            if crate::direct_java::find_class(project, &package_name, &class_name).is_some() {
                return Err(BusError::requires(
                    format!(
                        "کلاس «{class_name}» توی پوشهٔ {package_name} از قبل هست؛ یه اسم دیگه انتخاب کن."
                    ),
                    Some("className"),
                    format!("duplicate direct java class {package_name}.{class_name}"),
                ));
            }
            let node = crate::direct_java::default_direct_java(
                project,
                create_uuid(),
                class_name,
                package_name,
                source,
            );
            validate_direct_java_core(project, &node)?;
            let label_fa = forward.label_fa(project);
            project
                .nodes
                .insert(node.uuid.clone(), Node::DirectJava(node.clone()));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid: node.uuid },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::WriteDirectJava {
            uuid,
            source,
            base_source,
        } => {
            let Some(existing) = project.direct_java(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این فایل جاوا پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("direct java {uuid} not found"),
                )
                .with_node(&uuid));
            };
            if base_source.as_str() != existing.source.as_str() {
                return Err(BusError::requires(
                    "این فایل از وقتی بازش کردی عوض شده؛ اول تغییرات تازه رو ببین و دوباره ذخیره کن.",
                    Some("baseSource"),
                    "WriteDirectJava base_source does not match current source",
                )
                .with_node(&uuid));
            }
            let mut next = existing.clone();
            next.source = source.clone();
            validate_direct_java_core(project, &next)?;
            project.nodes.insert(uuid.clone(), Node::DirectJava(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreDirectJavaState {
                    direct_java: existing,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreDirectJavaState { direct_java } => {
            let existing = project.direct_java(&direct_java.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreDirectJavaState { direct_java: old },
                None => Command::DeleteNode {
                    uuid: direct_java.uuid.clone(),
                },
            };
            project.nodes.insert(
                direct_java.uuid.clone(),
                Node::DirectJava(direct_java.clone()),
            );
            let label_fa = format!("فایل جاوا «{}» برگشت", direct_java.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::ImportDatapack { plan } => {
            let mod_id = project.meta.mod_id.clone();
            let map_id = |raw: &str| -> String {
                let t = raw.trim();
                if let Some((ns, path)) = t.split_once(':') {
                    if ns == mod_id || ns == "minecraft" {
                        t.to_string()
                    } else {
                        format!("{mod_id}:{path}")
                    }
                } else {
                    format!("{mod_id}:{t}")
                }
            };
            let mut id_to_uuid: std::collections::BTreeMap<String, String> =
                std::collections::BTreeMap::new();
            for node in project.nodes.values() {
                match node {
                    Node::Item(i) => {
                        id_to_uuid.insert(i.id.clone(), i.uuid.clone());
                    }
                    Node::Block(b) => {
                        id_to_uuid.insert(b.id.clone(), b.uuid.clone());
                    }
                    _ => {}
                }
            }
            let mut created: Vec<String> = Vec::new();
            for item in &plan.items {
                let id = map_id(&item.id);
                validate_registry_id(&id).map_err(|e| {
                    BusError::requires(
                        format!("شناسهٔ آیتم واردشده «{id}» درست نیست."),
                        Some("plan"),
                        format!("invalid imported item id: {e}"),
                    )
                })?;
                if id_to_uuid.contains_key(&id) {
                    continue;
                }
                let uuid = create_uuid();
                let node = crate::ir::ItemNode {
                    uuid: uuid.clone(),
                    id: id.clone(),
                    name_fa: if item.name_fa.trim().is_empty() {
                        item.name_en.clone()
                    } else {
                        item.name_fa.clone()
                    },
                    name_en: if item.name_en.trim().is_empty() {
                        item.name_fa.clone()
                    } else {
                        item.name_en.clone()
                    },
                    max_stack: 64,
                    rarity: crate::ir::Rarity::Common,
                    glint: false,
                    fire_resistant: false,
                    lore: Vec::new(),
                    tooltip_color: None,
                    texture_ref: None,
                    model_ref: None,
                    creative_tab: mod_id.clone(),
                };
                project.nodes.insert(uuid.clone(), Node::Item(node));
                id_to_uuid.insert(id, uuid.clone());
                created.push(uuid);
            }
            for r in &plan.recipes {
                let id = map_id(&r.id);
                validate_registry_id(&id).map_err(|e| {
                    BusError::requires(
                        format!("شناسهٔ دستور ساخت واردشده «{id}» درست نیست."),
                        Some("plan"),
                        format!("invalid imported recipe id: {e}"),
                    )
                })?;
                if r.id.is_empty() {
                    continue;
                }
                let result_id = map_id(&r.result);
                let result_uuid = match id_to_uuid.get(&result_id) {
                    Some(u) => u.clone(),
                    None => {
                        return Err(BusError::requires(
                            format!("نتیجهٔ دستور ساخت واردشده «{result_id}» توی نقشهٔ ورود نبود."),
                            Some("plan"),
                            format!("missing imported result {result_id}"),
                        ));
                    }
                };
                let recipe_uuid = create_uuid();
                let mut grid: Vec<Option<String>> = vec![None; 9];
                for (i, cell) in r.cells.iter().take(9).enumerate() {
                    if let Some(item_id) = cell {
                        let mapped = map_id(item_id);
                        let Some(u) = id_to_uuid.get(&mapped) else {
                            return Err(BusError::requires(
                                format!("مادهٔ دستور ساخت واردشده «{mapped}» پیدا نشد."),
                                Some("plan"),
                                format!("missing imported ingredient {mapped}"),
                            ));
                        };
                        grid[i] = Some(u.clone());
                    }
                }
                let node = crate::ir::RecipeNode {
                    uuid: recipe_uuid.clone(),
                    id,
                    recipe_type: r.recipe_type,
                    grid,
                    result: Some(result_uuid),
                    result_count: r.result_count.max(1),
                    group: None,
                };
                project
                    .nodes
                    .insert(recipe_uuid.clone(), Node::Recipe(node));
                created.push(recipe_uuid);
            }
            for t in &plan.tags {
                let id = map_id(&t.id);
                validate_registry_id(&id).map_err(|e| {
                    BusError::requires(
                        format!("شناسهٔ تگ واردشده «{id}» درست نیست."),
                        Some("plan"),
                        format!("invalid imported tag id: {e}"),
                    )
                })?;
                let mut members: Vec<String> = t.members.iter().map(|m| map_id(m)).collect();
                members.sort();
                members.dedup();
                let duplicate = project.nodes.values().any(|n| match n {
                    Node::TagSet(existing) => existing.id == id && existing.registry == t.registry,
                    _ => false,
                });
                if duplicate {
                    return Err(BusError::requires(
                        format!("تگ «{id}» از قبل توی پروژه هست؛ اول اون رو عوض کن یا حذف کن."),
                        Some("plan"),
                        format!("duplicate imported tag {id}"),
                    ));
                }
                let uuid = create_uuid();
                let node = crate::ir::TagSetNode {
                    uuid: uuid.clone(),
                    id,
                    registry: t.registry,
                    members,
                    replace: t.replace,
                };
                project.nodes.insert(uuid.clone(), Node::TagSet(node));
                created.push(uuid);
            }
            let mut old_lang: Vec<crate::ir::LangEntryNode> = Vec::new();
            for l in &plan.lang {
                if l.key.trim().is_empty() || (l.fa.trim().is_empty() && l.en.trim().is_empty()) {
                    continue;
                }
                let existing = project.nodes.values().find_map(|n| match n {
                    Node::LangEntry(x) if x.key == l.key => Some(x.clone()),
                    _ => None,
                });
                if let Some(old) = existing {
                    if !old_lang.iter().any(|x| x.uuid == old.uuid) {
                        old_lang.push(old.clone());
                    }
                    let mut updated = old.clone();
                    if !l.fa.trim().is_empty() {
                        updated.fa = l.fa.clone();
                    }
                    if !l.en.trim().is_empty() {
                        updated.en = l.en.clone();
                    }
                    project
                        .nodes
                        .insert(old.uuid.clone(), Node::LangEntry(updated));
                } else {
                    let uuid = create_uuid();
                    project.nodes.insert(
                        uuid.clone(),
                        Node::LangEntry(crate::ir::LangEntryNode {
                            uuid: uuid.clone(),
                            key: l.key.clone(),
                            fa: l.fa.clone(),
                            en: l.en.clone(),
                        }),
                    );
                    created.push(uuid);
                }
            }
            let label_fa = format!("ورود آرشیو «{}» انجام شد", plan.file_name);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreImportState {
                    created_uuids: created,
                    old_lang,
                    plan: plan.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreImportState {
            created_uuids,
            old_lang,
            plan,
        } => {
            for uuid in created_uuids {
                project.nodes.remove(&uuid);
            }
            for old in old_lang {
                project
                    .nodes
                    .insert(old.uuid.clone(), Node::LangEntry(old.clone()));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::ImportDatapack { plan: plan.clone() },
                label_fa: "ورود آرشیو برگشت".to_string(),
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateCreativeTab {
            id,
            name_fa,
            name_en,
            icon,
            items,
        } => {
            unique_registry_id(project, "creative_tab", &id, None)?;
            require_mod_namespace(project, &id, "creative_tab")?;
            if name_fa.trim().is_empty() && name_en.trim().is_empty() {
                return Err(BusError::requires(
                    "یه اسم فارسی یا انگلیسی برای تب کریتیو بنویس.",
                    Some("nameFa"),
                    "tab name fa/en both empty",
                ));
            }
            let items = items.unwrap_or_default();
            validate_tab_refs(project, icon.as_deref(), &items)?;
            let uuid = create_uuid();
            let node = CreativeTabNode {
                uuid: uuid.clone(),
                id: id.clone(),
                name_fa: name_fa.trim().to_string(),
                name_en: name_en.trim().to_string(),
                icon: icon.filter(|i| !i.trim().is_empty()),
                items,
            };
            project
                .nodes
                .insert(uuid.clone(), Node::CreativeTab(node.clone()));
            let label_fa = format!("تب کریتیو «{}» ساخته شد", node.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetCreativeTabField { uuid, update } => {
            let Some(existing) = project.creative_tab(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این تب کریتیو پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("creative tab {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let inverse_update = match &update {
                CreativeTabFieldUpdate::NameFa(_) => {
                    CreativeTabFieldUpdate::NameFa(existing.name_fa.clone())
                }
                CreativeTabFieldUpdate::NameEn(_) => {
                    CreativeTabFieldUpdate::NameEn(existing.name_en.clone())
                }
                CreativeTabFieldUpdate::Icon(_) => {
                    CreativeTabFieldUpdate::Icon(existing.icon.clone())
                }
                CreativeTabFieldUpdate::Items(_) => {
                    CreativeTabFieldUpdate::Items(existing.items.clone())
                }
            };
            let mut next = existing.clone();
            match &update {
                CreativeTabFieldUpdate::NameFa(v) => {
                    if v.trim().is_empty() && next.name_en.trim().is_empty() {
                        return Err(BusError::requires(
                            "اسم فارسی تب نمی‌تونه خالی باشه.",
                            Some("nameFa"),
                            "nameFa empty while nameEn empty",
                        ));
                    }
                    next.name_fa = v.trim().to_string();
                }
                CreativeTabFieldUpdate::NameEn(v) => {
                    if v.trim().is_empty() && next.name_fa.trim().is_empty() {
                        return Err(BusError::requires(
                            "اسم انگلیسی تب نمی‌تونه خالی باشه.",
                            Some("nameEn"),
                            "nameEn empty while nameFa empty",
                        ));
                    }
                    next.name_en = v.trim().to_string();
                }
                CreativeTabFieldUpdate::Icon(v) => {
                    validate_tab_refs(project, v.as_deref(), &next.items)?;
                    next.icon = v.clone().filter(|i| !i.trim().is_empty());
                }
                CreativeTabFieldUpdate::Items(v) => {
                    validate_tab_refs(project, next.icon.as_deref(), v)?;
                    next.items = v.clone();
                }
            }
            project.nodes.insert(uuid.clone(), Node::CreativeTab(next));
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::SetCreativeTabField {
                    uuid,
                    update: inverse_update,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreCreativeTabState { tab } => {
            let existing = project.creative_tab(&tab.uuid).cloned();
            let inverse = match existing {
                Some(old) => Command::RestoreCreativeTabState { tab: old },
                None => Command::DeleteNode {
                    uuid: tab.uuid.clone(),
                },
            };
            project
                .nodes
                .insert(tab.uuid.clone(), Node::CreativeTab(tab.clone()));
            let label_fa = format!("تب «{}» برگشت", tab.display_name());
            Ok(AppliedStep {
                command: forward.clone(),
                inverse,
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RetargetProject { pins } => {
            let issues = crate::migration::target_pins_issues(&pins);
            if let Some(issue) = issues.first() {
                return Err(BusError::requires(
                    issue.message_fa.clone(),
                    Some(issue.field),
                    issue.technical.clone(),
                ));
            }
            let previous = project.meta.target.clone();
            project.meta.target = pins.clone();
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreProjectTarget { pins: previous },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreProjectTarget { pins } => {
            let previous = project.meta.target.clone();
            project.meta.target = pins;
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreProjectTarget { pins: previous },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreProjectBackup { project: backup } => {
            let previous = project.clone();
            *project = backup.clone();
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreProjectBackup { project: previous },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::ApplyTemplate { template_id } => {
            let nodes = crate::share::template_nodes(project, &template_id).map_err(|msg| {
                BusError::requires(msg, Some("templateId"), format!("template {template_id}"))
            })?;
            let previous = project.clone();
            for node in nodes {
                project.nodes.insert(node.uuid().to_string(), node);
            }
            let report = validate_project(project);
            if let Some(issue) = report.errors.first() {
                *project = previous;
                return Err(BusError::requires(
                    format!("این قالب با پروژهٔ فعلی جور در نیومد: {}", issue.message_fa),
                    Some("templateId"),
                    format!(
                        "template validation error {:?} {}",
                        issue.code, issue.technical
                    ),
                ));
            }
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreProjectBackup { project: previous },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetProjectMeta { update } => {
            let meta = project.meta.clone();
            let inverse_update = match &update {
                ProjectMetaUpdate::ModId(_) => ProjectMetaUpdate::ModId(meta.mod_id.clone()),
                ProjectMetaUpdate::NameFa(_) => ProjectMetaUpdate::NameFa(meta.name_fa.clone()),
                ProjectMetaUpdate::NameEn(_) => ProjectMetaUpdate::NameEn(meta.name_en.clone()),
                ProjectMetaUpdate::DescriptionFa(_) => {
                    ProjectMetaUpdate::DescriptionFa(meta.description_fa.clone())
                }
                ProjectMetaUpdate::DescriptionEn(_) => {
                    ProjectMetaUpdate::DescriptionEn(meta.description_en.clone())
                }
                ProjectMetaUpdate::Version(_) => ProjectMetaUpdate::Version(meta.version.clone()),
                ProjectMetaUpdate::Authors(_) => ProjectMetaUpdate::Authors(meta.authors.clone()),
                ProjectMetaUpdate::License(_) => ProjectMetaUpdate::License(meta.license.clone()),
            };
            let _ = (&meta, &update);
            let mut next = meta.clone();
            match &update {
                ProjectMetaUpdate::ModId(v) => {
                    let id = v.trim();
                    let valid = !id.is_empty()
                        && id.len() <= 64
                        && id
                            .chars()
                            .next()
                            .map(|c| c.is_ascii_lowercase())
                            .unwrap_or(false)
                        && id
                            .chars()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
                    if !valid {
                        return Err(BusError::requires(
                            "شناسهٔ مود باید با حرف کوچک انگلیسی شروع بشه و فقط حرف کوچک، عدد و _ داشته باشه (مثل firecraft).",
                            Some("modId"),
                            format!("invalid modId {id:?}"),
                        ));
                    }
                    if id != meta.mod_id && !project.nodes.is_empty() {
                        return Err(BusError::requires(
                            "بعد از ساختن شیءها نمی‌شه شناسهٔ مود رو عوض کرد؛ اول پروژهٔ خالی رو تنظیم کن.",
                            Some("modId"),
                            "cannot change modId on non-empty project",
                        ));
                    }
                    next.mod_id = id.to_string();
                }
                ProjectMetaUpdate::NameFa(v) => next.name_fa = v.trim().to_string(),
                ProjectMetaUpdate::NameEn(v) => next.name_en = v.trim().to_string(),
                ProjectMetaUpdate::DescriptionFa(v) => next.description_fa = v.trim().to_string(),
                ProjectMetaUpdate::DescriptionEn(v) => next.description_en = v.trim().to_string(),
                ProjectMetaUpdate::Version(v) => {
                    if !valid_version(v) {
                        return Err(BusError::requires(
                            "نسخه باید شبیه 1.0.0 باشه؛ سه عدد با نقطه.",
                            Some("version"),
                            format!("invalid version {v:?}"),
                        ));
                    }
                    next.version = v.trim().to_string();
                }
                ProjectMetaUpdate::Authors(v) => {
                    let cleaned: Vec<String> = v
                        .iter()
                        .map(|a| a.trim().to_string())
                        .filter(|a| !a.is_empty())
                        .collect();
                    if cleaned.is_empty() {
                        return Err(BusError::requires(
                            "حداقل اسم یه سازنده رو بنویس.",
                            Some("authors"),
                            "authors all empty",
                        ));
                    }
                    next.authors = cleaned;
                }
                ProjectMetaUpdate::License(v) => {
                    if v.trim().is_empty() {
                        return Err(BusError::requires(
                            "مشخص کن مودت با چه مجوزی منتشر می‌شه.",
                            Some("license"),
                            "license empty",
                        ));
                    }
                    next.license = v.trim().to_string();
                }
            }
            if next.name_fa.trim().is_empty() && next.name_en.trim().is_empty() {
                return Err(BusError::requires(
                    "یه اسم فارسی یا انگلیسی برای مودت بنویس.",
                    Some("nameFa"),
                    "nameFa and nameEn both empty",
                ));
            }
            project.meta = next;
            let label_fa = forward.label_fa(project);
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::SetProjectMeta {
                    update: inverse_update,
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetLangEntry { key, fa, en } => {
            if key.trim().is_empty() {
                return Err(BusError::requires(
                    "کلید متن نمی‌تونه خالی باشه.",
                    Some("key"),
                    "lang key empty",
                ));
            }
            if fa.trim().is_empty() && en.trim().is_empty() {
                return Err(BusError::requires(
                    "حداقل یه ترجمه (فارسی یا انگلیسی) بنویس.",
                    Some("fa"),
                    "lang fa/en both empty",
                ));
            }
            let existing = project.nodes.values().find_map(|n| match n {
                Node::LangEntry(l) if l.key == key => Some(l.clone()),
                _ => None,
            });
            if let Some(old) = existing {
                let mut updated = old.clone();
                updated.fa = fa.clone();
                updated.en = en.clone();
                project
                    .nodes
                    .insert(old.uuid.clone(), Node::LangEntry(updated));
                Ok(AppliedStep {
                    command: forward.clone(),
                    inverse: Command::SetLangEntry {
                        key: key.clone(),
                        fa: old.fa,
                        en: old.en,
                    },
                    label_fa: format!("متن «{key}» ذخیره شد"),
                    label_en: spec.name_en.to_string(),
                })
            } else {
                let uuid = create_uuid();
                let node = LangEntryNode {
                    uuid: uuid.clone(),
                    key: key.clone(),
                    fa,
                    en,
                };
                project.nodes.insert(uuid.clone(), Node::LangEntry(node));
                Ok(AppliedStep {
                    command: forward.clone(),
                    inverse: Command::DeleteNode { uuid },
                    label_fa: format!("متن «{key}» ذخیره شد"),
                    label_en: spec.name_en.to_string(),
                })
            }
        }
        Command::RenameRegistryId { uuid, new_id } => {
            let Some(existing) = project.nodes.get(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این شیء پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("node {uuid} not found"),
                )
                .with_node(&uuid));
            };
            if matches!(
                existing,
                Node::LangEntry(_)
                    | Node::FoodProfile(_)
                    | Node::ToolProfile(_)
                    | Node::ConfigKey(_)
            ) {
                return Err(BusError::requires(
                    "این شیء شناسهٔ مستقیم نداره؛ از خودِ فرمش ویرایش کن.",
                    Some("id"),
                    "RenameRegistryId refuses profile/lang nodes",
                ));
            }
            unique_registry_id(project, existing.kind_name(), &new_id, Some(&uuid))?;
            require_mod_namespace(project, &new_id, existing.kind_name())?;
            let old_id = existing.registry_id().to_string();
            let old_path = registry_path(&old_id).unwrap_or("").to_string();
            let new_path = registry_path(&new_id).unwrap_or("").to_string();
            let prefix_kind = match existing {
                Node::Item(_) => "item",
                Node::Block(_) => "block",
                Node::Texture(_) => "texture",
                Node::Recipe(_) => "recipe",
                Node::ArmorSet(_) => "armor",
                Node::Model(_) => "model",
                Node::LootTable(_) => "loot",
                Node::TagSet(_) => "tag",
                Node::CreativeTab(_) => "itemGroup",
                Node::Mob(_) => "entity",
                Node::Biome(_) => "biome",
                Node::Feature(_) => "feature",
                Node::Structure(_) => "structure",
                Node::Enchantment(_) => "enchantment",
                Node::Effect(_) => "effect",
                Node::Particle(_) => "particle",
                Node::Sound(_) => "sound",
                Node::GuiScreen(_) => "menu",
                Node::Machine(_) => "block",
                Node::Redstone(_) => "block",
                Node::Profession(_) => "entity",
                Node::Crop(_) => "block",
                Node::Fluid(_) => "fluid",
                Node::Command(_) => "command",
                Node::Advancement(_) => "advancement",
                Node::Dimension(_) => "dimension",
                Node::ConfigKey(_) => "config_key",
                Node::DirectJava(_) => "direct_java",
                Node::LangEntry(_) | Node::FoodProfile(_) | Node::ToolProfile(_) => unreachable!(),
            };
            let old_prefix = format!(
                "{prefix_kind}.{}.{}",
                project.meta.mod_id,
                old_path.replace('/', ".")
            );
            let new_prefix = format!(
                "{prefix_kind}.{}.{}",
                project.meta.mod_id,
                new_path.replace('/', ".")
            );
            let mut renamed = existing.clone();
            match &mut renamed {
                Node::Item(n) => n.id = new_id.clone(),
                Node::Block(n) => n.id = new_id.clone(),
                Node::Texture(n) => n.id = new_id.clone(),
                Node::Recipe(n) => n.id = new_id.clone(),
                Node::ArmorSet(n) => n.id = new_id.clone(),
                Node::Model(n) => n.id = new_id.clone(),
                Node::LootTable(n) => n.id = new_id.clone(),
                Node::TagSet(n) => n.id = new_id.clone(),
                Node::CreativeTab(n) => n.id = new_id.clone(),
                Node::Mob(n) => n.id = new_id.clone(),
                Node::Biome(n) => n.id = new_id.clone(),
                Node::Feature(n) => n.id = new_id.clone(),
                Node::Structure(n) => n.id = new_id.clone(),
                Node::Enchantment(n) => n.id = new_id.clone(),
                Node::Effect(n) => n.id = new_id.clone(),
                Node::Particle(n) => n.id = new_id.clone(),
                Node::Sound(n) => n.id = new_id.clone(),
                Node::GuiScreen(n) => n.id = new_id.clone(),
                Node::Machine(n) => n.id = new_id.clone(),
                Node::Redstone(n) => n.id = new_id.clone(),
                Node::Profession(n) => n.id = new_id.clone(),
                Node::Crop(n) => n.id = new_id.clone(),
                Node::Fluid(n) => n.id = new_id.clone(),
                Node::Command(n) => n.id = new_id.clone(),
                Node::Advancement(n) => n.id = new_id.clone(),
                Node::Dimension(n) => n.id = new_id.clone(),
                Node::ConfigKey(n) => n.key = new_id.clone(),
                Node::DirectJava(_) => unreachable!(),
                Node::LangEntry(_) | Node::FoodProfile(_) | Node::ToolProfile(_) => unreachable!(),
            }
            project.nodes.insert(uuid.clone(), renamed);
            // Rewrite explicit lang keys that follow the registry id.
            let keys: Vec<(String, String)> = project
                .nodes
                .values()
                .filter_map(|n| match n {
                    Node::LangEntry(l) => Some((l.uuid.clone(), l.key.clone())),
                    _ => None,
                })
                .collect();
            for (lang_uuid, key) in keys {
                let updated_key = if key == old_prefix {
                    Some(new_prefix.clone())
                } else if let Some(rest) = key.strip_prefix(&format!("{old_prefix}.")) {
                    Some(format!("{new_prefix}.{rest}"))
                } else {
                    None
                };
                if let Some(k) = updated_key {
                    if let Some(Node::LangEntry(l)) = project.nodes.get_mut(&lang_uuid) {
                        l.key = k;
                    }
                }
            }
            let now_id = project
                .nodes
                .get(&uuid)
                .map(|n| n.registry_id().to_string());
            if now_id.as_deref() != Some(new_id.as_str()) {
                return Err(BusError::ensures(
                    "شناسه عوض نشد.",
                    Some("id"),
                    "postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RenameRegistryId {
                    uuid,
                    new_id: old_id.clone(),
                },
                label_fa: format!("شناسهٔ «{old_id}» شد «{new_id}»"),
                label_en: spec.name_en.to_string(),
            })
        }
        Command::AttachFood {
            item_uuid,
            hunger,
            saturation,
            eat_ticks,
        } => {
            let Some(item) = project.item(&item_uuid).cloned() else {
                return Err(BusError::requires(
                    "این آیتم پیدا نشد؛ شاید حذف شده.",
                    Some("itemUuid"),
                    format!("item {item_uuid} not found"),
                ));
            };
            if let Some(existing) = project.food_for_item(&item_uuid) {
                return Err(BusError::requires(
                    "این آیتم از قبل غذاست؛ همون بخش غذا رو ویرایش کن.",
                    Some("itemUuid"),
                    format!("food profile {} already attached", existing.uuid),
                ));
            }
            let mut node = FoodProfileNode::default_for(&item_uuid);
            let uuid = create_uuid();
            node.uuid = uuid.clone();
            if let Some(h) = hunger {
                if h > 20 {
                    return Err(BusError::requires(
                        "گرسنگی‌بخش بودن غذا باید بین ۰ تا ۲۰ باشه.",
                        Some("hunger"),
                        "hunger > 20",
                    ));
                }
                node.hunger = h;
            }
            if let Some(s) = saturation {
                if !(0.0..=20.0).contains(&s) || s.is_nan() {
                    return Err(BusError::requires(
                        "سیری پنهان باید بین ۰ تا ۲۰ باشه.",
                        Some("saturation"),
                        "saturation outside 0..=20",
                    ));
                }
                node.saturation = s;
            }
            if let Some(t) = eat_ticks {
                if !(1..=200).contains(&t) {
                    return Err(BusError::requires(
                        "مدت خوردن باید بین ۱ تا ۲۰۰ تیک باشه.",
                        Some("eatTicks"),
                        "eatTicks outside 1..=200",
                    ));
                }
                node.eat_ticks = t;
            }
            let label_fa = format!("آیتم «{}» غذا شد", item.display_name());
            project.nodes.insert(uuid.clone(), Node::FoodProfile(node));
            let linked = project
                .food_for_item(&item_uuid)
                .map(|f| f.uuid == uuid)
                .unwrap_or(false);
            if !linked {
                return Err(BusError::ensures(
                    "پروفایل غذا به آیتم وصل نشد.",
                    Some("itemUuid"),
                    "food profile link postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetFoodField { uuid, update } => {
            let Some(existing) = project.food_profile(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این پروفایل غذا پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("food profile {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let mut updated = existing.clone();
            match &update {
                FoodFieldUpdate::Hunger(v) => {
                    if *v > 20 {
                        return Err(BusError::requires(
                            "گرسنگی‌بخش بودن غذا باید بین ۰ تا ۲۰ باشه.",
                            Some("hunger"),
                            "hunger > 20",
                        ));
                    }
                    updated.hunger = *v;
                }
                FoodFieldUpdate::Saturation(v) => {
                    if !(0.0..=20.0).contains(v) || v.is_nan() {
                        return Err(BusError::requires(
                            "سیری پنهان باید بین ۰ تا ۲۰ باشه.",
                            Some("saturation"),
                            "saturation outside 0..=20 or NaN",
                        ));
                    }
                    updated.saturation = *v;
                }
                FoodFieldUpdate::EatTicks(v) => {
                    if !(1..=200).contains(v) {
                        return Err(BusError::requires(
                            "مدت خوردن باید بین ۱ تا ۲۰۰ تیک باشه.",
                            Some("eatTicks"),
                            "eatTicks outside 1..=200",
                        ));
                    }
                    updated.eat_ticks = *v;
                }
                FoodFieldUpdate::AlwaysEdible(v) => updated.always_edible = *v,
                FoodFieldUpdate::Effects(v) => {
                    if v.len() > 16 {
                        return Err(BusError::requires(
                            "افکت‌های غذا خیلی زیاد شدن؛ حداکثر ۱۶ تا.",
                            Some("effects"),
                            "too many food effects",
                        ));
                    }
                    for (i, effect) in v.iter().enumerate() {
                        require_food_effect(effect, i)?;
                    }
                    updated.effects = v.clone();
                }
                FoodFieldUpdate::ContainerReturn(v) => {
                    validate_container_return(project, v).map_err(|err| {
                        BusError::requires(err, Some("containerReturn"), "invalid container return")
                    })?;
                    updated.container_return = v.clone();
                }
                FoodFieldUpdate::Animation(v) => updated.animation = *v,
                FoodFieldUpdate::Sound(v) => {
                    if !valid_food_sound(v) {
                        return Err(BusError::requires(
                            "این صدای خوردن رو نداریم؛ یکی از صداهای آماده رو انتخاب کن.",
                            Some("sound"),
                            format!("unknown food sound {v:?}"),
                        ));
                    }
                    updated.sound = v.clone();
                }
                FoodFieldUpdate::ConsumeParticles(v) => updated.consume_particles = *v,
            }
            let item_name = project
                .item(&existing.item_uuid)
                .map(|i| i.display_name())
                .unwrap_or_default();
            let label_fa = format!("{} غذای «{}» عوض شد", food_field_fa(&update), item_name);
            project
                .nodes
                .insert(uuid.clone(), Node::FoodProfile(updated));
            if !matches!(project.nodes.get(&uuid), Some(Node::FoodProfile(_))) {
                return Err(BusError::ensures(
                    "تغییر غذا اعمال نشد.",
                    None,
                    "food postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreFoodState {
                    food: existing.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreFoodState { food } => {
            let uuid = food.uuid.clone();
            let Some(existing) = project.food_profile(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این پروفایل غذا پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("food profile {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let label_fa = format!("غذای «{}» برگشت", uuid);
            project
                .nodes
                .insert(uuid.clone(), Node::FoodProfile(food.clone()));
            if project.food_profile(&uuid) != Some(&food) {
                return Err(BusError::ensures(
                    "برگرداندن غذا انجام نشد.",
                    None,
                    "restore food state postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreFoodState { food: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::AttachTool { item_uuid, kind } => {
            let Some(item) = project.item(&item_uuid).cloned() else {
                return Err(BusError::requires(
                    "این آیتم پیدا نشد؛ شاید حذف شده.",
                    Some("itemUuid"),
                    format!("item {item_uuid} not found"),
                ));
            };
            if let Some(existing) = project.tool_for_item(&item_uuid) {
                return Err(BusError::requires(
                    "این آیتم از قبل ابزاره؛ همون بخش ابزار رو ویرایش کن.",
                    Some("itemUuid"),
                    format!("tool profile {} already attached", existing.uuid),
                ));
            }
            let mut node = ToolProfileNode::default_for(&item_uuid, kind);
            let uuid = create_uuid();
            node.uuid = uuid.clone();
            let label_fa = format!("آیتم «{}» شد {}", item.display_name(), kind.label_fa());
            project.nodes.insert(uuid.clone(), Node::ToolProfile(node));
            let linked = project
                .tool_for_item(&item_uuid)
                .map(|t| t.uuid == uuid)
                .unwrap_or(false);
            if !linked {
                return Err(BusError::ensures(
                    "پروفایل ابزار به آیتم وصل نشد.",
                    Some("itemUuid"),
                    "tool profile link postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetToolField { uuid, update } => {
            let Some(existing) = project.tool_profile(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این پروفایل ابزار پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("tool profile {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let mut updated = existing.clone();
            match &update {
                ToolFieldUpdate::Kind(v) => updated.tool_kind = *v,
                ToolFieldUpdate::Tier(v) => updated.apply_tier_preset(*v),
                ToolFieldUpdate::MiningSpeed(v) => {
                    if !(0.1..=50.0).contains(v) || v.is_nan() {
                        return Err(BusError::requires(
                            "سرعت کنده‌کاری باید بین ۰٫۱ تا ۵۰ باشه.",
                            Some("miningSpeed"),
                            "tool miningSpeed outside 0.1..=50 or NaN",
                        ));
                    }
                    updated.mining_speed = *v;
                }
                ToolFieldUpdate::Durability(v) => {
                    if !(1..=10_000).contains(v) {
                        return Err(BusError::requires(
                            "دوام ابزار باید بین ۱ تا ۱۰۰۰۰ باشه.",
                            Some("durability"),
                            "tool durability outside 1..=10000",
                        ));
                    }
                    updated.durability = *v;
                }
                ToolFieldUpdate::Enchantability(v) => {
                    if *v > 100 {
                        return Err(BusError::requires(
                            "شانس جادویی باید بین ۰ تا ۱۰۰ باشه.",
                            Some("enchantability"),
                            "tool enchantability > 100",
                        ));
                    }
                    updated.enchantability = *v;
                }
                ToolFieldUpdate::AttackDamage(v) => {
                    if !(-10.0..=50.0).contains(v) || v.is_nan() {
                        return Err(BusError::requires(
                            "آسیب ابزار باید بین -۱۰ تا ۵۰ باشه.",
                            Some("attackDamage"),
                            "tool attackDamage outside -10..=50 or NaN",
                        ));
                    }
                    updated.attack_damage = *v;
                }
                ToolFieldUpdate::AttackSpeed(v) => {
                    if !(-10.0..=10.0).contains(v) || v.is_nan() {
                        return Err(BusError::requires(
                            "سرعت حمله باید بین -۱۰ تا ۱۰ باشه.",
                            Some("attackSpeed"),
                            "tool attackSpeed outside -10..=10 or NaN",
                        ));
                    }
                    updated.attack_speed = *v;
                }
                ToolFieldUpdate::RepairIngredient(v) => {
                    validate_tool_repair(project, v).map_err(|err| {
                        BusError::requires(
                            err,
                            Some("repairIngredient"),
                            "invalid tool repair item",
                        )
                    })?;
                    updated.repair_ingredient = v.clone();
                }
            }
            let item_name = project
                .item(&existing.item_uuid)
                .map(|i| i.display_name())
                .unwrap_or_default();
            let label_fa = format!("{} ابزار «{}» عوض شد", tool_field_fa(&update), item_name);
            project
                .nodes
                .insert(uuid.clone(), Node::ToolProfile(updated));
            if !matches!(project.nodes.get(&uuid), Some(Node::ToolProfile(_))) {
                return Err(BusError::ensures(
                    "تغییر ابزار اعمال نشد.",
                    None,
                    "tool postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreToolState {
                    tool: existing.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreToolState { tool } => {
            let uuid = tool.uuid.clone();
            let Some(existing) = project.tool_profile(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این پروفایل ابزار پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("tool profile {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let label_fa = format!("ابزار «{}» برگشت", uuid);
            project
                .nodes
                .insert(uuid.clone(), Node::ToolProfile(tool.clone()));
            if project.tool_profile(&uuid) != Some(&tool) {
                return Err(BusError::ensures(
                    "برگرداندن ابزار انجام نشد.",
                    None,
                    "restore tool state postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreToolState { tool: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateArmorSet {
            id,
            name_fa,
            name_en,
            defense,
            toughness,
            knockback_resistance,
            equip_sound,
            texture_ref,
        } => {
            unique_registry_id(project, "armor_set", &id, None)?;
            require_mod_namespace(project, &id, "زره کامل")?;
            if name_fa.trim().is_empty() && name_en.trim().is_empty() {
                return Err(BusError::requires(
                    "یه اسم فارسی یا انگلیسی برای زره بنویس.",
                    Some("nameFa"),
                    "armor nameFa and nameEn are both empty",
                ));
            }
            let defense = defense.unwrap_or_else(ArmorSetNode::default_defense);
            for (i, value) in defense.iter().enumerate() {
                if *value > 20 {
                    return Err(BusError::requires(
                        "دفاع هر تکهٔ زره باید بین ۰ تا ۲۰ باشه.",
                        Some("defense"),
                        format!("defense[{i}] {value} > 20"),
                    ));
                }
            }
            let toughness = toughness.unwrap_or(0.0);
            if !(0.0..=20.0).contains(&toughness) || toughness.is_nan() {
                return Err(BusError::requires(
                    "سختی زره باید بین ۰ تا ۲۰ باشه.",
                    Some("toughness"),
                    "toughness outside 0..=20",
                ));
            }
            let knockback_resistance = knockback_resistance.unwrap_or(0.0);
            if !(0.0..=1.0).contains(&knockback_resistance) || knockback_resistance.is_nan() {
                return Err(BusError::requires(
                    "مقاومت به پرت شدن باید بین ۰ تا ۱ باشه.",
                    Some("knockbackResistance"),
                    "knockbackResistance outside 0..=1",
                ));
            }
            let equip_sound = equip_sound.unwrap_or_else(|| "item.armor.equip_iron".to_string());
            if !valid_armor_equip_sound(&equip_sound) {
                return Err(BusError::requires(
                    "این صدای پوشیدن زره رو نمی‌شناسیم؛ یکی از صداهای آماده رو انتخاب کن.",
                    Some("equipSound"),
                    format!("unknown armor equip sound {equip_sound:?}"),
                ));
            }
            if let Some(t) = &texture_ref {
                if !matches!(project.nodes.get(t), Some(Node::Texture(_))) {
                    return Err(BusError::requires(
                        "بافت انتخاب‌شده پیدا نشد.",
                        Some("textureRef"),
                        format!("texture ref {t} missing"),
                    ));
                }
            }
            let uuid = create_uuid();
            let textures = [
                texture_ref.clone(),
                texture_ref.clone(),
                texture_ref.clone(),
                texture_ref,
            ];
            let node = ArmorSetNode {
                uuid: uuid.clone(),
                id: id.clone(),
                name_fa,
                name_en,
                defense,
                toughness,
                knockback_resistance,
                equip_sound,
                textures,
                layer1_ref: None,
                layer2_ref: None,
                trim_note: String::new(),
                creative_tab: project.meta.mod_id.clone(),
            };
            for (_, piece_id) in node.piece_ids() {
                if project
                    .nodes
                    .values()
                    .any(|n| matches!(n, Node::Item(i) if i.id == piece_id))
                {
                    return Err(BusError::requires(
                        "یکی از تکه‌های این زره با یه آیتم دیگه هم‌اسم شده؛ یه شناسهٔ دیگه انتخاب کن.",
                        Some("id"),
                        format!("derived armor item id {piece_id} already exists"),
                    ));
                }
            }
            let label_fa = format!("زرهٔ کامل «{}» ساخته شد", node.display_name());
            project.nodes.insert(uuid.clone(), Node::ArmorSet(node));
            if !matches!(project.nodes.get(&uuid), Some(Node::ArmorSet(_))) {
                return Err(BusError::ensures(
                    "زره ساخته‌شده توی پروژه نیست.",
                    None,
                    "insert failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetArmorField { uuid, update } => {
            let Some(existing) = project.armor_set(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این زره پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("armor set {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let mut updated = existing.clone();
            match &update {
                ArmorFieldUpdate::NameFa(v) => {
                    if v.trim().is_empty() && updated.name_en.trim().is_empty() {
                        return Err(BusError::requires(
                            "اسم زره نمی‌تونه خالی باشه.",
                            Some("nameFa"),
                            "armor nameFa empty while nameEn empty",
                        ));
                    }
                    updated.name_fa = v.clone();
                }
                ArmorFieldUpdate::NameEn(v) => {
                    if v.trim().is_empty() && updated.name_fa.trim().is_empty() {
                        return Err(BusError::requires(
                            "اسم انگلیسی زره نمی‌تونه خالی باشه.",
                            Some("nameEn"),
                            "armor nameEn empty while nameFa empty",
                        ));
                    }
                    updated.name_en = v.clone();
                }
                ArmorFieldUpdate::Defense(v) => {
                    for (i, value) in v.iter().enumerate() {
                        if *value > 20 {
                            return Err(BusError::requires(
                                "دفاع هر تکهٔ زره باید بین ۰ تا ۲۰ باشه.",
                                Some("defense"),
                                format!("defense[{i}] {value} > 20"),
                            ));
                        }
                    }
                    updated.defense = *v;
                }
                ArmorFieldUpdate::Toughness(v) => {
                    if !(0.0..=20.0).contains(v) || v.is_nan() {
                        return Err(BusError::requires(
                            "سختی زره باید بین ۰ تا ۲۰ باشه (مثل الماس ۲).",
                            Some("toughness"),
                            "armor toughness outside 0..=20 or NaN",
                        ));
                    }
                    updated.toughness = *v;
                }
                ArmorFieldUpdate::KnockbackResistance(v) => {
                    if !(0.0..=1.0).contains(v) || v.is_nan() {
                        return Err(BusError::requires(
                            "مقاومت به پرت شدن باید بین ۰ تا ۱ باشه.",
                            Some("knockbackResistance"),
                            "armor knockbackResistance outside 0..=1 or NaN",
                        ));
                    }
                    updated.knockback_resistance = *v;
                }
                ArmorFieldUpdate::EquipSound(v) => {
                    if !valid_armor_equip_sound(v) {
                        return Err(BusError::requires(
                            "این صدای پوشیدن زره رو نمی‌شناسیم؛ یکی از صداهای آماده رو انتخاب کن.",
                            Some("equipSound"),
                            format!("unknown armor equip sound {v:?}"),
                        ));
                    }
                    updated.equip_sound = v.clone();
                }
                ArmorFieldUpdate::Textures(v) => {
                    for (i, tex) in v.iter().enumerate() {
                        if let Some(t) = tex {
                            if !matches!(project.nodes.get(t), Some(Node::Texture(_))) {
                                return Err(BusError::requires(
                                    "بافت انتخاب‌شده پیدا نشد. یه بافت دیگه انتخاب کن.",
                                    Some("textures"),
                                    format!("textures[{i}] ref {t} missing"),
                                ));
                            }
                        }
                    }
                    updated.textures = v.clone();
                }
                ArmorFieldUpdate::Layer1(v) => {
                    if let Some(t) = v {
                        if !matches!(project.nodes.get(t), Some(Node::Texture(_))) {
                            return Err(BusError::requires(
                                "بافت لایهٔ یک پیدا نشد.",
                                Some("layer1"),
                                format!("layer1 ref {t} missing"),
                            ));
                        }
                    }
                    updated.layer1_ref = v.clone();
                }
                ArmorFieldUpdate::Layer2(v) => {
                    if let Some(t) = v {
                        if !matches!(project.nodes.get(t), Some(Node::Texture(_))) {
                            return Err(BusError::requires(
                                "بافت لایهٔ دو پیدا نشد.",
                                Some("layer2"),
                                format!("layer2 ref {t} missing"),
                            ));
                        }
                    }
                    updated.layer2_ref = v.clone();
                }
                ArmorFieldUpdate::TrimNote(v) => updated.trim_note = v.clone(),
                ArmorFieldUpdate::CreativeTab(v) => {
                    if v.trim().is_empty() {
                        return Err(BusError::requires(
                            "تبِ بخش خلاقیت نمی‌تونه خالی باشه.",
                            Some("creativeTab"),
                            "armor creativeTab empty",
                        ));
                    }
                    updated.creative_tab = v.clone();
                }
            }
            let label_fa = format!(
                "{} زرهٔ «{}» عوض شد",
                armor_field_fa(&update),
                existing.display_name()
            );
            project.nodes.insert(uuid.clone(), Node::ArmorSet(updated));
            if !matches!(project.nodes.get(&uuid), Some(Node::ArmorSet(_))) {
                return Err(BusError::ensures(
                    "تغییر زره اعمال نشد.",
                    None,
                    "armor postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreArmorState {
                    armor: existing.clone(),
                },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreArmorState { armor } => {
            let uuid = armor.uuid.clone();
            let Some(existing) = project.armor_set(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این زره پیدا نشد؛ شاید حذف شده.",
                    None,
                    format!("armor set {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let label_fa = format!("زرهٔ «{}» برگشت", existing.display_name());
            project
                .nodes
                .insert(uuid.clone(), Node::ArmorSet(armor.clone()));
            if project.armor_set(&uuid) != Some(&armor) {
                return Err(BusError::ensures(
                    "برگرداندن زره انجام نشد.",
                    None,
                    "restore armor state postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreArmorState { armor: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateModel {
            id,
            name_fa,
            name_en,
            parent,
            texture_ref,
        } => {
            unique_registry_id(project, "model", &id, None)?;
            require_mod_namespace(project, &id, "مدل")?;
            if name_fa.trim().is_empty() && name_en.trim().is_empty() {
                return Err(BusError::requires(
                    "یه اسم برای مدل بنویس.",
                    Some("nameFa"),
                    "model nameFa and nameEn are both empty",
                ));
            }
            let parent = parent.unwrap_or_else(|| "minecraft:block/cube_all".to_string());
            if validate_registry_id(&parent).is_err() {
                return Err(BusError::requires(
                    "والد مدل باید شبیه minecraft:block/cube_all باشه.",
                    Some("parent"),
                    format!("invalid model parent {parent:?}"),
                ));
            }
            require_texture_ref(project, &texture_ref, &id)?;
            let uuid = create_uuid();
            let node = ModelNode {
                uuid: uuid.clone(),
                id,
                name_fa,
                name_en,
                parent,
                texture_ref,
                elements: vec![ModelElement::default_cube(
                    "box_1",
                    [0.0, 0.0, 0.0],
                    [16.0, 16.0, 16.0],
                )],
                display: Default::default(),
                entity: false,
                bones: Vec::new(),
                resolution: None,
                animations: Vec::new(),
            };
            let label_fa = format!("مدل «{}» ساخته شد", node.name_fa.clone());
            project.nodes.insert(uuid.clone(), Node::Model(node));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::ImportBbModel {
            id,
            name_fa,
            name_en,
            source,
            texture_ref,
        } => {
            unique_registry_id(project, "model", &id, None)?;
            require_mod_namespace(project, &id, "مدل")?;
            if name_fa.trim().is_empty() && name_en.trim().is_empty() {
                return Err(BusError::requires(
                    "یه اسم برای مدل وارد کن.",
                    Some("nameFa"),
                    "imported model nameFa and nameEn are both empty",
                ));
            }
            require_texture_ref(project, &texture_ref, &id)?;
            let parsed = crate::bbmodel::import_bbmodel(&source).map_err(|msg| {
                BusError::requires(msg, Some("source"), "bbmodel parse/validation failed")
            })?;
            if parsed.elements.is_empty() {
                return Err(BusError::requires(
                    "فایل .bbmodel هیچ جعبهٔ قابل‌استفاده‌ای نداشت؛ یه مدل با جعبه انتخاب کن.",
                    Some("source"),
                    "bbmodel has no cube elements",
                ));
            }
            let bones: Vec<crate::ir::ModelBone> = parsed
                .bones
                .iter()
                .map(|b| crate::ir::ModelBone {
                    name: b.name.clone(),
                    pivot: b.pivot,
                    parent: b.parent.clone(),
                })
                .collect();
            require_bones(&bones)?;
            let mut elements = Vec::new();
            for (i, bel) in parsed.elements.iter().enumerate() {
                let mut faces = std::collections::BTreeMap::new();
                for (face, f) in [
                    ("north", &bel.faces.north),
                    ("east", &bel.faces.east),
                    ("south", &bel.faces.south),
                    ("west", &bel.faces.west),
                    ("up", &bel.faces.up),
                    ("down", &bel.faces.down),
                ] {
                    faces.insert(face.to_string(), f.uv);
                }
                if !bel.bone.is_empty() && !bones.iter().any(|b| b.name == bel.bone) {
                    return Err(BusError::requires(
                        format!("جعبهٔ «{}» به استخوانی وصل شده که توی فایل نیست.", bel.name),
                        Some(&format!("elements[{i}].bone")),
                        format!("bbmodel element bone {} missing", bel.bone),
                    ));
                }
                let el = ModelElement {
                    name: bel.name.clone(),
                    from: bel.from,
                    to: bel.to,
                    rotation: bel.rotation,
                    origin: bel.origin,
                    faces,
                    bone: bel.bone.clone(),
                };
                require_model_element(&el, i, Some(parsed.resolution))?;
                elements.push(el);
            }
            let uuid = create_uuid();
            let node = ModelNode {
                uuid: uuid.clone(),
                id,
                name_fa,
                name_en,
                parent: if parsed.entity {
                    "minecraft:entity/entity".to_string()
                } else {
                    "minecraft:block/cube_all".to_string()
                },
                texture_ref,
                elements,
                display: Default::default(),
                entity: parsed.entity,
                bones,
                resolution: Some(parsed.resolution),
                animations: Vec::new(),
            };
            let label_fa = format!("مدل «{}» از .bbmodel وارد شد", node.name_fa);
            project.nodes.insert(uuid.clone(), Node::Model(node));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::AddModelElement {
            model_uuid,
            from,
            to,
            uv,
        } => {
            let Some(existing) = project.model_node(&model_uuid).cloned() else {
                return Err(BusError::requires(
                    "این مدل پیدا نشد؛ شاید حذف شده.",
                    Some("modelUuid"),
                    format!("model {model_uuid} not found"),
                ));
            };
            let mut updated = existing.clone();
            let name = format!("box_{}", updated.elements.len() + 1);
            let mut element = ModelElement::default_cube(&name, from, to);
            if let Some(uv) = uv {
                for face in crate::ir::MODEL_FACES {
                    element.faces.insert(face.to_string(), uv);
                }
            }
            let index = updated.elements.len();
            require_model_element(&element, index, updated.resolution)?;
            updated.elements.push(element);
            let label_fa = format!("جعبهٔ تازه به مدل «{}» اضافه شد", existing.name_fa);
            project.nodes.insert(model_uuid, Node::Model(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreModelState { model: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetElementUv {
            model_uuid,
            index,
            face,
            uv,
        } => {
            let Some(existing) = project.model_node(&model_uuid).cloned() else {
                return Err(BusError::requires(
                    "این مدل پیدا نشد؛ شاید حذف شده.",
                    Some("modelUuid"),
                    format!("model {model_uuid} not found"),
                ));
            };
            if index >= existing.elements.len() {
                return Err(BusError::requires(
                    "این جعبه توی مدل نیست.",
                    Some("index"),
                    format!("element index {index} out of range"),
                ));
            }
            if !crate::ir::MODEL_FACES.contains(&face.as_str()) {
                return Err(BusError::requires(
                    "ضلع مدل باید یکی از شش ضلع شمال/شرق/جنوب/غرب/بالا/پایین باشه.",
                    Some("face"),
                    format!("unknown face {face:?}"),
                ));
            }
            require_uv_sized(
                &uv,
                &format!("elements[{index}].faces.{face}"),
                existing.resolution,
            )?;
            let mut updated = existing.clone();
            updated.elements[index].faces.insert(face.clone(), uv);
            let label_fa = format!("UV ضلع {face} مدل «{}» عوض شد", existing.name_fa);
            project.nodes.insert(model_uuid, Node::Model(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreModelState { model: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetModelField { uuid, update } => {
            let Some(existing) = project.model_node(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این مدل پیدا نشد؛ شاید حذف شده.",
                    Some("uuid"),
                    format!("model {uuid} not found"),
                ));
            };
            let mut updated = existing.clone();
            match &update {
                ModelFieldUpdate::Parent(v) => {
                    if validate_registry_id(v).is_err() {
                        return Err(BusError::requires(
                            "والد مدل باید شبیه minecraft:block/cube_all باشه.",
                            Some("parent"),
                            format!("invalid model parent {v:?}"),
                        ));
                    }
                    updated.parent = v.clone();
                }
                ModelFieldUpdate::TextureRef(v) => {
                    if let Some(t) = v {
                        if !matches!(project.nodes.get(t), Some(Node::Texture(_))) {
                            return Err(BusError::requires(
                                "بافت انتخاب‌شده پیدا نشد.",
                                Some("textureRef"),
                                format!("texture ref {t} missing"),
                            ));
                        }
                    }
                    updated.texture_ref = v.clone();
                }
                ModelFieldUpdate::Display { target, transform } => {
                    if !matches!(target.as_str(), "gui" | "hand" | "ground") {
                        return Err(BusError::requires(
                            "جای نمایش باید کیف، دست یا زمین باشه.",
                            Some("display"),
                            format!("unknown display target {target:?}"),
                        ));
                    }
                    require_transform(transform, target)?;
                    match target.as_str() {
                        "gui" => updated.display.gui = transform.clone(),
                        "hand" => updated.display.hand = transform.clone(),
                        _ => updated.display.ground = transform.clone(),
                    }
                }
                ModelFieldUpdate::SetElement { index, element } => {
                    if *index >= existing.elements.len() {
                        return Err(BusError::requires(
                            "این جعبه توی مدل نیست.",
                            Some("index"),
                            format!("element index {index} out of range"),
                        ));
                    }
                    require_model_element(element, *index, updated.resolution)?;
                    if !element.bone.trim().is_empty()
                        && !existing.bones.iter().any(|b| b.name == element.bone)
                    {
                        return Err(BusError::requires(
                            "این استخوان توی مدل نیست؛ اول یه استخوان با همین اسم بساز.",
                            Some(&format!("elements[{index}].bone")),
                            format!("element bone {:?} missing", element.bone),
                        ));
                    }
                    updated.elements[*index] = element.clone();
                }
                ModelFieldUpdate::Bones(bones) => {
                    require_bones(bones)?;
                    for (i, el) in existing.elements.iter().enumerate() {
                        if !el.bone.trim().is_empty() && !bones.iter().any(|b| b.name == el.bone) {
                            return Err(BusError::requires(
                                format!(
                                    "جعبهٔ «{}» هنوز به استخوان «{}» وصله؛ اول وصلش رو عوض کن.",
                                    el.name, el.bone
                                ),
                                Some(&format!("elements[{i}].bone")),
                                format!("element {i} still references bone {}", el.bone),
                            ));
                        }
                    }
                    updated.bones = bones.clone();
                }
                ModelFieldUpdate::Resolution(size) => {
                    if let Some([w, h]) = size {
                        if *w == 0 || *h == 0 || *w > 256 || *h > 256 {
                            return Err(BusError::requires(
                                "اندازهٔ بافت مدل باید بین ۱ تا ۲۵۶ در ۱ تا ۲۵۶ باشه (مثل ۶۴×۳۲).",
                                Some("resolution"),
                                format!("model resolution {w}x{h} outside 1..=256"),
                            ));
                        }
                    }
                    for (i, el) in existing.elements.iter().enumerate() {
                        require_model_element(el, i, *size)?;
                    }
                    updated.resolution = *size;
                }
                ModelFieldUpdate::RemoveElement { index } => {
                    if *index >= existing.elements.len() {
                        return Err(BusError::requires(
                            "این جعبه توی مدل نیست.",
                            Some("index"),
                            format!("element index {index} out of range"),
                        ));
                    }
                    if existing.elements.len() <= 1 {
                        return Err(BusError::requires(
                            "مدل باید حداقل یه جعبه داشته باشه؛ جعبهٔ آخری رو نمی‌شه برداشت.",
                            Some("elements"),
                            "cannot remove last model element",
                        ));
                    }
                    updated.elements.remove(*index);
                }
            }
            let label_fa = format!("تنظیم مدل «{}» عوض شد", existing.name_fa);
            project.nodes.insert(uuid, Node::Model(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreModelState { model: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::AddAnimationClip {
            model_uuid,
            name,
            length,
            looped,
        } => {
            let Some(existing) = project.model_node(&model_uuid).cloned() else {
                return Err(BusError::requires(
                    "این مدل پیدا نشد؛ شاید حذف شده.",
                    Some("modelUuid"),
                    format!("model {model_uuid} not found"),
                ));
            };
            if !existing.entity {
                return Err(BusError::requires(
                    "انیمیشن فقط برای مدل موجود (entity) ساخته می‌شه.",
                    Some("modelUuid"),
                    "animations require an entity model",
                ));
            }
            let name = name.trim().to_lowercase();
            if name.is_empty() || name.len() > 32 {
                return Err(BusError::requires(
                    "اسم انیمیشن نمی‌تونه خالی باشه و حداکثر ۳۲ حرف جا داره.",
                    Some("name"),
                    "animation clip name empty or too long",
                ));
            }
            if existing.animations.iter().any(|a| a.name == name) {
                return Err(BusError::requires(
                    format!("انیمیشنی با اسم «{name}» از قبل هست؛ اسم دیگه‌ای بذار."),
                    Some("name"),
                    format!("duplicate animation clip {name}"),
                ));
            }
            let length = length.unwrap_or(1.0);
            require_animation_length(length, "length")?;
            let mut updated = existing.clone();
            updated.animations.push(crate::ir::ModelAnimation {
                name: name.clone(),
                length,
                looped: looped.unwrap_or(true),
                tracks: Vec::new(),
            });
            let label_fa = format!("انیمیشن «{name}» به مدل «{}» اضافه شد", existing.name_fa);
            project.nodes.insert(model_uuid, Node::Model(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreModelState { model: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::AddKeyframe {
            model_uuid,
            clip,
            bone,
            time,
            rotation,
            position,
            easing,
        } => {
            let Some(existing) = project.model_node(&model_uuid).cloned() else {
                return Err(BusError::requires(
                    "این مدل پیدا نشد؛ شاید حذف شده.",
                    Some("modelUuid"),
                    format!("model {model_uuid} not found"),
                ));
            };
            let Some(ci) = existing.animations.iter().position(|a| a.name == clip) else {
                return Err(BusError::requires(
                    format!("انیمیشن «{clip}» توی این مدل نیست."),
                    Some("clip"),
                    format!("animation clip {clip} not found"),
                ));
            };
            if !existing.bones.iter().any(|b| b.name == bone) {
                return Err(BusError::requires(
                    format!("استخوان «{bone}» توی این مدل نیست."),
                    Some("bone"),
                    format!("animation bone {bone} not found"),
                ));
            }
            let length = existing.animations[ci].length;
            require_keyframe_values(
                time,
                length,
                &rotation,
                &position.unwrap_or([0.0; 3]),
                "time",
            )?;
            let mut updated = existing.clone();
            let anim = &mut updated.animations[ci];
            let ti = match anim.tracks.iter().position(|t| t.bone == bone) {
                Some(i) => i,
                None => {
                    anim.tracks.push(crate::ir::AnimationTrack {
                        bone: bone.clone(),
                        keyframes: Vec::new(),
                    });
                    anim.tracks.len() - 1
                }
            };
            let kf = crate::ir::AnimationKeyframe {
                time,
                rotation,
                position: position.unwrap_or([0.0; 3]),
                easing: easing.unwrap_or(crate::ir::AnimationEasing::Linear),
            };
            if anim.tracks[ti]
                .keyframes
                .iter()
                .any(|k| (k.time - kf.time).abs() < 1e-4)
            {
                return Err(BusError::requires(
                    "برای این استخوان توی همین زمان از قبل کی‌فریم هست؛ زمانش رو عوض کن.",
                    Some("time"),
                    "duplicate keyframe time for bone",
                ));
            }
            anim.tracks[ti].keyframes.push(kf);
            anim.tracks[ti].keyframes.sort_by(|a, b| {
                a.time
                    .partial_cmp(&b.time)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let label_fa = format!("کی‌فریم تازه به «{bone}» در انیمیشن «{clip}» اضافه شد");
            project.nodes.insert(model_uuid, Node::Model(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreModelState { model: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::MoveKeyframe {
            model_uuid,
            clip,
            bone,
            index,
            time,
            rotation,
            easing,
        } => {
            let Some(existing) = project.model_node(&model_uuid).cloned() else {
                return Err(BusError::requires(
                    "این مدل پیدا نشد؛ شاید حذف شده.",
                    Some("modelUuid"),
                    format!("model {model_uuid} not found"),
                ));
            };
            let Some(ci) = existing.animations.iter().position(|a| a.name == clip) else {
                return Err(BusError::requires(
                    format!("انیمیشن «{clip}» توی این مدل نیست."),
                    Some("clip"),
                    format!("animation clip {clip} not found"),
                ));
            };
            let Some(ti) = existing.animations[ci]
                .tracks
                .iter()
                .position(|t| t.bone == bone)
            else {
                return Err(BusError::requires(
                    format!("برای استخوان «{bone}» توی این انیمیشن کی‌فریمی نیست."),
                    Some("bone"),
                    format!("animation track for bone {bone} not found"),
                ));
            };
            if index >= existing.animations[ci].tracks[ti].keyframes.len() {
                return Err(BusError::requires(
                    "این کی‌فریم توی انیمیشن نیست.",
                    Some("index"),
                    format!("keyframe index {index} out of range"),
                ));
            }
            let length = existing.animations[ci].length;
            let old = existing.animations[ci].tracks[ti].keyframes[index].clone();
            let new_rot = rotation.unwrap_or(old.rotation);
            require_keyframe_values(time, length, &new_rot, &old.position, "time")?;
            if existing.animations[ci].tracks[ti]
                .keyframes
                .iter()
                .enumerate()
                .any(|(i, k)| i != index && (k.time - time).abs() < 1e-4)
            {
                return Err(BusError::requires(
                    "برای این استخوان توی همین زمان از قبل کی‌فریم هست؛ زمانش رو عوض کن.",
                    Some("time"),
                    "keyframe time collides with another keyframe",
                ));
            }
            let mut updated = existing.clone();
            let kf = &mut updated.animations[ci].tracks[ti].keyframes[index];
            kf.time = time;
            kf.rotation = new_rot;
            if let Some(e) = easing {
                kf.easing = e;
            }
            updated.animations[ci].tracks[ti].keyframes.sort_by(|a, b| {
                a.time
                    .partial_cmp(&b.time)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let label_fa = format!("کی‌فریم «{bone}» در انیمیشن «{clip}» جابه‌جا شد");
            project.nodes.insert(model_uuid, Node::Model(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreModelState { model: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RemoveKeyframe {
            model_uuid,
            clip,
            bone,
            index,
        } => {
            let Some(existing) = project.model_node(&model_uuid).cloned() else {
                return Err(BusError::requires(
                    "این مدل پیدا نشد؛ شاید حذف شده.",
                    Some("modelUuid"),
                    format!("model {model_uuid} not found"),
                ));
            };
            let Some(ci) = existing.animations.iter().position(|a| a.name == clip) else {
                return Err(BusError::requires(
                    format!("انیمیشن «{clip}» توی این مدل نیست."),
                    Some("clip"),
                    format!("animation clip {clip} not found"),
                ));
            };
            let Some(ti) = existing.animations[ci]
                .tracks
                .iter()
                .position(|t| t.bone == bone)
            else {
                return Err(BusError::requires(
                    format!("برای استخوان «{bone}» توی این انیمیشن کی‌فریمی نیست."),
                    Some("bone"),
                    format!("animation track for bone {bone} not found"),
                ));
            };
            if index >= existing.animations[ci].tracks[ti].keyframes.len() {
                return Err(BusError::requires(
                    "این کی‌فریم توی انیمیشن نیست.",
                    Some("index"),
                    format!("keyframe index {index} out of range"),
                ));
            }
            let mut updated = existing.clone();
            updated.animations[ci].tracks[ti].keyframes.remove(index);
            if updated.animations[ci].tracks[ti].keyframes.is_empty() {
                updated.animations[ci].tracks.remove(ti);
            }
            let label_fa = format!("کی‌فریم «{bone}» از انیمیشن «{clip}» حذف شد");
            project.nodes.insert(model_uuid, Node::Model(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreModelState { model: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreModelState { model } => {
            let uuid = model.uuid.clone();
            let Some(existing) = project.model_node(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این مدل پیدا نشد؛ شاید حذف شده.",
                    Some("uuid"),
                    format!("model {uuid} not found"),
                ));
            };
            let label_fa = format!("مدل «{}» برگشت", existing.name_fa);
            project
                .nodes
                .insert(uuid.clone(), Node::Model(model.clone()));
            if project.model_node(&uuid) != Some(&model) {
                return Err(BusError::ensures(
                    "برگرداندن مدل انجام نشد.",
                    None,
                    "restore model state postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreModelState { model: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateLootTable {
            id,
            name_fa,
            name_en,
            context,
        } => {
            unique_registry_id(project, "loot_table", &id, None)?;
            require_mod_namespace(project, &id, "جدول لوت")?;
            if name_fa.trim().is_empty() && name_en.trim().is_empty() {
                return Err(BusError::requires(
                    "یه اسم برای جدول لوت بنویس.",
                    Some("nameFa"),
                    "loot table nameFa and nameEn are both empty",
                ));
            }
            let uuid = create_uuid();
            let node = LootTableNode {
                uuid: uuid.clone(),
                id,
                name_fa,
                name_en,
                context: context.unwrap_or(LootContext::Block),
                pools: vec![LootPool::default_pool()],
            };
            let label_fa = format!("جدول لوت «{}» ساخته شد", node.name_fa);
            project.nodes.insert(uuid.clone(), Node::LootTable(node));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::AddLootEntry {
            table_uuid,
            item,
            weight,
            min,
            max,
            fortune_bonus,
            silk_touch,
            killed_by_player,
            pool_index,
        } => {
            let Some(existing) = project.loot_table(&table_uuid).cloned() else {
                return Err(BusError::requires(
                    "این جدول لوت پیدا نشد؛ شاید حذف شده.",
                    Some("tableUuid"),
                    format!("loot table {table_uuid} not found"),
                ));
            };
            let pi = pool_index.unwrap_or(0);
            if pi >= existing.pools.len() {
                return Err(BusError::requires(
                    "این استخر توی جدول لوت نیست.",
                    Some("poolIndex"),
                    format!("pool index {pi} out of range"),
                ));
            }
            let entry = LootEntry {
                item: item.clone(),
                weight: weight.unwrap_or(1),
                min: min.unwrap_or(1),
                max: max.unwrap_or(1),
                fortune_bonus: fortune_bonus.unwrap_or(false),
                silk_touch: silk_touch.unwrap_or(false),
                killed_by_player: killed_by_player.unwrap_or(false),
            };
            crate::loot::validate_loot_entry(&entry).map_err(|(msg, field, detail)| {
                BusError::requires(msg, Some(field), format!("loot pool {pi}: {detail}"))
            })?;
            let mut updated = existing.clone();
            updated.pools[pi].entries.push(entry);
            crate::loot::validate_pools(&updated.pools)
                .map_err(|(msg, field, _, detail)| BusError::requires(msg, Some(&field), detail))?;
            let label_fa = format!("ورودی «{item}» به جدول لوت «{}» اضافه شد", existing.name_fa);
            project.nodes.insert(table_uuid, Node::LootTable(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreLootState { table: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetLootField { uuid, update } => {
            let Some(existing) = project.loot_table(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این جدول لوت پیدا نشد؛ شاید حذف شده.",
                    Some("uuid"),
                    format!("loot table {uuid} not found"),
                ));
            };
            let mut updated = existing.clone();
            match &update {
                LootFieldUpdate::NameFa(v) => {
                    if v.trim().is_empty() && updated.name_en.trim().is_empty() {
                        return Err(BusError::requires(
                            "اسم جدول لوت نمی‌تونه خالی باشه.",
                            Some("nameFa"),
                            "loot nameFa empty while nameEn empty",
                        ));
                    }
                    updated.name_fa = v.clone();
                }
                LootFieldUpdate::NameEn(v) => {
                    if v.trim().is_empty() && updated.name_fa.trim().is_empty() {
                        return Err(BusError::requires(
                            "اسم انگلیسی جدول لوت نمی‌تونه خالی باشه.",
                            Some("nameEn"),
                            "loot nameEn empty while nameFa empty",
                        ));
                    }
                    updated.name_en = v.clone();
                }
                LootFieldUpdate::Context(c) => updated.context = *c,
                LootFieldUpdate::Pools(pools) => {
                    crate::loot::validate_pools(pools).map_err(|(msg, field, _, detail)| {
                        BusError::requires(msg, Some(&field), detail)
                    })?;
                    updated.pools = pools.clone();
                }
            }
            let label_fa = format!("تنظیم جدول لوت «{}» عوض شد", existing.name_fa);
            project.nodes.insert(uuid, Node::LootTable(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreLootState { table: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetLootRawJson { uuid, json } => {
            let Some(existing) = project.loot_table(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این جدول لوت پیدا نشد؛ شاید حذف شده.",
                    Some("uuid"),
                    format!("loot table {uuid} not found"),
                ));
            };
            let (context, pools) = crate::loot::parse_raw_loot_json(&json).map_err(|msg| {
                BusError::requires(msg, Some("rawJson"), "raw loot JSON rejected")
            })?;
            let mut updated = existing.clone();
            updated.context = context;
            updated.pools = pools;
            let label_fa = format!("JSON جدول لوت «{}» اعمال شد", existing.name_fa);
            project.nodes.insert(uuid, Node::LootTable(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreLootState { table: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreLootState { table } => {
            let uuid = table.uuid.clone();
            let Some(existing) = project.loot_table(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این جدول لوت پیدا نشد؛ شاید حذف شده.",
                    Some("uuid"),
                    format!("loot table {uuid} not found"),
                ));
            };
            let label_fa = format!("جدول لوت «{}» برگشت", existing.name_fa);
            project
                .nodes
                .insert(uuid.clone(), Node::LootTable(table.clone()));
            if project.loot_table(&uuid) != Some(&table) {
                return Err(BusError::ensures(
                    "برگرداندن جدول لوت انجام نشد.",
                    None,
                    "restore loot state postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreLootState { table: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::CreateTagSet {
            id,
            registry,
            members,
            replace,
        } => {
            unique_registry_id(project, "tag_set", &id, None)?;
            require_mod_or_minecraft_tag(&id)?;
            let members = members.unwrap_or_default();
            require_tag_members(&members)?;
            let uuid = create_uuid();
            let node = TagSetNode {
                uuid: uuid.clone(),
                id: id.clone(),
                registry: registry.unwrap_or(TagRegistry::Block),
                members,
                replace: replace.unwrap_or(false),
            };
            let label_fa = format!("تگ «{id}» ساخته شد");
            project.nodes.insert(uuid.clone(), Node::TagSet(node));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::ToggleTagMember { uuid, member } => {
            let Some(existing) = project.tag_set(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این تگ پیدا نشد؛ شاید حذف شده.",
                    Some("uuid"),
                    format!("tag set {uuid} not found"),
                ));
            };
            require_tag_members(std::slice::from_ref(&member))?;
            let mut updated = existing.clone();
            if let Some(pos) = updated.members.iter().position(|m| m == &member) {
                updated.members.remove(pos);
            } else {
                updated.members.push(member.clone());
                updated.members.sort();
                updated.members.dedup();
            }
            let label_fa = format!("عضو «{member}» تگ «{}» عوض شد", existing.id);
            project.nodes.insert(uuid, Node::TagSet(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreTagState { tag: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::SetTagField { uuid, update } => {
            let Some(existing) = project.tag_set(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این تگ پیدا نشد؛ شاید حذف شده.",
                    Some("uuid"),
                    format!("tag set {uuid} not found"),
                ));
            };
            let mut updated = existing.clone();
            match &update {
                TagFieldUpdate::Registry(r) => updated.registry = *r,
                TagFieldUpdate::Members(m) => {
                    require_tag_members(m)?;
                    updated.members = m.clone();
                }
                TagFieldUpdate::Replace(v) => updated.replace = *v,
            }
            let label_fa = format!("تنظیم تگ «{}» عوض شد", existing.id);
            project.nodes.insert(uuid, Node::TagSet(updated));
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreTagState { tag: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreTagState { tag } => {
            let uuid = tag.uuid.clone();
            let Some(existing) = project.tag_set(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این تگ پیدا نشد؛ شاید حذف شده.",
                    Some("uuid"),
                    format!("tag set {uuid} not found"),
                ));
            };
            let label_fa = format!("تگ «{}» برگشت", existing.id);
            project
                .nodes
                .insert(uuid.clone(), Node::TagSet(tag.clone()));
            if project.tag_set(&uuid) != Some(&tag) {
                return Err(BusError::ensures(
                    "برگرداندن تگ انجام نشد.",
                    None,
                    "restore tag set postcondition failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreTagState { tag: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::DeleteNode { uuid } => {
            let Some(existing) = project.nodes.get(&uuid).cloned() else {
                return Err(BusError::requires(
                    "این شیء پیدا نشد؛ شاید قبلاً حذف شده.",
                    None,
                    format!("node {uuid} not found"),
                )
                .with_node(&uuid));
            };
            let refs = referrers_of(project, &uuid);
            if !refs.is_empty() {
                let list = refs
                    .iter()
                    .map(|(_, id, fields)| format!("{id} ({})", fields.join(", ")))
                    .collect::<Vec<_>>()
                    .join("، ");
                return Err(BusError::requires(
                    format!(
                        "اول باید از «{}» استفاده‌هایی که شده رو برداری؛ این‌ها بهش وصل‌اند: {list}",
                        existing.display_name()
                    ),
                    None,
                    format!("referenced by {}", list),
                )
                .with_node(&uuid));
            }
            let label_fa = format!("«{}» حذف شد", existing.display_name());
            project.nodes.remove(&uuid);
            if project.nodes.contains_key(&uuid) {
                return Err(BusError::ensures(
                    "حذف انجام نشد.",
                    None,
                    "node still present",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::RestoreNode { node: existing },
                label_fa,
                label_en: spec.name_en.to_string(),
            })
        }
        Command::RestoreNode { node } => {
            let uuid = node.uuid().to_string();
            if project.nodes.contains_key(&uuid) {
                return Err(BusError::requires(
                    "این شیء از قبل توی پروژه هست.",
                    None,
                    format!("node {uuid} already exists"),
                ));
            }
            project.nodes.insert(uuid.clone(), node.clone());
            if !project.nodes.contains_key(&uuid) {
                return Err(BusError::ensures(
                    "بازگردانی انجام نشد.",
                    None,
                    "restore failed",
                ));
            }
            Ok(AppliedStep {
                command: forward.clone(),
                inverse: Command::DeleteNode { uuid },
                label_fa: format!("«{}» برگشت", node.display_name()),
                label_en: spec.name_en.to_string(),
            })
        }
    }
}

fn require_mod_or_minecraft_tag(id: &str) -> Result<(), BusError> {
    if validate_registry_id(id).is_err() {
        return Err(BusError::requires(
            "شناسهٔ تگ باید شبیه namespace:path باشه (مثلاً minecraft:mineable/pickaxe).",
            Some("id"),
            format!("invalid tag id {id:?}"),
        ));
    }
    let ns = crate::ir::registry_namespace(id).unwrap_or("");
    if ns.is_empty() {
        return Err(BusError::requires(
            "شناسهٔ تگ باید namespace داشته باشه.",
            Some("id"),
            format!("missing tag namespace in {id:?}"),
        ));
    }
    Ok(())
}

fn require_tag_members(members: &[String]) -> Result<(), BusError> {
    for (i, m) in members.iter().enumerate() {
        if validate_registry_id(m).is_err() {
            return Err(BusError::requires(
                "شناسهٔ عضو تگ باید شبیه namespace:name باشه.",
                Some("members"),
                format!("members[{i}] invalid id {m:?}"),
            ));
        }
    }
    Ok(())
}

fn require_model_ref(
    project: &ModProject,
    value: &Option<String>,
    node_uuid: &str,
) -> Result<(), BusError> {
    if let Some(m) = value {
        if !matches!(project.nodes.get(m), Some(Node::Model(_))) {
            return Err(BusError::requires(
                "مدل انتخاب‌شده پیدا نشد. یه مدل دیگه انتخاب کن.",
                Some("modelRef"),
                format!("model ref {m} missing"),
            )
            .with_node(node_uuid));
        }
    }
    Ok(())
}

fn require_uv_sized(uv: &[f32; 4], field: &str, size: Option<[u32; 2]>) -> Result<(), BusError> {
    let (max_w, max_h) = size
        .map(|[w, h]| (w as f32, h as f32))
        .unwrap_or((64.0, 64.0));
    if uv.iter().any(|v| !v.is_finite() || *v < 0.0)
        || uv[0] >= uv[2]
        || uv[1] >= uv[3]
        || uv[2] > max_w
        || uv[3] > max_h
    {
        let msg = if size.is_some() {
            format!(
                "UV باید داخل اندازهٔ بافت مدل ({}×{}) باشه و نقطهٔ شروعش از پایان کوچک‌تر باشه.",
                max_w as u32, max_h as u32
            )
        } else {
            "UV باید داخل محدودهٔ بافت باشه و نقطهٔ شروعش از پایان کوچک‌تر باشه (۰ تا ۶۴).".to_string()
        };
        return Err(BusError::requires(
            msg,
            Some(field),
            format!("invalid uv {uv:?} at {field}"),
        ));
    }
    Ok(())
}

fn require_animation_length(length: f32, field: &str) -> Result<(), BusError> {
    if !length.is_finite() || !(0.05..=10.0).contains(&length) {
        return Err(BusError::requires(
            "طول انیمیشن باید بین ۰٫۰۵ تا ۱۰ ثانیه باشه.",
            Some(field),
            format!("animation length {length} outside 0.05..=10"),
        ));
    }
    Ok(())
}

fn require_keyframe_values(
    time: f32,
    length: f32,
    rotation: &[f32; 3],
    position: &[f32; 3],
    field: &str,
) -> Result<(), BusError> {
    if !time.is_finite() || time < 0.0 || time > length {
        return Err(BusError::requires(
            "زمان کی‌فریم باید بین صفر تا طول انیمیشن باشه.",
            Some(field),
            format!("keyframe time {time} outside 0..={length}"),
        ));
    }
    if rotation
        .iter()
        .any(|v| !v.is_finite() || *v < -180.0 || *v > 180.0)
    {
        return Err(BusError::requires(
            "چرخش کی‌فریم باید بین -۱۸۰ تا ۱۸۰ درجه باشه.",
            Some("rotation"),
            format!("keyframe rotation {rotation:?} outside -180..=180"),
        ));
    }
    if position
        .iter()
        .any(|v| !v.is_finite() || *v < -64.0 || *v > 64.0)
    {
        return Err(BusError::requires(
            "جابه‌جایی کی‌فریم باید بین -۶۴ تا ۶۴ پیکسل باشه.",
            Some("position"),
            format!("keyframe position {position:?} outside -64..=64"),
        ));
    }
    Ok(())
}

fn require_bones(bones: &[crate::ir::ModelBone]) -> Result<(), BusError> {
    if bones.len() > 32 {
        return Err(BusError::requires(
            "مدل موجود حداکثر ۳۲ استخوان می‌تونه داشته باشه.",
            Some("bones"),
            format!("too many bones: {}", bones.len()),
        ));
    }
    for (i, bone) in bones.iter().enumerate() {
        let name = bone.name.trim();
        if name.is_empty() || name.chars().count() > 32 {
            return Err(BusError::requires(
                "اسم استخوان باید بین ۱ تا ۳۲ کاراکتر باشه.",
                Some(&format!("bones[{i}].name")),
                "bone name empty or too long",
            ));
        }
        if bones
            .iter()
            .enumerate()
            .any(|(j, other)| j < i && other.name.trim() == name)
        {
            return Err(BusError::requires(
                format!("اسم استخوان «{name}» دو بار استفاده شده؛ یه اسم دیگه بذار."),
                Some(&format!("bones[{i}].name")),
                format!("duplicate bone name {name:?}"),
            ));
        }
        if bone
            .pivot
            .iter()
            .any(|v| !v.is_finite() || *v < -64.0 || *v > 64.0)
        {
            return Err(BusError::requires(
                "نقطهٔ لولای استخوان باید بین -۶۴ تا ۶۴ باشه.",
                Some(&format!("bones[{i}].pivot")),
                format!("bone pivot {:?} outside -64..=64", bone.pivot),
            ));
        }
        if let Some(parent) = &bone.parent {
            if parent.trim() == name {
                return Err(BusError::requires(
                    "استخوان نمی‌تونه والد خودش باشه.",
                    Some(&format!("bones[{i}].parent")),
                    "bone is its own parent",
                ));
            }
            if !bones.iter().any(|b| b.name.trim() == parent.trim()) {
                return Err(BusError::requires(
                    format!("استخوان والد «{parent}» توی لیست استخوان‌ها نیست."),
                    Some(&format!("bones[{i}].parent")),
                    format!("missing parent bone {parent:?}"),
                ));
            }
        }
    }
    // Parent cycle check.
    for i in 0..bones.len() {
        let mut cur = bones[i].parent.as_deref();
        let mut depth = 0usize;
        while let Some(parent) = cur {
            depth += 1;
            if depth > bones.len() {
                return Err(BusError::requires(
                    "زنجیرهٔ والد استخوان‌ها حلقه شده؛ یه والد درست انتخاب کن.",
                    Some(&format!("bones[{i}].parent")),
                    "bone parent cycle",
                ));
            }
            cur = bones
                .iter()
                .find(|b| b.name.trim() == parent.trim())
                .and_then(|b| b.parent.as_deref());
        }
    }
    Ok(())
}

fn require_transform(t: &crate::ir::DisplayTransform, target: &str) -> Result<(), BusError> {
    for v in t
        .rotation
        .iter()
        .chain(t.translation.iter())
        .chain(t.scale.iter())
    {
        if !v.is_finite() {
            return Err(BusError::requires(
                "عددهای جای نمایش باید عدد واقعی باشن.",
                Some(&format!("display.{target}")),
                "non-finite display transform",
            ));
        }
    }
    if t.rotation.iter().any(|v| *v < -180.0 || *v > 180.0) {
        return Err(BusError::requires(
            "چرخش نمایش باید بین -۱۸۰ تا ۱۸۰ درجه باشه.",
            Some(&format!("display.{target}.rotation")),
            "display rotation outside -180..=180",
        ));
    }
    if t.translation.iter().any(|v| *v < -80.0 || *v > 80.0) {
        return Err(BusError::requires(
            "جابه‌جایی نمایش باید بین -۸۰ تا ۸۰ باشه.",
            Some(&format!("display.{target}.translation")),
            "display translation outside -80..=80",
        ));
    }
    if t.scale.iter().any(|v| *v < 0.1 || *v > 4.0) {
        return Err(BusError::requires(
            "اندازهٔ نمایش باید بین ۰٫۱ تا ۴ باشه.",
            Some(&format!("display.{target}.scale")),
            "display scale outside 0.1..=4",
        ));
    }
    Ok(())
}

fn require_model_element(
    el: &ModelElement,
    index: usize,
    size: Option<[u32; 2]>,
) -> Result<(), BusError> {
    for (i, v) in el.from.iter().enumerate() {
        if !v.is_finite() || *v < -16.0 || *v > 32.0 {
            return Err(BusError::requires(
                "مختصات شروع جعبه باید بین -۱۶ تا ۳۲ باشه (مثل مدل‌های خود ماینکرفت).",
                Some(&format!("elements[{index}].from")),
                format!("element from[{i}]={v} outside -16..=32"),
            ));
        }
    }
    for (i, v) in el.to.iter().enumerate() {
        if !v.is_finite() || *v < -16.0 || *v > 32.0 {
            return Err(BusError::requires(
                "مختصات پایان جعبه باید بین -۱۶ تا ۳۲ باشه (مثل مدل‌های خود ماینکرفت).",
                Some(&format!("elements[{index}].to")),
                format!("element to[{i}]={v} outside -16..=32"),
            ));
        }
    }
    for i in 0..3 {
        if el.from[i] > el.to[i] {
            return Err(BusError::requires(
                "نقطهٔ شروع جعبه نباید از پایان بزرگ‌تر باشه؛ اندازهٔ جعبه باید مثبت باشه.",
                Some(&format!("elements[{index}].to")),
                format!("from[{i}] > to[{i}]"),
            ));
        }
    }
    if let Some(rot) = el.rotation {
        let non_zero: Vec<(usize, f32)> = rot
            .iter()
            .enumerate()
            .filter(|(_, v)| v.abs() > 0.001)
            .map(|(i, v)| (i, *v))
            .collect();
        if non_zero.len() > 1 {
            return Err(BusError::requires(
                "جاهای مدل ماینکرفت فقط دور یک محور می‌چرخه؛ فقط یکی از سه عدد چرخش رو غیرصفر بذار.",
                Some(&format!("elements[{index}].rotation")),
                format!("multiple rotation axes in {rot:?}"),
            ));
        }
        for (_, angle) in non_zero {
            if ![-45.0, -22.5, 0.0, 22.5, 45.0].contains(&angle) {
                return Err(BusError::requires(
                    "چرخش جعبه فقط می‌تونه ۴۵، ۲۲٫۵، ۰، منفی ۲۲٫۵ یا منفی ۴۵ درجه باشه.",
                    Some(&format!("elements[{index}].rotation")),
                    format!("rotation angle {angle} not in allowed set"),
                ));
            }
        }
        let Some(origin) = el.origin else {
            return Err(BusError::requires(
                "برای جعبهٔ چرخیده نقطهٔ چرخش (مرکز دوران) هم لازمه.",
                Some(&format!("elements[{index}].origin")),
                "rotation without origin",
            ));
        };
        if origin
            .iter()
            .any(|v| !v.is_finite() || *v < -16.0 || *v > 32.0)
        {
            return Err(BusError::requires(
                "نقطهٔ چرخش جعبه باید بین -۱۶ تا ۳۲ باشه.",
                Some(&format!("elements[{index}].origin")),
                format!("origin {origin:?} outside -16..=32"),
            ));
        }
    } else if let Some(origin) = el.origin {
        if origin
            .iter()
            .any(|v| !v.is_finite() || *v < -16.0 || *v > 32.0)
        {
            return Err(BusError::requires(
                "نقطهٔ چرخش جعبه باید بین -۱۶ تا ۳۲ باشه.",
                Some(&format!("elements[{index}].origin")),
                format!("origin {origin:?} outside -16..=32"),
            ));
        }
    }
    for face in crate::ir::MODEL_FACES {
        if let Some(uv) = el.faces.get(face) {
            require_uv_sized(uv, &format!("elements[{index}].faces.{face}"), size)?;
        } else {
            return Err(BusError::requires(
                format!("UV ضلع {face} جعبه تنظیم نشده."),
                Some(&format!("elements[{index}].faces.{face}")),
                format!("missing face uv {face}"),
            ));
        }
    }
    Ok(())
}

fn armor_field_fa(update: &ArmorFieldUpdate) -> &'static str {
    match update {
        ArmorFieldUpdate::NameFa(_) => "اسم فارسی",
        ArmorFieldUpdate::NameEn(_) => "اسم انگلیسی",
        ArmorFieldUpdate::Defense(_) => "دفاع چهار تکه",
        ArmorFieldUpdate::Toughness(_) => "سختی",
        ArmorFieldUpdate::KnockbackResistance(_) => "مقاومت به پرت شدن",
        ArmorFieldUpdate::EquipSound(_) => "صدای پوشیدن",
        ArmorFieldUpdate::Textures(_) => "بافت تکه‌ها",
        ArmorFieldUpdate::Layer1(_) => "بافت لایهٔ یک",
        ArmorFieldUpdate::Layer2(_) => "بافت لایهٔ دو",
        ArmorFieldUpdate::TrimNote(_) => "یادداشت تزئین",
        ArmorFieldUpdate::CreativeTab(_) => "تب خلاقیت",
    }
}

fn tool_field_fa(update: &ToolFieldUpdate) -> &'static str {
    match update {
        ToolFieldUpdate::Kind(_) => "نوع",
        ToolFieldUpdate::Tier(_) => "جنس",
        ToolFieldUpdate::MiningSpeed(_) => "سرعت کنده‌کاری",
        ToolFieldUpdate::Durability(_) => "دوام",
        ToolFieldUpdate::Enchantability(_) => "شانس جادویی",
        ToolFieldUpdate::AttackDamage(_) => "آسیب",
        ToolFieldUpdate::AttackSpeed(_) => "سرعت حمله",
        ToolFieldUpdate::RepairIngredient(_) => "آیتم تعمیر",
    }
}

fn food_field_fa(update: &FoodFieldUpdate) -> &'static str {
    match update {
        FoodFieldUpdate::Hunger(_) => "گرسنگی",
        FoodFieldUpdate::Saturation(_) => "سیری",
        FoodFieldUpdate::EatTicks(_) => "مدت خوردن",
        FoodFieldUpdate::AlwaysEdible(_) => "همیشه قابل خوردن",
        FoodFieldUpdate::Effects(_) => "افکت‌ها",
        FoodFieldUpdate::ContainerReturn(_) => "ظرف باقی‌مانده",
        FoodFieldUpdate::Animation(_) => "حرکت خوردن",
        FoodFieldUpdate::Sound(_) => "صدای خوردن",
        FoodFieldUpdate::ConsumeParticles(_) => "ذره‌های خوردن",
    }
}

fn item_field_fa(update: &ItemFieldUpdate) -> &'static str {
    match update {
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
    }
}

fn block_field_fa(update: &BlockFieldUpdate) -> &'static str {
    match update {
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
    }
}

fn item_inverse(old: &ItemNode, update: &ItemFieldUpdate) -> ItemFieldUpdate {
    match update {
        ItemFieldUpdate::NameFa(_) => ItemFieldUpdate::NameFa(old.name_fa.clone()),
        ItemFieldUpdate::NameEn(_) => ItemFieldUpdate::NameEn(old.name_en.clone()),
        ItemFieldUpdate::MaxStack(_) => ItemFieldUpdate::MaxStack(old.max_stack),
        ItemFieldUpdate::Rarity(_) => ItemFieldUpdate::Rarity(old.rarity),
        ItemFieldUpdate::Glint(_) => ItemFieldUpdate::Glint(old.glint),
        ItemFieldUpdate::FireResistant(_) => ItemFieldUpdate::FireResistant(old.fire_resistant),
        ItemFieldUpdate::Lore(_) => ItemFieldUpdate::Lore(old.lore.clone()),
        ItemFieldUpdate::TooltipColor(_) => {
            ItemFieldUpdate::TooltipColor(old.tooltip_color.clone())
        }
        ItemFieldUpdate::TextureRef(_) => ItemFieldUpdate::TextureRef(old.texture_ref.clone()),
        ItemFieldUpdate::ModelRef(_) => ItemFieldUpdate::ModelRef(old.model_ref.clone()),
        ItemFieldUpdate::CreativeTab(_) => ItemFieldUpdate::CreativeTab(old.creative_tab.clone()),
    }
}

fn block_inverse(old: &BlockNode, update: &BlockFieldUpdate) -> BlockFieldUpdate {
    match update {
        BlockFieldUpdate::NameFa(_) => BlockFieldUpdate::NameFa(old.name_fa.clone()),
        BlockFieldUpdate::NameEn(_) => BlockFieldUpdate::NameEn(old.name_en.clone()),
        BlockFieldUpdate::Hardness(_) => BlockFieldUpdate::Hardness(old.hardness),
        BlockFieldUpdate::Resistance(_) => BlockFieldUpdate::Resistance(old.resistance),
        BlockFieldUpdate::Tool(_) => BlockFieldUpdate::Tool(old.tool),
        BlockFieldUpdate::ToolTier(_) => BlockFieldUpdate::ToolTier(old.tool_tier),
        BlockFieldUpdate::Light(_) => BlockFieldUpdate::Light(old.light),
        BlockFieldUpdate::SoundGroup(_) => BlockFieldUpdate::SoundGroup(old.sound_group.clone()),
        BlockFieldUpdate::MapColor(_) => BlockFieldUpdate::MapColor(old.map_color.clone()),
        BlockFieldUpdate::Shape(_) => BlockFieldUpdate::Shape(old.shape),
        BlockFieldUpdate::BlockstateProps(_) => {
            BlockFieldUpdate::BlockstateProps(old.blockstate_props.clone())
        }
        BlockFieldUpdate::LootRef(_) => BlockFieldUpdate::LootRef(old.loot_ref.clone()),
        BlockFieldUpdate::Tags(_) => BlockFieldUpdate::Tags(old.tags.clone()),
        BlockFieldUpdate::TextureRef(_) => BlockFieldUpdate::TextureRef(old.texture_ref.clone()),
        BlockFieldUpdate::ModelRef(_) => BlockFieldUpdate::ModelRef(old.model_ref.clone()),
        BlockFieldUpdate::CreativeTab(_) => BlockFieldUpdate::CreativeTab(old.creative_tab.clone()),
    }
}

/// Convenience for tests and callers that need a canonical snapshot.
pub fn project_fingerprint(project: &ModProject) -> String {
    canonical_json(project)
}
