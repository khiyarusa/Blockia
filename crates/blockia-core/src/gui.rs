//! Stage 31 GUI screens: slot layout math, pinned validation, procedural
//! background textures, shift-click rules and preview data for the canvas.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::{GuiScreenNode, GuiSlot, ModProject, Node, ShiftClickRule};

pub const GUI_WIDTH: u32 = 176;
pub const SLOT_PITCH: u32 = 18;
pub const SLOT_SIZE: u32 = 16;
pub const MAX_COLS: u8 = 9;
pub const MAX_ROWS: u8 = 6;
pub const PLAYER_SLOTS: u16 = 36;

pub struct GuiIssue {
    pub code: &'static str,
    pub severity: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
    pub fix: Option<crate::command::Command>,
}

fn gissue(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> GuiIssue {
    GuiIssue {
        code,
        severity: "error",
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
        fix: None,
    }
}

fn gwarning(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> GuiIssue {
    GuiIssue {
        code,
        severity: "warning",
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
        fix: None,
    }
}

pub fn default_slots(cols: u8, rows: u8) -> Vec<GuiSlot> {
    let mut out = Vec::new();
    let mut index = 0u16;
    for row in 0..rows {
        for col in 0..cols {
            out.push(GuiSlot { index, col, row });
            index += 1;
        }
    }
    out
}

pub fn default_rules(cols: u8, rows: u8, player_inventory: bool) -> Vec<ShiftClickRule> {
    let container = cols as u16 * rows as u16;
    if !player_inventory || container == 0 {
        return Vec::new();
    }
    vec![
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
    ]
}

pub fn padding_top() -> u32 {
    18
}

pub fn container_slot_pos(slot: &GuiSlot) -> (u32, u32) {
    (
        8 + slot.col as u32 * SLOT_PITCH,
        padding_top() + slot.row as u32 * SLOT_PITCH,
    )
}

pub fn player_inventory_y(rows: u8) -> u32 {
    padding_top() + rows as u32 * SLOT_PITCH + 12
}

pub fn gui_height(gui: &GuiScreenNode) -> u32 {
    if gui.player_inventory {
        player_inventory_y(gui.rows) + 58 + 18 + 6
    } else {
        padding_top() + gui.rows as u32 * SLOT_PITCH + 12
    }
}

pub fn player_inventory_label_y(rows: u8) -> u32 {
    player_inventory_y(rows).saturating_sub(12)
}

pub fn container_slots(gui: &GuiScreenNode) -> u16 {
    gui.cols as u16 * gui.rows as u16
}

pub fn total_slots(gui: &GuiScreenNode) -> u16 {
    container_slots(gui)
        + if gui.player_inventory {
            PLAYER_SLOTS
        } else {
            0
        }
}

pub fn player_slot_previews(gui: &GuiScreenNode) -> Vec<GuiSlotPreview> {
    if !gui.player_inventory {
        return Vec::new();
    }
    let base = container_slots(gui);
    let inv_y = player_inventory_y(gui.rows);
    let mut out = Vec::new();
    for row in 0..3u8 {
        for col in 0..9u8 {
            let idx = base + row as u16 * 9 + col as u16;
            out.push(GuiSlotPreview {
                index: idx,
                col,
                row,
                x: 8 + col as u32 * SLOT_PITCH,
                y: inv_y + row as u32 * SLOT_PITCH,
                hotbar: false,
            });
        }
    }
    for col in 0..9u8 {
        let idx = base + 27 + col as u16;
        out.push(GuiSlotPreview {
            index: idx,
            col,
            row: 3,
            x: 8 + col as u32 * SLOT_PITCH,
            y: inv_y + 58,
            hotbar: true,
        });
    }
    out
}

fn ranges_overlap(a0: u16, a1: u16, b0: u16, b1: u16) -> bool {
    a0 <= b1 && b0 <= a1
}

pub fn gui_issues(project: &ModProject, gui: &GuiScreenNode) -> Vec<GuiIssue> {
    let mut out = Vec::new();
    if gui.name_fa.trim().is_empty() && gui.name_en.trim().is_empty() {
        out.push(gissue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای صفحهٔ رابط بنویس.",
            "gui screen name fa/en both empty",
        ));
    }
    if !(1..=MAX_COLS).contains(&gui.cols) {
        out.push(gissue(
            "numeric.gui_cols",
            "cols",
            "تعداد ستون‌های صفحه باید بین ۱ تا ۹ باشه؛ صندوق‌های بازی ۹ ستون دارن.",
            format!("gui cols {} outside 1..=9", gui.cols),
        ));
    }
    if !(1..=MAX_ROWS).contains(&gui.rows) {
        out.push(gissue(
            "numeric.gui_rows",
            "rows",
            "تعداد ردیف‌های صفحه باید بین ۱ تا ۶ باشه؛ بیشتر از ۶ ردیف توی صفحهٔ بازی جا نمی‌شه.",
            format!("gui rows {} outside 1..=6", gui.rows),
        ));
    }
    let expected = gui.cols as usize * gui.rows as usize;
    if gui.slots.len() != expected {
        out.push(gissue(
            "gui.slots_count",
            "slots",
            format!(
                "تعداد خانه‌ها ({}) با اندازهٔ صفحه ({} ستون × {} ردیف = {} خانه) نمی‌خونه.",
                gui.slots.len(),
                gui.cols,
                gui.rows,
                expected
            ),
            format!("gui slots {} != cols*rows {}", gui.slots.len(), expected),
        ));
    }
    let mut by_index: std::collections::BTreeMap<u16, usize> = std::collections::BTreeMap::new();
    let mut by_cell: std::collections::BTreeMap<(u8, u8), usize> =
        std::collections::BTreeMap::new();
    for (i, slot) in gui.slots.iter().enumerate() {
        if slot.index as usize >= expected && expected > 0 {
            out.push(gissue(
                "gui.slot_index",
                format!("slots[{i}].index"),
                format!(
                    "ایندکس خانهٔ {} از تعداد خانه‌های صفحه ({}) بیشتره؛ ایندکس‌ها از ۰ تا {} هستن.",
                    slot.index,
                    expected,
                    expected.saturating_sub(1)
                ),
                format!("slot index {} out of range 0..{}", slot.index, expected),
            ));
        }
        if let Some(prev) = by_index.insert(slot.index, i) {
            out.push(gissue(
                "gui.slot_duplicate",
                format!("slots[{i}].index"),
                format!(
                    "دو خانه ایندکس یکسان {} دارن (خانه‌های {} و {})؛ هر خانه باید ایندکس یکتا داشته باشه.",
                    slot.index, prev, i
                ),
                format!("duplicate slot index {} at {} and {}", slot.index, prev, i),
            ));
        }
        if slot.col >= gui.cols {
            out.push(gissue(
                "gui.slot_bounds",
                format!("slots[{i}].col"),
                format!(
                    "خانهٔ {} توی ستون {}ـه ولی صفحه {} ستون داره؛ بذارش داخل محدوده.",
                    slot.index, slot.col, gui.cols
                ),
                format!("slot col {} >= cols {}", slot.col, gui.cols),
            ));
        }
        if slot.row >= gui.rows {
            out.push(gissue(
                "gui.slot_bounds",
                format!("slots[{i}].row"),
                format!(
                    "خانهٔ {} توی ردیف {}ـه ولی صفحه {} ردیف داره؛ بذارش داخل محدوده.",
                    slot.index, slot.row, gui.rows
                ),
                format!("slot row {} >= rows {}", slot.row, gui.rows),
            ));
        }
        if let Some(prev) = by_cell.insert((slot.col, slot.row), i) {
            out.push(gissue(
                "gui.slot_overlap",
                format!("slots[{i}].row"),
                format!(
                    "خانه‌های {} و {} روی یک خونه ({},{}) افتادن؛ هر خانه باید جای خودش رو داشته باشه.",
                    gui.slots[prev].index, slot.index, slot.col, slot.row
                ),
                format!("slot cell ({},{}) overlap", slot.col, slot.row),
            ));
        }
    }
    if gui.slots.len() == expected && expected > 0 {
        for idx in 0..expected as u16 {
            if !by_index.contains_key(&idx) {
                out.push(gissue(
                    "gui.slot_index",
                    "slots",
                    format!(
                        "خانهٔ شمارهٔ {} توی لیست صفحه نیست؛ شرط می‌شه ایندکس‌ها از ۰ تا {} کامل باشن.",
                        idx,
                        expected - 1
                    ),
                    format!("missing slot index {idx}"),
                ));
                break;
            }
        }
    }
    if let Some(tex_uuid) = gui.background_ref.as_deref() {
        match project.nodes.get(tex_uuid) {
            Some(Node::Texture(tex)) => {
                let expected_w = GUI_WIDTH;
                let expected_h = gui_height(gui);
                if tex.size as u32 != expected_w || tex.size as u32 != expected_h {
                    out.push(gwarning(
                        "gui.background_mismatch",
                        "backgroundRef",
                        format!(
                            "اندازهٔ بافت پس‌زمینه {}×{} است ولی این صفحه {}×{} است؛ موقع خروجی بافت برش می‌خوره و با اندازهٔ صفحه هم‌اندازه می‌شه.",
                            tex.size, tex.size, expected_w, expected_h
                        ),
                        format!(
                            "gui background {}x{} != {}x{}",
                            tex.size, tex.size, expected_w, expected_h
                        ),
                    ));
                }
            }
            _ => out.push(gissue(
                "reference.gui_background",
                "backgroundRef",
                "بافت پس‌زمینهٔ انتخاب‌شده پیدا نشد؛ شاید حذف شده. یه بافت تازه انتخاب کن یا پس‌زمینهٔ خودکار رو بذار.",
                format!("gui background {tex_uuid} missing or not a texture"),
            )),
        }
    }
    let total = total_slots(gui);
    let rules = &gui.shift_click_rules;
    for (i, rule) in rules.iter().enumerate() {
        if rule.from_start > rule.from_end {
            out.push(gissue(
                "numeric.gui_shift_range",
                format!("shiftClickRules[{i}].fromStart"),
                "شروع بازهٔ مبدأ نباید از پایانش بیشتر باشه.",
                format!(
                    "rule {i} from_start {} > from_end {}",
                    rule.from_start, rule.from_end
                ),
            ));
        }
        if rule.to_start > rule.to_end {
            out.push(gissue(
                "numeric.gui_shift_range",
                format!("shiftClickRules[{i}].toStart"),
                "شروع بازهٔ مقصد نباید از پایانش بیشتر باشه.",
                format!(
                    "rule {i} to_start {} > to_end {}",
                    rule.to_start, rule.to_end
                ),
            ));
        }
        if total > 0 && rule.from_end >= total {
            out.push(gissue(
                "numeric.gui_shift_range",
                format!("shiftClickRules[{i}].fromEnd"),
                format!(
                    "بازهٔ مبدأ تا خانهٔ {} می‌ره ولی کل خانه‌های این صفحه {} تاست (۰ تا {}).",
                    rule.from_end,
                    total,
                    total - 1
                ),
                format!("rule {i} from_end {} >= total {}", rule.from_end, total),
            ));
        }
        if total > 0 && rule.to_end >= total {
            out.push(gissue(
                "numeric.gui_shift_range",
                format!("shiftClickRules[{i}].toEnd"),
                format!(
                    "بازهٔ مقصد تا خانهٔ {} می‌ره ولی کل خانه‌های این صفحه {} تاست (۰ تا {}).",
                    rule.to_end,
                    total,
                    total - 1
                ),
                format!("rule {i} to_end {} >= total {}", rule.to_end, total),
            ));
        }
        if rule.from_start <= rule.from_end
            && rule.to_start <= rule.to_end
            && ranges_overlap(rule.from_start, rule.from_end, rule.to_start, rule.to_end)
        {
            out.push(gissue(
                "gui.shift_overlap",
                format!("shiftClickRules[{i}].toStart"),
                "بازهٔ مقصد با بازهٔ مبدأ هم‌پوشانی داره؛ آیتم‌ها نمی‌تونن به همون خانه‌ها برگردن.",
                format!("rule {i} from and to ranges overlap"),
            ));
        }
        for (j, prev) in rules.iter().enumerate().take(i) {
            if prev.from_start <= prev.from_end
                && rule.from_start <= rule.from_end
                && ranges_overlap(
                    prev.from_start,
                    prev.from_end,
                    rule.from_start,
                    rule.from_end,
                )
            {
                out.push(gissue(
                    "gui.shift_duplicate",
                    format!("shiftClickRules[{i}].fromStart"),
                    format!(
                        "قانون {} روی بخشی از خانه‌های مبدأ قانون {} افتاده؛ برای هر خانه فقط یه قانون shift-click بذار.",
                        i + 1,
                        j + 1
                    ),
                    format!("rule {i} from range overlaps rule {j}"),
                ));
            }
        }
    }
    if gui.player_inventory && rules.is_empty() {
        let mut w = gwarning(
            "gui.shift_rules_empty",
            "shiftClickRules",
            "هیچ قانون shift-click نذاشتی؛ با Shift-click آیتم‌ها بین صندوق و کیف بازیکن جابه‌جا نمی‌شن.",
            "player inventory on but no shift-click rules",
        );
        let default = default_rules(gui.cols, gui.rows, gui.player_inventory);
        w.fix = Some(crate::command::Command::SetGuiField {
            uuid: gui.uuid.clone(),
            update: crate::command::GuiFieldUpdate::ShiftClickRules(default),
        });
        out.push(w);
    }
    out
}

/// Procedural original GUI background in RGBA8: warm dark panel, title strip,
/// recessed slot wells for every container and player slot.
pub fn procedural_background(gui: &GuiScreenNode) -> Vec<u8> {
    let w = GUI_WIDTH as usize;
    let h = gui_height(gui) as usize;
    let seed = gui
        .id
        .bytes()
        .fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let mut px = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let edge = x < 2 || y < 2 || x >= w - 2 || y >= h - 2;
            let inner_edge = x == 2 || y == 2 || x == w - 3 || y == h - 3;
            let mut rgb = if edge {
                [34u8, 24, 18]
            } else if inner_edge {
                [98, 66, 40]
            } else {
                let grad = ((y as f32 / h as f32) * 10.0) as u8;
                let grain = ((x as u32 * 7 + y as u32 * 13 + seed) % 5) as u8;
                [
                    62 + grad / 2 + grain,
                    44 + grad / 3 + grain / 2,
                    32 + grain / 3,
                ]
            };
            if !edge && !inner_edge {
                let title_band = (4..16).contains(&y);
                if title_band {
                    rgb = [52, 35, 24];
                }
                if (16..18).contains(&y) {
                    rgb = [112, 76, 44];
                }
            }
            let idx = (y * w + x) * 4;
            px[idx] = rgb[0];
            px[idx + 1] = rgb[1];
            px[idx + 2] = rgb[2];
            px[idx + 3] = 255;
        }
    }
    let mut wells: Vec<(u32, u32)> = gui.slots.iter().map(container_slot_pos).collect();
    wells.extend(player_slot_previews(gui).into_iter().map(|s| (s.x, s.y)));
    for (sx, sy) in wells {
        for dy in 0..SLOT_SIZE {
            for dx in 0..SLOT_SIZE {
                let x = sx + dx;
                let y = sy + dy;
                if x >= GUI_WIDTH || y as usize >= h {
                    continue;
                }
                let idx = (y as usize * w + x as usize) * 4;
                let is_top_left = dx < 2 || dy < 2;
                let is_bottom_right = dx >= SLOT_SIZE - 2 || dy >= SLOT_SIZE - 2;
                let rgb = if is_top_left && !is_bottom_right {
                    [26, 19, 15]
                } else if is_bottom_right && !is_top_left {
                    [118, 84, 52]
                } else {
                    let n = ((x * 5 + y * 11) % 3) as u8;
                    [40 + n, 30 + n, 23 + n]
                };
                px[idx] = rgb[0];
                px[idx + 1] = rgb[1];
                px[idx + 2] = rgb[2];
                px[idx + 3] = 255;
            }
        }
    }
    // Corner accents (no Mojang pixels; original procedural art).
    for (cx, cy) in [(3usize, 3usize), (w - 6, 3), (3, h - 6), (w - 6, h - 6)] {
        for dy in 0..3 {
            for dx in 0..3 {
                let idx = ((cy + dy) * w + cx + dx) * 4;
                px[idx] = 255;
                px[idx + 1] = 180;
                px[idx + 2] = 84;
                px[idx + 3] = 255;
            }
        }
    }
    px
}

