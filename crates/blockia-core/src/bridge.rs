//! Shared API bridge: devserver (browser preview/screenshots) and Tauri shell
//! both route typed JSON through this same Rust state. The UI never writes
//! project files or state directly.

use std::path::PathBuf;

use serde_json::json;

use crate::api::*;
use crate::bus::{CommandBus, TransactionLabels};
use crate::command::Actor;
use crate::project_io::{HistoryFile, save_manual};

pub struct Bridge {
    bus: CommandBus,
    last_error: Option<crate::bus::BusError>,
    focus: Option<FocusHint>,
    focus_nonce: u64,
    project_dir: PathBuf,
    export: ExportView,
    boot: BootView,
    agent: AgentView,
    saved_revision: u64,
}

impl Bridge {
    pub fn new_demo() -> Self {
        Self::with_project(crate::fixture::slice_project())
    }

    pub fn new_empty() -> Self {
        Self::with_project(crate::ir::ModProject::empty_slice())
    }

    fn with_project(project: crate::ir::ModProject) -> Self {
        let project_dir = std::env::temp_dir().join("blockia-slice-project");
        Self {
            bus: CommandBus::new(project),
            last_error: None,
            focus: None,
            focus_nonce: 0,
            project_dir,
            export: ExportView::default(),
            boot: BootView::default(),
            agent: default_agent_view(),
            saved_revision: 0,
        }
    }

    pub fn bus(&self) -> &CommandBus {
        &self.bus
    }

    pub fn bus_mut(&mut self) -> &mut CommandBus {
        &mut self.bus
    }

    pub fn project_dir(&self) -> &PathBuf {
        &self.project_dir
    }

    pub fn set_project_dir(&mut self, dir: PathBuf) {
        self.project_dir = dir;
    }

    pub fn set_focus(
        &mut self,
        screen: Option<String>,
        node_uuid: Option<String>,
        camera: Option<String>,
    ) {
        self.focus_nonce += 1;
        self.focus = Some(FocusHint {
            screen,
            node_uuid,
            camera,
            cursor: None,
            nonce: self.focus_nonce,
        });
    }

    pub fn set_cursor(&mut self, cursor: Option<AgentCursor>) {
        if let Some(focus) = self.focus.as_mut() {
            focus.cursor = cursor;
            self.focus_nonce += 1;
            focus.nonce = self.focus_nonce;
        } else if cursor.is_some() {
            self.focus_nonce += 1;
            self.focus = Some(FocusHint {
                screen: None,
                node_uuid: None,
                camera: None,
                cursor,
                nonce: self.focus_nonce,
            });
        }
    }

    pub fn export_mut(&mut self) -> &mut ExportView {
        &mut self.export
    }

    pub fn boot_mut(&mut self) -> &mut BootView {
        &mut self.boot
    }

    pub fn agent_mut(&mut self) -> &mut AgentView {
        &mut self.agent
    }

    pub fn set_agent(&mut self, agent: AgentView) {
        self.agent = agent;
    }

    pub fn snapshot(&self) -> Snapshot {
        let project = self.bus.project();
        let validation = crate::validate::validate_project(project);
        let map_history = |records: &[crate::bus::TransactionRecord]| -> Vec<HistoryItem> {
            records
                .iter()
                .map(|r| HistoryItem {
                    id: r.id.clone(),
                    seq: r.seq,
                    label_fa: r.label_fa.clone(),
                    label_en: r.label_en.clone(),
                    actor: r.actor,
                    actor_label_fa: r.actor.label_fa().to_string(),
                    actor_icon: r.actor.icon().to_string(),
                    step_count: r.steps.len(),
                    created_nodes: r.created_nodes.clone(),
                })
                .collect()
        };
        let mut block_tags = std::collections::BTreeMap::new();
        for node in project.nodes.values() {
            if let crate::ir::Node::Block(block) = node {
                block_tags.insert(
                    block.uuid.clone(),
                    crate::codegen::effective_block_tags(block),
                );
            }
        }
        Snapshot {
            project: project.clone(),
            revision: self.bus.revision(),
            validation,
            history: map_history(self.bus.history()),
            redo: map_history(self.bus.redo_stack()),
            can_undo: self.bus.can_undo(),
            can_redo: self.bus.can_redo(),
            target: crate::target_summary(),
            app_name: crate::APP_NAME.to_string(),
            agent: self.agent.clone(),
            export: self.export.clone(),
            boot: self.boot.clone(),
            focus: self.focus.clone(),
            block_tags,
            last_error: self.last_error.clone(),
        }
    }

