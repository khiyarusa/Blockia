//! Stage 55: crash/log analyzer. Classifies common Fabric/Minecraft failures
//! in Persian, maps safe fixes to IR nodes via validation fixes (undoable on
//! the Command Bus), and builds a sanitized problem-report bundle preview.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::ModProject;
use crate::validate::{Severity, ValidationFix};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct CrashDiagnosis {
    pub id: String,
    pub title_fa: String,
    pub explanation_fa: String,
    pub severity: Severity,
    pub guidance_fa: Vec<String>,
    pub matched_node_uuid: Option<String>,
    pub matched_node_label_fa: Option<String>,
    pub safe_fix: Option<ValidationFix>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct CrashAnalysis {
    pub file_name: String,
    pub kind: String,
    pub size_bytes: usize,
    pub summary_fa: String,
    pub causes: Vec<CrashDiagnosis>,
    pub sanitized_excerpt: Vec<String>,
    pub bundle_preview: String,
    pub redaction_count: usize,
    pub path_redaction_count: usize,
    pub safe_fix_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CrashAnalyzeRequest {
    pub file_name: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CrashResponse {
    pub ok: bool,
    pub message_fa: String,
    pub analysis: Option<CrashAnalysis>,
    pub snapshot: crate::api::Snapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CrashBundleExportRequest {
    pub dir: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CrashBundleExportResponse {
    pub ok: bool,
    pub message_fa: String,
    pub path: Option<String>,
    pub snapshot: crate::api::Snapshot,
}

fn contains_any(text: &str, words: &[&str]) -> bool {
    let lower = text.to_lowercase();
    words.iter().any(|w| lower.contains(w))
}

fn sanitize_line(line: &str) -> (String, bool, bool) {
    let mut redacted = false;
    let mut path_redacted = false;
    let mut out = line.to_string();
    let lower = out.to_lowercase();
    if lower.contains("api_key")
        || lower.contains("apikey")
        || lower.contains("token=")
        || lower.contains("bearer ")
        || lower.contains("sk-")
        || lower.contains("ghp_")
        || lower.contains("password")
        || lower.contains("secret")
    {
        // Redact the whole credential-bearing line value rather than risking
        // leaking partial tokens.
        out = match out.find(['=', ':']) {
            Some(idx) => {
                let prefix = out[..idx].trim();
                if prefix.is_empty() || prefix.len() > 48 || prefix.chars().any(char::is_whitespace)
                {
                    "<REDACTED>".to_string()
                } else {
                    format!("{prefix}=<REDACTED>")
                }
            }
            None => "<REDACTED>".to_string(),
        };
        redacted = true;
    }
    for marker in ["/home/", "/Users/", "C:\\Users\\", "/root/"] {
        if out.contains(marker) {
            out = out
                .split_whitespace()
                .map(|word| {
                    if word.contains(marker) || word.contains(".minecraft/logs") {
                        "<PATH>"
                    } else {
                        word
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
            path_redacted = true;
        }
    }
    (out, redacted, path_redacted)
}

fn sanitize_excerpt(content: &str) -> (Vec<String>, usize, usize) {
    let mut lines = Vec::new();
    let mut redactions = 0usize;
    let mut paths = 0usize;
    for line in content.lines().take(120) {
        let trimmed = line.trim_end();
        if trimmed.trim().is_empty() {
            continue;
        }
        let (clean, r, p) = sanitize_line(trimmed);
        if r {
            redactions += 1;
        }
        if p {
            paths += 1;
        }
        lines.push(clean);
        if lines.len() >= 80 {
            break;
        }
    }
    (lines, redactions, paths)
}

fn diagnosis(
    id: &str,
    title_fa: &str,
    explanation_fa: String,
    guidance_fa: Vec<&str>,
) -> CrashDiagnosis {
    CrashDiagnosis {
        id: id.to_string(),
        title_fa: title_fa.to_string(),
        explanation_fa,
        severity: Severity::Error,
        guidance_fa: guidance_fa.into_iter().map(str::to_string).collect(),
        matched_node_uuid: None,
        matched_node_label_fa: None,
        safe_fix: None,
    }
}

pub fn analyze(project: &ModProject, file_name: &str, content: &str) -> CrashAnalysis {
    let lower = content.to_lowercase();
    let mut causes = Vec::new();
    if contains_any(
        &lower,
        &[
            "requires mod",
            "which is missing",
            "missing dependency",
            "mod resolutionexception",
        ],
    ) {
        causes.push(diagnosis(
            "crash.missing_dependency",
            "وابستگی مود کمه یا نسخه‌اش جور نیست",
            "مود یا Fabric API که مودت بهش نیاز داره توی پوشهٔ مودها نیست، یا نسخه‌اش با این نسخهٔ بازی نمی‌خونه. معمولاً Fabric Loader دقیقاً اسم مود یا نسخهٔ لازم رو توی همین خطا نوشته."
                .to_string(),
            vec![
                "نسخهٔ درست Fabric API یا مود وابسته رو از منبع رسمی بردار و توی پوشهٔ mods بذار.",
                "چک کن نسخهٔ مود و Fabric API با Minecraft 26.4.1 یکی باشه.",
                "بعد از درست‌کردن، دوباره تست سرور واقعی بلاکیا رو اجرا کن.",
            ],
        ));
    }
    if contains_any(
        &lower,
        &[
            "unsupportedclassversionerror",
            "class file version",
            "requires java 25",
        ],
    ) {
        causes.push(diagnosis(
            "crash.java_version",
            "نسخهٔ جاوا برای اجرای مود قدیمیه",
            "این مود برای Minecraft 26.4.1 با Java 25 ساخته شده، ولی سرور یا بازی با نسخهٔ قدیمی‌تر جاوا اجرا می‌شه. خطای class file version یعنی فایل کلاس جدیدتر از Runtime فعلیه."
                .to_string(),
            vec![
                "Java 25 نصب کن و سرور یا لانچر رو با همون اجرا کن.",
                "توی بلاکیا صفحهٔ خروجی، JDK 25 رو انتخاب کن و jar رو دوباره بساز.",
                "اگه از سرور آماده استفاده می‌کنی، فایل run.sh/run.bat رو با JAVA_HOME جاوا ۲۵ اجرا کن.",
            ],
        ));
    }
    if contains_any(
        &lower,
        &[
            "outofmemoryerror",
            "java heap space",
            "gc overhead limit exceeded",
        ],
    ) {
        causes.push(diagnosis(
            "crash.out_of_memory",
            "حافظهٔ جاوا تموم شد",
            "بازی یا سرور موقع اجرا به سقف حافظهٔ اختصاص‌داده‌شده خورد. این معمولاً با بافت‌های خیلی بزرگ، موجود یا ماشین زیاد، یا مقدار -Xmx کم پیش می‌آد."
                .to_string(),
            vec![
                "حافظهٔ سرور/بازی رو کمی بیشتر کن (مثلاً -Xmx2G) و دوباره تست کن.",
                "توی بلاکیا صفحهٔ «کارایی و لینت» رو باز کن و بافت‌های ۱۲۸×۱۲۸ یا جدول‌های لوت شلوغ رو سبک‌تر کن.",
                "همهٔ مودهای غیرضروری رو موقتاً بردار تا ببینی مشکل از کدوم موده.",
            ],
        ));
    }
    if contains_any(
        &lower,
        &[
            "missing texture",
            "unable to load model",
            "missingno",
            "missing asset",
            "failed to load texture",
        ],
    ) {
        causes.push(diagnosis(
            "crash.missing_asset",
            "بافت یا فایل مدل پیدا نشد",
            "مود یا ریسورس‌پک داره به یه بافت/مدل اشاره می‌کنه که توی jar نیست یا اسمش عوض شده. این خطا توی بازی معمولاً به‌شکل بافت بنفش‌وسفید دیده می‌شه."
                .to_string(),
            vec![
                "از صفحهٔ «شیءها» اون بلوک یا آیتم رو باز کن و بافتش رو دوباره انتخاب کن.",
                "توی صفحهٔ خروجی یه بار jar رو از نو بساز تا فایل‌های assets دوباره نوشته بشن.",
                "اگه بافت رو دستی عوض کردی، اسم فایل و مسیرش رو با شناسهٔ مود یکی کن.",
            ],
        ));
    }
    if contains_any(
        &lower,
        &[
            "mixin",
            "mixinextras",
            "invalid injection",
            "failed to apply mixin",
        ],
    ) {
        causes.push(diagnosis(
            "crash.mixin_incompatible",
            "میکسین یا مود با نسخهٔ بازی نمی‌سازه",
            "یکی از مودها با روش تزریق میکسین به کلاس‌های Minecraft دست زده و با نسخهٔ 26.4.1 یا مود دیگه‌ای تداخل کرده. این معمولاً تقصیر ترکیب مودهاست نه خود بلاکیا."
                .to_string(),
            vec![
                "مودهای غیرضروری رو موقتاً بردار و یکی‌یکی اضافه کن تا مود مشکل‌دار پیدا بشه.",
                "نسخهٔ همهٔ مودها رو با Minecraft 26.4.1 هماهنگ کن.",
                "اگه از جاوا مستقیم داخل مودت استفاده کردی، توی صفحهٔ «جاوا» هشدارها رو چک کن.",
            ],
        ));
    }
    if contains_any(
        &lower,
        &[
            "exception in mod initializer",
            "error loading mod",
            "fabricloaderimpl.load",
            "oninitialize",
        ],
    ) {
        causes.push(diagnosis(
            "crash.mod_init_exception",
            "مود موقع راه‌اندازی خطا داد",
            "کد مود وقتی بازی می‌خواست مود رو لود کنه Exception پرت کرده. اگه توی خطا اسم یه فایل جاوا مستقیم یا یه شناسهٔ شیء باشه، همون‌جا دنبال مشکل بگرد."
                .to_string(),
            vec![
                "چند خط اول Caused by رو بخون؛ آخرین خط معمولاً دقیق‌ترین جای خطاست.",
                "اگه فایل جاوا مستقیم داری، توی صفحهٔ «جاوا» خطاهایش رو ببین و درستش کن.",
                "بعد از اصلاح دوباره تست سرور واقعی رو بگیر.",
            ],
        ));
    }
    if contains_any(
        &lower,
        &[
            "unknown mapcolor",
            "failed to validate block",
            "invalid block",
            "failed to load block",
        ],
    ) {
        causes.push(diagnosis(
            "crash.block_data",
            "داده‌های یه بلوک درست نیست",
            "سرور موقع لود بلوک به یه مقدار نامعتبر برخورد کرده (مثلاً رنگ نقشه یا ویژگی‌های بلوک). بلاکیا می‌تونه مقدارهای شناخته‌شده رو با یه پیشنهاد امن و قابل برگشت درست کنه."
                .to_string(),
            vec![
                "اگه شیء مربوطه توی پروژه هست، پیشنهاد رفع امن رو بزن؛ با Ctrl+Z برمی‌گرده.",
                "اگه مقدار رو دستی عوض کردی، از صفحهٔ همون شیء مقدار معتبر انتخاب کن.",
                "بعد از رفع، تست سرور واقعی رو تکرار کن.",
            ],
        ));
    }
    if contains_any(
        &lower,
        &[
            "failed to parse json",
            "jsonsyntaxexception",
            "malformed json",
            "invalid json",
        ],
    ) {
        causes.push(diagnosis(
            "crash.data_schema",
            "یکی از فایل‌های JSON خراب یا ناسازگاره",
            "سرور نتونسته یه فایل data یا asset رو بخونه. معمولاً کاما یا آکولاد اضافه/کم یا فیلد ناشناخته برای نسخهٔ 26.4.1 باعثش می‌شه."
                .to_string(),
            vec![
                "توی خطا اسم فایل JSON نوشته شده؛ توی صفحهٔ همون بخش (رسپی، لوت، بایوم و…) بررسی‌اش کن.",
                "از خروجی تازه استفاده کن؛ بلاکیا فایل‌های data رو با اسکیمای 26.4.1 دوباره می‌سازه.",
                "اگه فایل رو دستی تغییر دادی، برگردونش به آخرین نسخهٔ سالم.",
            ],
        ));
    }

    // Map referenced project objects to safe validation fixes (only commands
    // through the shared Command Bus, never deleting user content).
    let report = crate::validate::validate_project(project);
    let mut matched_nodes: Vec<&crate::ir::Node> = project.nodes.values().collect();
    matched_nodes.sort_by(|a, b| a.registry_id().cmp(b.registry_id()));
    for node in matched_nodes {
        let id = node.registry_id();
        if id.is_empty() || !lower.contains(&id.to_lowercase()) {
            continue;
        }
        let name_fa = match node {
            crate::ir::Node::Block(b) => b.name_fa.clone(),
            crate::ir::Node::Item(i) => i.name_fa.clone(),
            crate::ir::Node::Mob(m) => m.name_fa.clone(),
            crate::ir::Node::Machine(m) => m.name_fa.clone(),
            crate::ir::Node::LootTable(l) => l.name_fa.clone(),
            crate::ir::Node::Texture(t) => t.id.clone(),
            _ => node.kind_fa().to_string(),
        };
        for issue in report
            .errors
            .iter()
            .chain(report.warnings.iter())
            .filter(|i| i.node_uuid.as_deref() == Some(node.uuid()) && i.fix.is_some())
        {
            let fix = issue.fix.clone().unwrap();
            causes.push(CrashDiagnosis {
                id: format!("crash.safe_fix_{}", issue.code),
                title_fa: format!("رفع امن برای {} «{}»", node.kind_fa(), name_fa),
                explanation_fa: issue.message_fa.clone(),
                severity: Severity::Warning,
                guidance_fa: vec![
                    format!(
                        "این پیشنهاد ({}) فقط مقدار مشکل‌دار رو عوض می‌کنه و از مسیر Command Bus قابل برگشته.",
                        fix.label_fa
                    ),
                    "بعدش دوباره تست سرور واقعی بگیر تا مطمئن شی خطای کرش تکرار نمی‌شه.".to_string(),
                ],
                matched_node_uuid: Some(node.uuid().to_string()),
                matched_node_label_fa: Some(format!("{} «{}» ({})", node.kind_fa(), name_fa, id)),
                safe_fix: Some(fix),
            });
        }
    }
    if causes.is_empty() {
        causes.push(CrashDiagnosis {
            id: "crash.unknown".to_string(),
            title_fa: "این خطا هنوز شناخته‌شده نیست".to_string(),
            explanation_fa: "بلاکیا الگوی آشنایی توی این لاگ پیدا نکرد. این یعنی یا خطا مال چیز تازه‌ایه یا لاگ کامل نیست. می‌تونی چند خط آخر رو از پنل کپی کنی یا گزارش مشکل رو با مسیرها و توکن‌های پاک‌شده ذخیره کنی و بفرستی."
                .to_string(),
            severity: Severity::Warning,
            guidance_fa: vec![
                "کل فایل crash-report یا latest.log رو بررسی کن؛ معمولاً خطای اصلی نزدیک کلمات Caused by هست.".to_string(),
                "مسیرهای شخصی و توکن‌ها رو قبل از فرستادن حتماً پاک کن؛ گزارش بلاکیا خودش این کار رو انجام می‌ده.".to_string(),
            ],
            matched_node_uuid: None,
            matched_node_label_fa: None,
            safe_fix: None,
        });
    }
    let (excerpt, redactions, paths) = sanitize_excerpt(content);
    let safe_fix_count = causes.iter().filter(|c| c.safe_fix.is_some()).count();
    let kind = if file_name.to_lowercase().contains("crash") {
        "crash_report"
    } else if file_name.to_lowercase().contains("latest.log")
        || file_name.to_lowercase().ends_with(".log")
    {
        "log"
    } else {
        "unknown"
    }
    .to_string();
    let (display_file_name, name_redacted, name_path) = sanitize_line(file_name);
    let (display_file_name, redactions, paths) = if name_redacted || name_path {
        (
            display_file_name,
            redactions + usize::from(name_redacted),
            paths + usize::from(name_path),
        )
    } else {
        (display_file_name, redactions, paths)
    };
    let title_list: Vec<String> = causes
        .iter()
        .map(|c| format!("- {}: {}", c.title_fa, c.explanation_fa))
        .collect();
    let mut bundle = String::new();
    bundle.push_str("# Blockia problem report / گزارش مشکل\n\n");
    bundle.push_str(&format!(
        "Mod: {} {}\n",
        project.meta.mod_id, project.meta.version
    ));
    bundle.push_str(&format!(
        "Target: Minecraft {} / Fabric {}\n",
        crate::TARGET_MINECRAFT,
        crate::TARGET_LOADER
    ));
    bundle.push_str(&format!(
        "Input: {} ({} bytes)\n",
        display_file_name,
        content.len()
    ));
    bundle.push_str("Secrets and absolute paths were redacted automatically.\n\n");
    bundle.push_str("## Diagnoses\n");
    for line in &title_list {
        bundle.push_str(line);
        bundle.push('\n');
    }
    bundle.push_str("\n## Sanitized log excerpt\n");
    for line in &excerpt {
        bundle.push_str(line);
        bundle.push('\n');
    }
    let summary_fa = format!(
        "{} دلیل برای این لاگ پیدا شد؛ {} پیشنهاد امن قابل برگشت هست و توی گزارش مشکل {} خط حساس/مسیر پاک شد.",
        causes.len(),
        safe_fix_count,
        redactions + paths
    );
    CrashAnalysis {
        file_name: display_file_name,
        kind,
        size_bytes: content.len(),
        summary_fa,
        causes,
        sanitized_excerpt: excerpt,
        bundle_preview: bundle,
        redaction_count: redactions,
        path_redaction_count: paths,
        safe_fix_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> &'static str {
        match name {
            "missing_dependency" => include_str!("../../../fixtures/crash/missing_dependency.log"),
            "java_version" => include_str!("../../../fixtures/crash/java_version.log"),
            "out_of_memory" => include_str!("../../../fixtures/crash/out_of_memory.log"),
            "mod_init" => include_str!("../../../fixtures/crash/mod_init.log"),
            "map_color" => include_str!("../../../fixtures/crash/map_color.log"),
            "missing_asset" => include_str!("../../../fixtures/crash/missing_asset.log"),
            _ => "",
        }
    }

    #[test]
    fn golden_crash_logs_are_classified_correctly() {
        let project = crate::fixture::crash_project();
        for (name, expected) in [
            ("missing_dependency", "crash.missing_dependency"),
            ("java_version", "crash.java_version"),
            ("out_of_memory", "crash.out_of_memory"),
            ("mod_init", "crash.mod_init_exception"),
            ("map_color", "crash.block_data"),
            ("missing_asset", "crash.missing_asset"),
        ] {
            let analysis = analyze(&project, &format!("{name}.log"), fixture(name));
            assert!(
                analysis.causes.iter().any(|c| c.id == expected),
                "{name}: missing {expected}, got {:?}",
                analysis.causes.iter().map(|c| &c.id).collect::<Vec<_>>()
            );
            assert!(!analysis.summary_fa.trim().is_empty());
            assert!(
                !analysis
                    .bundle_preview
                    .contains("sk-secret-1234567890abcdef")
            );
        }
        let unknown = analyze(&project, "latest.log", "something odd happened here");
        assert!(unknown.causes.iter().any(|c| c.id == "crash.unknown"));
    }

    #[test]
    fn only_safe_fix_is_offered_for_map_color_and_undo_restores() {
        let project = crate::fixture::crash_project();
        for name in [
            "missing_dependency",
            "java_version",
            "out_of_memory",
            "missing_asset",
        ] {
            let analysis = analyze(&project, &format!("{name}.log"), fixture(name));
            assert_eq!(analysis.safe_fix_count, 0, "{name}");
            assert!(analysis.causes.iter().all(|c| c.safe_fix.is_none()));
        }
        let analysis = analyze(&project, "map_color.log", fixture("map_color"));
        assert!(analysis.safe_fix_count >= 1);
        let fix = analysis
            .causes
            .iter()
            .find_map(|c| c.safe_fix.clone())
            .expect("safe fix");
        assert!(fix.commands.iter().all(|cmd| matches!(
            cmd,
            crate::command::Command::SetBlockField { .. }
                | crate::command::Command::SetItemField { .. }
        )));
        assert!(analysis.bundle_preview.contains("<REDACTED>"));
        assert!(analysis.bundle_preview.contains("<PATH>"));
        assert!(!analysis.bundle_preview.contains("/home/amin"));
        assert!(!analysis.bundle_preview.contains("sk-secret"));
        assert!(!analysis.bundle_preview.contains("ghp_"));
        let named = analyze(
            &project,
            "/home/amin/ghp_secret_token_latest.log",
            fixture("map_color"),
        );
        assert!(!named.bundle_preview.contains("/home/amin"));
        assert!(!named.bundle_preview.contains("ghp_secret"));
        assert!(!named.file_name.contains("/home/amin"));
        let mut bus = crate::bus::CommandBus::new(project);
        bus.apply_transaction(
            fix.commands,
            crate::command::Actor::User,
            crate::bus::TransactionLabels::default(),
        )
        .unwrap();
        let block = bus.project().block_by_id("firecraft:ember_block").unwrap();
        assert_eq!(block.map_color, "stone");
        bus.undo().unwrap();
        let block = bus.project().block_by_id("firecraft:ember_block").unwrap();
        assert_eq!(block.map_color, "weirdcolor");
    }
}
