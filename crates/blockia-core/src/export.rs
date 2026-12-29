//! Export pipeline: validation -> deterministic project files -> diff preview
//! -> atomic write with manifest -> bounded Gradle build subprocess.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::ir::ModProject;
use crate::validate::validate_project;

const MANIFEST_NAME: &str = ".blockia-export.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatus {
    New,
    Changed,
    Same,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedFile {
    pub path: String,
    pub status: FileStatus,
    pub kind: String,
}

impl PlannedFile {
    pub fn status_fa(&self) -> &'static str {
        match self.status {
            FileStatus::New => "جدید",
            FileStatus::Changed => "عوض شد",
            FileStatus::Same => "بدون تغییر",
            FileStatus::Removed => "حذف می‌شه",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ExportPlan {
    pub dir: PathBuf,
    pub files: Vec<PlannedFile>,
    pub changed: usize,
    pub new: usize,
    pub same: usize,
    pub removed: usize,
    pub needs_confirm: bool,
    pub summary_fa: String,
    generated: BTreeMap<String, Vec<u8>>,
    previous_generated: Vec<String>,
}

impl ExportPlan {
    fn to_export_diff(&self) -> Vec<crate::api::ExportDiffItem> {
        self.files
            .iter()
            .map(|f| crate::api::ExportDiffItem {
                path: f.path.clone(),
                status_fa: f.status_fa().to_string(),
                kind: f.kind.clone(),
            })
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct ExportFailure {
    pub message_fa: String,
    pub detail: String,
}

impl ExportFailure {
    fn new(message_fa: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            message_fa: message_fa.into(),
            detail: detail.into(),
        }
    }
}

pub enum ExportAttempt {
    Written(WrittenExport),
    NeedsConfirm(ExportPlan),
}

pub struct WrittenExport {
    pub plan: ExportPlan,
    pub files_written: usize,
}

pub fn to_fa_digits(value: impl ToString) -> String {
    value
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
        .collect()
}

pub fn export_dir_kind(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "java" => "java",
        "png" => "texture",
        "ogg" => "sound",
        "json" => "json",
        "gradle" | "properties" | "jar" => "gradle",
        "bat" | "sh" => "script",
        _ => "doc",
    }
}

fn pretty_json(value: &serde_json::Value) -> Vec<u8> {
    let mut s = serde_json::to_string_pretty(value).unwrap_or_default();
    s.push('\n');
    s.into_bytes()
}

fn read_manifest(dir: &Path) -> Vec<String> {
    let Ok(bytes) = fs::read(dir.join(MANIFEST_NAME)) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return Vec::new();
    };
    if value.get("generatedBy").and_then(|v| v.as_str()) != Some("Blockia") {
        return Vec::new();
    }
    value
        .get("files")
        .and_then(|f| f.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn manifest_bytes(files: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    let paths: Vec<&String> = files.keys().collect();
    let value = serde_json::json!({
        "generatedBy": "Blockia",
        "version": 1,
        "files": paths
    });
    pretty_json(&value)
}

fn dir_is_non_empty(dir: &Path) -> bool {
    fs::read_dir(dir)
        .map(|mut it| it.next().is_some())
        .unwrap_or(false)
}

/// Build the deterministic export plan and Persian diff summary without
/// touching disk. Validation always runs before codegen (docs/09).
pub fn plan_export(project: &ModProject, dir: &Path) -> Result<ExportPlan, ExportFailure> {
    plan_export_for(project, dir, "fabric")
}

pub fn plan_export_for(
    project: &ModProject,
    dir: &Path,
    loader: &str,
) -> Result<ExportPlan, ExportFailure> {
    let report = validate_project(project);
    if !report.errors.is_empty() {
        let first = report
            .errors
            .first()
            .map(|e| e.message_fa.clone())
            .unwrap_or_default();
        let detail = report
            .errors
            .iter()
            .map(|e| format!("{} {}: {}", e.path, e.field, e.technical))
            .collect::<Vec<_>>()
            .join("; ");
        return Err(ExportFailure::new(
            format!(
                "پروژه هنوز {} ایراد داره و export نمی‌شه. اول درستشون کن: {}",
                to_fa_digits(report.errors.len()),
                first
            ),
            detail,
        ));
    }
    let generated = match loader {
        "neoforge" => {
            if !crate::target::NEOFORGE_GATE_PASSED {
                return Err(ExportFailure::new(
                    "دروازهٔ پاریتی NeoForge هنوز رد نشده؛ فعلاً فقط Fabric خروجی می‌گیره.",
                    "neoforge parity gate is closed",
                ));
            }
            crate::neoforge::project_files(project).map_err(|e| {
                ExportFailure::new(
                    "خروجی NeoForge برای این پروژه آماده نیست؛ فقط نوع‌های پاریتی‌شده ساخته می‌شن.",
                    e,
                )
            })?
        }
        _ => crate::codegen::project_files(project)
            .map_err(|e| ExportFailure::new("ساختن فایل‌های مود از پروژه‌ت نشد.", e))?,
    };
    let previous_generated = if dir.is_dir() && dir.join(MANIFEST_NAME).is_file() {
        read_manifest(dir)
    } else {
        Vec::new()
    };
    let mut files = Vec::new();
    let mut changed = 0usize;
    let mut new_count = 0usize;
    let mut same = 0usize;
    for (path, bytes) in &generated {
        let target = dir.join(path);
        let status = if !target.exists() {
            new_count += 1;
            FileStatus::New
        } else {
            match fs::read(&target) {
                Ok(existing) if &existing == bytes => {
                    same += 1;
                    FileStatus::Same
                }
                _ => {
                    changed += 1;
                    FileStatus::Changed
                }
            }
        };
        files.push(PlannedFile {
            path: path.clone(),
            status,
            kind: export_dir_kind(path).to_string(),
        });
    }
    let mut removed = 0usize;
    for old in &previous_generated {
        if !generated.contains_key(old) && dir.join(old).exists() {
            removed += 1;
            files.push(PlannedFile {
                path: old.clone(),
                status: FileStatus::Removed,
                kind: export_dir_kind(old).to_string(),
            });
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    // Re-export to a previous Blockia folder always shows the diff first if
    // anything would change; a fresh folder writes directly.
    let needs_confirm = if previous_generated.is_empty() {
        dir.exists() && dir_is_non_empty(dir)
    } else {
        changed > 0 || new_count > 0 || removed > 0
    };
    let summary_fa = if files.is_empty() {
        "پروژه هیچ فایلی برای export نداره.".to_string()
    } else if new_count == 0 && changed == 0 && removed == 0 {
        format!(
            "همهٔ {} فایل مثل قبل هستن؛ چیزی عوض نمی‌شه.",
            to_fa_digits(same)
        )
    } else {
        let mut parts = Vec::new();
        if new_count > 0 {
            parts.push(format!("{} فایل جدید", to_fa_digits(new_count)));
        }
        if changed > 0 {
            parts.push(format!("{} فایل عوض شد", to_fa_digits(changed)));
        }
        if removed > 0 {
            parts.push(format!("{} فایل حذف می‌شه", to_fa_digits(removed)));
        }
        if same > 0 {
            parts.push(format!("{} فایل بدون تغییر", to_fa_digits(same)));
        }
        format!("خلاصهٔ تغییرات: {}", parts.join("، "))
    };
    Ok(ExportPlan {
        dir: dir.to_path_buf(),
        files,
        changed,
        new: new_count,
        same,
        removed,
        needs_confirm,
        summary_fa,
        generated,
        previous_generated,
    })
}

pub fn preview(project: &ModProject, dir: &Path) -> Result<ExportPlan, ExportFailure> {
    plan_export(project, dir)
}

fn atomic_write(target: &Path, bytes: &[u8]) -> Result<(), ExportFailure> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| ExportFailure::new("ساختن پوشهٔ خروجی نشد.", format!("{parent:?}: {e}")))?;
    }
    let mut tmp_name = target
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    tmp_name.push(".blockia-tmp");
    let tmp = target.with_file_name(tmp_name);
    fs::write(&tmp, bytes)
        .map_err(|e| ExportFailure::new("نوشتن فایل خروجی نشد.", format!("{tmp:?}: {e}")))?;
    if let Err(e) = fs::rename(&tmp, target) {
        let _ = fs::remove_file(&tmp);
        return Err(ExportFailure::new(
            "نوشتن فایل خروجی نشد.",
            format!("{target:?}: {e}"),
        ));
    }
    Ok(())
}

/// Write the generated project. Never deletes files it did not generate
/// (tracked in the Blockia manifest); stale generated files are removed only
/// when a previous manifest listed them.
pub fn export_project(
    project: &ModProject,
    dir: &Path,
    confirm_overwrite: bool,
) -> Result<ExportAttempt, ExportFailure> {
    export_project_for(project, dir, confirm_overwrite, "fabric")
}

pub fn export_project_for(
    project: &ModProject,
    dir: &Path,
    confirm_overwrite: bool,
    loader: &str,
) -> Result<ExportAttempt, ExportFailure> {
    let plan = plan_export_for(project, dir, loader)?;
    if plan.needs_confirm && !confirm_overwrite {
        return Ok(ExportAttempt::NeedsConfirm(plan));
    }
    fs::create_dir_all(dir)
        .map_err(|e| ExportFailure::new("ساختن پوشهٔ خروجی نشد.", format!("{dir:?}: {e}")))?;
    let mut written = 0usize;
    for (path, bytes) in &plan.generated {
        let target = dir.join(path);
        let unchanged = fs::read(&target)
            .map(|existing| &existing == bytes)
            .unwrap_or(false);
        if !unchanged {
            atomic_write(&target, bytes)?;
            written += 1;
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let gradlew = dir.join("gradlew");
        if let Ok(meta) = fs::metadata(&gradlew) {
            let mut perms = meta.permissions();
            perms.set_mode(0o755);
            let _ = fs::set_permissions(&gradlew, perms);
        }
    }
    // Remove only files the previous Blockia manifest claimed to own.
    for path in &plan.previous_generated {
        if !plan.generated.contains_key(path) {
            let target = dir.join(path);
            if target.is_file() {
                let _ = fs::remove_file(target);
            }
        }
    }
    atomic_write(&dir.join(MANIFEST_NAME), &manifest_bytes(&plan.generated))?;
    Ok(ExportAttempt::Written(WrittenExport {
        plan,
        files_written: written,
    }))
}

pub fn plan_to_diff(plan: &ExportPlan) -> Vec<crate::api::ExportDiffItem> {
    plan.to_export_diff()
}

#[derive(Debug, Clone)]
pub struct BuildOutcome {
    pub ok: bool,
    pub message_fa: String,
    pub jar_path: Option<String>,
    pub log_tail: Vec<String>,
}

fn translate_progress(line: &str) -> Option<&'static str> {
    if line.contains("> Task :compileJava") {
        Some("در حال کامپایل کد جاوا…")
    } else if line.contains("> Task :compileClientJava") {
        Some("در حال کامپایل بخش کلاینت…")
    } else if line.contains("> Task :processResources") {
        Some("در حال آماده‌کردن فایل‌های داده و بافت‌ها…")
    } else if line.contains("> Task :jar") {
        Some("در حال بسته‌بندی فایل jar…")
    } else if line.contains("BUILD SUCCESSFUL") {
        Some("ساخت jar تموم شد.")
    } else if line.contains("BUILD FAILED") {
        Some("ساخت jar به مشکل خورد.")
    } else {
        None
    }
}

fn find_built_jar(dir: &Path, mod_id: &str) -> Option<PathBuf> {
    let libs = dir.join("build/libs");
    let mut jars: Vec<PathBuf> = fs::read_dir(libs)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.ends_with(".jar") && !name.ends_with("-sources.jar") && !name.ends_with("-dev.jar")
        })
        .collect();
    jars.sort();
    let found = jars
        .iter()
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with(&format!("{mod_id}-")))
                .unwrap_or(false)
        })
        .cloned();
    found.or_else(|| jars.first().cloned())
}

