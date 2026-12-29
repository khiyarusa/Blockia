//! Stage 45 villager professions and trades: 26.4.1 data-driven trade tables,
//! workstation POI linking, trade validation, preview and emblem pixels.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::{ModProject, Node, ProfessionKind, ProfessionNode, TradePool, VillagerTradeOffer};

pub const MAX_SET_AMOUNT: u8 = 10;
pub const MAX_COUNT: u8 = 64;
pub const MAX_USES: u16 = 64;
pub const MAX_XP: u16 = 1000;

pub const WORK_SOUNDS: [(&str, &str); 12] = [
    (
        "minecraft:entity.villager.work_armorer",
        "VILLAGER_WORK_ARMORER",
    ),
    (
        "minecraft:entity.villager.work_butcher",
        "VILLAGER_WORK_BUTCHER",
    ),
    (
        "minecraft:entity.villager.work_cartographer",
        "VILLAGER_WORK_CARTOGRAPHER",
    ),
    (
        "minecraft:entity.villager.work_cleric",
        "VILLAGER_WORK_CLERIC",
    ),
    (
        "minecraft:entity.villager.work_farmer",
        "VILLAGER_WORK_FARMER",
    ),
    (
        "minecraft:entity.villager.work_fisherman",
        "VILLAGER_WORK_FISHERMAN",
    ),
    (
        "minecraft:entity.villager.work_fletcher",
        "VILLAGER_WORK_FLETCHER",
    ),
    (
        "minecraft:entity.villager.work_leatherworker",
        "VILLAGER_WORK_LEATHERWORKER",
    ),
    (
        "minecraft:entity.villager.work_librarian",
        "VILLAGER_WORK_LIBRARIAN",
    ),
    (
        "minecraft:entity.villager.work_mason",
        "VILLAGER_WORK_MASON",
    ),
    (
        "minecraft:entity.villager.work_shepherd",
        "VILLAGER_WORK_SHEPHERD",
    ),
    (
        "minecraft:entity.villager.work_toolsmith",
        "VILLAGER_WORK_TOOLSMITH",
    ),
];

pub fn work_sound_const(id: &str) -> Option<&'static str> {
    WORK_SOUNDS
        .iter()
        .find(|(sound_id, _)| *sound_id == id.trim())
        .map(|(_, constant)| *constant)
}