    pub fn handle(&mut self, method: &str, path: &str, body: &str) -> (u16, String) {
        let clean_path = path.split('?').next().unwrap_or(path);
        let (status, value) = match (method, clean_path) {
            ("GET", "/api/health") => (
                200,
                json!({
                    "ok": true,
                    "app": crate::APP_NAME,
                    "irVersion": crate::IR_VERSION,
                    "target": crate::target_summary(),
                }),
            ),
            ("GET", "/api/snapshot") => (
                200,
                serde_json::to_value(self.snapshot()).unwrap_or(json!({"error": "snapshot"})),
            ),
            ("POST", "/api/command") => self.handle_command(body),
            ("POST", "/api/transaction") => self.handle_transaction(body),
            ("POST", "/api/undo") => {
                let error = self.bus.undo().err();
                self.last_error = error.clone();
                let ok = error.is_none();
                (
                    200,
                    serde_json::to_value(ActionResponse {
                        ok,
                        outcome: None,
                        error,
                        snapshot: self.snapshot(),
                    })
                    .unwrap(),
                )
            }
            ("POST", "/api/redo") => {
                let error = self.bus.redo().err();
                self.last_error = error.clone();
                let ok = error.is_none();
                (
                    200,
                    serde_json::to_value(ActionResponse {
                        ok,
                        outcome: None,
                        error,
                        snapshot: self.snapshot(),
                    })
                    .unwrap(),
                )
            }
            ("POST", "/api/suggest-id") => match serde_json::from_str::<SuggestIdRequest>(body) {
                Ok(req) => {
                    let (id, reason_fa) = crate::suggest::suggest_registry_id(
                        &self.bus.project().meta.mod_id,
                        &req.kind,
                        &req.name,
                    );
                    (
                        200,
                        serde_json::to_value(SuggestIdResponse {
                            suggestion: id,
                            reason_fa,
                        })
                        .unwrap(),
                    )
                }
                Err(e) => (400, json!({"error": e.to_string()})),
            },
            ("POST", "/api/demo/load") => {
                self.bus = CommandBus::new(crate::fixture::slice_project());
                self.last_error = None;
                self.focus = None;
                (
                    200,
                    serde_json::to_value(SimpleResponse {
                        ok: true,
                        message_fa: "پروژهٔ نمونه باز شد.".to_string(),
                        snapshot: self.snapshot(),
                    })
                    .unwrap(),
                )
            }
            ("POST", "/api/texture/generate") => {
                match serde_json::from_str::<GenerateTextureRequest>(body) {
                    Ok(req) => {
                        let command = crate::command::Command::GenerateTexture {
                            uuid: req.uuid,
                            generator: req.generator,
                            seed: req.seed,
                            palette: req.palette,
                        };
                        let payload = serde_json::to_string(&CommandRequest {
                            command,
                            actor: Some(Actor::User),
                            labels: None,
                        })
                        .unwrap_or_default();
                        self.handle_command(&payload)
                    }
                    Err(e) => (400, json!({"error": e.to_string()})),
                }
            }
            ("POST", "/api/project/save") => {
                let history = HistoryFile {
                    history: self.bus.history().to_vec(),
                    redo: self.bus.redo_stack().to_vec(),
                };
                match save_manual(&self.project_dir, self.bus.project(), &history) {
                    Ok(_) => {
                        self.saved_revision = self.bus.revision();
                        self.last_error = None;
                        (
                            200,
                            serde_json::to_value(SimpleResponse {
                                ok: true,
                                message_fa: "پروژه ذخیره شد.".to_string(),
                                snapshot: self.snapshot(),
                            })
                            .unwrap(),
                        )
                    }
                    Err(err) => (
                        200,
                        serde_json::to_value(SimpleResponse {
                            ok: false,
                            message_fa: format!("ذخیره نشد: {err}"),
                            snapshot: self.snapshot(),
                        })
                        .unwrap(),
                    ),
                }
            }
            _ => (404, json!({"error": "not found"})),
        };
        (status, value.to_string())
    }