/// Run `./gradlew build` as a bounded subprocess; returns translated status
/// and the raw log tail for the export panel.
pub fn run_gradle_build(dir: &Path, mod_id: &str, timeout_secs: u64) -> BuildOutcome {
    let mut last: Option<BuildOutcome> = None;
    for attempt in 1..=3u64 {
        let outcome = run_gradle_build_once(dir, mod_id, timeout_secs);
        if outcome.ok {
            return outcome;
        }
        let rate_limited = outcome.log_tail.iter().any(|l| {
            l.contains("Received status code 429")
                || l.contains("Could not resolve")
                || l.contains("Could not GET")
        });
        if attempt == 3 || !rate_limited {
            return outcome;
        }
        last = Some(outcome);
        thread::sleep(Duration::from_secs(attempt * 15));
    }
    last.unwrap_or_else(|| BuildOutcome {
        ok: false,
        message_fa: "ساخت jar انجام نشد.".to_string(),
        jar_path: None,
        log_tail: Vec::new(),
    })
}

fn run_gradle_build_once(dir: &Path, mod_id: &str, timeout_secs: u64) -> BuildOutcome {
    let gradlew = if cfg!(windows) {
        dir.join("gradlew.bat")
    } else {
        dir.join("gradlew")
    };
    if !gradlew.is_file() {
        return BuildOutcome {
            ok: false,
            message_fa: "فایل gradlew توی پوشهٔ خروجی نیست؛ اول export کن.".to_string(),
            jar_path: None,
            log_tail: vec![format!("missing {}", gradlew.display())],
        };
    }
    let mut command = if cfg!(windows) {
        Command::new(&gradlew)
    } else {
        let mut c = Command::new(&gradlew);
        c.arg("build");
        c
    };
    #[cfg(windows)]
    {
        command.arg("build");
    }
    let child = command
        .arg("--no-daemon")
        .arg("--console=plain")
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            return BuildOutcome {
                ok: false,
                message_fa: "اجرای Gradle شروع نشد. مطمئن شو JDK 25 نصب و توی مسیر سیستمه."
                    .to_string(),
                jar_path: None,
                log_tail: vec![format!("spawn gradlew failed: {e}")],
            };
        }
    };
    let (tx, rx) = mpsc::channel::<String>();
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let tx_out = tx.clone();
    let out_thread = thread::spawn(move || {
        use std::io::{BufRead, BufReader};
        if let Some(stream) = stdout {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                let _ = tx_out.send(line);
            }
        }
    });
    let tx_err = tx.clone();
    let err_thread = thread::spawn(move || {
        use std::io::{BufRead, BufReader};
        if let Some(stream) = stderr {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                let _ = tx_err.send(line);
            }
        }
    });
    let started = Instant::now();
    let timeout = Duration::from_secs(timeout_secs);
    let mut timed_out = false;
    let mut log_tail: Vec<String> = Vec::new();
    let mut progress: Vec<String> = Vec::new();
    loop {
        while let Ok(line) = rx.try_recv() {
            if let Some(p) = translate_progress(&line) {
                if progress.last().map(|s| s.as_str()) != Some(p) {
                    progress.push(p.to_string());
                }
            }
            log_tail.push(line);
            if log_tail.len() > 120 {
                let drop = log_tail.len() - 120;
                log_tail.drain(0..drop);
            }
        }
        if let Ok(Some(_status)) = child.try_wait() {
            break;
        }
        if started.elapsed() > timeout {
            timed_out = true;
            let _ = child.kill();
            let _ = child.wait();
            break;
        }
        thread::sleep(Duration::from_millis(80));
    }
    let _ = out_thread.join();
    let _ = err_thread.join();
    while let Ok(line) = rx.try_recv() {
        log_tail.push(line);
        if log_tail.len() > 120 {
            let drop = log_tail.len() - 120;
            log_tail.drain(0..drop);
        }
    }
    let log_path = dir.join("build/blockia-build.log");
    if let Some(parent) = log_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&log_path, log_tail.join("\n") + "\n");
    let jar = if timed_out {
        None
    } else {
        find_built_jar(dir, mod_id)
    };
    if timed_out {
        return BuildOutcome {
            ok: false,
            message_fa: format!(
                "ساخت jar بیشتر از {} ثانیه طول کشید و متوقف شد. لاگ رو نگاه کن.",
                to_fa_digits(timeout_secs)
            ),
            jar_path: None,
            log_tail,
        };
    }
    match jar {
        Some(jar) => BuildOutcome {
            ok: true,
            message_fa: format!(
                "jar ساخته شد: {}",
                jar.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("mod.jar")
            ),
            jar_path: Some(jar.display().to_string()),
            log_tail,
        },
        None => BuildOutcome {
            ok: false,
            message_fa: "Gradle تموم شد ولی فایل jar پیدا نشد. لاگ رو نگاه کن.".to_string(),
            jar_path: None,
            log_tail,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::slice_project;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("blockia-export-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn export_writes_deterministic_project_and_manifest() {
        let project = slice_project();
        let dir = temp_dir("write");
        let attempt = export_project(&project, &dir, false).unwrap();
        let ExportAttempt::Written(written) = attempt else {
            panic!("fresh folder should write directly");
        };
        assert_eq!(written.files_written, 27);
        let jar_expected = crate::codegen::project_files(&project).unwrap();
        for (path, bytes) in &jar_expected {
            assert_eq!(&fs::read(dir.join(path)).unwrap(), bytes, "{path}");
        }
        assert!(dir.join(MANIFEST_NAME).is_file());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn reexport_preview_shows_diff_and_requires_confirmation() {
        let mut project = slice_project();
        let dir = temp_dir("reexport");
        assert!(matches!(
            export_project(&project, &dir, false).unwrap(),
            ExportAttempt::Written(_)
        ));
        // Same project -> no changes, no confirm needed.
        let plan = preview(&project, &dir).unwrap();
        assert_eq!(plan.changed, 0);
        assert_eq!(plan.new, 0);
        assert_eq!(plan.removed, 0);
        assert!(!plan.needs_confirm);
        assert!(plan.summary_fa.contains("مثل قبل"));
        assert!(matches!(
            export_project(&project, &dir, false).unwrap(),
            ExportAttempt::Written(_)
        ));
        // Change item name -> one or more files changed, confirm required.
        let item_uuid = crate::fixture::fixed_item_uuid();
        project.nodes.insert(
            item_uuid.clone(),
            match project.nodes.get(&item_uuid).unwrap().clone() {
                crate::ir::Node::Item(mut item) => {
                    item.name_en = "Ember Shard Prime".to_string();
                    crate::ir::Node::Item(item)
                }
                other => other,
            },
        );
        let plan = preview(&project, &dir).unwrap();
        assert!(plan.changed >= 1, "lang file should change");
        assert!(plan.needs_confirm);
        let attempt = export_project(&project, &dir, false).unwrap();
        assert!(matches!(attempt, ExportAttempt::NeedsConfirm(_)));
        // Confirm applies changes and updates manifest.
        assert!(matches!(
            export_project(&project, &dir, true).unwrap(),
            ExportAttempt::Written(_)
        ));
        let lang =
            fs::read_to_string(dir.join("src/main/resources/assets/firecraft/lang/en_us.json"))
                .unwrap();
        assert!(lang.contains("Ember Shard Prime"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unowned_files_are_never_deleted_on_reexport() {
        let project = slice_project();
        let dir = temp_dir("keep-user");
        let _ = export_project(&project, &dir, false).unwrap();
        let user_file = dir.join("custom/MyThing.java");
        fs::create_dir_all(user_file.parent().unwrap()).unwrap();
        fs::write(&user_file, "// user code\n").unwrap();
        let _ = export_project(&project, &dir, true).unwrap();
        assert!(user_file.is_file());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_refuses_project_with_validation_errors() {
        let mut project = slice_project();
        let item_uuid = crate::fixture::fixed_item_uuid();
        if let Some(crate::ir::Node::Item(item)) = project.nodes.get_mut(&item_uuid) {
            item.max_stack = 0;
        }
        let dir = temp_dir("invalid");
        let err = plan_export(&project, &dir).unwrap_err();
        assert!(err.message_fa.contains("ایراد"));
        assert!(err.message_fa.contains("export نمی‌شه"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn fa_digits_are_persian() {
        assert_eq!(to_fa_digits(27), "۲۷");
    }
}
