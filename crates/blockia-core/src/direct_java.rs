//! Stage 39 direct Java editor: custom/ package boundary, deterministic Java
//! diagnostics mapped to lines with Persian summaries, and preview metadata.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::{DirectJavaNode, ModProject};

pub const BOUNDARY_MARKER: &str = "// BLOCKIA-CUSTOM";

fn valid_class_name(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some(c) if c.is_ascii_uppercase() => {}
        _ => return false,
    }
    value.len() <= 64 && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn valid_package_segment(seg: &str) -> bool {
    let mut chars = seg.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return false,
    }
    !seg.is_empty()
        && seg.len() <= 32
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn valid_package_name(value: &str) -> bool {
    !value.is_empty() && value.len() <= 96 && value.split('.').all(valid_package_segment)
}

pub fn full_package(project: &ModProject, node: &DirectJavaNode) -> String {
    format!(
        "{}.{}",
        crate::codegen::java_package(&project.meta.mod_id),
        node.package_name.trim()
    )
}

pub fn export_path(project: &ModProject, node: &DirectJavaNode) -> String {
    format!(
        "src/main/java/{}/{}.java",
        full_package(project, node).replace('.', "/"),
        node.class_name
    )
}

pub fn default_source(project: &ModProject, class_name: &str, package_name: &str) -> String {
    let pkg = format!(
        "{}.{}",
        crate::codegen::java_package(&project.meta.mod_id),
        package_name
    );
    format!(
        "{BOUNDARY_MARKER}: user code — Blockia never overwrites this file.\npackage {pkg};\n\npublic final class {class_name} {{\n\tprivate {class_name}() {{}}\n\n\tpublic static String describe() {{\n\t\treturn \"{class_name}\";\n\t}}\n}}\n"
    )
}

pub fn default_direct_java(
    project: &ModProject,
    uuid: String,
    class_name: String,
    package_name: String,
    source: Option<String>,
) -> DirectJavaNode {
    let source =
        source.unwrap_or_else(|| default_source(project, class_name.trim(), package_name.trim()));
    DirectJavaNode {
        uuid,
        class_name: class_name.trim().to_string(),
        package_name: package_name.trim().to_string(),
        source,
        boundary_marker: BOUNDARY_MARKER.to_string(),
    }
}

pub fn find_class<'a>(
    project: &'a ModProject,
    package_name: &str,
    class_name: &str,
) -> Option<&'a DirectJavaNode> {
    project
        .direct_javas()
        .into_iter()
        .find(|f| f.package_name == package_name && f.class_name == class_name)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct JavaDiagnostic {
    pub line: u32,
    pub column: u32,
    pub severity: String,
    pub code: String,
    pub message_fa: String,
    pub technical: String,
}