    fn handle_command(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: CommandRequest = match serde_json::from_str(body) {
            Ok(r) => r,
            Err(e) => {
                let snapshot = self.snapshot();
                return (
                    400,
                    serde_json::to_value(ActionResponse {
                        ok: false,
                        outcome: None,
                        error: Some(crate::bus::BusError {
                            code: "bad_request".to_string(),
                            message_fa: "درخواست خراب بود؛ دوباره امتحان کن.".to_string(),
                            field: None,
                            node_uuid: None,
                            detail: e.to_string(),
                        }),
                        snapshot,
                    })
                    .unwrap(),
                );
            }
        };
        match self.bus.apply_transaction(
            vec![req.command],
            req.actor.unwrap_or(Actor::User),
            req.labels.unwrap_or_default(),
        ) {
            Ok(outcome) => {
                self.last_error = None;
                (
                    200,
                    serde_json::to_value(ActionResponse {
                        ok: true,
                        outcome: Some(outcome),
                        error: None,
                        snapshot: self.snapshot(),
                    })
                    .unwrap(),
                )
            }
            Err(err) => {
                self.last_error = Some(err.clone());
                (
                    200,
                    serde_json::to_value(ActionResponse {
                        ok: false,
                        outcome: None,
                        error: Some(err),
                        snapshot: self.snapshot(),
                    })
                    .unwrap(),
                )
            }
        }
    }

    fn handle_transaction(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: TransactionRequest = match serde_json::from_str(body) {
            Ok(r) => r,
            Err(e) => {
                let snapshot = self.snapshot();
                return (
                    400,
                    serde_json::to_value(ActionResponse {
                        ok: false,
                        outcome: None,
                        error: Some(crate::bus::BusError {
                            code: "bad_request".to_string(),
                            message_fa: "درخواست خراب بود؛ دوباره امتحان کن.".to_string(),
                            field: None,
                            node_uuid: None,
                            detail: e.to_string(),
                        }),
                        snapshot,
                    })
                    .unwrap(),
                );
            }
        };
        match self.bus.apply_transaction(
            req.commands,
            req.actor.unwrap_or(Actor::User),
            req.labels.unwrap_or_default(),
        ) {
            Ok(outcome) => {
                self.last_error = None;
                (
                    200,
                    serde_json::to_value(ActionResponse {
                        ok: true,
                        outcome: Some(outcome),
                        error: None,
                        snapshot: self.snapshot(),
                    })
                    .unwrap(),
                )
            }
            Err(err) => {
                self.last_error = Some(err.clone());
                (
                    200,
                    serde_json::to_value(ActionResponse {
                        ok: false,
                        outcome: None,
                        error: Some(err),
                        snapshot: self.snapshot(),
                    })
                    .unwrap(),
                )
            }
        }
    }
}

fn default_agent_view() -> AgentView {
    AgentView {
        available: false,
        key_present: false,
        keyring_ok: false,
        running: false,
        session_cost_cents: 0.0,
        cost_cap_cents: 50.0,
        model: "DeepSeek V4.1 Flash 1214 (free)".to_string(),
        endpoint_host: "unset".to_string(),
        checklist: Vec::new(),
        cursor: None,
        message: "دستیار آماده‌ست؛ بدون کلید هم می‌تونی کارهای نمونه رو ببینی.".to_string(),
        last_error: None,
    }
}

/// Helper used by tests to send a command through the JSON bridge surface.
pub fn parse_labels(_: &TransactionLabels) {}
