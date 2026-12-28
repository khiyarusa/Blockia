//! Stage 32 machines and block entities: validation, process preview lists,
//! procedural block textures and GUI layout binding.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::gui;
use crate::ir::{
    GuiScreenNode, GuiSlot, MachineNode, MachinePreset, MachineProcess, MachineRedstoneMode,
    ModProject, Node, ShiftClickRule,
};

pub const MIN_SLOTS: u8 = 2;
pub const MAX_SLOTS: u8 = 27;
pub const PLAYER_SLOTS: u16 = 36;

pub struct MachineIssue {
    pub code: &'static str,
    pub severity: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

fn missue(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> MachineIssue {
    MachineIssue {
        code,
        severity: "error",
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

fn mwarning(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> MachineIssue {
    MachineIssue {
        code,
        severity: "warning",
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

fn valid_id(value: &str) -> bool {
    crate::ir::validate_registry_id(value.trim()).is_ok()
}

pub fn fuel_slot_for(preset: MachinePreset) -> Option<u8> {
    match preset {
        MachinePreset::Furnace | MachinePreset::Crusher => Some(1),
        MachinePreset::Chest | MachinePreset::Tank => None,
    }
}

pub fn output_slot_for(preset: MachinePreset) -> u8 {
    match preset {
        MachinePreset::Furnace | MachinePreset::Crusher => 2,
        MachinePreset::Chest => 0,
        MachinePreset::Tank => 1,
    }
}

pub fn slot_count_for(preset: MachinePreset) -> u8 {
    match preset {
        MachinePreset::Furnace | MachinePreset::Crusher => 3,
        MachinePreset::Chest => 27,
        MachinePreset::Tank => 2,
    }
}

pub fn default_processes(preset: MachinePreset) -> Vec<MachineProcess> {
    match preset {
        MachinePreset::Furnace => vec![MachineProcess {
            input_item: "minecraft:raw_iron".to_string(),
            input_count: 1,
            output_item: "minecraft:iron_ingot".to_string(),
            output_count: 1,
            process_ticks: 200,
        }],
        MachinePreset::Crusher => vec![MachineProcess {
            input_item: "minecraft:cobblestone".to_string(),
            input_count: 1,
            output_item: "minecraft:gravel".to_string(),
            output_count: 1,
            process_ticks: 100,
        }],
        MachinePreset::Chest | MachinePreset::Tank => Vec::new(),
    }
}

pub fn default_machine_fields(preset: MachinePreset) -> (u8, u8, Option<u8>, u8, String, u32) {
    let fuel_slot = fuel_slot_for(preset);
    (
        slot_count_for(preset),
        0,
        fuel_slot,
        output_slot_for(preset),
        if fuel_slot.is_some() {
            "minecraft:coal".to_string()
        } else {
            String::new()
        },
        if fuel_slot.is_some() { 200 } else { 0 },
    )
}

pub fn slot_role_fa(machine: &MachineNode, index: u16) -> String {
    if machine.preset == MachinePreset::Chest {
        return "ذخیره".to_string();
    }
    if index == machine.input_slot as u16 {
        "ورودی".to_string()
    } else if machine.fuel_slot == Some(index as u8) {
        "سوخت".to_string()
    } else if index == machine.output_slot as u16 {
        "خروجی".to_string()
    } else {
        "ذخیره".to_string()
    }
}

pub fn machine_issues(project: &ModProject, machine: &MachineNode) -> Vec<MachineIssue> {
    let mut out = Vec::new();
    if machine.name_fa.trim().is_empty() && machine.name_en.trim().is_empty() {
        out.push(missue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای ماشین بنویس.",
            "machine name fa/en both empty",
        ));
    }
    if !valid_id(&machine.id) {
        out.push(missue(
            "machine.bad_id",
            "id",
            "شناسهٔ ماشین باید شبیه «اسم‌مود:اسم_ماشین» باشه.",
            format!("invalid machine id {:?}", machine.id),
        ));
    } else if project.block_by_id(&machine.id).is_some()
        || project.item_by_id(&machine.id).is_some()
    {
        out.push(missue(
            "machine.id_conflict",
            "id",
            format!(
                "شناسهٔ «{}» از قبل برای یه بلوک یا آیتم توی پروژه استفاده شده؛ یه اسم دیگه برای ماشین انتخاب کن.",
                machine.id
            ),
            format!("machine id {} conflicts with existing block/item", machine.id),
        ));
    }
    if !(MIN_SLOTS..=MAX_SLOTS).contains(&machine.slot_count) {
        out.push(missue(
            "numeric.machine_slots",
            "slotCount",
            format!(
                "تعداد خانه‌های ماشین باید بین {} تا {} باشه.",
                MIN_SLOTS, MAX_SLOTS
            ),
            format!("machine slot_count {} outside 2..=27", machine.slot_count),
        ));
    }
    if machine.slot_count > 0 {
        if machine.input_slot >= machine.slot_count {
            out.push(missue(
                "numeric.machine_input_slot",
                "inputSlot",
                format!(
                    "شمارهٔ خانهٔ ورودی ({}) باید کمتر از تعداد خانه‌ها ({}) باشه.",
                    machine.input_slot, machine.slot_count
                ),
                format!(
                    "machine input slot {} >= slot_count {}",
                    machine.input_slot, machine.slot_count
                ),
            ));
        }
        if machine.output_slot >= machine.slot_count {
            out.push(missue(
                "numeric.machine_output_slot",
                "outputSlot",
                format!(
                    "شمارهٔ خانهٔ خروجی ({}) باید کمتر از تعداد خانه‌ها ({}) باشه.",
                    machine.output_slot, machine.slot_count
                ),
                format!(
                    "machine output slot {} >= slot_count {}",
                    machine.output_slot, machine.slot_count
                ),
            ));
        }
        if machine.input_slot == machine.output_slot && machine.preset != MachinePreset::Chest {
            out.push(missue(
                "machine.slot_overlap",
                "outputSlot",
                "خانهٔ ورودی و خروجی نباید یکی باشن؛ آیتم واردشده همون‌جا گم می‌شه.",
                "machine input_slot == output_slot",
            ));
        }
    }
    let needs_fuel = matches!(
        machine.preset,
        MachinePreset::Furnace | MachinePreset::Crusher
    );
    match (needs_fuel, machine.fuel_slot) {
        (true, None) => out.push(missue(
            "machine.fuel_slot",
            "fuelSlot",
            format!(
                "ماشین «{}» باید یه خانهٔ سوخت داشته باشه.",
                machine.preset.label_fa()
            ),
            "furnace/crusher machine requires fuel_slot",
        )),
        (false, Some(_)) => out.push(missue(
            "machine.fuel_slot",
            "fuelSlot",
            format!(
                "ماشین «{}» سوخت نمی‌خواد؛ خانهٔ سوخت رو خالی بذار.",
                machine.preset.label_fa()
            ),
            "chest/tank machine must not have fuel_slot",
        )),
        (true, Some(fuel)) => {
            if machine.slot_count > 0 && fuel >= machine.slot_count {
                out.push(missue(
                    "numeric.machine_fuel_slot",
                    "fuelSlot",
                    format!(
                        "شمارهٔ خانهٔ سوخت ({fuel}) باید کمتر از تعداد خانه‌ها ({}) باشه.",
                        machine.slot_count
                    ),
                    format!(
                        "machine fuel slot {fuel} >= slot_count {}",
                        machine.slot_count
                    ),
                ));
            }
            if fuel == machine.input_slot || fuel == machine.output_slot {
                out.push(missue(
                    "machine.slot_overlap",
                    "fuelSlot",
                    "خانهٔ سوخت باید با خانهٔ ورودی و خروجی فرق داشته باشه.",
                    "machine fuel_slot overlaps input/output slot",
                ));
            }
            if !valid_id(&machine.fuel_item) {
                out.push(missue(
                    "machine.fuel_item",
                    "fuelItem",
                    "آیتم سوخت باید شناسه‌ای شبیه minecraft:coal باشه.",
                    format!("invalid machine fuel item {:?}", machine.fuel_item),
                ));
            }
            if !(1..=2000).contains(&machine.fuel_burn_ticks) {
                out.push(missue(
                    "numeric.machine_fuel_ticks",
                    "fuelBurnTicks",
                    "مدت سوختن هر آیتم سوخت باید بین ۱ تا ۲۰۰۰ تیک باشه (۲۰ تیک = یک ثانیه).",
                    format!(
                        "machine fuel_burn_ticks {} outside 1..=2000",
                        machine.fuel_burn_ticks
                    ),
                ));
            }
        }
        _ => {}
    }
    if machine.preset == MachinePreset::Chest && !machine.processes.is_empty() {
        out.push(missue(
            "machine.chest_process",
            "processes",
            "صندوق فقط جا برای نگه‌داری آیتم‌هاست و دستور پردازش نمی‌گیره؛ اگه پردازش می‌خوای نوع ماشین رو عوض کن.",
            "chest machine cannot have processes",
        ));
    }
    let mut seen_inputs: Vec<&str> = Vec::new();
    for (i, process) in machine.processes.iter().enumerate() {
        if !valid_id(&process.input_item) {
            out.push(missue(
                "machine.process_item",
                format!("processes[{i}].inputItem"),
                format!(
                    "آیتم ورودی دستور {} باید شناسهٔ درستی شبیه minecraft:raw_iron باشه.",
                    i + 1
                ),
                format!("invalid process input {:?}", process.input_item),
            ));
        }
        if !valid_id(&process.output_item) {
            out.push(missue(
                "machine.process_item",
                format!("processes[{i}].outputItem"),
                format!(
                    "آیتم خروجی دستور {} باید شناسهٔ درستی شبیه minecraft:iron_ingot باشه.",
                    i + 1
                ),
                format!("invalid process output {:?}", process.output_item),
            ));
        }
        if process.input_item == process.output_item && valid_id(&process.input_item) {
            out.push(missue(
                "machine.process_same_item",
                format!("processes[{i}].outputItem"),
                "آیتم خروجی نباید با آیتم ورودی یکی باشه؛ وگرنه پردازش بی‌معنیه.",
                "process input_item == output_item",
            ));
        }
        if process.input_count == 0 || process.input_count > 64 {
            out.push(missue(
                "numeric.machine_process_counts",
                format!("processes[{i}].inputCount"),
                "تعداد آیتم ورودی هر بار پردازش باید بین ۱ تا ۶۴ باشه.",
                format!("process input_count {} outside 1..=64", process.input_count),
            ));
        }
        if process.output_count == 0 || process.output_count > 64 {
            out.push(missue(
                "numeric.machine_process_counts",
                format!("processes[{i}].outputCount"),
                "تعداد آیتم خروجی هر بار پردازش باید بین ۱ تا ۶۴ باشه.",
                format!("output_count {} outside 1..=64", process.output_count),
            ));
        }
        if !(5..=1200).contains(&process.process_ticks) {
            out.push(missue(
                "numeric.machine_process_ticks",
                format!("processes[{i}].processTicks"),
                "مدت هر پردازش باید بین ۵ تا ۱۲۰۰ تیک باشه (۲۰ تیک = یک ثانیه).",
                format!("process_ticks {} outside 5..=1200", process.process_ticks),
            ));
        }
        if seen_inputs.contains(&process.input_item.as_str()) {
            out.push(missue(
                "machine.process_duplicate",
                format!("processes[{i}].inputItem"),
                format!(
                    "برای آیتم «{}» بیش از یک دستور پردازش گذاشتی؛ هر آیتم ورودی فقط یه دستور می‌تونه داشته باشه.",
                    process.input_item
                ),
                format!("duplicate process input {:?}", process.input_item),
            ));
        } else {
            seen_inputs.push(&process.input_item);
        }
    }
    if needs_fuel && machine.processes.is_empty() {
        out.push(mwarning(
            "machine.no_process",
            "processes",
            "هیچ دستور پردازشی برای این ماشین نذاشتی؛ ماشین فقط سوخت مصرف می‌کنه و چیزی نمی‌سازه.",
            "furnace/crusher machine has no process recipes",
        ));
    }
    match machine.gui_ref.as_deref() {
        Some(gui_uuid) => match project.nodes.get(gui_uuid) {
            Some(Node::GuiScreen(gui)) => {
                if gui::container_slots(gui) != machine.slot_count as u16 {
                    out.push(missue(
                        "machine.gui_slots",
                        "guiRef",
                        format!(
                            "صفحهٔ رابط «{}» {} خانه داره ولی این ماشین {} خانه داره؛ اندازه‌شون باید یکی باشه.",
                            gui.display_name(),
                            gui::container_slots(gui),
                            machine.slot_count
                        ),
                        format!(
                            "machine gui container slots {} != machine slot_count {}",
                            gui::container_slots(gui),
                            machine.slot_count
                        ),
                    ));
                }
            }
            _ => out.push(missue(
                "reference.machine_gui",
                "guiRef",
                "صفحهٔ رابط انتخاب‌شده پیدا نشد؛ شاید حذف شده. یه صفحهٔ تازه انتخاب کن یا بدون صفحه بذارش.",
                format!("machine gui {gui_uuid} missing or not a gui_screen"),
            )),
        },
        None => out.push(mwarning(
            "machine.gui_unbound",
            "guiRef",
            "هنوز صفحهٔ رابطی به این ماشین وصل نکردی؛ ماشین کار می‌کنه ولی بازیکن نمی‌تونه بازش کنه تا صفحه بسازی.",
            "machine has no bound GUI screen",
        )),
    }
    out
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct MachineSlotPreview {
    pub index: u16,
    pub role_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct MachineProcessPreview {
    pub label_fa: String,
    pub process_ticks: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct MachinePreview {
    pub preset_label_fa: String,
    pub slot_count: u8,
    pub input_slot: u8,
    pub fuel_slot: Option<u8>,
    pub output_slot: u8,
    pub slots: Vec<MachineSlotPreview>,
    pub processes: Vec<MachineProcessPreview>,
    pub fuel_label_fa: String,
    pub redstone_label_fa: String,
    pub comparator_label_fa: String,
    pub persistence_label_fa: String,
    pub gui_label_fa: String,
    pub comparator_formula_fa: String,
    pub texture_pixels: Vec<u8>,
}

pub fn machine_preview(project: &ModProject, machine: &MachineNode) -> MachinePreview {
    let slots = (0..machine.slot_count as u16)
        .map(|index| MachineSlotPreview {
            index,
            role_fa: slot_role_fa(machine, index),
        })
        .collect();
    let processes = machine
        .processes
        .iter()
        .map(|p| MachineProcessPreview {
            label_fa: format!(
                "{} ×{} → {} ×{} ({} تیک)",
                p.input_item, p.input_count, p.output_item, p.output_count, p.process_ticks
            ),
            process_ticks: p.process_ticks,
        })
        .collect();
    let fuel_label_fa = match machine.fuel_slot {
        Some(slot) => format!(
            "سوخت: {} در خانهٔ {} (هر دانه {} تیک)",
            machine.fuel_item, slot, machine.fuel_burn_ticks
        ),
        None => "این نوع ماشین سوخت نمی‌خواد".to_string(),
    };
    let redstone_label_fa = match machine.redstone_mode {
        MachineRedstoneMode::Ignored => "به سیگنال ردستون کاری نداره".to_string(),
        MachineRedstoneMode::RequiresSignal => "فقط با سیگنال ردستون روشن کار می‌کنه".to_string(),
        MachineRedstoneMode::Inverted => "وقتی سیگنال ردستون قطع باشه کار می‌کنه".to_string(),
    };
    let comparator_label_fa = if machine.comparator {
        "سیگنال مقایسه‌گر روشنه".to_string()
    } else {
        "سیگنال مقایسه‌گر خاموشه".to_string()
    };
    let persistence_label_fa = if machine.persistence {
        "محتویات و پیشرفت پردازش توی ذخیرهٔ دنیا می‌مونه".to_string()
    } else {
        "بعد از بستن دنیا محتویات پاک می‌شه".to_string()
    };
    let gui_label_fa = machine
        .gui_ref
        .as_deref()
        .and_then(|u| project.gui(u))
        .map(|g| format!("صفحهٔ «{}» ({})", g.display_name(), g.id))
        .unwrap_or_else(|| "بدون صفحهٔ رابط".to_string());
    MachinePreview {
        preset_label_fa: machine.preset.label_fa().to_string(),
        slot_count: machine.slot_count,
        input_slot: machine.input_slot,
        fuel_slot: machine.fuel_slot,
        output_slot: machine.output_slot,
        slots,
        processes,
        fuel_label_fa,
        redstone_label_fa,
        comparator_label_fa,
        persistence_label_fa,
        gui_label_fa,
        comparator_formula_fa: "سیگنال مقایسه‌گر از پرشدگی خانه‌ها حساب می‌شه؛ اگه در حال پردازش یا سوختن باشه حداقل ۱ می‌ده (۰ تا ۱۵)."
            .to_string(),
        texture_pixels: machine_texture_pixels(machine),
    }
}

pub fn machine_texture_pixels(machine: &MachineNode) -> Vec<u8> {
    let seed = machine
        .id
        .bytes()
        .fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let (metal, accent, dark) = match machine.preset {
        MachinePreset::Furnace => ([86u8, 78, 72], [255u8, 150, 60], [26, 22, 20]),
        MachinePreset::Crusher => ([74, 82, 94], [196u8, 210, 226], [20, 24, 30]),
        MachinePreset::Chest => ([148, 104, 58], [255u8, 204, 120], [48, 32, 18]),
        MachinePreset::Tank => ([94, 124, 142], [110u8, 208, 255], [18, 32, 42]),
    };
    let mut out = Vec::with_capacity(16 * 16 * 4);
    for y in 0..16u32 {
        for x in 0..16u32 {
            let edge = x == 0 || y == 0 || x == 15 || y == 15;
            let inset = x == 2 || y == 2 || x == 13 || y == 13;
            let g = ((seed.wrapping_add(x * 7 + y * 13)) % 5) as u8;
            let mut rgb = if edge {
                dark
            } else if inset {
                [
                    metal[0].saturating_sub(24),
                    metal[1].saturating_sub(22),
                    metal[2].saturating_sub(20),
                ]
            } else {
                [
                    metal[0].saturating_add(g),
                    metal[1].saturating_add(g),
                    metal[2].saturating_add(g),
                ]
            };
            match machine.preset {
                MachinePreset::Furnace => {
                    if (5..11).contains(&x) && (7..13).contains(&y) {
                        rgb = if y > 8 { [255, 120, 40] } else { accent };
                    }
                    if (4..12).contains(&y) && y == 5 {
                        rgb = dark;
                    }
                }
                MachinePreset::Crusher => {
                    let cx = x as i32 - 7;
                    let cy = y as i32 - 8;
                    let d = cx * cx + cy * cy;
                    if (4..=22).contains(&d) && (cx + cy) % 2 == 0 {
                        rgb = accent;
                    }
                    if d < 4 {
                        rgb = dark;
                    }
                }
                MachinePreset::Chest => {
                    if y == 6 || y == 7 {
                        rgb = dark;
                    }
                    if (7..9).contains(&x) && (6..10).contains(&y) {
                        rgb = accent;
                    }
                }
                MachinePreset::Tank => {
                    if (3..13).contains(&x) && (3..13).contains(&y) {
                        let wave = ((x + y) % 4) as u8;
                        rgb = [
                            accent[0].saturating_sub(wave * 8),
                            accent[1].saturating_sub(wave * 6),
                            accent[2],
                        ];
                        if x == 3 || x == 12 || y == 3 {
                            rgb = [210, 236, 250];
                        }
                    }
                }
            }
            out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
    }
    out
}

pub struct MachineScreenModel {
    pub background_path: String,
    pub width: u32,
    pub height: u32,
    pub slots: Vec<(u16, u32, u32)>,
    pub player_inventory: bool,
    pub player_inv_y: u32,
    pub player_label_y: u32,
    pub rules: Vec<ShiftClickRule>,
    pub total_slots: u16,
    pub synthetic_gui: Option<GuiScreenNode>,
}

/// Layout + background binding for a machine menu/screen. When `gui_ref`
/// resolves, the machine reuses that GUI's background, slot positions and
/// shift-click rules; otherwise it gets an implicit compact layout.
pub fn machine_screen_model(project: &ModProject, machine: &MachineNode) -> MachineScreenModel {
    let path = crate::ir::registry_path(&machine.id)
        .unwrap_or(&machine.id)
        .to_string();
    if let Some(gui) = machine.gui_ref.as_deref().and_then(|u| project.gui(u)) {
        let gui_path = crate::ir::registry_path(&gui.id)
            .unwrap_or(&gui.id)
            .to_string();
        let mut ordered: Vec<&GuiSlot> = gui.slots.iter().collect();
        ordered.sort_by_key(|s| s.index);
        let slots = ordered
            .into_iter()
            .map(|s| {
                let (x, y) = gui::container_slot_pos(s);
                (s.index, x, y)
            })
            .collect();
        return MachineScreenModel {
            background_path: gui_path,
            width: gui::GUI_WIDTH,
            height: gui::gui_height(gui),
            slots,
            player_inventory: gui.player_inventory,
            player_inv_y: gui::player_inventory_y(gui.rows),
            player_label_y: gui::player_inventory_label_y(gui.rows),
            rules: gui.shift_click_rules.clone(),
            total_slots: machine.slot_count as u16
                + if gui.player_inventory {
                    PLAYER_SLOTS
                } else {
                    0
                },
            synthetic_gui: None,
        };
    }
    let cols = machine.slot_count.clamp(1, 9);
    let rows = machine.slot_count.div_ceil(cols).max(1);
    let slots: Vec<GuiSlot> = (0..machine.slot_count)
        .map(|i| GuiSlot {
            index: i as u16,
            col: i % cols,
            row: i / cols,
        })
        .collect();
    let container = machine.slot_count as u16;
    let rules = vec![
        ShiftClickRule {
            from_start: 0,
            from_end: container - 1,
            to_start: container,
            to_end: container + PLAYER_SLOTS - 1,
        },
        ShiftClickRule {
            from_start: container,
            from_end: container + PLAYER_SLOTS - 1,
            to_start: 0,
            to_end: container - 1,
        },
    ];
    let synthetic = GuiScreenNode {
        uuid: format!("synthetic-{}", machine.uuid),
        id: machine.id.clone(),
        name_fa: machine.name_fa.clone(),
        name_en: machine.name_en.clone(),
        cols,
        rows,
        background_ref: None,
        player_inventory: true,
        slots: slots.clone(),
        shift_click_rules: rules.clone(),
    };
    let positioned: Vec<(u16, u32, u32)> = slots
        .iter()
        .map(|s| {
            let (x, y) = gui::container_slot_pos(s);
            (s.index, x, y)
        })
        .collect();
    MachineScreenModel {
        background_path: path,
        width: gui::GUI_WIDTH,
        height: gui::gui_height(&synthetic),
        slots: positioned,
        player_inventory: true,
        player_inv_y: gui::player_inventory_y(rows),
        player_label_y: gui::player_inventory_label_y(rows),
        rules,
        total_slots: container + PLAYER_SLOTS,
        synthetic_gui: Some(synthetic),
    }
}

pub fn machine_summary(project: &ModProject, machine: &MachineNode) -> String {
    let gui = machine
        .gui_ref
        .as_deref()
        .and_then(|u| project.gui(u))
        .map(|g| g.id.clone())
        .unwrap_or_else(|| "none".to_string());
    format!(
        "{}|{}|slots:{}|in:{}|fuel:{}|out:{}|processes:{}|fuel:{}:{}|redstone:{}|comparator:{}|persist:{}|gui:{}",
        machine.id,
        machine.preset.mc_name(),
        machine.slot_count,
        machine.input_slot,
        machine
            .fuel_slot
            .map(|s| s.to_string())
            .unwrap_or_else(|| "-".to_string()),
        machine.output_slot,
        machine.processes.len(),
        if machine.fuel_item.trim().is_empty() {
            "-"
        } else {
            machine.fuel_item.trim()
        },
        machine.fuel_burn_ticks,
        machine.redstone_mode.mc_name(),
        machine.comparator,
        machine.persistence,
        gui
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn machine_fixture_is_clean_and_layout_matches_gui() {
        let project = crate::fixture::machine_project();
        let machine = project
            .machine_by_id("firecraft:ember_furnace")
            .expect("machine fixture");
        let issues = machine_issues(&project, machine);
        assert!(
            issues.is_empty(),
            "machine issues: {:?}",
            issues
                .iter()
                .map(|i| (i.code, i.field.clone(), i.message_fa.clone()))
                .collect::<Vec<_>>()
        );
        assert_eq!(machine.preset, MachinePreset::Furnace);
        assert_eq!(machine.slot_count, 3);
        assert_eq!(machine.fuel_slot, Some(1));
        assert_eq!(machine.output_slot, 2);
        assert_eq!(machine.processes.len(), 1);
        assert_eq!(machine.processes[0].process_ticks, 10);
        let preview = machine_preview(&project, machine);
        assert_eq!(preview.slot_count, 3);
        assert_eq!(preview.slots.len(), 3);
        assert_eq!(preview.slots[0].role_fa, "ورودی");
        assert_eq!(preview.slots[1].role_fa, "سوخت");
        assert_eq!(preview.slots[2].role_fa, "خروجی");
        assert_eq!(preview.processes.len(), 1);
        assert_eq!(preview.texture_pixels.len(), 16 * 16 * 4);
        let screen = machine_screen_model(&project, machine);
        assert_eq!(screen.background_path, "ember_furnace_gui");
        assert_eq!(screen.width, 176);
        assert_eq!(screen.height, 130);
        assert_eq!(screen.slots.len(), 3);
        assert_eq!(screen.slots[2], (2, 44, 18));
        assert!(screen.player_inventory);
        assert_eq!(screen.total_slots, 39);
        assert!(machine_summary(&project, machine).contains(
            "firecraft:ember_furnace|furnace|slots:3|in:0|fuel:1|out:2|processes:1|fuel:minecraft:coal:200|redstone:ignored|comparator:true|persist:true|gui:firecraft:ember_furnace_gui"
        ));
    }

    #[test]
    fn machine_issues_catch_ranges_processes_fuel_and_gui_mismatch() {
        let project = crate::fixture::machine_project();
        let mut machine = project
            .machine_by_id("firecraft:ember_furnace")
            .unwrap()
            .clone();
        machine.id = "firecraft:ember_block".to_string();
        machine.slot_count = 50;
        machine.input_slot = 60;
        machine.output_slot = 61;
        machine.fuel_slot = None;
        machine.processes = vec![
            MachineProcess {
                input_item: "bad id".to_string(),
                input_count: 0,
                output_item: "bad out".to_string(),
                output_count: 99,
                process_ticks: 1,
            },
            MachineProcess {
                input_item: "minecraft:iron_ore".to_string(),
                input_count: 1,
                output_item: "minecraft:iron_ore".to_string(),
                output_count: 1,
                process_ticks: 200,
            },
            MachineProcess {
                input_item: "minecraft:iron_ore".to_string(),
                input_count: 1,
                output_item: "minecraft:iron_ingot".to_string(),
                output_count: 1,
                process_ticks: 200,
            },
        ];
        machine.gui_ref = Some(crate::fixture::fixed_gui_uuid());
        let issues = machine_issues(&project, &machine);
        let has =
            |code: &str, field: &str| issues.iter().any(|i| i.code == code && i.field == field);
        assert!(has("machine.id_conflict", "id"));
        assert!(has("numeric.machine_slots", "slotCount"));
        assert!(has("numeric.machine_input_slot", "inputSlot"));
        assert!(has("machine.fuel_slot", "fuelSlot"));
        assert!(has("machine.process_item", "processes[0].inputItem"));
        assert!(has("machine.process_item", "processes[0].outputItem"));
        assert!(has(
            "numeric.machine_process_counts",
            "processes[0].inputCount"
        ));
        assert!(has(
            "numeric.machine_process_counts",
            "processes[0].outputCount"
        ));
        assert!(has(
            "numeric.machine_process_ticks",
            "processes[0].processTicks"
        ));
        assert!(has("machine.process_same_item", "processes[1].outputItem"));
        assert!(has("machine.process_duplicate", "processes[2].inputItem"));
        assert!(has("machine.gui_slots", "guiRef"));
        machine.gui_ref = Some("missing-gui".to_string());
        let issues = machine_issues(&project, &machine);
        assert!(
            issues
                .iter()
                .any(|i| i.code == "reference.machine_gui" && i.field == "guiRef")
        );
        machine.gui_ref = None;
        machine.processes.clear();
        machine.slot_count = 3;
        machine.preset = MachinePreset::Chest;
        machine.fuel_slot = Some(1);
        machine.processes.push(MachineProcess {
            input_item: "minecraft:cobblestone".to_string(),
            input_count: 1,
            output_item: "minecraft:gravel".to_string(),
            output_count: 1,
            process_ticks: 20,
        });
        let issues = machine_issues(&project, &machine);
        assert!(issues.iter().any(|i| i.code == "machine.chest_process"));
        assert!(issues.iter().any(|i| i.code == "machine.fuel_slot"));
        assert!(issues.iter().any(|i| i.code == "machine.gui_unbound"));
    }
}