/// Deterministic lightweight Java diagnostic pass (comments/strings aware)
/// used for editor line markers and write gating without spawning a compiler.
pub fn diagnose_java(source: &str) -> Vec<JavaDiagnostic> {
    let mut out: Vec<JavaDiagnostic> = Vec::new();
    let mut brace_stack: Vec<(u32, u32)> = Vec::new();
    let mut paren_stack: Vec<(u32, u32)> = Vec::new();
    let mut in_block_comment = false;
    let mut saw_package = false;
    let lines: Vec<&str> = source.lines().collect();

    for (idx, raw_line) in lines.iter().enumerate() {
        let line_no = (idx + 1) as u32;
        let trimmed = raw_line.trim();
        if !saw_package
            && !trimmed.is_empty()
            && !trimmed.starts_with("//")
            && !trimmed.starts_with("/*")
        {
            if trimmed.starts_with("package ") {
                saw_package = true;
            } else {
                out.push(JavaDiagnostic {
                    line: line_no,
                    column: 1,
                    severity: "error".to_string(),
                    code: "java.missing_package".to_string(),
                    message_fa:
                        "فایل جاوا باید با خط package شروع بشه تا کلاس توی پوشهٔ درست قرار بگیره."
                            .to_string(),
                    technical: "missing package declaration".to_string(),
                });
                saw_package = true;
            }
        }
        let chars: Vec<char> = raw_line.chars().collect();
        let mut i = 0usize;
        let mut in_string = false;
        let mut quote_char = '"';
        while i < chars.len() {
            let c = chars[i];
            let next = chars.get(i + 1).copied().unwrap_or('\0');
            if in_block_comment {
                if c == '*' && next == '/' {
                    in_block_comment = false;
                    i += 2;
                    continue;
                }
                i += 1;
                continue;
            }
            if in_string {
                if c == '\\' {
                    i += 2;
                    continue;
                }
                if c == quote_char {
                    in_string = false;
                }
                i += 1;
                continue;
            }
            if c == '/' && next == '/' {
                break;
            }
            if c == '/' && next == '*' {
                in_block_comment = true;
                i += 2;
                continue;
            }
            if c == '"' || c == '\'' {
                in_string = true;
                quote_char = c;
                i += 1;
                continue;
            }
            match c {
                '{' => brace_stack.push((line_no, (i + 1) as u32)),
                '}' => {
                    if brace_stack.pop().is_none() {
                        out.push(JavaDiagnostic {
                            line: line_no,
                            column: (i + 1) as u32,
                            severity: "error".to_string(),
                            code: "java.unmatched_brace".to_string(),
                            message_fa:
                                "این آکولاد بسته «}» جفت آکولاد باز نداره؛ احتمالاً یکی اضافه گذاشتی."
                                    .to_string(),
                            technical: "unmatched closing brace".to_string(),
                        });
                    }
                }
                '(' => paren_stack.push((line_no, (i + 1) as u32)),
                ')' => {
                    if paren_stack.pop().is_none() {
                        out.push(JavaDiagnostic {
                            line: line_no,
                            column: (i + 1) as u32,
                            severity: "error".to_string(),
                            code: "java.unmatched_paren".to_string(),
                            message_fa: "این پرانتز بسته «)» جفت پرانتز باز نداره.".to_string(),
                            technical: "unmatched closing paren".to_string(),
                        });
                    }
                }
                _ => {}
            }
            i += 1;
        }
        if in_string {
            out.push(JavaDiagnostic {
                line: line_no,
                column: chars.len().max(1) as u32,
                severity: "error".to_string(),
                code: "java.unclosed_string".to_string(),
                message_fa: "گیومهٔ این خط بسته نشده؛ رشته رو با \" تموم کن.".to_string(),
                technical: "unclosed string literal".to_string(),
            });
        }
        let code_part = strip_line_comment(raw_line).trim().to_string();
        if !code_part.is_empty()
            && !code_part.ends_with(';')
            && !code_part.ends_with('{')
            && !code_part.ends_with('}')
            && !code_part.ends_with(',')
            && !code_part.ends_with('(')
            && !code_part.ends_with(':')
            && !code_part.starts_with('@')
            && !code_part.starts_with("package ")
            && !code_part.starts_with("import ")
            && !code_part.starts_with("//")
            && !code_part.starts_with('*')
            && !code_part.ends_with(')')
            && (code_part.contains('=')
                || code_part.starts_with("return ")
                || code_part.matches(' ').count() >= 1
                    && !code_part.contains("class ")
                    && !code_part.contains("interface ")
                    && !code_part.contains("enum ")
                    && !code_part.contains("throws "))
        {
            out.push(JavaDiagnostic {
                line: line_no,
                column: code_part.chars().count().max(1) as u32,
                severity: "error".to_string(),
                code: "java.missing_semicolon".to_string(),
                message_fa: format!("خط {line_no}: آخر این خط نقطه‌ویرگول (;) نداره."),
                technical: "statement line does not end with semicolon".to_string(),
            });
        }
    }
    if in_block_comment {
        out.push(JavaDiagnostic {
            line: lines.len().max(1) as u32,
            column: 1,
            severity: "error".to_string(),
            code: "java.unclosed_comment".to_string(),
            message_fa: "کامنت /* بسته نشده؛ آخرش */ بذار.".to_string(),
            technical: "unclosed block comment".to_string(),
        });
    }
    if let Some((line, col)) = brace_stack.last().copied() {
        out.push(JavaDiagnostic {
            line,
            column: col,
            severity: "error".to_string(),
            code: "java.unclosed_brace".to_string(),
            message_fa: format!("خط {line}: این آکولاد باز «{{» بسته نشده."),
            technical: "unclosed brace".to_string(),
        });
    }
    if let Some((line, col)) = paren_stack.last().copied() {
        out.push(JavaDiagnostic {
            line,
            column: col,
            severity: "error".to_string(),
            code: "java.unclosed_paren".to_string(),
            message_fa: format!("خط {line}: این پرانتز باز «(» بسته نشده."),
            technical: "unclosed paren".to_string(),
        });
    }
    out.sort_by_key(|d| (d.line, d.column));
    out
}