pub fn gui_background_pixels(project: &ModProject, gui: &GuiScreenNode) -> Vec<u8> {
    let w = GUI_WIDTH as usize;
    let h = gui_height(gui) as usize;
    if let Some(tex) = gui
        .background_ref
        .as_deref()
        .and_then(|u| project.texture(u))
    {
        let src = tex.size as usize;
        if src > 0 && tex.pixels.len() >= src * src * 4 {
            let mut out = vec![0u8; w * h * 4];
            for y in 0..h {
                for x in 0..w {
                    let sx = x * src / w;
                    let sy = y * src / h;
                    let si = (sy * src + sx) * 4;
                    let di = (y * w + x) * 4;
                    out[di..di + 4].copy_from_slice(&tex.pixels[si..si + 4]);
                }
            }
            return out;
        }
    }
    procedural_background(gui)
}

pub fn background_source_fa(project: &ModProject, gui: &GuiScreenNode) -> String {
    if let Some(tex) = gui
        .background_ref
        .as_deref()
        .and_then(|u| project.texture(u))
    {
        format!("بافت خودت: {} ({}×{})", tex.id, tex.size, tex.size)
    } else {
        "پس‌زمینهٔ خودکار بلاکیا".to_string()
    }
}

pub fn rule_label_fa(rule: &ShiftClickRule) -> String {
    format!(
        "Shift-click از خانهٔ {} تا {} → مقصد {} تا {}",
        rule.from_start, rule.from_end, rule.to_start, rule.to_end
    )
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuiSlotPreview {
    pub index: u16,
    pub col: u8,
    pub row: u8,
    pub x: u32,
    pub y: u32,
    pub hotbar: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuiPreview {
    pub width: u32,
    pub height: u32,
    pub cols: u8,
    pub rows: u8,
    pub container_slots: u16,
    pub total_slots: u16,
    pub player_inventory: bool,
    pub player_inv_y: u32,
    pub player_label_y: u32,
    pub slots: Vec<GuiSlotPreview>,
    pub player_slots: Vec<GuiSlotPreview>,
    pub background_pixels: Vec<u8>,
    pub background_source_fa: String,
    pub shift_rule_labels_fa: Vec<String>,
    pub title_fa: String,
    pub title_en: String,
}

pub fn gui_preview(project: &ModProject, gui: &GuiScreenNode) -> GuiPreview {
    let mut slots: Vec<GuiSlotPreview> = gui
        .slots
        .iter()
        .map(|s| {
            let (x, y) = container_slot_pos(s);
            GuiSlotPreview {
                index: s.index,
                col: s.col,
                row: s.row,
                x,
                y,
                hotbar: false,
            }
        })
        .collect();
    slots.sort_by_key(|s| s.index);
    GuiPreview {
        width: GUI_WIDTH,
        height: gui_height(gui),
        cols: gui.cols,
        rows: gui.rows,
        container_slots: container_slots(gui),
        total_slots: total_slots(gui),
        player_inventory: gui.player_inventory,
        player_inv_y: player_inventory_y(gui.rows),
        player_label_y: player_inventory_label_y(gui.rows),
        slots,
        player_slots: player_slot_previews(gui),
        background_pixels: gui_background_pixels(project, gui),
        background_source_fa: background_source_fa(project, gui),
        shift_rule_labels_fa: gui.shift_click_rules.iter().map(rule_label_fa).collect(),
        title_fa: gui.name_fa.clone(),
        title_en: gui.name_en.clone(),
    }
}

pub fn gui_summary(project: &ModProject, gui: &GuiScreenNode) -> String {
    let bg = match gui
        .background_ref
        .as_deref()
        .and_then(|u| match project.nodes.get(u) {
            Some(Node::Texture(t)) => Some(t.id.as_str()),
            _ => None,
        }) {
        Some(id) => format!("texture:{id}"),
        None => "generated".to_string(),
    };
    format!(
        "{}|{}x{}|slots:{}|total:{}|player:{}|rules:{}|bg:{}",
        gui.id,
        gui.cols,
        gui.rows,
        gui.slots.len(),
        total_slots(gui),
        gui.player_inventory,
        gui.shift_click_rules.len(),
        bg
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gui_fixture_is_clean_and_layout_matches_slots() {
        let project = crate::fixture::gui_project();
        let gui = project
            .gui_by_id("firecraft:ember_chest")
            .expect("gui fixture");
        let issues = gui_issues(&project, gui);
        assert!(
            issues.iter().all(|i| i.severity != "error") && issues.is_empty(),
            "gui issues: {:?}",
            issues
                .iter()
                .map(|i| (i.code, i.message_fa.clone()))
                .collect::<Vec<_>>()
        );
        assert_eq!(gui_height(gui), 166);
        assert_eq!(container_slots(gui), 27);
        assert_eq!(total_slots(gui), 63);
        let preview = gui_preview(&project, gui);
        assert_eq!(preview.slots.len(), 27);
        assert_eq!(preview.player_slots.len(), 36);
        assert_eq!(preview.background_pixels.len(), 176 * 166 * 4);
        assert_eq!(preview.player_inv_y, 84);
        assert_eq!(preview.player_label_y, 72);
        assert_eq!(preview.shift_rule_labels_fa.len(), 2);
        assert_eq!(preview.slots[0].x, 8);
        assert_eq!(preview.slots[0].y, 18);
        assert_eq!(preview.slots[10].x, 8 + 18);
        assert_eq!(preview.slots[10].y, 18 + 18);
        assert!(gui_summary(&project, gui).contains(
            "firecraft:ember_chest|9x3|slots:27|total:63|player:true|rules:2|bg:generated"
        ));
    }

    #[test]
    fn gui_issues_catch_slot_index_overlap_bounds_and_shift_ranges() {
        let project = crate::fixture::gui_project();
        let mut gui = project.gui_by_id("firecraft:ember_chest").unwrap().clone();
        gui.rows = 8;
        gui.cols = 12;
        gui.slots[0].index = 99;
        gui.slots[1].index = 99;
        gui.slots[2].col = 0;
        gui.slots[2].row = 0;
        gui.slots[3].row = 9;
        gui.slots.truncate(10);
        gui.background_ref = Some("missing-texture".to_string());
        gui.shift_click_rules = vec![
            ShiftClickRule {
                from_start: 10,
                from_end: 5,
                to_start: 0,
                to_end: 3,
            },
            ShiftClickRule {
                from_start: 0,
                from_end: 999,
                to_start: 2,
                to_end: 400,
            },
            ShiftClickRule {
                from_start: 0,
                from_end: 4,
                to_start: 2,
                to_end: 8,
            },
        ];
        let issues = gui_issues(&project, &gui);
        let has =
            |code: &str, field: &str| issues.iter().any(|i| i.code == code && i.field == field);
        assert!(has("numeric.gui_rows", "rows"));
        assert!(has("numeric.gui_cols", "cols"));
        assert!(has("gui.slots_count", "slots"));
        assert!(has("gui.slot_index", "slots[0].index"));
        assert!(has("gui.slot_duplicate", "slots[1].index"));
        assert!(has("gui.slot_overlap", "slots[2].row"));
        assert!(has("gui.slot_bounds", "slots[3].row"));
        assert!(has("reference.gui_background", "backgroundRef"));
        assert!(has(
            "numeric.gui_shift_range",
            "shiftClickRules[0].fromStart"
        ));
        assert!(has("numeric.gui_shift_range", "shiftClickRules[1].fromEnd"));
        assert!(has("numeric.gui_shift_range", "shiftClickRules[1].toEnd"));
        assert!(has("gui.shift_overlap", "shiftClickRules[2].toStart"));
        assert!(has("gui.shift_duplicate", "shiftClickRules[2].fromStart"));
    }
}
