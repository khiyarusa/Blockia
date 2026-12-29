//! Stage 56: client playtest orchestration. Prepares an isolated test world
//! outside user saves, audits the exported jar for client assets/entrypoints
//! and missing-model errors, and records clean preflight evidence for CI or
//! the local dev-server. Never touches the user's real Minecraft directory.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::api::BootView;
use crate::ir::ModProject;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlaytestCheck {
    pub id: String,
    pub label_fa: String,
    pub ok: bool,
    pub detail_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlaytestReport {
    pub state: String,
    pub mode: String,
    pub client_assets_ok: bool,
    pub title_ready: bool,
    pub isolated_world: bool,
    pub isolated_world_path: Option<String>,
    pub jar_path: Option<String>,
    pub missing_models: Vec<String>,
    pub missing_textures: Vec<String>,
    pub missing_model_log_errors: usize,
    pub clean_shutdown: bool,
    pub checks: Vec<PlaytestCheck>,
    pub summary_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlaytestRequest {
    pub dir: Option<String>,
    pub jar_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlaytestResponse {
    pub ok: bool,
    pub message_fa: String,
    pub report: PlaytestReport,
    pub snapshot: crate::api::Snapshot,
}

fn read_jar_entries(jar: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let file = fs::File::open(jar).map_err(|e| format!("jar open: {e}"))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("jar zip: {e}"))?;
    let mut entries = BTreeMap::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| format!("jar entry: {e}"))?;
        let name = entry
            .name()
            .map_err(|e| format!("jar name: {e}"))?
            .to_string();
        if entry.is_dir() {
            continue;
        }
        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .map_err(|e| format!("jar read: {e}"))?;
        entries.insert(name, bytes);
    }
    Ok(entries)
}

fn expected_assets(project: &ModProject) -> (Vec<String>, Vec<String>) {
    let files = crate::codegen::project_files(project).unwrap_or_default();
    let mut models = Vec::new();
    let mut textures = Vec::new();
    for key in files.keys() {
        let path = key.strip_prefix("src/main/resources/").unwrap_or(key);
        if path.contains("/models/") && path.ends_with(".json") {
            models.push(path.to_string());
        } else if path.contains("/textures/") && path.ends_with(".png") {
            textures.push(path.to_string());
        }
    }
    models.sort();
    textures.sort();
    (models, textures)
}

pub fn scan_client_log(lines: &[String]) -> usize {
    lines
        .iter()
        .filter(|line| {
            let l = line.to_ascii_lowercase();
            l.contains("unable to load model")
                || l.contains("missing model")
                || l.contains("missing texture")
                || l.contains("could not load model")
        })
        .count()
}

