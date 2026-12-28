//! Stage 35 custom commands: sentence-built Brigadier tree validation,
//! tab-completion preview, Persian argument checks and command summaries.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::{
    CommandActionKind, CommandArgKind, CommandArgument, CommandBranch, CommandNode,
    CommandPermission, ModProject, Node,
};

fn valid_id(value: &str) -> bool {
    crate::ir::validate_registry_id(value.trim()).is_ok()
}

fn valid_literal(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return false,
    }
    value.len() <= 32 && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn valid_arg_name(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return false,
    }
    value.len() <= 24 && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn valid_choice(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 24
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub const VANILLA_COMMANDS: &[&str] = &[
    "advancement",
    "attribute",
    "ban",
    "ban-ip",
    "banlist",
    "bossbar",
    "clear",
    "clone",
    "damage",
    "data",
    "datapack",
    "debug",
    "defaultgamemode",
    "deop",
    "difficulty",
    "effect",
    "enchant",
    "execute",
    "experience",
    "fill",
    "fillbiome",
    "forceload",
    "function",
    "gamemode",
    "gamerule",
    "give",
    "help",
    "item",
    "jfr",
    "kick",
    "kill",
    "list",
    "locate",
    "loot",
    "me",
    "msg",
    "op",
    "pardon",
    "particle",
    "perf",
    "place",
    "playsound",
    "publish",
    "random",
    "recipe",
    "reload",
    "return",
    "ride",
    "save-all",
    "save-off",
    "save-on",
    "say",
    "schedule",
    "scoreboard",
    "seed",
    "setblock",
    "setidletimeout",
    "setworldspawn",
    "spawnpoint",
    "spectate",
    "spreadplayers",
    "stop",
    "stopsound",
    "summon",
    "tag",
    "team",
    "teammsg",
    "teleport",
    "tell",
    "tellraw",
    "tick",
    "time",
    "title",
    "tm",
    "tp",
    "trigger",
    "w",
    "weather",
    "whitelist",
    "worldborder",
    "xp",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandIssue {
    pub severity: &'static str,
    pub code: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

fn cissue(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> CommandIssue {
    CommandIssue {
        severity: "error",
        code,
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

fn cwarning(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> CommandIssue {
    CommandIssue {
        severity: "warning",
        code,
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

pub fn default_literal(id: &str) -> String {
    let path = crate::ir::registry_path(id).unwrap_or(id);
    let mut out = String::new();
    for ch in path.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_lowercase() || lower.is_ascii_digit() || lower == '_' {
            out.push(lower);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() || !out.chars().next().unwrap_or('a').is_ascii_lowercase() {
        out = format!("cmd_{out}");
    }
    out.truncate(32);
    out
}

pub fn default_command(
    uuid: String,
    id: String,
    name_fa: String,
    name_en: String,
    literal: Option<String>,
) -> CommandNode {
    let literal = literal
        .map(|l| l.trim().to_ascii_lowercase())
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| default_literal(&id));
    CommandNode {
        uuid,
        id,
        name_fa,
        name_en,
        literal,
        permission: CommandPermission::Gamemasters,
        branches: vec![CommandBranch {
            literal: "hello".to_string(),
            arguments: Vec::new(),
            action: CommandActionKind::Message,
            text: "سلام از دستور مود".to_string(),
        }],
    }
}

pub fn default_branch() -> CommandBranch {
    CommandBranch {
        literal: "hello".to_string(),
        arguments: Vec::new(),
        action: CommandActionKind::Message,
        text: "سلام از دستور مود".to_string(),
    }
}

pub fn command_arg_count(command: &CommandNode) -> usize {
    command
        .branches
        .iter()
        .map(|b| b.arguments.len())
        .sum::<usize>()
}

pub fn command_actions_summary(command: &CommandNode) -> String {
    command
        .branches
        .iter()
        .map(|b| match b.action {
            CommandActionKind::Message => "message",
            CommandActionKind::Sum => "sum",
            CommandActionKind::HealPlayer => "heal_player",
            CommandActionKind::GiveItem => "give_item",
        })
        .collect::<Vec<_>>()
        .join(",")
}

pub fn command_summary(command: &CommandNode) -> String {
    format!(
        "{}|literal:{}|perm:{}|branches:{}|args:{}|actions:{}",
        command.id,
        command.literal,
        command.permission.as_str(),
        command.branches.len(),
        command_arg_count(command),
        command_actions_summary(command)
    )
}

pub fn project_has_item_id(project: &ModProject, id: &str) -> bool {
    if project.item_by_id(id).is_some() {
        return true;
    }
    if project
        .armor_sets()
        .iter()
        .any(|a| a.piece_ids().iter().any(|(_, piece)| piece == id))
    {
        return true;
    }
    if project.crops().iter().any(|c| c.seed_item == id) {
        return true;
    }
    project.fluids().iter().any(|f| f.bucket_item == id)
}

fn valid_item_reference(project: &ModProject, id: &str) -> bool {
    if !valid_id(id) {
        return false;
    }
    let ns = crate::ir::registry_namespace(id).unwrap_or("");
    if ns == project.meta.mod_id {
        project_has_item_id(project, id)
    } else {
        true
    }
}

pub fn command_issues(project: &ModProject, command: &CommandNode) -> Vec<CommandIssue> {
    let mut out = Vec::new();
    if command.name_fa.trim().is_empty() && command.name_en.trim().is_empty() {
        out.push(cissue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای دستور بنویس.",
            "command name fa/en both empty",
        ));
    }
    if !valid_id(&command.id) {
        out.push(cissue(
            "command.bad_id",
            "id",
            "شناسهٔ دستور باید شبیه «اسم‌مود:اسم_دستور» باشه.",
            format!("invalid command id {:?}", command.id),
        ));
    } else if project.block_by_id(&command.id).is_some()
        || project.item_by_id(&command.id).is_some()
        || project.machine_by_id(&command.id).is_some()
        || project.crop_by_id(&command.id).is_some()
        || project.fluid_by_id(&command.id).is_some()
    {
        out.push(cissue(
            "command.id_conflict",
            "id",
            format!(
                "شناسهٔ «{}» از قبل برای یه شیء دیگه استفاده شده؛ یه اسم دیگه انتخاب کن.",
                command.id
            ),
            format!("command id {} conflicts with existing node", command.id),
        ));
    }
    if !valid_literal(&command.literal) {
        out.push(cissue(
            "command.literal_invalid",
            "literal",
            "کلمهٔ دستور فقط حرف کوچیک انگلیسی، عدد و _ می‌گیره و باید با حرف شروع بشه (حداکثر ۳۲ حرف).",
            format!("invalid command literal {:?}", command.literal),
        ));
    } else {
        if VANILLA_COMMANDS.contains(&command.literal.as_str()) {
            out.push(cissue(
                "command.literal_vanilla",
                "literal",
                format!(
                    "کلمهٔ «{}» اسم دستور خود بازیه و قاطی می‌شه؛ یه اسم دیگه انتخاب کن.",
                    command.literal
                ),
                format!("command literal {} conflicts with vanilla", command.literal),
            ));
        }
        if project
            .commands()
            .into_iter()
            .any(|c| c.uuid != command.uuid && c.literal == command.literal)
        {
            out.push(cissue(
                "command.literal_duplicate",
                "literal",
                format!(
                    "دستور دیگه‌ای با کلمهٔ «{}» داری؛ کلمهٔ یکی رو عوض کن.",
                    command.literal
                ),
                format!("duplicate command literal {}", command.literal),
            ));
        }
    }
    if command.branches.len() > 16 {
        out.push(cissue(
            "numeric.command_branches",
            "branches",
            "هر دستور حداکثر ۱۶ شاخه می‌تونه داشته باشه.",
            format!("command branches {} > 16", command.branches.len()),
        ));
    }
    if command.branches.is_empty() {
        out.push(cwarning(
            "command.branches_empty",
            "branches",
            "هنوز هیچ شاخه‌ای نساختی؛ دستور فقط با اسم خودش ثبت می‌شه و کاری انجام نمی‌ده.",
            "command has no branches",
        ));
    }
    let mut seen_branch: Vec<String> = Vec::new();
    for (bi, branch) in command.branches.iter().enumerate() {
        if !valid_literal(&branch.literal) {
            out.push(cissue(
                "command.branch_literal",
                format!("branches[{bi}].literal"),
                "کلمهٔ شاخه هم فقط حرف کوچیک انگلیسی، عدد و _ می‌گیره و باید با حرف شروع بشه.",
                format!("invalid branch literal {:?}", branch.literal),
            ));
        } else if seen_branch.contains(&branch.literal) {
            out.push(cissue(
                "command.branch_duplicate",
                format!("branches[{bi}].literal"),
                format!(
                    "شاخهٔ «{}» توی همین دستور دو بار تکرار شده؛ یه کلمهٔ دیگه بذار.",
                    branch.literal
                ),
                format!("duplicate branch literal {}", branch.literal),
            ));
        } else {
            seen_branch.push(branch.literal.clone());
        }
        if branch.arguments.len() > 6 {
            out.push(cissue(
                "numeric.command_args",
                format!("branches[{bi}].arguments"),
                "هر شاخه حداکثر ۶ آرگومان می‌گیره.",
                format!("branch {} args {}", bi, branch.arguments.len()),
            ));
        }
        let mut seen_arg: Vec<String> = Vec::new();
        for (ai, arg) in branch.arguments.iter().enumerate() {
            let base = format!("branches[{bi}].arguments[{ai}]");
            if !valid_arg_name(&arg.name) {
                out.push(cissue(
                    "command.arg_name",
                    format!("{base}.name"),
                    "اسم آرگومان فقط حرف کوچیک انگلیسی، عدد و _ می‌گیره و باید با حرف شروع بشه.",
                    format!("invalid argument name {:?}", arg.name),
                ));
            } else if seen_arg.contains(&arg.name) {
                out.push(cissue(
                    "command.arg_duplicate",
                    format!("{base}.name"),
                    format!(
                        "اسم آرگومان «{}» توی این شاخه دو بار تکرار شده؛ یه اسم دیگه بذار.",
                        arg.name
                    ),
                    format!("duplicate argument name {}", arg.name),
                ));
            } else {
                seen_arg.push(arg.name.clone());
            }
            if arg.kind == CommandArgKind::Integer {
                if arg.min > arg.max {
                    out.push(cissue(
                        "numeric.command_arg_range",
                        format!("{base}.min"),
                        "کمترین عدد آرگومان نباید از بیشترین بیشتر باشه.",
                        format!("arg {} min {} > max {}", arg.name, arg.min, arg.max),
                    ));
                }
                if arg.min < -1_000_000 || arg.max > 1_000_000 {
                    out.push(cissue(
                        "numeric.command_arg_range",
                        format!("{base}.min"),
                        "بازهٔ عدد آرگومان باید بین ۱-میلیون تا ۱+میلیون باشه.",
                        format!("arg {} range outside limits", arg.name),
                    ));
                }
            }
            if !arg.choices.is_empty() && arg.kind != CommandArgKind::String {
                out.push(cissue(
                    "command.choices_kind",
                    format!("{base}.choices"),
                    "پیشنهاد تکمیل فقط برای آرگومان متنی (string) معنی داره.",
                    format!("choices on non-string arg {}", arg.name),
                ));
            }
            if arg.choices.len() > 16 {
                out.push(cissue(
                    "numeric.command_choices",
                    format!("{base}.choices"),
                    "هر آرگومان حداکثر ۱۶ پیشنهاد تکمیل داره.",
                    format!("arg {} choices > 16", arg.name),
                ));
            }
            let mut seen_choice: Vec<&str> = Vec::new();
            for (ci, choice) in arg.choices.iter().enumerate() {
                if !valid_choice(choice) {
                    out.push(cissue(
                        "command.choice_invalid",
                        format!("{base}.choices[{ci}]"),
                        "پیشنهاد تکمیل باید فقط حرف انگلیسی، عدد، _ یا - باشه (بدون فاصله).",
                        format!("invalid choice {choice:?}"),
                    ));
                } else if seen_choice.contains(&choice.as_str()) {
                    out.push(cissue(
                        "command.choice_duplicate",
                        format!("{base}.choices[{ci}]"),
                        format!("پیشنهاد «{choice}» دو بار تکرار شده."),
                        format!("duplicate choice {choice}"),
                    ));
                } else {
                    seen_choice.push(choice.as_str());
                }
            }
        }
        let action_base = format!("branches[{bi}]");
        match branch.action {
            CommandActionKind::Message => {
                if branch.text.trim().is_empty() {
                    out.push(cissue(
                        "command.message_empty",
                        format!("{action_base}.text"),
                        "متن پیام این شاخه خالیه؛ یه پیام کوتاه بنویس.",
                        format!("branch {bi} message text empty"),
                    ));
                } else {
                    let mut rest = branch.text.as_str();
                    while let Some(start) = rest.find('{') {
                        let after = &rest[start + 1..];
                        let Some(end) = after.find('}') else {
                            out.push(cissue(
                                "command.placeholder_syntax",
                                format!("{action_base}.text"),
                                "آکولاد پیام بسته نشده؛ مثل {name} بنویس یا آکولاد رو بردار.",
                                "unclosed placeholder brace",
                            ));
                            rest = "";
                            break;
                        };
                        let name = &after[..end];
                        if !branch.arguments.iter().any(|a| a.name == name) {
                            out.push(cissue(
                                "command.unknown_placeholder",
                                format!("{action_base}.text"),
                                format!(
                                    "توی پیام {{{}}} نوشتی ولی آرگومانی با این اسم نداری؛ اسم آرگومان‌ها: {}.",
                                    name,
                                    if branch.arguments.is_empty() {
                                        "هیچی".to_string()
                                    } else {
                                        branch
                                            .arguments
                                            .iter()
                                            .map(|a| a.name.clone())
                                            .collect::<Vec<_>>()
                                            .join("، ")
                                    }
                                ),
                                format!("unknown placeholder {{{name}}}"),
                            ));
                        }
                        rest = &after[end + 1..];
                    }
                }
            }
            CommandActionKind::Sum => {
                if !branch
                    .arguments
                    .iter()
                    .any(|a| a.kind == CommandArgKind::Integer)
                {
                    out.push(cissue(
                        "command.sum_needs_integer",
                        format!("{action_base}.action"),
                        "برای جمع کردن حداقل یه آرگومان عددی (integer) لازمه.",
                        format!("branch {bi} sum without integer arg"),
                    ));
                }
            }
            CommandActionKind::HealPlayer => {
                if !branch
                    .arguments
                    .iter()
                    .any(|a| a.kind == CommandArgKind::Player)
                {
                    out.push(cissue(
                        "command.heal_needs_player",
                        format!("{action_base}.action"),
                        "برای پر کردن سلامتی یه آرگومان بازیکن (player) لازمه.",
                        format!("branch {bi} heal without player arg"),
                    ));
                }
            }
            CommandActionKind::GiveItem => {
                if !branch
                    .arguments
                    .iter()
                    .any(|a| a.kind == CommandArgKind::Player)
                {
                    out.push(cissue(
                        "command.give_needs_player",
                        format!("{action_base}.action"),
                        "برای دادن آیتم یه آرگومان بازیکن (player) لازمه.",
                        format!("branch {bi} give without player arg"),
                    ));
                }
                if !valid_item_reference(project, branch.text.trim()) {
                    out.push(cissue(
                        "reference.command_item",
                        format!("{action_base}.text"),
                        format!(
                            "آیتم «{}» پیدا نشد؛ یا شناسه‌اش غلطه یا هنوز توی پروژه نساختیش.",
                            branch.text.trim()
                        ),
                        format!("command give item {:?} missing", branch.text),
                    ));
                }
            }
        }
    }
    if command.permission == CommandPermission::All {
        let mutating = command.branches.iter().any(|b| {
            matches!(
                b.action,
                CommandActionKind::HealPlayer | CommandActionKind::GiveItem
            )
        });
        if mutating {
            out.push(cissue(
                "command.unsafe_permission",
                "permission",
                "این دستور سلامتی یا آیتم می‌ده؛ برای همه بازش نکن. حداقل «گرداننده» یا بالاتر انتخاب کن.",
                "mutating command open to all players",
            ));
        } else {
            out.push(cwarning(
                "command.permission_open",
                "permission",
                "این دستور برای همه بازه؛ مطمئنی؟ برای دستورهای معمولی «گرداننده» امن‌تره.",
                "command permission is all",
            ));
        }
    }
    out
}

pub fn permission_java_const(permission: CommandPermission) -> &'static str {
    match permission {
        CommandPermission::All => "LEVEL_ALL",
        CommandPermission::Moderators => "LEVEL_MODERATORS",
        CommandPermission::Gamemasters => "LEVEL_GAMEMASTERS",
        CommandPermission::Admins => "LEVEL_ADMINS",
        CommandPermission::Owners => "LEVEL_OWNERS",
    }
}

pub fn arg_kind_label_fa(kind: CommandArgKind) -> &'static str {
    match kind {
        CommandArgKind::Integer => "عدد صحیح",
        CommandArgKind::String => "متن کوتاه",
        CommandArgKind::Player => "بازیکن",
        CommandArgKind::Item => "آیتم",
        CommandArgKind::BlockPos => "مختصات بلوک",
    }
}

pub fn action_label_fa(action: CommandActionKind) -> &'static str {
    match action {
        CommandActionKind::Message => "پیام بفرست",
        CommandActionKind::Sum => "عددها رو جمع کن",
        CommandActionKind::HealPlayer => "سلامتی بازیکن رو پر کن",
        CommandActionKind::GiveItem => "آیتم به بازیکن بده",
    }
}

pub fn permission_label_fa(permission: CommandPermission) -> &'static str {
    match permission {
        CommandPermission::All => "همه بازیکن‌ها",
        CommandPermission::Moderators => "گرداننده (OP ۱)",
        CommandPermission::Gamemasters => "گردانندهٔ بازی (OP ۲)",
        CommandPermission::Admins => "مدیر (OP ۳)",
        CommandPermission::Owners => "مالک سرور (OP ۴)",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct CommandPathPreview {
    pub path: String,
    pub branch_literal: String,
    pub args: Vec<String>,
    pub choices: Vec<String>,
    pub action_label_fa: String,
    pub action: CommandActionKind,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct CommandPreview {
    pub literal: String,
    pub permission_label_fa: String,
    pub root_completions: Vec<String>,
    pub paths: Vec<CommandPathPreview>,
    pub limits_fa: Vec<String>,
    pub summary: String,
}

pub fn command_limits_fa() -> Vec<String> {
    vec![
        "دستور با Brigadier ساخته می‌شه و فقط سمت سرور ثبت می‌شه؛ پس توی تک‌نفره و سرور هر دو کار می‌کنه.".to_string(),
        "بررسی عدد و متن با پیام فارسی انجام می‌شه، ولی خود بازی ممکنه برای خطای نقل‌قول یا بازیکن ناموجود پیام خودش رو نشون بده.".to_string(),
        "کلیدهای پیشنهاد تکمیل فقط برای آرگومان متنی دلخواهن؛ آرگومان بازیکن و آیتم و مختصات از تکمیل خود بازی استفاده می‌کنن.".to_string(),
        "این دستور فقط درخت ثابت می‌سازه؛ دستور تودرتو با زیرشاخه‌های عمیق‌تر یا پارامتر اختیاری پیچیده توی این مرحله نیست.".to_string(),
    ]
}

pub fn command_preview(command: &CommandNode) -> CommandPreview {
    let root_completions = command
        .branches
        .iter()
        .map(|b| b.literal.clone())
        .collect::<Vec<_>>();
    let paths = command
        .branches
        .iter()
        .map(|branch| {
            let mut path = format!("/{} {}", command.literal, branch.literal);
            for arg in &branch.arguments {
                path.push_str(&format!(" <{}:{}>", arg.name, arg_kind_label_fa(arg.kind)));
            }
            let choices = branch
                .arguments
                .iter()
                .flat_map(|a| a.choices.iter().cloned())
                .collect::<Vec<_>>();
            let args = branch
                .arguments
                .iter()
                .map(|a| {
                    if a.kind == CommandArgKind::Integer {
                        format!("{} (عدد {} تا {})", a.name, a.min, a.max)
                    } else {
                        format!("{} ({})", a.name, arg_kind_label_fa(a.kind))
                    }
                })
                .collect::<Vec<_>>();
            CommandPathPreview {
                path,
                branch_literal: branch.literal.clone(),
                args,
                choices,
                action_label_fa: action_label_fa(branch.action).to_string(),
                action: branch.action,
                text: branch.text.clone(),
            }
        })
        .collect();
    CommandPreview {
        literal: command.literal.clone(),
        permission_label_fa: permission_label_fa(command.permission).to_string(),
        root_completions,
        paths,
        limits_fa: command_limits_fa(),
        summary: command_summary(command),
    }
}

pub fn arg_placeholder_help(arg: &CommandArgument) -> String {
    match arg.kind {
        CommandArgKind::Integer => format!("عدد {} تا {}", arg.min, arg.max),
        CommandArgKind::String => {
            if arg.choices.is_empty() {
                "متن کوتاه".to_string()
            } else {
                arg.choices.join(" یا ")
            }
        }
        CommandArgKind::Player => "نام بازیکن".to_string(),
        CommandArgKind::Item => "شناسهٔ آیتم".to_string(),
        CommandArgKind::BlockPos => "x y z".to_string(),
    }
}

/// Project-wide summary helper used by boot harness checks.
pub fn command_branch_stats(command: &CommandNode) -> (usize, usize) {
    (command.branches.len(), command_arg_count(command))
}

pub fn find_command_for_node<'a>(project: &'a ModProject, uuid: &str) -> Option<&'a CommandNode> {
    match project.nodes.get(uuid) {
        Some(Node::Command(c)) => Some(c),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_fixture_is_clean_and_preview_lists_completions() {
        let project = crate::fixture::command_project();
        let command = project
            .command_by_id("firecraft:ember_cmd")
            .expect("command fixture");
        let issues = command_issues(&project, command);
        assert!(
            issues.is_empty(),
            "command issues: {:?}",
            issues
                .iter()
                .map(|i| (i.code, i.field.clone(), i.message_fa.clone()))
                .collect::<Vec<_>>()
        );
        assert_eq!(command.literal, "ember_cmd");
        assert_eq!(command.permission, CommandPermission::Gamemasters);
        assert_eq!(command.branches.len(), 5);
        assert_eq!(command_arg_count(command), 8);
        assert_eq!(
            command_summary(command),
            "firecraft:ember_cmd|literal:ember_cmd|perm:gamemasters|branches:5|args:8|actions:message,sum,heal_player,give_item,message"
        );
        let preview = command_preview(command);
        assert_eq!(preview.literal, "ember_cmd");
        assert_eq!(
            preview.root_completions,
            vec!["greet", "add", "heal", "give", "mark"]
        );
        assert_eq!(preview.paths.len(), 5);
        assert_eq!(
            preview.paths[0].path,
            "/ember_cmd greet <count:عدد صحیح> <word:متن کوتاه>"
        );
        assert_eq!(preview.paths[0].choices, vec!["ember", "spark"]);
        assert!(preview.paths[0].text.contains("{word}"));
        assert!(preview.permission_label_fa.contains("OP ۲"));
        assert!(preview.limits_fa.iter().any(|l| l.contains("Brigadier")));
        assert!(preview.limits_fa.iter().any(|l| l.contains("فارسی")));
    }

    #[test]
    fn command_issues_catch_vanilla_collision_ranges_actions_and_permission() {
        let project = crate::fixture::command_project();
        let mut command = project
            .command_by_id("firecraft:ember_cmd")
            .unwrap()
            .clone();
        command.literal = "give".to_string();
        command.permission = CommandPermission::All;
        command.branches[0].literal = "Bad Name".to_string();
        command.branches[0].arguments[0].min = 12;
        command.branches[0].arguments[0].max = 4;
        command.branches[0].arguments[0].choices = vec!["bad choice".to_string()];
        command.branches[0].text = "سلام {missing}".to_string();
        command.branches[1].action = CommandActionKind::Sum;
        command.branches[1].arguments.clear();
        command.branches[2].action = CommandActionKind::HealPlayer;
        command.branches[2].arguments.clear();
        command.branches[3].action = CommandActionKind::GiveItem;
        command.branches[3].arguments.clear();
        command.branches[3].text = "firecraft:no_such_item".to_string();
        let issues = command_issues(&project, &command);
        let has = |code: &str| issues.iter().any(|i| i.code == code);
        assert!(has("command.literal_vanilla"));
        assert!(has("command.branch_literal"));
        assert!(has("numeric.command_arg_range"));
        assert!(has("command.choices_kind"));
        assert!(has("command.choice_invalid"));
        assert!(has("command.unknown_placeholder"));
        assert!(has("command.sum_needs_integer"));
        assert!(has("command.heal_needs_player"));
        assert!(has("command.give_needs_player"));
        assert!(has("reference.command_item"));
        assert!(has("command.unsafe_permission"));
        command.permission = CommandPermission::All;
        command.branches[1].action = CommandActionKind::Message;
        command.branches[1].text = "سلام".to_string();
        command.branches[2].action = CommandActionKind::Message;
        command.branches[2].text = "سلام".to_string();
        command.branches[3].action = CommandActionKind::Message;
        command.branches[3].text = "سلام".to_string();
        command.branches[0].arguments[0].min = 1;
        command.branches[0].arguments[0].max = 9;
        command.branches[0].arguments[0].choices = vec![];
        command.branches[0].text = "سلام".to_string();
        command.branches[0].literal = "greet".to_string();
        let issues = command_issues(&project, &command);
        assert!(
            issues
                .iter()
                .any(|i| i.code == "command.permission_open" && i.severity == "warning")
        );
        command.branches.clear();
        let issues = command_issues(&project, &command);
        assert!(issues.iter().any(|i| i.code == "command.branches_empty"));
    }
}