fn strip_line_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_str = false;
    let mut quote = b'"';
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == quote {
                in_str = false;
            }
        } else if b == b'"' || b == b'\'' {
            in_str = true;
            quote = b;
        } else if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
            return &line[..i];
        }
        i += 1;
    }
    line
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectJavaIssue {
    pub severity: &'static str,
    pub code: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
}

fn jissue(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> DirectJavaIssue {
    DirectJavaIssue {
        severity: "error",
        code,
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
    }
}

pub fn direct_java_issues(project: &ModProject, node: &DirectJavaNode) -> Vec<DirectJavaIssue> {
    let mut out = Vec::new();
    if !valid_class_name(node.class_name.trim()) {
        out.push(jissue(
            "direct_java.bad_class_name",
            "className",
            "اسم کلاس باید با حرف بزرگ انگلیسی شروع بشه و فقط حرف انگلیسی، عدد و _ داشته باشه (مثل EmberHelper).",
            format!("invalid Java class name {:?}", node.class_name),
        ));
    }
    if !valid_package_name(node.package_name.trim()) {
        out.push(jissue(
            "direct_java.bad_package",
            "packageName",
            "اسم پکیج فقط حرف کوچیک انگلیسی، عدد، _ و نقطه می‌گیره؛ مثل custom یا helpers.ember.",
            format!("invalid Java package {:?}", node.package_name),
        ));
    }
    if project.direct_javas().into_iter().any(|other| {
        other.uuid != node.uuid
            && other.package_name.trim() == node.package_name.trim()
            && other.class_name.trim() == node.class_name.trim()
    }) {
        out.push(jissue(
            "direct_java.class_conflict",
            "className",
            format!(
                "کلاس «{}» توی پوشهٔ {} از قبل هست؛ یه اسم دیگه انتخاب کن.",
                node.class_name.trim(),
                node.package_name.trim()
            ),
            format!("duplicate direct Java class {}", node.class_name),
        ));
    }
    let marker = node.boundary_marker.trim();
    if marker.is_empty() || !node.source.contains(marker) {
        out.push(jissue(
            "direct_java.missing_boundary",
            "source",
            "نشان مرز فایل‌های دست‌ساز (// BLOCKIA-CUSTOM) توی کد نیست؛ این خط رو نگه دار تا کدساز هیچ‌وقت فایلت رو دست نزنه.",
            "boundary marker missing from direct Java source",
        ));
    }
    if node.source.len() > 64 * 1024 {
        out.push(jissue(
            "direct_java.too_large",
            "source",
            "حجم فایل جاوا بیشتر از ۶۴ کیلوبایته؛ کد رو کوتاه‌تر یا به چند کلاس تقسیم کن.",
            "direct Java source larger than 64 KiB",
        ));
    }
    if node.source.contains("net.minecraft.client.")
        || node.source.contains("net.minecraft.client")
        || node.source.contains("EnvType.CLIENT")
    {
        out.push(jissue(
            "direct_java.client_import",
            "source",
            "این فایل توی بخش مشترک سرور و بازیکن کامپایل می‌شه؛ کلاس‌های net.minecraft.client اینجا باعث کرش سرور می‌شن.",
            "client-only import in common direct Java source",
        ));
    }
    let expected_pkg = full_package(project, node);
    if !node
        .source
        .lines()
        .any(|l| l.trim() == format!("package {expected_pkg};"))
    {
        out.push(jissue(
            "direct_java.package_mismatch",
            "source",
            format!("خط package باید دقیقاً «package {expected_pkg};» باشه."),
            format!("missing package {expected_pkg};"),
        ));
    }
    let class_token = format!("class {}", node.class_name.trim());
    if !node.source.contains(&class_token) {
        out.push(jissue(
            "direct_java.class_mismatch",
            "source",
            format!(
                "توی کد کلاسی به اسم «{}» پیدا نشد؛ اسم کلاس باید با اسم فایل یکی باشه.",
                node.class_name.trim()
            ),
            format!("class {} not found in source", node.class_name),
        ));
    }
    out
}

pub fn line_count(source: &str) -> usize {
    source.lines().count().max(1)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct DirectJavaPreview {
    pub path: String,
    pub full_package: String,
    pub class_name: String,
    pub line_count: u32,
    pub boundary_ok: bool,
    pub boundary_marker: String,
    pub summary: String,
    pub source_chars: u32,
    pub diagnostics: Vec<JavaDiagnostic>,
    pub is_common: bool,
}

pub fn direct_java_preview(project: &ModProject, node: &DirectJavaNode) -> DirectJavaPreview {
    let diagnostics = diagnose_java(&node.source);
    let boundary_ok = !node.boundary_marker.trim().is_empty()
        && node.source.contains(node.boundary_marker.trim());
    DirectJavaPreview {
        path: export_path(project, node),
        full_package: full_package(project, node),
        class_name: node.class_name.clone(),
        line_count: line_count(&node.source) as u32,
        boundary_ok,
        boundary_marker: node.boundary_marker.clone(),
        summary: format!(
            "{}|lines:{}|boundary:{}|errors:{}",
            export_path(project, node),
            line_count(&node.source),
            boundary_ok,
            diagnostics.iter().filter(|d| d.severity == "error").count()
        ),
        source_chars: node.source.chars().count() as u32,
        diagnostics,
        is_common: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_java_fixture_is_clean_and_preview_valid() {
        let project = crate::fixture::direct_java_project();
        let files = project.direct_javas();
        assert_eq!(files.len(), 1);
        let file = files[0];
        assert_eq!(file.class_name, "EmberHelper");
        assert_eq!(file.package_name, "custom");
        let issues = direct_java_issues(&project, file);
        assert!(issues.is_empty(), "issues: {issues:?}");
        assert!(diagnose_java(&file.source).is_empty());
        let preview = direct_java_preview(&project, file);
        assert_eq!(
            preview.path,
            "src/main/java/com/blockia/firecraft/custom/EmberHelper.java"
        );
        assert!(preview.boundary_ok);
        assert_eq!(preview.diagnostics.len(), 0);
        assert!(preview.summary.contains("boundary:true"));
    }

    #[test]
    fn broken_golden_java_maps_errors_to_lines_in_persian() {
        let broken = include_str!("../../../fixtures/broken/DirectJavaBroken.java");
        let diagnostics = diagnose_java(broken);
        let errors: Vec<&JavaDiagnostic> = diagnostics
            .iter()
            .filter(|d| d.severity == "error")
            .collect();
        assert!(!errors.is_empty());
        assert!(
            errors
                .iter()
                .any(|d| d.code == "java.missing_semicolon" && d.line == 8)
        );
        assert!(errors.iter().any(|d| d.code == "java.unclosed_brace"));
        for d in &errors {
            assert!(
                d.message_fa
                    .chars()
                    .any(|c| ('\u{0600}'..='\u{06FF}').contains(&c))
            );
            assert!(d.line >= 1);
        }
        let mut project = crate::fixture::slice_project();
        let bad = DirectJavaNode {
            uuid: "bad-java".to_string(),
            class_name: "DirectJavaBroken".to_string(),
            package_name: "custom".to_string(),
            source: format!("{broken}\nimport net.minecraft.client.Minecraft;\n"),
            boundary_marker: BOUNDARY_MARKER.to_string(),
        };
        project
            .nodes
            .insert(bad.uuid.clone(), crate::ir::Node::DirectJava(bad.clone()));
        let issues = direct_java_issues(&project, &bad);
        assert!(issues.iter().any(|i| i.code == "direct_java.client_import"));
    }
}
