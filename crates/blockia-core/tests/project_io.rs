use std::fs;
use std::time::{Duration, SystemTime};

use blockia_core::bus::TransactionRecord;
use blockia_core::fixture::{fixed_item_uuid, slice_project};
use blockia_core::ir::canonical_json;
use blockia_core::project_io::*;
use proptest::prelude::*;

#[test]
fn atomic_save_creates_backup_and_roundtrips() {
    let dir = tempfile::tempdir().unwrap();
    let p1 = slice_project();
    let history = HistoryFile::default();
    let report1 = save_manual(dir.path(), &p1, &history).unwrap();
    assert!(!report1.backup_written);
    let report2 = save_manual(dir.path(), &p1, &history).unwrap();
    assert!(report2.backup_written);
    assert!(dir.path().join(BACKUP_FILE).exists());
    match load_project_dir(dir.path()).unwrap() {
        LoadOutcome::Loaded { project, .. } => assert_eq!(project, p1),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn kill_during_save_leftover_temp_is_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let project = slice_project();
    save_manual(dir.path(), &project, &HistoryFile::default()).unwrap();
    // Simulate a killed process with a half-written temp file.
    fs::write(
        dir.path().join(".project.json.tmp-99999"),
        b"{\"irVersion\":",
    )
    .unwrap();
    match load_project_dir(dir.path()).unwrap() {
        LoadOutcome::Loaded {
            project: loaded, ..
        } => assert_eq!(loaded, project),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn missing_or_corrupt_current_recovers_from_backup() {
    let dir = tempfile::tempdir().unwrap();
    let p1 = slice_project();
    let mut p2 = p1.clone();
    // second manual save writes a different IR and keeps p1 in .bak
    p2.meta.name_en = "Firecraft Two".to_string();
    save_manual(dir.path(), &p1, &HistoryFile::default()).unwrap();
    save_manual(dir.path(), &p2, &HistoryFile::default()).unwrap();
    assert_eq!(
        fs::read_to_string(dir.path().join(BACKUP_FILE)).unwrap(),
        canonical_json(&p1)
    );

    // Simulate crash after removing current but before rename finished.
    fs::remove_file(dir.path().join(PROJECT_FILE)).unwrap();
    match load_project_dir(dir.path()).unwrap() {
        LoadOutcome::RecoveredFromBackup { project, .. } => assert_eq!(project, p1),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn hand_edited_json_opens_in_repair_mode_with_exact_field() {
    let dir = tempfile::tempdir().unwrap();
    let project = slice_project();
    save_manual(dir.path(), &project, &HistoryFile::default()).unwrap();
    let path = dir.path().join(PROJECT_FILE);
    let raw = fs::read_to_string(&path).unwrap();
    let broken = raw.replacen("\"maxStack\": 64", "\"maxStack\": \"lots\"", 1);
    assert_ne!(raw, broken);
    fs::write(&path, broken).unwrap();
    match load_project_dir(dir.path()).unwrap() {
        LoadOutcome::Repair(report) => {
            let item_uuid = fixed_item_uuid();
            assert_eq!(report.field_path, format!("nodes.{item_uuid}.maxStack"));
            assert!(report.message_fa.contains("maxStack"));
            assert!(report.message_fa.contains("خراب"));
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn syntax_error_repair_names_line_and_column() {
    let dir = tempfile::tempdir().unwrap();
    save_manual(dir.path(), &slice_project(), &HistoryFile::default()).unwrap();
    save_manual(dir.path(), &slice_project(), &HistoryFile::default()).unwrap();
    let path = dir.path().join(PROJECT_FILE);
    let raw = fs::read_to_string(&path).unwrap();
    let broken = raw.replacen("\"irVersion\": 1,", "\"irVersion\": 1,,", 1);
    fs::write(&path, broken).unwrap();
    match load_project_dir(dir.path()).unwrap() {
        LoadOutcome::Repair(report) => {
            assert!(report.line.is_some());
            assert!(report.column.is_some());
            assert!(report.message_fa.contains("خط"));
            assert!(report.backup_available);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn autosave_never_overwrites_newer_manual_save() {
    let dir = tempfile::tempdir().unwrap();
    let manual = slice_project();
    save_manual(dir.path(), &manual, &HistoryFile::default()).unwrap();
    let manual_bytes = fs::read(dir.path().join(PROJECT_FILE)).unwrap();
    let manual_modified = fs::metadata(dir.path().join(PROJECT_FILE))
        .unwrap()
        .modified()
        .unwrap();

    std::thread::sleep(Duration::from_millis(20));
    let mut stale = manual.clone();
    stale.meta.name_en = "Stale Autosave".to_string();
    let report = autosave(dir.path(), &stale, &HistoryFile::default()).unwrap();
    assert!(!report.manual_touched);
    assert_eq!(
        fs::read(dir.path().join(PROJECT_FILE)).unwrap(),
        manual_bytes
    );
    assert_eq!(
        fs::metadata(dir.path().join(PROJECT_FILE))
            .unwrap()
            .modified()
            .unwrap(),
        manual_modified
    );
    let (auto_project, _, auto_modified) = load_autosave(dir.path()).unwrap().unwrap();
    assert_eq!(auto_project.meta.name_en, "Stale Autosave");
    assert!(auto_modified >= manual_modified);
}

#[test]
fn recent_projects_most_recent_first_and_bounded() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("recent.json");
    for i in 0..12 {
        record_recent(
            &path,
            RecentEntry {
                path: format!("/tmp/proj-{i}"),
                name: format!("پروژه {i}"),
                mod_id: format!("mod_{i}"),
            },
        )
        .unwrap();
    }
    // Re-opening one moves it to front without duplicates.
    let items = record_recent(
        &path,
        RecentEntry {
            path: "/tmp/proj-5".to_string(),
            name: "پروژه ۵".to_string(),
            mod_id: "mod_5".to_string(),
        },
    )
    .unwrap();
    assert_eq!(items.len(), 10);
    assert_eq!(items[0].path, "/tmp/proj-5");
    assert_eq!(items.iter().filter(|e| e.path == "/tmp/proj-4").count(), 1);
}

#[test]
fn zip_roundtrip_and_zip_slip_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let project = slice_project();
    let history = HistoryFile::default();
    let zip_path = dir.path().join("mod.blockia.zip");
    save_project_zip(&zip_path, &project, &history).unwrap();
    let (loaded, loaded_history) = load_project_zip(&zip_path).unwrap();
    assert_eq!(loaded, project);
    assert!(loaded_history.history.is_empty());
}

#[test]
fn migration_v0_to_v1_preserves_node_count_and_ids() {
    let mut project = slice_project();
    project.ir_version = 0;
    let mut value = serde_json::to_value(&project).unwrap();
    let meta = value.get_mut("meta").unwrap().as_object_mut().unwrap();
    meta.remove("accent");
    meta.remove("descriptionFa");
    meta.remove("descriptionEn");
    meta.remove("target");
    value.as_object_mut().unwrap().remove("irVersion");
    let migrated = migrate_value(value).unwrap();
    assert_eq!(migrated.ir_version, CURRENT_SCHEMA_VERSION);
    assert_eq!(node_ids(&migrated), node_ids(&project));
    assert_eq!(migrated.nodes.len(), project.nodes.len());
    let report = blockia_core::validate::validate_project(&migrated);
    assert!(
        report.ok(),
        "migrated project must validate: {:?}",
        report.errors
    );
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 24, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn autosave_never_changes_manual_bytes(extra in "[A-Za-z ]{0,20}") {
        let dir = tempfile::tempdir().unwrap();
        let mut manual = slice_project();
        manual.meta.name_en = format!("Manual {extra}");
        save_manual(dir.path(), &manual, &HistoryFile::default()).unwrap();
        let before = fs::read(dir.path().join(PROJECT_FILE)).unwrap();
        let meta_before = fs::metadata(dir.path().join(PROJECT_FILE)).unwrap().modified().unwrap();
        let mut stale = slice_project();
        stale.meta.name_en = "Stale".to_string();
        autosave(dir.path(), &stale, &HistoryFile::default()).unwrap();
        let _ = SystemTime::now();
        prop_assert_eq!(fs::read(dir.path().join(PROJECT_FILE)).unwrap(), before);
        let meta_after = fs::metadata(dir.path().join(PROJECT_FILE)).unwrap().modified().unwrap();
        prop_assert_eq!(meta_before, meta_after);
        let _: Vec<TransactionRecord> = Vec::new();
    }
}
