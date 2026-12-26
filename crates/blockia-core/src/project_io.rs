//! Project folder/zip format, atomic save + .bak, autosave isolation, recent
//! projects, schema migration and corrupt-file repair mode (stage 02).

use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::bus::TransactionRecord;
use crate::ir::{ModProject, Node, canonical_json};

pub const PROJECT_FILE: &str = "project.json";
pub const BACKUP_FILE: &str = "project.json.bak";
pub const HISTORY_FILE: &str = "history.json";
pub const AUTOSAVE_FILE: &str = "autosave.json";
pub const CURRENT_SCHEMA_VERSION: u32 = crate::IR_VERSION;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HistoryFile {
    #[serde(default)]
    pub history: Vec<TransactionRecord>,
    #[serde(default)]
    pub redo: Vec<TransactionRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SaveReport {
    pub project_path: String,
    pub bytes_written: usize,
    pub backup_written: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AutosaveReport {
    pub autosave_path: String,
    pub bytes_written: usize,
    pub manual_touched: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RepairReport {
    pub path: String,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub field_path: String,
    pub message_fa: String,
    pub technical: String,
    pub raw_excerpt: String,
    pub backup_available: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LoadOutcome {
    Loaded {
        project: ModProject,
        history: HistoryFile,
    },
    /// Current file was missing/corrupt but the previous `.bak` was valid.
    RecoveredFromBackup {
        project: ModProject,
        history: HistoryFile,
        note_fa: String,
    },
    /// Hand-edited/corrupt file: report exact error; open read-only repair mode.
    Repair(RepairReport),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecentEntry {
    pub path: String,
    pub name: String,
    pub mod_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecentFile {
    pub items: Vec<RecentEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectIoError {
    Io(String),
    Zip(String),
    Migration(String),
}

impl std::fmt::Display for ProjectIoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectIoError::Io(e) => write!(f, "io: {e}"),
            ProjectIoError::Zip(e) => write!(f, "zip: {e}"),
            ProjectIoError::Migration(e) => write!(f, "migration: {e}"),
        }
    }
}

impl std::error::Error for ProjectIoError {}

impl From<std::io::Error> for ProjectIoError {
    fn from(value: std::io::Error) -> Self {
        ProjectIoError::Io(value.to_string())
    }
}

fn temp_path_for(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("project.json");
    path.with_file_name(format!(".{file_name}.tmp-{}", std::process::id()))
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), ProjectIoError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = temp_path_for(path);
    {
        let mut file = File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    if path.exists() {
        let _ = fs::copy(
            path,
            path.with_file_name(format!(
                "{}.bak",
                path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("project.json")
            )),
        );
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Manual save: atomic replace of project.json (previous copy kept as .bak).
pub fn save_manual(
    dir: &Path,
    project: &ModProject,
    history: &HistoryFile,
) -> Result<SaveReport, ProjectIoError> {
    fs::create_dir_all(dir)?;
    let project_path = dir.join(PROJECT_FILE);
    let had_existing = project_path.exists();
    let json = canonical_json(project);
    atomic_write(&project_path, json.as_bytes())?;
    let history_json = canonical_json(history);
    atomic_write(&dir.join(HISTORY_FILE), history_json.as_bytes())?;
    Ok(SaveReport {
        project_path: project_path.to_string_lossy().to_string(),
        bytes_written: json.len(),
        backup_written: had_existing,
    })
}

/// Autosave never touches project.json; a newer manual save can never be
/// overwritten by a late autosave.
pub fn autosave(
    dir: &Path,
    project: &ModProject,
    history: &HistoryFile,
) -> Result<AutosaveReport, ProjectIoError> {
    fs::create_dir_all(dir)?;
    let path = dir.join(AUTOSAVE_FILE);
    let payload = serde_json::json!({
        "project": project,
        "history": history,
    });
    let json = canonical_json(&payload);
    atomic_write(&path, json.as_bytes())?;
    Ok(AutosaveReport {
        autosave_path: path.to_string_lossy().to_string(),
        bytes_written: json.len(),
        manual_touched: false,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AutosavePayload {
    project: Value,
    #[serde(default)]
    history: HistoryFile,
}

pub fn load_autosave(
    dir: &Path,
) -> Result<Option<(ModProject, HistoryFile, SystemTime)>, ProjectIoError> {
    let path = dir.join(AUTOSAVE_FILE);
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(&path)?;
    let value: Value = serde_json::from_str(&raw).map_err(|e| ProjectIoError::Io(e.to_string()))?;
    let payload: AutosavePayload =
        serde_json::from_value(value).map_err(|e| ProjectIoError::Io(e.to_string()))?;
    let project = migrate_value(payload.project).map_err(ProjectIoError::Migration)?;
    let modified = fs::metadata(&path)?
        .modified()
        .unwrap_or(SystemTime::UNIX_EPOCH);
    Ok(Some((project, payload.history, modified)))
}

pub fn load_project_dir(dir: &Path) -> Result<LoadOutcome, ProjectIoError> {
    let project_path = dir.join(PROJECT_FILE);
    let backup_path = dir.join(BACKUP_FILE);
    let current_raw = fs::read_to_string(&project_path).ok();

    match current_raw {
        Some(raw) => match parse_project_lenient(&raw, &project_path) {
            Ok(project) => {
                let history = read_history(dir);
                Ok(LoadOutcome::Loaded { project, history })
            }
            Err(report) => {
                if backup_path.exists() {
                    if let Ok(backup_raw) = fs::read_to_string(&backup_path) {
                        if parse_project_lenient(&backup_raw, &backup_path).is_ok() {
                            let mut report = report;
                            report.backup_available = true;
                            // Repair mode is returned for hand-edited current
                            // files; the UI offers the backup as recovery.
                            return Ok(LoadOutcome::Repair(report));
                        }
                    }
                }
                Ok(LoadOutcome::Repair(report))
            }
        },
        None => {
            if backup_path.exists() {
                if let Ok(backup_raw) = fs::read_to_string(&backup_path) {
                    if let Ok(project) = parse_project_lenient(&backup_raw, &backup_path) {
                        let history = read_history(dir);
                        return Ok(LoadOutcome::RecoveredFromBackup {
                            project,
                            history,
                            note_fa: "فایل اصلی نبود؛ آخرین نسخهٔ پشتیبان باز شد.".to_string(),
                        });
                    }
                }
            }
            Err(ProjectIoError::Io(format!(
                "project file not found in {}",
                dir.display()
            )))
        }
    }
}

fn read_history(dir: &Path) -> HistoryFile {
    let path = dir.join(HISTORY_FILE);
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<HistoryFile>(&raw).ok())
        .unwrap_or_default()
}

pub fn parse_project_lenient(raw: &str, path: &Path) -> Result<ModProject, RepairReport> {
    match serde_json::from_str::<Value>(raw) {
        Err(err) => Err(RepairReport {
            path: path.to_string_lossy().to_string(),
            line: Some(err.line()),
            column: Some(err.column()),
            field_path: String::new(),
            message_fa: format!(
                "فایل پروژه خط {}، ستون {} خراب شده. با نسخهٔ پشتیبان برش گردون یا دستی درستش کن.",
                err.line(),
                err.column()
            ),
            technical: err.to_string(),
            raw_excerpt: excerpt(raw, err.line()),
            backup_available: path.with_file_name(BACKUP_FILE).exists(),
        }),
        Ok(value) => {
            let version = value.get("irVersion").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
            if version < CURRENT_SCHEMA_VERSION {
                return migrate_value(value).map_err(|err| RepairReport {
                    path: path.to_string_lossy().to_string(),
                    line: None,
                    column: None,
                    field_path: "irVersion".to_string(),
                    message_fa: "فایل پروژه با نسخهٔ قدیمی‌تر ساخته شده و خودکار ارتقا پیدا نکرد."
                        .to_string(),
                    technical: err,
                    raw_excerpt: excerpt(raw, 1),
                    backup_available: path.with_file_name(BACKUP_FILE).exists(),
                });
            }
            if let Some(issue) = locate_schema_error(&value) {
                return Err(RepairReport {
                    path: path.to_string_lossy().to_string(),
                    line: None,
                    column: None,
                    field_path: issue.path,
                    message_fa: issue.message_fa,
                    technical: issue.technical,
                    raw_excerpt: excerpt(raw, 1),
                    backup_available: path.with_file_name(BACKUP_FILE).exists(),
                });
            }
            migrate_value(value).map_err(|err| RepairReport {
                path: path.to_string_lossy().to_string(),
                line: None,
                column: None,
                field_path: "irVersion".to_string(),
                message_fa: if err.contains("newer") {
                    "این پروژه با نسخهٔ جدیدتری از بلاکیا ساخته شده. اول بلاکیا رو به‌روز کن."
                        .to_string()
                } else {
                    "نسخهٔ فایل پروژه قابل ارتقا نیست.".to_string()
                },
                technical: err,
                raw_excerpt: excerpt(raw, 1),
                backup_available: path.with_file_name(BACKUP_FILE).exists(),
            })
        }
    }
}

fn excerpt(raw: &str, line: usize) -> String {
    let start = line.saturating_sub(2).max(1);
    raw.lines()
        .skip(start - 1)
        .take(3)
        .collect::<Vec<_>>()
        .join("\n")
}

pub struct SchemaIssue {
    pub path: String,
    pub message_fa: String,
    pub technical: String,
}

/// Locate the first obvious schema/type problem so repair mode names the exact
/// field instead of dumping a serde error.
pub fn locate_schema_error(value: &Value) -> Option<SchemaIssue> {
    let Some(root) = value.as_object() else {
        return Some(SchemaIssue {
            path: "$".to_string(),
            message_fa: "فایل پروژه باید یه شیء JSON باشه.".to_string(),
            technical: "root is not an object".to_string(),
        });
    };
    for key in ["meta", "nodes"] {
        if !root.contains_key(key) {
            return Some(SchemaIssue {
                path: key.to_string(),
                message_fa: format!("بخش «{key}» توی فایل پروژه نیست."),
                technical: format!("missing root key {key}"),
            });
        }
    }
    let Some(nodes) = root["nodes"].as_object() else {
        return Some(SchemaIssue {
            path: "nodes".to_string(),
            message_fa: "بخش «nodes» باید یه دیکشنری از آیتم‌ها باشه.".to_string(),
            technical: "nodes is not an object".to_string(),
        });
    };
    let Some(meta) = root["meta"].as_object() else {
        return Some(SchemaIssue {
            path: "meta".to_string(),
            message_fa: "بخش «meta» باید یه شیء باشه.".to_string(),
            technical: "meta is not an object".to_string(),
        });
    };
    if !meta.contains_key("modId") {
        return Some(SchemaIssue {
            path: "meta.modId".to_string(),
            message_fa: "شناسهٔ مود («modId») توی فایل پروژه نیست.".to_string(),
            technical: "missing meta.modId".to_string(),
        });
    }
    for (uuid, node) in nodes {
        let Some(obj) = node.as_object() else {
            return Some(SchemaIssue {
                path: format!("nodes.{uuid}"),
                message_fa: format!("شیء «{uuid}» توی فایل پروژه درست نیست."),
                technical: "node is not an object".to_string(),
            });
        };
        let Some(kind) = obj.get("kind").and_then(|k| k.as_str()) else {
            return Some(SchemaIssue {
                path: format!("nodes.{uuid}.kind"),
                message_fa: format!("نوع شیء «{uuid}» مشخص نیست."),
                technical: "missing node kind".to_string(),
            });
        };
        let required: &[(&str, &str)] = match kind {
            "item" => &[
                ("id", "string"),
                ("nameFa", "string"),
                ("nameEn", "string"),
                ("maxStack", "u8"),
                ("rarity", "string"),
                ("glint", "bool"),
                ("fireResistant", "bool"),
                ("lore", "array"),
                ("textureRef", "string_or_null"),
                ("creativeTab", "string"),
            ],
            "block" => &[
                ("id", "string"),
                ("nameFa", "string"),
                ("nameEn", "string"),
                ("hardness", "number"),
                ("resistance", "number"),
                ("tool", "string"),
                ("toolTier", "string"),
                ("light", "u8"),
                ("soundGroup", "string"),
                ("mapColor", "string"),
                ("shape", "string"),
                ("tags", "array"),
                ("creativeTab", "string"),
            ],
            "texture" => &[
                ("id", "string"),
                ("size", "u16"),
                ("pixels", "array"),
                ("palette", "array"),
                ("provenance", "object"),
            ],
            "recipe" => &[
                ("id", "string"),
                ("recipeType", "string"),
                ("grid", "array"),
                ("result", "string_or_null"),
                ("resultCount", "u8"),
            ],
            "lang_entry" => &[("key", "string"), ("fa", "string"), ("en", "string")],
            _ => {
                return Some(SchemaIssue {
                    path: format!("nodes.{uuid}.kind"),
                    message_fa: format!("نوع «{kind}» شناخته‌شده نیست."),
                    technical: format!("unknown node kind {kind}"),
                });
            }
        };
        for (field, ty) in required {
            let Some(v) = obj.get(*field) else {
                return Some(SchemaIssue {
                    path: format!("nodes.{uuid}.{field}"),
                    message_fa: format!("فیلد «{field}» توی شیء «{uuid}» جا افتاده."),
                    technical: format!("missing field {field} on {kind}"),
                });
            };
            let ok = match *ty {
                "string" => v.is_string(),
                "string_or_null" => v.is_string() || v.is_null(),
                "number" => v.is_number(),
                "bool" => v.is_boolean(),
                "array" => v.is_array(),
                "object" => v.is_object(),
                "u8" => v.as_u64().is_some_and(|n| n <= 255),
                "u16" => v.as_u64().is_some_and(|n| n <= 65535),
                _ => true,
            };
            if !ok {
                return Some(SchemaIssue {
                    path: format!("nodes.{uuid}.{field}"),
                    message_fa: format!(
                        "مقدار «{field}» توی شیء «{uuid}» خراب شده؛ باید {ty} باشه."
                    ),
                    technical: format!("field {field} expected {ty}, got {v}"),
                });
            }
        }
    }
    None
}

/// Schema migration harness. Migrations are explicit functions, never silent
/// best-effort parsing.
pub fn migrate_value(mut value: Value) -> Result<ModProject, String> {
    let Some(obj) = value.as_object_mut() else {
        return Err("project root is not an object".to_string());
    };
    let mut version = obj.get("irVersion").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    if version > CURRENT_SCHEMA_VERSION {
        return Err(format!(
            "project schema {version} is newer than supported {CURRENT_SCHEMA_VERSION}"
        ));
    }
    while version < CURRENT_SCHEMA_VERSION {
        match version {
            0 => {
                migrate_v0_to_v1(obj);
                version = 1;
                obj.insert("irVersion".to_string(), Value::from(1));
            }
            other => return Err(format!("no migration registered from schema {other}")),
        }
    }
    serde_json::from_value(Value::Object(obj.clone()))
        .map_err(|e| format!("schema mismatch after migration: {e}"))
}

fn migrate_v0_to_v1(obj: &mut serde_json::Map<String, Value>) {
    if let Some(meta) = obj.get_mut("meta").and_then(|m| m.as_object_mut()) {
        meta.entry("modId".to_string())
            .or_insert_with(|| Value::from("my_mod"));
        meta.entry("nameFa".to_string())
            .or_insert_with(|| Value::from("مود من"));
        meta.entry("nameEn".to_string())
            .or_insert_with(|| Value::from("My Mod"));
        meta.entry("version".to_string())
            .or_insert_with(|| Value::from("1.0.0"));
        meta.entry("authors".to_string())
            .or_insert_with(|| Value::from(vec!["سازندهٔ مود"]));
        meta.entry("license".to_string())
            .or_insert_with(|| Value::from("All Rights Reserved"));
        meta.entry("descriptionFa".to_string())
            .or_insert_with(|| Value::from("یک مود ساده که با بلاکیا ساخته شده."));
        meta.entry("descriptionEn".to_string())
            .or_insert_with(|| Value::from("A small mod made with Blockia."));
        meta.entry("icon".to_string()).or_insert(Value::Null);
        meta.entry("accent".to_string())
            .or_insert_with(|| Value::from("#ffb454"));
        meta.entry("target".to_string()).or_insert_with(|| {
            serde_json::json!({
                "loader": crate::TARGET_LOADER,
                "minecraft": crate::TARGET_MINECRAFT,
                "fabricApi": crate::TARGET_FABRIC_API,
                "loom": crate::TARGET_LOOM,
                "gradle": crate::TARGET_GRADLE,
                "java": crate::TARGET_JAVA
            })
        });
    }
    obj.entry("nodes".to_string())
        .or_insert_with(|| Value::Object(serde_json::Map::new()));
}

pub fn read_recent(path: &Path) -> Vec<RecentEntry> {
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<RecentFile>(&raw).ok())
        .map(|f| f.items)
        .unwrap_or_default()
}

pub fn record_recent(path: &Path, entry: RecentEntry) -> Result<Vec<RecentEntry>, ProjectIoError> {
    let mut items = read_recent(path);
    items.retain(|item| item.path != entry.path);
    items.insert(0, entry);
    items.truncate(10);
    let file = RecentFile { items };
    atomic_write(path, canonical_json(&file).as_bytes())?;
    Ok(file.items)
}

/// Zip project container (used for sharing/backups). Zip-slip safe on read.
pub fn save_project_zip(
    zip_path: &Path,
    project: &ModProject,
    history: &HistoryFile,
) -> Result<(), ProjectIoError> {
    if let Some(parent) = zip_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = File::create(zip_path)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let project_json = canonical_json(project);
    zip.start_file(PROJECT_FILE, options)
        .map_err(|e| ProjectIoError::Zip(e.to_string()))?;
    zip.write_all(project_json.as_bytes())?;
    let history_json = canonical_json(history);
    zip.start_file(HISTORY_FILE, options)
        .map_err(|e| ProjectIoError::Zip(e.to_string()))?;
    zip.write_all(history_json.as_bytes())?;
    zip.finish()
        .map_err(|e| ProjectIoError::Zip(e.to_string()))?;
    Ok(())
}

pub fn load_project_zip(zip_path: &Path) -> Result<(ModProject, HistoryFile), ProjectIoError> {
    let bytes = fs::read(zip_path)?;
    let mut archive =
        ZipArchive::new(Cursor::new(bytes)).map_err(|e| ProjectIoError::Zip(e.to_string()))?;
    let mut project_raw = None;
    let mut history_raw = None;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| ProjectIoError::Zip(e.to_string()))?;
        let name = entry
            .name()
            .map_err(|e| ProjectIoError::Zip(e.to_string()))?
            .to_string();
        if name.contains("..") || name.starts_with('/') {
            return Err(ProjectIoError::Zip(format!("unsafe zip entry {name}")));
        }
        if entry.size() > 64 * 1024 * 1024 {
            return Err(ProjectIoError::Zip(format!("zip entry too large: {name}")));
        }
        let mut raw = String::new();
        entry.read_to_string(&mut raw)?;
        match name.as_str() {
            PROJECT_FILE => project_raw = Some(raw),
            HISTORY_FILE => history_raw = Some(raw),
            _ => {}
        }
    }
    let project_raw = project_raw
        .ok_or_else(|| ProjectIoError::Zip("project.json missing from zip".to_string()))?;
    let project = parse_project_lenient(&project_raw, zip_path)
        .map_err(|report| ProjectIoError::Migration(report.technical))?;
    let history = history_raw
        .and_then(|raw| serde_json::from_str::<HistoryFile>(&raw).ok())
        .unwrap_or_default();
    Ok((project, history))
}

/// Convenience: collect node ids in stable order (used by migration tests).
pub fn node_ids(project: &ModProject) -> Vec<String> {
    let mut ids: Vec<String> = project
        .nodes
        .values()
        .filter(|n| {
            !matches!(
                n,
                Node::LangEntry(_) | Node::FoodProfile(_) | Node::ToolProfile(_)
            )
        })
        .map(|n| n.registry_id().to_string())
        .collect();
    ids.sort();
    ids
}
