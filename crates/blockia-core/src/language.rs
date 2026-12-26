//! Language helpers and translation completeness report (stage 18).
//! Persian plural/count copy stays human and ZWNJ-correct; missing fa/en
//! entries are listed explicitly instead of silently exporting empty text.

use crate::api::{LangReport, LangRow};
use crate::ir::ModProject;

/// Persian plural helper: «خرده» -> «خرده‌ها», already plural stays intact.
pub fn fa_plural(word: &str) -> String {
    let w = word.trim();
    if w.is_empty() {
        return String::new();
    }
    if w.ends_with("ها") || w.ends_with("های") || w.ends_with("هایی") {
        return w.to_string();
    }
    format!("{w}\u{200c}ها")
}

/// Human Persian count phrase: ۱ آیتم، ۳ آیتم‌ها -> «۳ آیتم».
pub fn fa_count(count: u32, singular: &str) -> String {
    let n = fa_digits_u32(count);
    if count == 1 {
        format!("{n} {}", singular.trim())
    } else {
        format!("{n} {}", fa_plural(singular))
    }
}

pub fn fa_digits_u32(value: u32) -> String {
    let mut out = String::new();
    for ch in value.to_string().chars() {
        let mapped = match ch {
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
            _ => ch,
        };
        out.push(mapped);
    }
    out
}

/// English plural helper for lang/tooltip copy.
pub fn en_plural(word: &str, count: u32) -> String {
    let w = word.trim();
    if count == 1 || w.is_empty() {
        return w.to_string();
    }
    if w.ends_with('s') || w.ends_with('x') || w.ends_with("ch") || w.ends_with("sh") {
        format!("{w}es")
    } else if let Some(stem) = w.strip_suffix('y') {
        if stem
            .chars()
            .last()
            .is_some_and(|c| !"aeiouAEIOU".contains(c))
        {
            format!("{stem}ies")
        } else {
            format!("{w}s")
        }
    } else {
        format!("{w}s")
    }
}

pub fn en_count(count: u32, singular: &str) -> String {
    format!("{count} {}", en_plural(singular, count))
}

/// Build the derived language table plus explicit missing translation list.
pub fn lang_report(project: &ModProject) -> LangReport {
    let mut entries = Vec::new();
    let mut missing_fa = Vec::new();
    let mut missing_en = Vec::new();
    for (key, (fa, en)) in project.derived_lang() {
        let miss_fa = fa.trim().is_empty();
        let miss_en = en.trim().is_empty();
        if miss_fa {
            missing_fa.push(key.clone());
        }
        if miss_en {
            missing_en.push(key.clone());
        }
        entries.push(LangRow {
            key,
            fa,
            en,
            missing_fa: miss_fa,
            missing_en: miss_en,
        });
    }
    let complete = missing_fa.is_empty() && missing_en.is_empty();
    LangReport {
        entries,
        missing_fa,
        missing_en,
        complete,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::slice_project;

    #[test]
    fn persian_plural_and_count_are_human() {
        assert_eq!(fa_plural("خرده"), "خرده\u{200c}ها");
        assert_eq!(fa_plural("آیتم"), "آیتم\u{200c}ها");
        assert_eq!(fa_plural("آیتم\u{200c}ها"), "آیتم\u{200c}ها");
        assert_eq!(fa_count(1, "آیتم"), "۱ آیتم");
        assert_eq!(fa_count(3, "خرده"), "۳ خرده\u{200c}ها");
        assert_eq!(fa_count(0, "بلوک"), "۰ بلوک\u{200c}ها");
    }

    #[test]
    fn english_plural_helpers() {
        assert_eq!(en_plural("shard", 1), "shard");
        assert_eq!(en_plural("shard", 2), "shards");
        assert_eq!(en_plural("box", 2), "boxes");
        assert_eq!(en_plural("berry", 2), "berries");
        assert_eq!(en_plural("day", 2), "days");
        assert_eq!(en_count(4, "shard"), "4 shards");
    }

    #[test]
    fn project_meta_command_updates_and_undoes_with_persian_errors() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command, ProjectMetaUpdate};
        let mut bus = CommandBus::new(slice_project());
        bus.apply(
            Command::SetProjectMeta {
                update: ProjectMetaUpdate::DescriptionFa("توضیح تازه برای مود".into()),
            },
            Actor::User,
        )
        .expect("meta update");
        assert_eq!(bus.project().meta.description_fa, "توضیح تازه برای مود");
        let err = bus
            .apply(
                Command::SetProjectMeta {
                    update: ProjectMetaUpdate::Version("bad".into()),
                },
                Actor::User,
            )
            .expect_err("bad version");
        assert_eq!(err.field.as_deref(), Some("version"));
        assert!(err.message_fa.contains("1.0.0"));
        bus.undo().expect("undo");
        assert_eq!(
            bus.project().meta.description_fa,
            "آیتم و بلوک اخگر برای گرم کردن شب‌های سرد."
        );
    }

    #[test]
    fn golden_language_is_complete_and_missing_is_listed() {
        let project = slice_project();
        let report = lang_report(&project);
        assert!(report.complete);
        assert!(report.missing_fa.is_empty());
        assert!(
            report
                .entries
                .iter()
                .any(|e| e.key == "item.firecraft.ember_shard")
        );
        assert!(
            report
                .entries
                .iter()
                .any(|e| e.key == "block.firecraft.ember_block")
        );
        let mut broken = project;
        if let Some(crate::ir::Node::Item(item)) = broken
            .nodes
            .values_mut()
            .find(|n| matches!(n, crate::ir::Node::Item(_)))
        {
            item.name_fa.clear();
        }
        let report = lang_report(&broken);
        assert!(!report.complete);
        assert!(
            report
                .missing_fa
                .iter()
                .any(|k| k == "item.firecraft.ember_shard")
        );
    }
}