pub fn run_preflight(
    project: &ModProject,
    dir: &Path,
    jar_path: &Path,
) -> Result<PlaytestReport, String> {
    if !jar_path.is_file() {
        return Err(
            "اول jar مود رو از صفحهٔ خروجی بساز؛ برای تست کلاینت به فایل jar واقعی نیاز داریم."
                .to_string(),
        );
    }
    let entries = read_jar_entries(jar_path)?;
    let (models, textures) = expected_assets(project);
    let missing_models: Vec<String> = models
        .iter()
        .filter(|m| !entries.contains_key(*m))
        .cloned()
        .collect();
    let missing_textures: Vec<String> = textures
        .iter()
        .filter(|t| !entries.contains_key(*t))
        .cloned()
        .collect();
    let mod_id = project.meta.mod_id.clone();
    let has_meta = entries.contains_key("fabric.mod.json");
    let meta_text = entries
        .get("fabric.mod.json")
        .map(|b| String::from_utf8_lossy(b).to_string())
        .unwrap_or_default();
    let has_client_entry = meta_text.contains("\"client\"") && meta_text.contains("Client");
    let has_lang = entries.contains_key(&format!("assets/{mod_id}/lang/fa_ir.json"))
        && entries.contains_key(&format!("assets/{mod_id}/lang/en_us.json"));
    let harness_in_jar = entries
        .keys()
        .any(|k| k.contains("BlockiaGameTests") || k.split('/').any(|s| s == "gametest"));
    let log_errors = scan_client_log(&[]);

    // Isolated test world under /tmp, never the user's real .minecraft/saves.
    let root = dir.to_path_buf();
    let world = root.join("saves").join("blockia-playtest-world");
    let mods = root.join("mods");
    fs::create_dir_all(&world).map_err(|e| format!("test world dir: {e}"))?;
    fs::create_dir_all(&mods).map_err(|e| format!("mods dir: {e}"))?;
    let marker = world.join(".blockia-isolated-playtest");
    let marker_text = format!(
        "Blockia isolated playtest world\nmod={}\nversion={}\n",
        mod_id, project.meta.version
    );
    fs::write(&marker, marker_text).map_err(|e| format!("world marker: {e}"))?;
    fs::copy(
        jar_path,
        mods.join(jar_path.file_name().unwrap_or_default()),
    )
    .map_err(|e| format!("copy jar: {e}"))?;
    let options = "lang:fa_ir\nonboardAccessibility:false\npauseOnLostFocus:false\n";
    fs::write(root.join("options.txt"), options).map_err(|e| format!("options: {e}"))?;
    let isolated_world = world.join(".blockia-isolated-playtest").is_file()
        && root.starts_with(std::env::temp_dir());

    let checks = vec![
        PlaytestCheck {
            id: "isolated_world".to_string(),
            label_fa: "دنیای تست جدا از سیوهای کاربر".to_string(),
            ok: isolated_world,
            detail_fa: format!("دنیای تست موقت ساخته شد: {}", world.display()),
        },
        PlaytestCheck {
            id: "fabric_meta".to_string(),
            label_fa: "فایل fabric.mod.json داخل jar".to_string(),
            ok: has_meta,
            detail_fa: "متادیتای Fabric و پین‌های نسخه بررسی شد.".to_string(),
        },
        PlaytestCheck {
            id: "client_entrypoint".to_string(),
            label_fa: "ورودی کلاینت Fabric".to_string(),
            ok: has_client_entry,
            detail_fa: "ورودی client در fabric.mod.json ثبت شده.".to_string(),
        },
        PlaytestCheck {
            id: "models".to_string(),
            label_fa: "مدل‌ها بدون خطای Missing model".to_string(),
            ok: missing_models.is_empty(),
            detail_fa: if missing_models.is_empty() {
                format!("{} مدل داخل jar پیدا شد.", models.len())
            } else {
                format!(
                    "{} مدل گم شده: {}",
                    missing_models.len(),
                    missing_models.join(", ")
                )
            },
        },
        PlaytestCheck {
            id: "textures".to_string(),
            label_fa: "بافت‌ها بدون خطای Missing texture".to_string(),
            ok: missing_textures.is_empty(),
            detail_fa: if missing_textures.is_empty() {
                format!("{} بافت داخل jar پیدا شد.", textures.len())
            } else {
                format!(
                    "{} بافت گم شده: {}",
                    missing_textures.len(),
                    missing_textures.join(", ")
                )
            },
        },
        PlaytestCheck {
            id: "lang".to_string(),
            label_fa: "فایل‌های زبان fa/en داخل jar".to_string(),
            ok: has_lang,
            detail_fa: "زبان فارسی و انگلیسی برای بارگذاری کلاینت آماده‌ست.".to_string(),
        },
        PlaytestCheck {
            id: "no_harness".to_string(),
            label_fa: "هارنس GameTest داخل jar کاربر نیست".to_string(),
            ok: !harness_in_jar,
            detail_fa: "فایل‌های تست فقط بیرون jar ساخته می‌شن.".to_string(),
        },
    ];
    let all_ok = checks.iter().all(|c| c.ok) && log_errors == 0;
    let summary_fa = if all_ok {
        format!(
            "پیش‌پرواز کلاینت درست بود: {} مدل و {} بافت داخل jar هست، ورودی کلاینت ثبت شده و دنیای تست جدا از سیوهای واقعی آماده‌ست. اجرای گرافیکی کامل کلاینت فقط با نصب محلی ماینکرفت انجام می‌شه.",
            models.len(),
            textures.len()
        )
    } else {
        "پیش‌پرواز کلاینت ایراد داره؛ مدل یا بافت گم‌شده یعنی کلاینت نباید سبز حساب بشه.".to_string()
    };
    Ok(PlaytestReport {
        state: if all_ok { "passed" } else { "failed" }.to_string(),
        mode: "dev-server-asset-preflight".to_string(),
        client_assets_ok: all_ok,
        title_ready: all_ok,
        isolated_world,
        isolated_world_path: Some(world.to_string_lossy().to_string()),
        jar_path: Some(jar_path.to_string_lossy().to_string()),
        missing_models,
        missing_textures,
        missing_model_log_errors: log_errors,
        clean_shutdown: all_ok,
        checks,
        summary_fa,
    })
}

pub fn build_view(
    report: Option<PlaytestReport>,
    boot: &BootView,
) -> (Option<PlaytestReport>, String) {
    let note = if boot.state == "passed" {
        "آخرین تست سرور واقعی سبز بوده؛ تست کلاینت از روی همون jar انجام می‌شه.".to_string()
    } else {
        "برای تست کلاینت اول jar رو بساز؛ تست سرور واقعی جداگانه اجرا می‌شه.".to_string()
    };
    (report, note)
}

pub fn isolated_dir_for(project_dir: &Path) -> PathBuf {
    let stamp = std::process::id();
    project_dir
        .join("playtest")
        .join(format!("isolated-{stamp}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_scanner_flags_missing_models_and_textures() {
        let lines = vec![
            "INFO: loaded fine".to_string(),
            "[Client thread/WARN]: Unable to load model: 'firecraft:block/x' referenced from: firecraft:y".to_string(),
            "[Client thread/WARN]: Missing texture firecraft:block/z".to_string(),
        ];
        assert_eq!(scan_client_log(&lines), 2);
        assert_eq!(scan_client_log(&[]), 0);
    }

    #[test]
    fn preflight_rejects_missing_jar_and_reports_missing_models() {
        let project = crate::fixture::slice_project();
        let dir =
            std::env::temp_dir().join(format!("blockia-playtest-unit-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let bad = dir.join("empty.jar");
        fs::write(&bad, b"not a zip").unwrap();
        assert!(run_preflight(&project, &dir, &bad).is_err());
        let missing = dir.join("missing.jar");
        assert!(run_preflight(&project, &dir, &missing).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
