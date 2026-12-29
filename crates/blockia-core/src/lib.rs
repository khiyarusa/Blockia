#![allow(
    clippy::collapsible_if,
    clippy::manual_map,
    clippy::result_large_err,
    clippy::explicit_counter_loop
)]

//! Blockia heavy core. Owns the IR, the Command Bus, validation, codegen,
//! project IO and boot-test orchestration. The UI never mutates state itself.

pub mod advancement;
pub mod agent;
pub mod api;
pub mod bbmodel;
pub mod biome;
pub mod boot;
pub mod bridge;
pub mod bus;
pub mod codegen;
pub mod command;
pub mod command_tree;
pub mod config;
pub mod crash;
pub mod crop;
pub mod dimension;
pub mod direct_java;
pub mod effect;
pub mod enchant;
pub mod export;
pub mod family;
pub mod fixture;
pub mod fluid;
pub mod gametest;
pub mod gui;
pub mod import;
pub mod ir;
pub mod language;
pub mod loot;
pub mod machine;
pub mod migration;
pub mod neoforge;
pub mod particle;
pub mod perf;
pub mod playtest;
pub mod profession;
pub mod project_io;
pub mod publish;
pub mod redstone;
pub mod search;
pub mod share;
pub mod sound;
pub mod spawn;
pub mod standalone;
pub mod suggest;
pub mod target;
pub mod texture;
pub mod validate;
pub mod worldgen;

pub use bus::{
    ApplyOutcome, AuditEntry, BusError, CommandBus, TransactionLabels, TransactionRecord,
};
pub use command::{Actor, Command};
pub use ir::{ModProject, Node};

pub const APP_NAME: &str = "Blockia";
pub const IR_VERSION: u32 = 1;

/// Locked export target pins (docs/00, docs/08).
pub const TARGET_MINECRAFT: &str = "26.4.1";
pub const TARGET_LOADER: &str = "0.20.1";
pub const TARGET_FABRIC_API: &str = "0.170.1+26.4.1";
pub const TARGET_LOOM: &str = "1.20.2";
pub const TARGET_GRADLE: &str = "9.9.4";
pub const TARGET_JAVA: u32 = 25;

