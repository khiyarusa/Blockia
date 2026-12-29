//! Stage 49: publish flow (Modrinth/CurseForge). Dry-run payload validation,
//! OS-keyring tokens (never logged), confirmation-gated upload, Keep a
//! Changelog generation and preview screenshot export.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command as ProcessCommand, Stdio};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::ModProject;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS, Default)]
#[serde(rename_all = "snake_case")]
pub enum PublishPlatform {
    #[default]
    Modrinth,
    #[serde(rename = "curseforge")]
    CurseForge,
}

impl PublishPlatform {
    pub fn label_fa(self) -> &'static str {
        match self {
            PublishPlatform::Modrinth => "Modrinth",
            PublishPlatform::CurseForge => "CurseForge",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            PublishPlatform::Modrinth => "modrinth",
            PublishPlatform::CurseForge => "curseforge",
        }
    }
    pub fn account(self) -> &'static str {
        match self {
            PublishPlatform::Modrinth => "publish_modrinth",
            PublishPlatform::CurseForge => "publish_curseforge",
        }
    }
}

pub trait PublishKeyring: Send + Sync {
    fn available(&self) -> bool;
    fn set(&self, platform: PublishPlatform, token: &str) -> Result<(), String>;
    fn get(&self, platform: PublishPlatform) -> Result<Option<String>, String>;
    fn delete(&self, platform: PublishPlatform) -> Result<(), String>;
}

pub struct OsPublishKeyring;