pub struct ProfessionIssue {
    pub code: &'static str,
    pub severity: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

fn issue(
    code: &'static str,
    severity: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> ProfessionIssue {
    ProfessionIssue {
        code,
        severity,
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

fn error(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> ProfessionIssue {
    issue(code, "error", field, message_fa, technical)
}

fn warning(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> ProfessionIssue {
    issue(code, "warning", field, message_fa, technical)
}

fn valid_id(value: &str) -> bool {
    crate::ir::validate_registry_id(value.trim()).is_ok()
}

fn valid_slug(value: &str) -> bool {
    let v = value.trim();
    !v.is_empty()
        && v.len() <= 48
        && v.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

pub fn default_trade(id: &str, pool: TradePool, kind: ProfessionKind) -> VillagerTradeOffer {
    if kind == ProfessionKind::WanderingTrader {
        VillagerTradeOffer {
            id: id.to_string(),
            pool,
            wants_item: "minecraft:emerald".to_string(),
            wants_count: 1,
            additional_wants_item: String::new(),
            additional_wants_count: 1,
            gives_item: "minecraft:oak_sapling".to_string(),
            gives_count: 1,
            max_uses: 8,
            xp: 0,
            reputation_discount: 0.05,
        }
    } else {
        VillagerTradeOffer {
            id: id.to_string(),
            pool,
            wants_item: "minecraft:emerald".to_string(),
            wants_count: 1,
            additional_wants_item: String::new(),
            additional_wants_count: 1,
            gives_item: "minecraft:bread".to_string(),
            gives_count: 2,
            max_uses: 12,
            xp: 1,
            reputation_discount: 0.05,
        }
    }
}

pub fn default_profession(
    uuid: String,
    id: String,
    name_fa: String,
    name_en: String,
    kind: ProfessionKind,
    workstation_block: String,
) -> ProfessionNode {
    let pool = match kind {
        ProfessionKind::Villager => TradePool::Level1,
        ProfessionKind::WanderingTrader => TradePool::WanderingCommon,
    };
    ProfessionNode {
        uuid,
        id,
        name_fa,
        name_en,
        profession_kind: kind,
        workstation_block,
        work_sound: "minecraft:entity.villager.work_toolsmith".to_string(),
        trade_set_amount: 2,
        trades: vec![default_trade("first_trade", pool, kind)],
    }
}

pub fn profession_issues(project: &ModProject, node: &ProfessionNode) -> Vec<ProfessionIssue> {
    let mut out = Vec::new();
    if node.name_fa.trim().is_empty() && node.name_en.trim().is_empty() {
        out.push(error(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای شغل بنویس.",
            "profession name fa/en both empty",
        ));
    }
    if !valid_id(&node.id) {
        out.push(error(
            "profession.bad_id",
            "id",
            "شناسهٔ شغل باید شبیه «اسم‌مود:اسم_شغل» باشه.",
            format!("invalid profession id {:?}", node.id),
        ));
    } else if crate::ir::registry_namespace(&node.id) != Some(project.meta.mod_id.as_str()) {
        out.push(error(
            "profession.bad_id",
            "id",
            format!(
                "شناسهٔ شغل باید با اسم مود تو شروع بشه: «{}:…».",
                project.meta.mod_id
            ),
            format!("profession namespace mismatch {}", node.id),
        ));
    } else if project
        .professions()
        .into_iter()
        .any(|other| other.uuid != node.uuid && other.id == node.id)
    {
        out.push(error(
            "profession.id_conflict",
            "id",
            format!(
                "شغل دیگه‌ای با شناسهٔ «{}» داری؛ یه اسم دیگه انتخاب کن.",
                node.id
            ),
            format!("duplicate profession id {}", node.id),
        ));
    } else if let Some(other) = project
        .nodes
        .values()
        .find(|n| !matches!(n, Node::Profession(_)) && n.registry_id() == node.id)
    {
        out.push(error(
            "profession.id_conflict",
            "id",
            format!(
                "این شناسه از قبل برای {} «{}» استفاده شده؛ یه شناسهٔ دیگه انتخاب کن.",
                other.kind_fa(),
                node.id
            ),
            format!(
                "profession id conflicts with {} {}",
                other.kind_name(),
                node.id
            ),
        ));
    }
    match node.profession_kind {
        ProfessionKind::Villager => {
            let wb = node.workstation_block.trim();
            if wb.is_empty() {
                out.push(error(
                    "profession.workstation_required",
                    "workstationBlock",
                    "برای شغل روستایی یه بلوک ایستگاه کار انتخاب کن تا روستایی‌ها بتونن کنارش کار پیدا کنن.",
                    "villager profession workstation_block empty",
                ));
            } else if project.block_by_id(wb).is_none() {
                out.push(error(
                    "reference.profession_workstation",
                    "workstationBlock",
                    format!(
                        "بلوک ایستگاه کار «{wb}» توی پروژه پیدا نشد؛ اول از «شیءها» یه بلوک بساز یا از بلوک‌های خودت انتخاب کن."
                    ),
                    format!("profession workstation block {wb:?} missing"),
                ));
            }
            if work_sound_const(&node.work_sound).is_none() {
                out.push(error(
                    "profession.work_sound_invalid",
                    "workSound",
                    "صدای کار باید یکی از صداهای کار وانیلا باشه (مثل minecraft:entity.villager.work_toolsmith).",
                    format!("invalid work sound {:?}", node.work_sound),
                ));
            }
        }
        ProfessionKind::WanderingTrader => {
            if !node.workstation_block.trim().is_empty() {
                out.push(warning(
                    "profession.workstation_ignored",
                    "workstationBlock",
                    "مسافر دوره‌گرد ایستگاه کار لازم نداره؛ این بلوک نادیده گرفته می‌شه.",
                    "wandering trader workstation ignored",
                ));
            }
        }
    }
    if node.trade_set_amount < 1 || node.trade_set_amount > MAX_SET_AMOUNT {
        out.push(error(
            "numeric.profession_amount",
            "tradeSetAmount",
            format!(
                "تعداد معامله‌های نمایش‌داده‌شده در هر سطح باید بین ۱ تا ۱۰ باشه؛ الان {} هست.",
                node.trade_set_amount
            ),
            format!(
                "profession trade_set_amount {} outside 1..=10",
                node.trade_set_amount
            ),
        ));
    }
    if node.trades.is_empty() {
        out.push(error(
            "profession.no_trades",
            "trades",
            "حداقل یه معامله برای این شغل بساز؛ بدون معامله روستایی چیزی برای پیشنهاد دادن نداره.",
            "profession has no trades",
        ));
    }
    let mut seen_ids = BTreeSet::new();
    let mut levels_present = BTreeSet::new();
    for (i, trade) in node.trades.iter().enumerate() {
        let prefix = format!("trades[{i}]");
        if !valid_slug(&trade.id) {
            out.push(error(
                "trade.bad_id",
                format!("{prefix}.id"),
                "شناسهٔ معامله باید فقط حروف کوچک انگلیسی، عدد و زیرخط باشه (مثل ember_for_emerald).",
                format!("invalid trade id {:?}", trade.id),
            ));
        } else if !seen_ids.insert(trade.id.trim().to_string()) {
            out.push(error(
                "trade.duplicate",
                format!("{prefix}.id"),
                format!(
                    "یه معاملهٔ دیگه با شناسهٔ «{}» توی همین شغل هست؛ عوضش کن.",
                    trade.id
                ),
                format!("duplicate trade id {}", trade.id),
            ));
        }
        let pool_ok = match node.profession_kind {
            ProfessionKind::Villager => !trade.pool.is_wandering(),
            ProfessionKind::WanderingTrader => trade.pool.is_wandering(),
        };
        if !pool_ok {
            out.push(error(
                "profession.trade_pool_mismatch",
                format!("{prefix}.pool"),
                if node.profession_kind == ProfessionKind::Villager {
                    "شغل روستایی فقط سطح‌های ۱ تا ۵ داره؛ استخر مسافر دوره‌گرد رو انتخاب نکن."
                } else {
                    "مسافر دوره‌گرد فقط استخر معمولی/کمیاب/خرید داره؛ سطح روستایی انتخاب نکن."
                },
                format!("trade pool {:?} mismatches kind", trade.pool),
            ));
        }
        if let Some(level) = trade.pool.level() {
            levels_present.insert(level);
        }
        let custom_items = crate::advancement::project_item_ids(project);
        let item_issue = |value: &str, field: String, label: &str| -> Option<ProfessionIssue> {
            let v = value.trim();
            if validate_registry_id_opt(v).is_none() {
                return Some(error(
                    "profession.trade_item_invalid",
                    field,
                    format!(
                        "شناسهٔ آیتمی که {label} «{v}» درست نیست؛ شبیه minecraft:emerald یا firecraft:ember_shard بنویس."
                    ),
                    format!("invalid trade item {label} {v:?}"),
                ));
            }
            if crate::ir::registry_namespace(v) == Some(project.meta.mod_id.as_str())
                && !custom_items.iter().any(|id| id == v)
            {
                return Some(error(
                    "reference.profession_trade_item",
                    field,
                    format!(
                        "آیتم «{v}» توی پروژه پیدا نشد؛ اول از «شیءها» بسازش یا شناسهٔ آیتم دیگه‌ای بده."
                    ),
                    format!("trade item {v} missing from project"),
                ));
            }
            None
        };
        if let Some(issue) = item_issue(
            &trade.wants_item,
            format!("{prefix}.wantsItem"),
            "بازیکن باید بده",
        ) {
            out.push(issue);
        }
        if let Some(issue) = item_issue(
            &trade.gives_item,
            format!("{prefix}.givesItem"),
            "معامله می‌ده",
        ) {
            out.push(issue);
        }
        let extra = trade.additional_wants_item.trim();
        if !extra.is_empty() {
            if let Some(issue) = item_issue(extra, format!("{prefix}.additionalWantsItem"), "کمکیه")
            {
                out.push(issue);
            }
        }
        if trade.wants_count < 1 || trade.wants_count > MAX_COUNT {
            out.push(error(
                "numeric.profession_trade_count",
                format!("{prefix}.wantsCount"),
                format!(
                    "تعداد آیتم ورودی معامله باید بین ۱ تا ۶۴ باشه؛ الان {} هست.",
                    trade.wants_count
                ),
                format!("trade wants_count {} outside 1..=64", trade.wants_count),
            ));
        }
        if !extra.is_empty()
            && (trade.additional_wants_count < 1 || trade.additional_wants_count > MAX_COUNT)
        {
            out.push(error(
                "numeric.profession_trade_count",
                format!("{prefix}.additionalWantsCount"),
                format!(
                    "تعداد آیتم کمکی معامله باید بین ۱ تا ۶۴ باشه؛ الان {} هست.",
                    trade.additional_wants_count
                ),
                format!(
                    "trade additional_wants_count {} outside 1..=64",
                    trade.additional_wants_count
                ),
            ));
        }
        if trade.gives_count < 1 || trade.gives_count > MAX_COUNT {
            out.push(error(
                "numeric.profession_trade_count",
                format!("{prefix}.givesCount"),
                format!(
                    "تعداد آیتم خروجی معامله باید بین ۱ تا ۶۴ باشه؛ الان {} هست.",
                    trade.gives_count
                ),
                format!("trade gives_count {} outside 1..=64", trade.gives_count),
            ));
        }
        if trade.max_uses < 1 || trade.max_uses > MAX_USES {
            out.push(error(
                "numeric.profession_trade_uses",
                format!("{prefix}.maxUses"),
                format!(
                    "تعداد استفادهٔ هر معامله باید بین ۱ تا ۶۴ باشه؛ الان {} هست.",
                    trade.max_uses
                ),
                format!("trade max_uses {} outside 1..=64", trade.max_uses),
            ));
        }
        if trade.xp > MAX_XP {
            out.push(error(
                "numeric.profession_trade_xp",
                format!("{prefix}.xp"),
                format!(
                    "تجربهٔ هر معامله باید بین ۰ تا ۱۰۰۰ باشه؛ الان {} هست.",
                    trade.xp
                ),
                format!("trade xp {} > 1000", trade.xp),
            ));
        }
        if !trade.reputation_discount.is_finite()
            || !(0.0..=1.0).contains(&trade.reputation_discount)
        {
            out.push(error(
                "numeric.profession_trade_discount",
                format!("{prefix}.reputationDiscount"),
                "تخفیف اعتبار باید بین ۰ تا ۱ باشه (مثل ۰٫۰۵ یعنی ۵٪).",
                format!("trade discount {} outside 0..=1", trade.reputation_discount),
            ));
        }
        if trade.gives_count > 0
            && trade.wants_count > 0
            && trade.gives_count as u32 > trade.wants_count as u32 * 16
            && !trade.gives_item.trim().starts_with("minecraft:emerald")
        {
            out.push(warning(
                "profession.trade_generous",
                format!("{prefix}.givesCount"),
                "این معامله خیلی سخاوتمندانه‌ست و می‌تونه اقتصاد بازی رو به‌هم بزنه؛ ورودی یا خروجی رو دوباره چک کن.",
                "trade gives_count > wants_count * 16",
            ));
        }
    }
    if node.profession_kind == ProfessionKind::Villager && levels_present.len() >= 2 {
        let min = *levels_present.iter().next().unwrap_or(&1);
        let max = *levels_present.iter().next_back().unwrap_or(&min);
        for level in min..=max {
            if !levels_present.contains(&level) {
                out.push(warning(
                    "profession.level_empty",
                    "trades",
                    format!(
                        "سطح {level} هیچ معامله‌ای نداره؛ روستایی وقتی به این سطحبرسه معاملهٔ تازه‌ای نمی‌گیره."
                    ),
                    format!("profession missing trades at level {level}"),
                ));
            }
        }
    }
    out
}

fn validate_registry_id_opt(value: &str) -> Option<()> {
    if crate::ir::validate_registry_id(value.trim()).is_ok() {
        Some(())
    } else {
        None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProfessionTradePreview {
    pub id: String,
    pub pool: TradePool,
    pub pool_label_fa: String,
    pub line_fa: String,
    pub wants_item: String,
    pub wants_count: u8,
    pub additional_wants_item: String,
    pub additional_wants_count: u8,
    pub gives_item: String,
    pub gives_count: u8,
    pub max_uses: u16,
    pub xp: u16,
    pub reputation_discount: f32,
    pub discount_label_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProfessionLevelCount {
    pub level: u8,
    pub label_fa: String,
    pub count: u8,
    pub amount: u8,
    pub has_trades: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProfessionPreview {
    pub kind_label_fa: String,
    pub workstation_label_fa: String,
    pub workstation_note_fa: String,
    pub trade_set_amount: u8,
    pub total_trades: usize,
    pub level_counts: Vec<ProfessionLevelCount>,
    pub trades: Vec<ProfessionTradePreview>,
    pub limits_fa: Vec<String>,
    pub emblem_pixels: Vec<u8>,
}

pub fn profession_preview(project: &ModProject, node: &ProfessionNode) -> ProfessionPreview {
    let workstation_label_fa = match node.profession_kind {
        ProfessionKind::Villager => {
            let wb = node.workstation_block.trim();
            if let Some(block) = project.block_by_id(wb) {
                let name = if block.name_fa.trim().is_empty() {
                    block.name_en.clone()
                } else {
                    block.name_fa.clone()
                };
                format!("{} ({})", name, block.id)
            } else if wb.is_empty() {
                "انتخاب نشده".to_string()
            } else {
                wb.to_string()
            }
        }
        ProfessionKind::WanderingTrader => "لازم نداره".to_string(),
    };
    let workstation_note_fa = match node.profession_kind {
        ProfessionKind::Villager => format!(
            "وقتی بلوک ایستگاه کار «{}» رو توی دنیا بذاری و یه روستایی بی‌کار نزدیکش باشه، خودش این شغل رو برمی‌داره، کنار همون بلوک کار می‌کنه و با معامله‌کردن سطحش بالا می‌ره تا معامله‌های سطح بعد باز بشن.",
            workstation_label_fa
        ),
        ProfessionKind::WanderingTrader => "معامله‌های مسافر دوره‌گرد توی استخر معمولی، کمیاب یا خرید اضافه می‌شن؛ به ایستگاه کار و شغل روستایی نیاز ندارن.".to_string(),
    };
    let mut level_counts = Vec::new();
    for level in 1..=5u8 {
        let pool = match level {
            1 => TradePool::Level1,
            2 => TradePool::Level2,
            3 => TradePool::Level3,
            4 => TradePool::Level4,
            _ => TradePool::Level5,
        };
        let count = node.trades.iter().filter(|t| t.pool == pool).count() as u8;
        level_counts.push(ProfessionLevelCount {
            level,
            label_fa: pool.label_fa().to_string(),
            count,
            amount: node
                .trade_set_amount
                .min(count)
                .max(if count > 0 { 1 } else { 0 }),
            has_trades: count > 0,
        });
    }
    let trades: Vec<ProfessionTradePreview> = node
        .trades
        .iter()
        .map(|t| ProfessionTradePreview {
            id: t.id.clone(),
            pool: t.pool,
            pool_label_fa: t.pool.label_fa().to_string(),
            line_fa: t.display_fa(),
            wants_item: t.wants_item.clone(),
            wants_count: t.wants_count,
            additional_wants_item: t.additional_wants_item.clone(),
            additional_wants_count: t.additional_wants_count,
            gives_item: t.gives_item.clone(),
            gives_count: t.gives_count,
            max_uses: t.max_uses,
            xp: t.xp,
            reputation_discount: t.reputation_discount,
            discount_label_fa: format!(
                "{}٪ تخفیف اعتبار",
                ((t.reputation_discount * 100.0).round() as i32)
                    .to_string()
                    .chars()
                    .map(|c| match c {
                        '0' => '۰',
                        '1' => '۱',
                        '2' => '۲',
                        '3' => '۳',
                        '4' => '۴',
                        '5' => '۵',
                        '6' => '۶',
                        '7' => '۷',
                        '8' => '۸',
                        '9' => '۹',
                        _ => c,
                    })
                    .collect::<String>()
            ),
        })
        .collect();
    let mut limits_fa = vec![
        "هر معامله ۱ تا ۶۴ بار قابل استفاده‌ست و بین ۰ تا ۱۰۰۰ تجربه می‌ده.".to_string(),
        "تخفیف اعتبار بین ۰ تا ۱ باشه؛ مثلاً ۰٫۰۵ یعنی ۵٪.".to_string(),
    ];
    if node.profession_kind == ProfessionKind::Villager {
        limits_fa.push(
            "روستایی برای برداشتن شغل به بلوک ایستگاه کار ثبت‌شده نزدیکش نیاز داره.".to_string(),
        );
    } else {
        limits_fa.push(
            "تعداد معامله‌های هر استخر مسافر توی فایل trade_set وانیلا تعیین می‌شه؛ این بسته فقط معامله‌های تازه رو به تگ اضافه می‌کنه.".to_string(),
        );
    }
    ProfessionPreview {
        kind_label_fa: node.profession_kind.label_fa().to_string(),
        workstation_label_fa,
        workstation_note_fa,
        trade_set_amount: node.trade_set_amount,
        total_trades: node.trades.len(),
        level_counts,
        trades,
        limits_fa,
        emblem_pixels: profession_emblem_pixels(node),
    }
}

pub fn profession_summary(node: &ProfessionNode) -> String {
    let mut levels: Vec<String> = node
        .trades
        .iter()
        .filter_map(|t| t.pool.level().map(|l| l.to_string()))
        .collect();
    levels.sort();
    levels.dedup();
    let wandering: usize = node.trades.iter().filter(|t| t.pool.is_wandering()).count();
    format!(
        "{}|{}|workstation:{}|sound:{}|amount:{}|trades:{}|levels:{}|wandering:{}",
        node.id,
        node.profession_kind.mc_name(),
        if node.workstation_block.trim().is_empty() {
            "none"
        } else {
            node.workstation_block.trim()
        },
        node.work_sound.trim(),
        node.trade_set_amount,
        node.trades.len(),
        if levels.is_empty() {
            "-".to_string()
        } else {
            levels.join(",")
        },
        wandering
    )
}

pub fn profession_emblem_pixels(node: &ProfessionNode) -> Vec<u8> {
    let seed = node
        .id
        .bytes()
        .fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let (base, accent) = match node.profession_kind {
        ProfessionKind::Villager => ([74u8, 86, 62], [240u8, 198, 90]),
        ProfessionKind::WanderingTrader => ([62, 82, 112], [128, 226, 214]),
    };
    let mut out = Vec::with_capacity(16 * 16 * 4);
    for y in 0..16u32 {
        for x in 0..16u32 {
            let edge = x == 0 || y == 0 || x == 15 || y == 15;
            let g = ((seed.wrapping_add(x * 3 + y * 7)) % 6) as u8;
            let rgb = if edge {
                [26, 22, 20]
            } else if (5..11).contains(&x) && (4..8).contains(&y) {
                accent
            } else if (4..12).contains(&x) && (8..12).contains(&y) {
                [
                    base[0].saturating_add(g),
                    base[1].saturating_add(g),
                    base[2].saturating_add(g),
                ]
            } else if y == 12 && (4..12).contains(&x) {
                [58, 42, 30]
            } else {
                [
                    base[0].saturating_sub(10) + g,
                    base[1].saturating_sub(10) + g,
                    base[2].saturating_sub(10) + g,
                ]
            };
            out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_profession_is_valid_and_preview_has_workstation_note() {
        let project = crate::fixture::profession_project();
        let report = crate::validate::validate_project(&project);
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        let prof = project.professions()[0];
        let preview = profession_preview(&project, prof);
        assert!(preview.workstation_note_fa.contains("روستایی"));
        assert!(preview.workstation_note_fa.contains("ایستگاه"));
        assert_eq!(preview.total_trades, 3);
        assert_eq!(preview.emblem_pixels.len(), 16 * 16 * 4);
        assert!(
            preview
                .level_counts
                .iter()
                .any(|l| l.level == 1 && l.count == 2)
        );
    }

    #[test]
    fn trade_validation_is_exact_persian_at_fields() {
        let project = crate::fixture::profession_project();
        let mut node = project.professions()[0].clone();
        node.trades[0].wants_count = 0;
        node.trades[0].gives_count = 65;
        node.trades[0].max_uses = 0;
        node.trades[0].xp = 2000;
        node.trades[0].reputation_discount = 2.0;
        node.trades[0].pool = TradePool::WanderingCommon;
        let issues = profession_issues(&project, &node);
        for (code, field) in [
            ("numeric.profession_trade_count", "trades[0].wantsCount"),
            ("numeric.profession_trade_count", "trades[0].givesCount"),
            ("numeric.profession_trade_uses", "trades[0].maxUses"),
            ("numeric.profession_trade_xp", "trades[0].xp"),
            (
                "numeric.profession_trade_discount",
                "trades[0].reputationDiscount",
            ),
            ("profession.trade_pool_mismatch", "trades[0].pool"),
        ] {
            assert!(
                issues.iter().any(|i| i.code == code && i.field == field),
                "missing {code} at {field}"
            );
        }
        assert!(
            issues
                .iter()
                .any(|i| i.code == "numeric.profession_trade_xp"
                    && i.message_fa.contains("۰ تا ۱۰۰۰"))
        );
    }

    #[test]
    fn workstation_and_trade_references_are_validated() {
        let project = crate::fixture::profession_project();
        let mut node = project.professions()[0].clone();
        node.workstation_block = "firecraft:missing_station".to_string();
        node.work_sound = "minecraft:block.anvil.land".to_string();
        node.trades[0].wants_item = "BAD ITEM".to_string();
        node.trades[0].gives_item = "firecraft:ghost_item".to_string();
        node.trades.push(node.trades[0].clone());
        let issues = profession_issues(&project, &node);
        for code in [
            "reference.profession_workstation",
            "profession.work_sound_invalid",
            "profession.trade_item_invalid",
            "reference.profession_trade_item",
            "trade.duplicate",
        ] {
            assert!(issues.iter().any(|i| i.code == code), "{code}");
        }
    }
}