pub fn target_summary() -> String {
    format!(
        "Fabric {TARGET_LOADER} / Minecraft {TARGET_MINECRAFT} / Fabric API {TARGET_FABRIC_API} / Loom {TARGET_LOOM} / Gradle {TARGET_GRADLE} / Java {TARGET_JAVA}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::canonical_json;

    #[test]
    fn pins_match_locked_versions() {
        assert_eq!(TARGET_MINECRAFT, "26.4.1");
        assert_eq!(TARGET_LOADER, "0.20.1");
        assert_eq!(TARGET_FABRIC_API, "0.170.1+26.4.1");
        assert_eq!(TARGET_LOOM, "1.20.2");
        assert_eq!(TARGET_GRADLE, "9.9.4");
        assert_eq!(TARGET_JAVA, 25);
        assert!(target_summary().contains("26.4.1"));
    }

    #[test]
    fn canonical_json_golden_matches() {
        let project = fixture::slice_project();
        let json = canonical_json(&project);
        if std::env::var("UPDATE_GOLDEN").is_ok() {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../golden/canonical-project.json"
            );
            std::fs::write(path, &json).expect("write golden");
            return;
        }
        let golden = include_str!("../../../golden/canonical-project.json");
        assert_eq!(json, golden, "canonical project JSON drifted from golden");
    }

    #[test]
    fn history_records_carry_persian_labels_and_actor() {
        use crate::command::{Actor, Command};
        let mut bus = bus::CommandBus::new(fixture::slice_project());
        bus.apply(
            Command::SetItemField {
                uuid: fixture::fixed_item_uuid(),
                update: command::ItemFieldUpdate::Glint(false),
            },
            Actor::Agent,
        )
        .expect("apply");
        let history = bus.history();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].actor, Actor::Agent);
        assert_eq!(history[0].actor.label_fa(), "دستیار");
        assert!(history[0].label_fa.contains("درخشش"));
        assert_eq!(history[0].steps[0].label_en, "SetItemField");
        assert_eq!(history[0].id, "tx-1");
    }

    #[test]
    fn export_typescript_bindings() {
        let dir = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../frontend/src/lib/generated"
        );
        std::fs::create_dir_all(dir).expect("create generated dir");
        // SAFETY: test runs single-threaded with respect to env mutation in this crate.
        unsafe {
            std::env::set_var("TS_RS_EXPORT_DIR", dir);
            std::env::set_var("TS_RS_IMPORT_EXTENSION", "");
            std::env::set_var("TS_RS_LARGE_INT", "number");
        }
        let cfg = ts_rs::Config::from_env();
        use ts_rs::TS;
        api::Snapshot::export_all(&cfg).expect("export Snapshot");
        command::Command::export_all(&cfg).expect("export Command");
        api::CommandRequest::export_all(&cfg).expect("export CommandRequest");
        api::TransactionRequest::export_all(&cfg).expect("export TransactionRequest");
        api::ActionResponse::export_all(&cfg).expect("export ActionResponse");
        api::SuggestIdRequest::export_all(&cfg).expect("export SuggestIdRequest");
        api::SuggestIdResponse::export_all(&cfg).expect("export SuggestIdResponse");
        api::GenerateTextureRequest::export_all(&cfg).expect("export GenerateTextureRequest");
        api::LootSimRequest::export_all(&cfg).expect("export LootSimRequest");
        api::LootSimResponse::export_all(&cfg).expect("export LootSimResponse");
        api::ExportRequest::export_all(&cfg).expect("export ExportRequest");
        api::ExportResponse::export_all(&cfg).expect("export ExportResponse");
        api::AgentRunRequest::export_all(&cfg).expect("export AgentRunRequest");
        api::AgentRunResponse::export_all(&cfg).expect("export AgentRunResponse");
        api::AgentFixLoopRequest::export_all(&cfg).expect("export AgentFixLoopRequest");
        api::AgentFixLoopResponse::export_all(&cfg).expect("export AgentFixLoopResponse");
        api::AgentKeyRequest::export_all(&cfg).expect("export AgentKeyRequest");
        api::AgentKeyResponse::export_all(&cfg).expect("export AgentKeyResponse");
        api::SimpleResponse::export_all(&cfg).expect("export SimpleResponse");
        api::ExportPreview::export_all(&cfg).expect("export ExportPreview");
        api::BootRunRequest::export_all(&cfg).expect("export BootRunRequest");
        api::GenerateTextureRequest::export_all(&cfg).expect("export GenerateTextureRequest");
        api::LootSimRequest::export_all(&cfg).expect("export LootSimRequest");
        api::LootSimResponse::export_all(&cfg).expect("export LootSimResponse");
        api::LangReport::export_all(&cfg).expect("export LangReport");
        api::LangPreviewRequest::export_all(&cfg).expect("export LangPreviewRequest");
        api::LangPreviewResponse::export_all(&cfg).expect("export LangPreviewResponse");
        crate::import::ImportPlan::export_all(&cfg).expect("export ImportPlan");
        api::ImportAnalyzeRequest::export_all(&cfg).expect("export ImportAnalyzeRequest");
        api::ImportAnalyzeResponse::export_all(&cfg).expect("export ImportAnalyzeResponse");
        api::SearchRequest::export_all(&cfg).expect("export SearchRequest");
        api::SearchResponse::export_all(&cfg).expect("export SearchResponse");
        api::StandaloneView::export_all(&cfg).expect("export StandaloneView");
        api::StandaloneFile::export_all(&cfg).expect("export StandaloneFile");
        api::StandaloneWarning::export_all(&cfg).expect("export StandaloneWarning");
        api::StandaloneCapability::export_all(&cfg).expect("export StandaloneCapability");
        api::StandaloneBootView::export_all(&cfg).expect("export StandaloneBootView");
        api::StandaloneExportRequest::export_all(&cfg).expect("export StandaloneExportRequest");
        api::StandaloneBootRequest::export_all(&cfg).expect("export StandaloneBootRequest");
    }

    #[test]
    fn create_item_defaults_and_duplicate_id_message_is_persian() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command};
        let mut bus = CommandBus::new(crate::ir::ModProject::empty_slice());
        bus.apply(
            Command::CreateItem {
                id: "firecraft:first_item".into(),
                name_fa: "شمشیر آتشین".into(),
                name_en: "Fire Sword".into(),
                max_stack: None,
            },
            Actor::User,
        )
        .expect("create");
        let item = bus
            .project()
            .item_by_id("firecraft:first_item")
            .expect("item exists");
        assert_eq!(item.max_stack, 64);
        assert_eq!(item.rarity, crate::ir::Rarity::Common);
        assert_eq!(item.creative_tab, "firecraft");
        let err = bus
            .apply(
                Command::CreateItem {
                    id: "firecraft:first_item".into(),
                    name_fa: "یه چیز دیگه".into(),
                    name_en: "Another".into(),
                    max_stack: None,
                },
                Actor::User,
            )
            .expect_err("duplicate id must fail");
        assert_eq!(err.field.as_deref(), Some("id"));
        assert!(err.message_fa.contains("قبلاً"));
        assert!(!err.message_fa.contains("duplicate"));
    }

    #[test]
    fn serialize_parse_serialize_is_stable() {
        let project = fixture::slice_project();
        let first = canonical_json(&project);
        let parsed = ir::parse_project(&first).expect("parse canonical");
        let second = canonical_json(&parsed);
        assert_eq!(first, second);
        assert_eq!(project, parsed);
    }
}