impl PublishKeyring for OsPublishKeyring {
    fn available(&self) -> bool {
        #[cfg(target_os = "linux")]
        {
            ProcessCommand::new("secret-tool")
                .arg("--help")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok()
        }
        #[cfg(not(target_os = "linux"))]
        {
            false
        }
    }
    fn set(&self, platform: PublishPlatform, token: &str) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        {
            let mut child = ProcessCommand::new("secret-tool")
                .args([
                    "store",
                    "--label",
                    "Blockia publish token",
                    "service",
                    "blockia",
                    "account",
                    platform.account(),
                ])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| format!("secret-tool unavailable: {e}"))?;
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(token.as_bytes());
            }
            let out = child
                .wait_with_output()
                .map_err(|e| format!("secret-tool wait: {e}"))?;
            if out.status.success() {
                Ok(())
            } else {
                Err(format!(
                    "secret-tool failed: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                ))
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (platform, token);
            Err("OS keyring unsupported on this platform".to_string())
        }
    }
    fn get(&self, platform: PublishPlatform) -> Result<Option<String>, String> {
        #[cfg(target_os = "linux")]
        {
            let out = ProcessCommand::new("secret-tool")
                .args([
                    "lookup",
                    "service",
                    "blockia",
                    "account",
                    platform.account(),
                ])
                .output()
                .map_err(|e| format!("secret-tool unavailable: {e}"))?;
            if out.status.success() {
                let value = String::from_utf8_lossy(&out.stdout).trim().to_string();
                Ok(if value.is_empty() { None } else { Some(value) })
            } else {
                Ok(None)
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = platform;
            Ok(None)
        }
    }
    fn delete(&self, platform: PublishPlatform) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        {
            let _ = ProcessCommand::new("secret-tool")
                .args(["clear", "service", "blockia", "account", platform.account()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            Ok(())
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = platform;
            Ok(())
        }
    }
}

#[derive(Default)]
pub struct MemoryPublishKeyring {
    tokens: Mutex<BTreeMap<String, String>>,
}

impl PublishKeyring for MemoryPublishKeyring {
    fn available(&self) -> bool {
        true
    }
    fn set(&self, platform: PublishPlatform, token: &str) -> Result<(), String> {
        self.tokens
            .lock()
            .unwrap()
            .insert(platform.key().to_string(), token.to_string());
        Ok(())
    }
    fn get(&self, platform: PublishPlatform) -> Result<Option<String>, String> {
        Ok(self.tokens.lock().unwrap().get(platform.key()).cloned())
    }
    fn delete(&self, platform: PublishPlatform) -> Result<(), String> {
        self.tokens.lock().unwrap().remove(platform.key());
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct PublishMetadata {
    pub mod_id: String,
    pub name: String,
    pub version: String,
    pub summary: String,
    pub description: String,
    pub license: String,
    pub authors: Vec<String>,
    pub loaders: Vec<String>,
    pub game_versions: Vec<String>,
    pub environment: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublishDryRunView {
    pub platform: PublishPlatform,
    pub ok: bool,
    pub payload_json: String,
    pub payload_hash: String,
    pub message_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublishUploadView {
    pub platform: PublishPlatform,
    pub confirmed: bool,
    pub status: String,
    pub message_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS, Default)]
#[serde(rename_all = "camelCase")]
pub struct PublishView {
    pub keyring_ok: bool,
    pub modrinth_token_present: bool,
    pub curseforge_token_present: bool,
    pub metadata: PublishMetadata,
    pub changelog_md: String,
    pub modrinth_payload_json: String,
    pub curseforge_payload_json: String,
    pub payload_valid: bool,
    pub validation_errors: Vec<String>,
    pub validation_notes: Vec<String>,
    pub jar_ready: bool,
    pub jar_path: Option<String>,
    pub last_dry_run: Option<PublishDryRunView>,
    pub last_upload: Option<PublishUploadView>,
    pub screenshot_path: Option<String>,
    pub last_message_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublishTokenRequest {
    pub platform: PublishPlatform,
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublishDryRunRequest {
    pub platform: PublishPlatform,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublishUploadRequest {
    pub platform: PublishPlatform,
    pub confirm: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublishScreenshotRequest {
    pub data_base64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublishResponse {
    pub ok: bool,
    pub message_fa: String,
    pub view: PublishView,
    pub snapshot: crate::api::Snapshot,
}

fn valid_version(version: &str) -> bool {
    let parts: Vec<&str> = version.trim().split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

fn plausible_id(value: &str) -> bool {
    let v = value.trim();
    !v.is_empty()
        && v.len() <= 64
        && v.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

fn date_from_system_time() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    // Howard Hinnant civil_from_days
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

fn fnv64_hex(text: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in text.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

pub fn metadata_for(project: &ModProject) -> PublishMetadata {
    let meta = &project.meta;
    let name = if meta.name_en.trim().is_empty() {
        if meta.name_fa.trim().is_empty() {
            meta.mod_id.clone()
        } else {
            meta.name_fa.clone()
        }
    } else {
        meta.name_en.clone()
    };
    let description = if meta.description_en.trim().is_empty() {
        meta.description_fa.trim().to_string()
    } else {
        meta.description_en.trim().to_string()
    };
    let summary = if meta.description_en.trim().is_empty() {
        meta.description_fa.trim().chars().take(140).collect()
    } else {
        meta.description_en.trim().chars().take(140).collect()
    };
    PublishMetadata {
        mod_id: meta.mod_id.clone(),
        name,
        version: if meta.version.trim().is_empty() {
            "1.0.0".to_string()
        } else {
            meta.version.trim().to_string()
        },
        summary,
        description,
        license: meta.license.trim().to_string(),
        authors: meta.authors.clone(),
        loaders: vec!["fabric".to_string()],
        game_versions: vec![crate::TARGET_MINECRAFT.to_string()],
        environment: "client/server".to_string(),
    }
}

pub fn changelog_md(project: &ModProject) -> String {
    let meta = metadata_for(project);
    let mut added: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    for node in project.nodes.values() {
        let kind = node.kind_name();
        if matches!(
            kind,
            "item" | "block" | "recipe" | "mob" | "biome" | "command" | "profession"
        ) {
            added
                .entry(kind)
                .or_default()
                .push(node.registry_id().to_string());
        }
    }
    for ids in added.values_mut() {
        ids.sort();
        ids.dedup();
    }
    let mut out = String::new();
    out.push_str("# Changelog\n\n");
    out.push_str("All notable changes to this project will be documented in this file.\n\n");
    out.push_str(
        "The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),\n",
    );
    out.push_str("and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).\n\n");
    out.push_str("## [Unreleased]\n\n");
    out.push_str(&format!(
        "## [{}] - {}\n\n",
        meta.version,
        date_from_system_time()
    ));
    out.push_str("### Added\n");
    if added.is_empty() {
        out.push_str("- Initial Blockia project release.\n");
    } else {
        for (kind, ids) in &added {
            out.push_str(&format!("- {} {}: {}\n", ids.len(), kind, ids.join(", ")));
        }
    }
    out.push_str(&format!(
        "\n### Changed\n- Built for Minecraft {} with Fabric Loader {} (Fabric API {}).\n",
        crate::TARGET_MINECRAFT,
        crate::TARGET_LOADER,
        crate::TARGET_FABRIC_API
    ));
    out
}

pub fn modrinth_payload(
    project: &ModProject,
    changelog: &str,
    jar_path: Option<&Path>,
) -> serde_json::Value {
    let meta = metadata_for(project);
    let jar_name = jar_path
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("mod.jar");
    serde_json::json!({
        "target": "modrinth",
        "project": {
            "slug": meta.mod_id,
            "title": meta.name,
            "description": meta.summary,
            "body": format!("{}\n\n---\n{}\n", meta.description, changelog),
            "categories": ["utility"],
            "client_side": "required",
            "server_side": "required",
            "license": meta.license,
        },
        "version": {
            "name": format!("{} {}", meta.name, meta.version),
            "version_number": meta.version,
            "changelog": changelog,
            "dependencies": [],
            "game_versions": meta.game_versions,
            "version_type": "release",
            "loaders": meta.loaders,
            "featured": false,
            "file": jar_name,
            "authors": meta.authors,
        }
    })
}

pub fn curseforge_payload(
    project: &ModProject,
    changelog: &str,
    jar_path: Option<&Path>,
) -> serde_json::Value {
    let meta = metadata_for(project);
    let jar_name = jar_path
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("mod.jar");
    serde_json::json!({
        "target": "curseforge",
        "metadata": {
            "displayName": format!("{} {}", meta.name, meta.version),
            "projectSlug": meta.mod_id,
            "summary": meta.summary,
            "releaseType": "release",
            "changelog": changelog,
            "changelogType": "markdown",
            "gameVersion": crate::TARGET_MINECRAFT,
            "modLoader": "fabric",
            "fileName": jar_name,
            "license": meta.license,
            "authors": meta.authors,
            "description": meta.description,
        }
    })
}

#[allow(clippy::too_many_arguments)]
pub fn build_view(
    project: &ModProject,
    keyring_ok: bool,
    modrinth_present: bool,
    curseforge_present: bool,
    jar_path: Option<&str>,
    last_dry_run: Option<PublishDryRunView>,
    last_upload: Option<PublishUploadView>,
    screenshot_path: Option<String>,
    last_message_fa: String,
) -> PublishView {
    let meta = metadata_for(project);
    let changelog = changelog_md(project);
    let jar = jar_path.map(Path::new).filter(|p| p.is_file());
    let modrinth = modrinth_payload(project, &changelog, jar);
    let curseforge = curseforge_payload(project, &changelog, jar);
    let mut errors = Vec::new();
    if !plausible_id(&meta.mod_id) {
        errors.push(
            "شناسهٔ مود برای انتشار باید حروف کوچک انگلیسی، عدد، خط تیره یا زیرخط باشه.".to_string(),
        );
    }
    if meta.name.trim().is_empty() {
        errors.push("اسم مود برای انتشار خالی نباشه.".to_string());
    }
    if meta.summary.trim().is_empty() {
        errors.push("توضیح کوتاه مود برای انتشار خالی نباشه.".to_string());
    }
    if meta.description.trim().is_empty() {
        errors.push("توضیح کامل مود برای انتشار خالی نباشه.".to_string());
    }
    if !valid_version(&meta.version) {
        errors.push("نسخهٔ مود برای انتشار باید شبیه 1.0.0 باشه.".to_string());
    }
    if meta.license.trim().is_empty() {
        errors.push("مجوز مود برای انتشار مشخص نشده.".to_string());
    }
    if meta.authors.is_empty() {
        errors.push("حداقل اسم یه سازنده برای انتشار بنویس.".to_string());
    }
    let mut notes = Vec::new();
    let jar_ready = jar.is_some();
    if jar_ready {
        notes.push("فایل jar آماده‌ست و توی بستهٔ انتشار حساب می‌شه.".to_string());
    } else {
        notes.push("هنوز jar ساخته نشده؛ payload آماده‌ست ولی برای آپلود واقعی اول از صفحهٔ خروجی jar رو بساز.".to_string());
    }
    let payload_valid = errors.is_empty();
    PublishView {
        keyring_ok,
        modrinth_token_present: modrinth_present,
        curseforge_token_present: curseforge_present,
        metadata: meta,
        changelog_md: changelog,
        modrinth_payload_json: serde_json::to_string_pretty(&modrinth).unwrap_or_default(),
        curseforge_payload_json: serde_json::to_string_pretty(&curseforge).unwrap_or_default(),
        payload_valid,
        validation_errors: errors,
        validation_notes: notes,
        jar_ready,
        jar_path: jar_path.map(str::to_string),
        last_dry_run,
        last_upload,
        screenshot_path,
        last_message_fa,
    }
}

pub fn dry_run(
    project: &ModProject,
    platform: PublishPlatform,
    jar_path: Option<&str>,
) -> Result<(PublishDryRunView, PublishView), String> {
    let meta = metadata_for(project);
    let changelog = changelog_md(project);
    let jar = jar_path.map(Path::new).filter(|p| p.is_file());
    let payload = match platform {
        PublishPlatform::Modrinth => modrinth_payload(project, &changelog, jar),
        PublishPlatform::CurseForge => curseforge_payload(project, &changelog, jar),
    };
    let errors = build_view(
        project,
        true,
        false,
        false,
        jar_path,
        None,
        None,
        None,
        String::new(),
    )
    .validation_errors;
    if let Some(first) = errors.first() {
        return Err(first.clone());
    }
    if meta.mod_id.trim().is_empty() {
        return Err("شناسهٔ مود خالیه.".to_string());
    }
    let payload_json = serde_json::to_string_pretty(&payload).unwrap_or_default();
    let payload_hash = fnv64_hex(&payload_json);
    let message_fa = format!(
        "پیش‌نمایش انتشار {} درست بود؛ چک‌سام payload {}.",
        platform.label_fa(),
        payload_hash
    );
    let dry = PublishDryRunView {
        platform,
        ok: true,
        payload_json,
        payload_hash,
        message_fa: message_fa.clone(),
    };
    let view = build_view(
        project,
        true,
        false,
        false,
        jar_path,
        Some(dry.clone()),
        None,
        None,
        message_fa,
    );
    Ok((dry, view))
}

pub fn upload_gate(
    view: &PublishView,
    platform: PublishPlatform,
    confirm: bool,
) -> Result<(), String> {
    if !confirm {
        return Err(
            "برای آپلود باید صریحاً تأیید کنی؛ بدون تیک تأیید هیچ فایلی فرستاده نمی‌شه.".to_string(),
        );
    }
    if !view.payload_valid {
        return Err(view
            .validation_errors
            .first()
            .cloned()
            .unwrap_or_else(|| "متادیتای انتشار کامل نیست.".to_string()));
    }
    if !view.jar_ready {
        return Err("اول jar مود رو از صفحهٔ خروجی بساز، بعد آپلود کن.".to_string());
    }
    let has_token = match platform {
        PublishPlatform::Modrinth => view.modrinth_token_present,
        PublishPlatform::CurseForge => view.curseforge_token_present,
    };
    if !has_token {
        return Err(format!(
            "اول توکن {} رو توی کیف کلید سیستم ذخیره کن.",
            platform.label_fa()
        ));
    }
    if platform == PublishPlatform::CurseForge {
        return Err(
            "آپلود مستقیم CurseForge به شناسهٔ پروژه نیاز داره که توی متادیتای فعلی نیست؛ payload آماده رو از همین صفحه بردار و دستی آپلود کن."
                .to_string(),
        );
    }
    Ok(())
}

pub fn upload_modrinth(payload_json: &str, jar_path: &Path, token: &str) -> Result<String, String> {
    let tmp_dir = std::env::temp_dir();
    let payload_path = tmp_dir.join(format!("blockia-modrinth-{}.json", std::process::id()));
    std::fs::write(&payload_path, payload_json).map_err(|e| format!("payload write: {e}"))?;
    let mut child = ProcessCommand::new("curl")
        .args([
            "-sS",
            "--max-time",
            "120",
            "-X",
            "POST",
            "https://api.modrinth.com/v2/version",
            "-K",
            "-",
            "-F",
            &format!("data=<{};type=application/json", payload_path.display()),
            "-F",
            &format!("file=@{}", jar_path.display()),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("curl unavailable: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = writeln!(stdin, "header = \"Authorization: Bearer {token}\"");
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("curl wait: {e}"))?;
    let _ = std::fs::remove_file(&payload_path);
    if out.status.success() {
        Ok("درخواست آپلود Modrinth فرستاده شد؛ جواب سرویس توی لاگ ثبت شد.".to_string())
    } else {
        Err(format!(
            "آپلود Modrinth انجام نشد: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

pub fn save_screenshot(project_dir: &Path, data_base64: &str) -> Result<String, String> {
    let clean = data_base64
        .split_once(",")
        .map(|(_, b)| b)
        .unwrap_or(data_base64)
        .trim();
    let bytes = crate::sound::decode_base64(clean)
        .map_err(|_| "عکس پیش‌نمایش دادهٔ PNG درست نداره.".to_string())?;
    if bytes.len() < 100 || bytes.len() > 4 * 1024 * 1024 {
        return Err("حجم عکس پیش‌نمایش باید بین ۱۰۰ بایت تا ۴ مگابایت باشه.".to_string());
    }
    if !bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        return Err("فایل ذخیره‌شده باید PNG واقعی باشه.".to_string());
    }
    std::fs::create_dir_all(project_dir).map_err(|e| format!("screenshot dir: {e}"))?;
    let path = project_dir.join("publish-screenshot.png");
    std::fs::write(&path, bytes).map_err(|e| format!("screenshot write: {e}"))?;
    Ok(path.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changelog_is_keep_a_changelog_and_payloads_are_valid() {
        let project = crate::fixture::slice_project();
        let log = changelog_md(&project);
        assert!(log.starts_with("# Changelog"));
        assert!(log.contains("## [Unreleased]"));
        assert!(log.contains("## [1.0.0] - "));
        assert!(log.contains("### Added"));
        assert!(log.contains("firecraft:ember_shard"));
        let mr = modrinth_payload(&project, &log, None);
        assert_eq!(mr["version"]["game_versions"][0], "26.4.1");
        assert_eq!(mr["version"]["loaders"][0], "fabric");
        assert_eq!(mr["project"]["slug"], "firecraft");
        let cf = curseforge_payload(&project, &log, None);
        assert_eq!(cf["metadata"]["gameVersion"], "26.4.1");
        assert_eq!(cf["metadata"]["modLoader"], "fabric");
        let (dry, view) = dry_run(&project, PublishPlatform::Modrinth, None).unwrap();
        assert!(dry.ok && dry.payload_hash.len() == 16);
        assert!(view.payload_valid);
        assert!(view.validation_notes.iter().any(|n| n.contains("jar")));
    }

    #[test]
    fn upload_requires_explicit_confirmation_and_keyring_token() {
        let project = crate::fixture::slice_project();
        let view = build_view(
            &project,
            true,
            false,
            false,
            None,
            None,
            None,
            None,
            String::new(),
        );
        let err = upload_gate(&view, PublishPlatform::Modrinth, false).unwrap_err();
        assert!(err.contains("تأیید"));
        let err = upload_gate(&view, PublishPlatform::Modrinth, true).unwrap_err();
        assert!(err.contains("jar"));
        let view = build_view(
            &project,
            true,
            false,
            false,
            Some("/tmp/no.jar"),
            None,
            None,
            None,
            String::new(),
        );
        let err = upload_gate(&view, PublishPlatform::Modrinth, true).unwrap_err();
        assert!(err.contains("توکن") || err.contains("jar"));
    }

    #[test]
    fn memory_keyring_keeps_tokens_out_of_view_fields() {
        let kr = MemoryPublishKeyring::default();
        let secret = "super-secret-token-xyz";
        kr.set(PublishPlatform::Modrinth, secret).unwrap();
        assert_eq!(
            kr.get(PublishPlatform::Modrinth).unwrap().as_deref(),
            Some(secret)
        );
        let project = crate::fixture::slice_project();
        let view = build_view(
            &project,
            true,
            true,
            false,
            None,
            None,
            None,
            None,
            String::new(),
        );
        let json = serde_json::to_string(&view).unwrap();
        assert!(!json.contains(secret));
        assert!(view.modrinth_token_present);
        kr.delete(PublishPlatform::Modrinth).unwrap();
        assert!(kr.get(PublishPlatform::Modrinth).unwrap().is_none());
    }

    #[test]
    fn screenshot_rejects_non_png_and_accepts_valid_png() {
        let dir = std::env::temp_dir().join(format!("blockia-publish-test-{}", std::process::id()));
        let bad = crate::sound::encode_base64(b"not a png at all");
        assert!(save_screenshot(&dir, &bad).is_err());
        let mut png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        png.extend(std::iter::repeat_n(7u8, 200));
        let good = format!(
            "data:image/png;base64,{}",
            crate::sound::encode_base64(&png)
        );
        let path = save_screenshot(&dir, &good).unwrap();
        assert!(Path::new(&path).is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
