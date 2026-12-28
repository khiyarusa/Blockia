//! Stage 38 config system: typed config keys, ranges/defaults, common/client
//! split, secret guard, deterministic config JSON and in-game screen preview.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::{ConfigKeyNode, ConfigSide, ConfigValueType, ModProject};

fn valid_key(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return false,
    }
    value.len() <= 32 && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn looks_secret(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    [
        "secret",
        "token",
        "password",
        "passwd",
        "api_key",
        "apikey",
        "credential",
    ]
    .iter()
    .any(|needle| k.contains(needle))
}

fn clean_float(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

pub fn trim_float(v: f64) -> String {
    if (v - v.round()).abs() < 1e-4 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{:.3}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn config_default_normalized(node: &ConfigKeyNode) -> String {
    let raw = node.default_value.trim();
    match node.value_type {
        ConfigValueType::Bool => {
            if raw.eq_ignore_ascii_case("true") {
                "true".to_string()
            } else {
                "false".to_string()
            }
        }
        ConfigValueType::Int => raw
            .parse::<i64>()
            .map(|v| v.to_string())
            .unwrap_or_else(|_| "0".to_string()),
        ConfigValueType::Float => raw
            .parse::<f64>()
            .map(trim_float)
            .unwrap_or_else(|_| "0".to_string()),
        ConfigValueType::String => raw.to_string(),
    }
}

pub fn config_range_label_fa(node: &ConfigKeyNode) -> String {
    match node.value_type {
        ConfigValueType::Bool => "درست یا نادرست".to_string(),
        ConfigValueType::String => "متن آزاد".to_string(),
        ConfigValueType::Int => format!(
            "عدد صحیح {} تا {}",
            trim_float(node.min_value),
            trim_float(node.max_value)
        ),
        ConfigValueType::Float => format!(
            "عدد {} تا {}",
            trim_float(node.min_value),
            trim_float(node.max_value)
        ),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigIssue {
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
) -> ConfigIssue {
    ConfigIssue {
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
) -> ConfigIssue {
    ConfigIssue {
        severity: "warning",
        code,
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

pub fn default_config_key(
    uuid: String,
    key: String,
    name_fa: String,
    name_en: String,
    value_type: Option<ConfigValueType>,
) -> ConfigKeyNode {
    let fa = if name_fa.trim().is_empty() {
        "تنظیم تازه".to_string()
    } else {
        name_fa.trim().to_string()
    };
    let en = if name_en.trim().is_empty() {
        "New Setting".to_string()
    } else {
        name_en.trim().to_string()
    };
    let value_type = value_type.unwrap_or(ConfigValueType::Float);
    let (default_value, min_value, max_value) = match value_type {
        ConfigValueType::Bool => ("true".to_string(), 0.0, 1.0),
        ConfigValueType::Int => ("5".to_string(), 1.0, 20.0),
        ConfigValueType::Float => ("0.5".to_string(), 0.0, 1.0),
        ConfigValueType::String => ("سلام".to_string(), 0.0, 0.0),
    };
    ConfigKeyNode {
        uuid,
        key,
        name_fa: fa,
        name_en: en,
        comment_fa: "این تنظیم رو از اینجا عوض کن.".to_string(),
        comment_en: "Change this setting here.".to_string(),
        value_type,
        default_value,
        min_value,
        max_value,
        side: ConfigSide::Common,
        requires_restart: false,
    }
}

pub fn config_issues(project: &ModProject, node: &ConfigKeyNode) -> Vec<ConfigIssue> {
    let mut out = Vec::new();
    if node.name_fa.trim().is_empty() && node.name_en.trim().is_empty() {
        out.push(cissue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای تنظیم بنویس.",
            "config key name fa/en both empty",
        ));
    }
    if !valid_key(node.key.trim()) {
        out.push(cissue(
            "config.bad_key",
            "key",
            "کلید تنظیم فقط حرف کوچیک انگلیسی، عدد و _ می‌گیره و باید با حرف شروع بشه (حداکثر ۳۲ حرف).",
            format!("invalid config key {:?}", node.key),
        ));
    } else {
        if looks_secret(&node.key) {
            out.push(cissue(
                "config.secret_forbidden",
                "key",
                "کلیدهای حساس مثل رمز و توکن نباید توی فایل تنظیمات ذخیره بشن؛ اسم تنظیم رو عوض کن.",
                format!("sensitive config key name {:?}", node.key),
            ));
        }
        if project
            .config_keys()
            .into_iter()
            .any(|other| other.uuid != node.uuid && other.key.trim() == node.key.trim())
        {
            out.push(cissue(
                "config.key_conflict",
                "key",
                format!(
                    "کلید تنظیم «{}» دو بار استفاده شده؛ یه اسم دیگه انتخاب کن.",
                    node.key.trim()
                ),
                format!("duplicate config key {}", node.key),
            ));
        }
    }
    let uses_range = matches!(
        node.value_type,
        ConfigValueType::Int | ConfigValueType::Float
    );
    if uses_range {
        if !node.min_value.is_finite() || !node.max_value.is_finite() {
            out.push(cissue(
                "numeric.config_range",
                "minValue",
                "کمترین و بیشترین مقدار تنظیم باید عدد معتبر باشن.",
                "config range is not finite",
            ));
        } else if node.min_value > node.max_value {
            out.push(cissue(
                "numeric.config_range",
                "minValue",
                "کمترین مقدار تنظیم نباید از بیشترین مقدار بیشتر باشه.",
                format!("config min {} > max {}", node.min_value, node.max_value),
            ));
        }
    }
    let raw = node.default_value.trim();
    match node.value_type {
        ConfigValueType::Bool => {
            if !raw.eq_ignore_ascii_case("true") && !raw.eq_ignore_ascii_case("false") {
                out.push(cissue(
                    "config.default_invalid",
                    "defaultValue",
                    "مقدار پیش‌فرض این تنظیم باید true یا false باشه.",
                    format!("invalid bool default {raw:?}"),
                ));
            }
        }
        ConfigValueType::Int => match raw.parse::<i64>() {
            Err(_) => out.push(cissue(
                "config.default_invalid",
                "defaultValue",
                "مقدار پیش‌فرض این تنظیم باید عدد صحیح باشه.",
                format!("invalid int default {raw:?}"),
            )),
            Ok(v) => {
                if uses_range && (v as f64) >= node.min_value && (v as f64) <= node.max_value {
                    // ok
                } else if uses_range {
                    out.push(cissue(
                        "config.default_out_of_range",
                        "defaultValue",
                        format!(
                            "مقدار پیش‌فرض باید بین {} تا {} باشه.",
                            trim_float(node.min_value),
                            trim_float(node.max_value)
                        ),
                        format!("int default {v} outside range"),
                    ));
                }
            }
        },
        ConfigValueType::Float => match raw.parse::<f64>() {
            Err(_) => out.push(cissue(
                "config.default_invalid",
                "defaultValue",
                "مقدار پیش‌فرض این تنظیم باید عدد باشه (مثل 0.5).",
                format!("invalid float default {raw:?}"),
            )),
            Ok(v) => {
                if uses_range && (v < node.min_value || v > node.max_value) {
                    out.push(cissue(
                        "config.default_out_of_range",
                        "defaultValue",
                        format!(
                            "مقدار پیش‌فرض باید بین {} تا {} باشه.",
                            trim_float(node.min_value),
                            trim_float(node.max_value)
                        ),
                        format!("float default {v} outside range"),
                    ));
                }
            }
        },
        ConfigValueType::String => {
            if raw.chars().count() > 128 {
                out.push(cissue(
                    "numeric.config_string_length",
                    "defaultValue",
                    "مقدار پیش‌فرض متنی حداکثر ۱۲۸ حرف می‌تونه باشه.",
                    "string default longer than 128 chars",
                ));
            }
        }
    }
    if node.comment_fa.trim().is_empty() && node.comment_en.trim().is_empty() {
        out.push(cwarning(
            "config.missing_comment",
            "commentFa",
            "توضیح تنظیم خالیه؛ توی صفحهٔ تنظیمات بازیکن نمی‌فهمه این کلید چیکار می‌کنه.",
            "config comment fa/en both empty",
        ));
    }
    out
}

pub fn config_summary(node: &ConfigKeyNode) -> String {
    let range = match node.value_type {
        ConfigValueType::Bool | ConfigValueType::String => "any".to_string(),
        _ => format!(
            "{}..{}",
            trim_float(node.min_value),
            trim_float(node.max_value)
        ),
    };
    format!(
        "{}|type:{}|default:{}|range:{}|side:{}|restart:{}",
        node.key.trim(),
        node.value_type.as_str(),
        config_default_normalized(node),
        range,
        node.side.as_str(),
        node.requires_restart
    )
}

pub fn config_json_value(node: &ConfigKeyNode) -> serde_json::Value {
    match node.value_type {
        ConfigValueType::Bool => serde_json::json!(config_default_normalized(node) == "true"),
        ConfigValueType::Int => {
            serde_json::json!(config_default_normalized(node).parse::<i64>().unwrap_or(0))
        }
        ConfigValueType::Float => serde_json::json!(clean_float(
            config_default_normalized(node)
                .parse::<f64>()
                .unwrap_or(0.0)
        )),
        ConfigValueType::String => serde_json::json!(node.default_value.trim()),
    }
}

pub fn config_defaults_json(project: &ModProject) -> serde_json::Value {
    let mut obj = serde_json::Map::new();
    for key in project.config_keys() {
        obj.insert(key.key.trim().to_string(), config_json_value(key));
    }
    serde_json::Value::Object(obj)
}

pub fn config_label_key(project: &ModProject, node: &ConfigKeyNode) -> String {
    format!("config.{}.{}.label", project.meta.mod_id, node.key.trim())
}

pub fn config_comment_key(project: &ModProject, node: &ConfigKeyNode) -> String {
    format!("config.{}.{}.comment", project.meta.mod_id, node.key.trim())
}

pub fn config_lang_entries(
    project: &ModProject,
    node: &ConfigKeyNode,
) -> Vec<(String, String, String)> {
    let label_fa = if node.name_fa.trim().is_empty() {
        node.name_en.trim().to_string()
    } else {
        node.name_fa.trim().to_string()
    };
    let label_en = if node.name_en.trim().is_empty() {
        node.name_fa.trim().to_string()
    } else {
        node.name_en.trim().to_string()
    };
    let comment_fa = if node.comment_fa.trim().is_empty() {
        node.comment_en.trim().to_string()
    } else {
        node.comment_fa.trim().to_string()
    };
    let comment_en = if node.comment_en.trim().is_empty() {
        node.comment_fa.trim().to_string()
    } else {
        node.comment_en.trim().to_string()
    };
    vec![
        (config_label_key(project, node), label_fa, label_en),
        (config_comment_key(project, node), comment_fa, comment_en),
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConfigPreview {
    pub key: String,
    pub type_label_fa: String,
    pub default_label_fa: String,
    pub range_label_fa: String,
    pub side_label_fa: String,
    pub restart_label_fa: String,
    pub warnings_fa: Vec<String>,
    pub summary: String,
    pub label_key: String,
    pub comment_key: String,
    pub json_preview: String,
    pub defaults_json_preview: String,
    pub screen_lines: Vec<String>,
}

pub fn config_preview(project: &ModProject, node: &ConfigKeyNode) -> ConfigPreview {
    let type_label_fa = match node.value_type {
        ConfigValueType::Bool => "درست / نادرست",
        ConfigValueType::Int => "عدد صحیح",
        ConfigValueType::Float => "عدد اعشاری",
        ConfigValueType::String => "متن",
    }
    .to_string();
    let side_label_fa = match node.side {
        ConfigSide::Common => "مشترک سرور و بازیکن".to_string(),
        ConfigSide::Client => "فقط سمت بازیکن".to_string(),
    };
    let restart_label_fa = if node.requires_restart {
        "برای اعمال شدن به ری‌استارت نیاز داره".to_string()
    } else {
        "بدون نیاز به ری‌استارت".to_string()
    };
    let warnings_fa = config_issues(project, node)
        .into_iter()
        .filter(|i| i.severity == "warning")
        .map(|i| i.message_fa)
        .collect();
    let mut defaults = serde_json::Map::new();
    for key in project.config_keys() {
        defaults.insert(key.key.trim().to_string(), config_json_value(key));
    }
    let mut one = serde_json::Map::new();
    one.insert(node.key.trim().to_string(), config_json_value(node));
    let mut json_preview = serde_json::to_string_pretty(&serde_json::Value::Object(one))
        .unwrap_or_else(|_| "{}".to_string());
    json_preview.push('\n');
    let mut defaults_json_preview =
        serde_json::to_string_pretty(&serde_json::Value::Object(defaults))
            .unwrap_or_else(|_| "{}".to_string());
    defaults_json_preview.push('\n');
    let screen_lines = project
        .config_keys()
        .iter()
        .map(|k| {
            format!(
                "{} [{}] = {}{}",
                k.display_name(),
                config_range_label_fa(k),
                config_default_normalized(k),
                if k.requires_restart { " (restart)" } else { "" }
            )
        })
        .collect();
    ConfigPreview {
        key: node.key.trim().to_string(),
        type_label_fa,
        default_label_fa: config_default_normalized(node),
        range_label_fa: config_range_label_fa(node),
        side_label_fa,
        restart_label_fa,
        warnings_fa,
        summary: config_summary(node),
        label_key: config_label_key(project, node),
        comment_key: config_comment_key(project, node),
        json_preview,
        defaults_json_preview,
        screen_lines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_fixture_valid_and_preview_matches_defaults() {
        let project = crate::fixture::config_project();
        let keys = project.config_keys();
        assert_eq!(keys.len(), 4);
        for key in &keys {
            let issues = config_issues(&project, key);
            assert!(issues.is_empty(), "config issues: {issues:?}");
        }
        let glow = project.config_key_by_key("ember_glow").unwrap();
        assert_eq!(glow.value_type, ConfigValueType::Float);
        assert_eq!(glow.default_value, "0.5");
        assert_eq!(glow.side, ConfigSide::Common);
        let preview = config_preview(&project, glow);
        assert_eq!(preview.key, "ember_glow");
        assert_eq!(preview.default_label_fa, "0.5");
        assert_eq!(preview.range_label_fa, "عدد 0 تا 1");
        assert!(preview.json_preview.contains("\"ember_glow\": 0.5"));
        assert!(
            preview
                .defaults_json_preview
                .contains("\"ember_glow\": 0.5")
        );
        assert!(
            preview
                .defaults_json_preview
                .contains("\"max_ember_blocks\": 8")
        );
        assert!(
            preview
                .defaults_json_preview
                .contains("\"show_hints\": true")
        );
        assert!(preview.label_key.ends_with(".label"));
        let hints = project.config_key_by_key("show_hints").unwrap();
        assert_eq!(hints.side, ConfigSide::Client);
        assert!(
            config_summary(hints).starts_with(
                "show_hints|type:bool|default:true|range:any|side:client|restart:false"
            )
        );
        let text = project.config_key_by_key("greeting").unwrap();
        assert_eq!(text.value_type, ConfigValueType::String);
        assert_eq!(config_default_normalized(text), "سلام از بلاکیا");
    }

    #[test]
    fn config_issues_catch_bad_keys_secrets_ranges_defaults_comments() {
        let project = crate::fixture::config_project();
        let base = project.config_key_by_key("ember_glow").unwrap().clone();
        let mut bad = base.clone();
        bad.uuid = "bad-uuid".to_string();
        bad.key = "api_token".to_string();
        bad.min_value = 5.0;
        bad.max_value = 1.0;
        bad.default_value = "0.5".to_string();
        let issues = config_issues(&project, &bad);
        let has = |code: &str| issues.iter().any(|i| i.code == code);
        assert!(has("config.secret_forbidden"));
        assert!(has("numeric.config_range"));
        assert!(has("config.default_out_of_range"));
        bad.key = "Bad Key".to_string();
        bad.min_value = 0.0;
        bad.max_value = 1.0;
        bad.default_value = "abc".to_string();
        bad.comment_fa.clear();
        bad.comment_en.clear();
        let issues = config_issues(&project, &bad);
        assert!(issues.iter().any(|i| i.code == "config.bad_key"));
        assert!(issues.iter().any(|i| i.code == "config.default_invalid"));
        assert!(issues.iter().any(|i| i.code == "config.missing_comment"));
        bad.key = "ember_glow".to_string();
        bad.value_type = ConfigValueType::Bool;
        bad.default_value = "maybe".to_string();
        let issues = config_issues(&project, &bad);
        assert!(issues.iter().any(|i| i.code == "config.default_invalid"));
        bad.value_type = ConfigValueType::Int;
        bad.default_value = "5".to_string();
        bad.min_value = 1.0;
        bad.max_value = 3.0;
        let issues = config_issues(&project, &bad);
        assert!(
            issues
                .iter()
                .any(|i| i.code == "config.default_out_of_range")
        );
    }
}
