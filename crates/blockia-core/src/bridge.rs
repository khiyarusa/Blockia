//! Shared API bridge: devserver (browser preview/screenshots) and Tauri shell
//! both route typed JSON through this same Rust state. The UI never writes
//! project files or state directly.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use serde_json::json;

use crate::api::*;
use crate::bus::{CommandBus, TransactionLabels};
use crate::command::Actor;
use crate::project_io::{HistoryFile, save_manual};

pub struct Bridge {
    pub(crate) bus: CommandBus,
    pub(crate) last_error: Option<crate::bus::BusError>,
    pub(crate) focus: Option<FocusHint>,
    pub(crate) focus_nonce: u64,
    pub(crate) project_dir: PathBuf,
    pub(crate) export: ExportView,
    pub(crate) boot: BootView,
    pub(crate) agent: AgentView,
    pub(crate) saved_revision: u64,
    pub(crate) agent_keyring: std::sync::Arc<dyn crate::agent::AgentKeyring>,
    pub(crate) agent_stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub(crate) agent_base_url: String,
    pub(crate) import_report: Option<crate::import::ImportReport>,
    pub(crate) standalone_view: StandaloneView,
    pub(crate) publish_keyring: std::sync::Arc<dyn crate::publish::PublishKeyring>,
    pub(crate) publish_modrinth_present: bool,
    pub(crate) publish_curseforge_present: bool,
    pub(crate) publish_last_dry_run: Option<crate::publish::PublishDryRunView>,
    pub(crate) publish_last_upload: Option<crate::publish::PublishUploadView>,
    pub(crate) publish_screenshot_path: Option<String>,
    pub(crate) publish_last_message: String,
    pub(crate) share_last_path: Option<String>,
    pub(crate) share_last_format: Option<String>,
    pub(crate) share_last_message: String,
    pub(crate) crash_analysis: Option<crate::crash::CrashAnalysis>,
    pub(crate) playtest_report: Option<crate::playtest::PlaytestReport>,
}

impl Bridge {
    pub fn new_demo() -> Self {
        Self::with_project(crate::fixture::slice_project())
    }

    pub fn new_empty() -> Self {
        Self::with_project(crate::ir::ModProject::empty_slice())
    }

    pub fn new_food_demo() -> Self {
        Self::with_project(crate::fixture::food_project())
    }

    pub fn new_tools_demo() -> Self {
        Self::with_project(crate::fixture::tools_project())
    }

    pub fn new_armor_demo() -> Self {
        Self::with_project(crate::fixture::armor_project())
    }

    pub fn new_family_demo() -> Self {
        Self::with_project(crate::fixture::family_project())
    }

    pub fn new_model_demo() -> Self {
        Self::with_project(crate::fixture::model_project())
    }

    pub fn new_loot_demo() -> Self {
        Self::with_project(crate::fixture::loot_project())
    }

    pub fn new_tag_demo() -> Self {
        Self::with_project(crate::fixture::tag_project())
    }

    pub fn new_tabs_demo() -> Self {
        Self::with_project(crate::fixture::tab_project())
    }

    pub fn new_mob_demo() -> Self {
        Self::with_project(crate::fixture::mob_project())
    }

    pub fn new_mob_model_demo() -> Self {
        Self::with_project(crate::fixture::mob_model_project())
    }
    pub fn new_behavior_demo() -> Self {
        Self::with_project(crate::fixture::behavior_project())
    }
    pub fn new_spawn_demo() -> Self {
        Self::with_project(crate::fixture::spawn_project())
    }
    pub fn new_biome_demo() -> Self {
        Self::with_project(crate::fixture::biome_project())
    }
    pub fn new_worldgen_demo() -> Self {
        Self::with_project(crate::fixture::feature_project())
    }
    pub fn new_enchant_demo() -> Self {
        Self::with_project(crate::fixture::enchant_project())
    }
    pub fn new_effect_demo() -> Self {
        Self::with_project(crate::fixture::effect_project())
    }
    pub fn new_particle_demo() -> Self {
        Self::with_project(crate::fixture::particle_project())
    }
    pub fn new_sound_demo() -> Self {
        Self::with_project(crate::fixture::sound_project())
    }
    pub fn new_gui_demo() -> Self {
        Self::with_project(crate::fixture::gui_project())
    }
    pub fn new_machine_demo() -> Self {
        Self::with_project(crate::fixture::machine_project())
    }
    pub fn new_crop_demo() -> Self {
        Self::with_project(crate::fixture::crop_project())
    }
    pub fn new_fluid_demo() -> Self {
        Self::with_project(crate::fixture::fluid_project())
    }
    pub fn new_command_demo() -> Self {
        Self::with_project(crate::fixture::command_project())
    }
    pub fn new_advancement_demo() -> Self {
        Self::with_project(crate::fixture::advancement_project())
    }
    pub fn new_dimension_demo() -> Self {
        Self::with_project(crate::fixture::dimension_project())
    }
    pub fn new_config_demo() -> Self {
        Self::with_project(crate::fixture::config_project())
    }
    pub fn new_java_demo() -> Self {
        Self::with_project(crate::fixture::direct_java_project())
    }
    pub fn new_fix_loop_demo() -> Self {
        Self::with_project(crate::fixture::fix_loop_project())
    }
    pub fn new_import_demo() -> Self {
        let mut bridge = Self::with_project(crate::fixture::slice_project());
        bridge.load_sample_import();
        bridge
    }
    pub fn new_crash_demo() -> Self {
        let mut bridge = Self::with_project(crate::fixture::crash_project());
        let analysis = crate::crash::analyze(
            bridge.bus.project(),
            "map_color.log",
            include_str!("../../../fixtures/crash/map_color.log"),
        );
        bridge.crash_analysis = Some(analysis);
        bridge
    }
    pub fn new_gametest_demo() -> Self {
        Self::with_project(crate::fixture::gametest_project())
    }
    pub fn new_tutorial_demo() -> Self {
        Self::with_project(crate::fixture::tutorial_project())
    }
    pub fn new_perf_demo() -> Self {
        Self::with_project(crate::fixture::perf_project())
    }
    pub fn new_migration_demo() -> Self {
        Self::with_project(crate::fixture::migration_project())
    }
    pub fn new_profession_demo() -> Self {
        Self::with_project(crate::fixture::profession_project())
    }
    pub fn new_redstone_demo() -> Self {
        Self::with_project(crate::fixture::redstone_project())
    }
    pub fn new_standalone_demo() -> Self {
        let mut bridge = Self::with_project(crate::fixture::standalone_project());
        bridge.refresh_standalone_view();
        bridge.standalone_view.last_message_fa =
            "نمونهٔ خروجی تنها آماده‌ست؛ بزن «تولید بسته‌ها» تا فایل‌ها نوشته بشن.".to_string();
        bridge
    }

    fn with_project(project: crate::ir::ModProject) -> Self {
        let project_dir = std::env::temp_dir().join("blockia-slice-project");
        let keyring: std::sync::Arc<dyn crate::agent::AgentKeyring> =
            std::sync::Arc::new(crate::agent::OsKeyring);
        let mut agent = default_agent_view();
        agent.keyring_ok = keyring.available();
        agent.available = true;
        agent.key_present = keyring.get().ok().flatten().is_some();
        let publish_keyring: std::sync::Arc<dyn crate::publish::PublishKeyring> =
            std::sync::Arc::new(crate::publish::OsPublishKeyring);
        let publish_modrinth_present = publish_keyring
            .get(crate::publish::PublishPlatform::Modrinth)
            .ok()
            .flatten()
            .is_some();
        let publish_curseforge_present = publish_keyring
            .get(crate::publish::PublishPlatform::CurseForge)
            .ok()
            .flatten()
            .is_some();
        Self {
            bus: CommandBus::new(project),
            last_error: None,
            focus: None,
            focus_nonce: 0,
            project_dir,
            export: ExportView {
                loader_target: "fabric".to_string(),
                ..ExportView::default()
            },
            boot: BootView::default(),
            agent,
            saved_revision: 0,
            agent_keyring: keyring,
            agent_stop: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            agent_base_url: "https://api.openai.com/v1/chat/completions".to_string(),
            import_report: None,
            standalone_view: StandaloneView::default(),
            publish_keyring,
            publish_modrinth_present,
            publish_curseforge_present,
            publish_last_dry_run: None,
            publish_last_upload: None,
            publish_screenshot_path: None,
            publish_last_message: String::new(),
            share_last_path: None,
            share_last_format: None,
            share_last_message: String::new(),
            crash_analysis: None,
            playtest_report: None,
        }
    }

    pub fn set_publish_keyring(
        &mut self,
        keyring: std::sync::Arc<dyn crate::publish::PublishKeyring>,
    ) {
        self.publish_modrinth_present = keyring
            .get(crate::publish::PublishPlatform::Modrinth)
            .ok()
            .flatten()
            .is_some();
        self.publish_curseforge_present = keyring
            .get(crate::publish::PublishPlatform::CurseForge)
            .ok()
            .flatten()
            .is_some();
        self.publish_keyring = keyring;
    }

    pub fn set_keyring(&mut self, keyring: std::sync::Arc<dyn crate::agent::AgentKeyring>) {
        self.agent.keyring_ok = keyring.available();
        self.agent.key_present = keyring.get().ok().flatten().is_some();
        self.agent_keyring = keyring;
    }

    pub fn set_stop_flag(&mut self, flag: std::sync::Arc<std::sync::atomic::AtomicBool>) {
        self.agent_stop = flag;
    }

    pub fn stop_flag(&self) -> std::sync::Arc<std::sync::atomic::AtomicBool> {
        self.agent_stop.clone()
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

    pub fn default_export_dir(&self) -> PathBuf {
        if let Some(dir) = &self.export.last_export_dir {
            PathBuf::from(dir)
        } else {
            self.project_dir.join("export")
        }
    }

    pub fn export_preview(&self) -> crate::api::ExportPreview {
        let dir = self.default_export_dir();
        match crate::export::preview(self.bus.project(), &dir) {
            Ok(plan) => crate::api::ExportPreview {
                summary_fa: plan.summary_fa.clone(),
                files: crate::export::plan_to_diff(&plan),
                jar_available: self
                    .export
                    .jar_path
                    .as_ref()
                    .map(|p| std::path::Path::new(p).is_file())
                    .unwrap_or(false),
                jar_path: self.export.jar_path.clone(),
            },
            Err(fail) => crate::api::ExportPreview {
                summary_fa: fail.message_fa,
                files: Vec::new(),
                jar_available: false,
                jar_path: self.export.jar_path.clone(),
            },
        }
    }

    pub(crate) fn publish_view_now(&self) -> crate::publish::PublishView {
        crate::publish::build_view(
            self.bus.project(),
            self.publish_keyring.available(),
            self.publish_modrinth_present,
            self.publish_curseforge_present,
            self.export.jar_path.as_deref(),
            self.publish_last_dry_run.clone(),
            self.publish_last_upload.clone(),
            self.publish_screenshot_path.clone(),
            self.publish_last_message.clone(),
        )
    }

    fn publish_response(&self, ok: bool, message_fa: String) -> (u16, serde_json::Value) {
        (
            200,
            serde_json::to_value(crate::publish::PublishResponse {
                ok,
                message_fa,
                view: self.publish_view_now(),
                snapshot: self.snapshot(),
            })
            .unwrap(),
        )
    }

    pub(crate) fn handle_publish_token(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: crate::publish::PublishTokenRequest = match serde_json::from_str(body) {
            Ok(r) => r,
            Err(e) => return (400, json!({"error": e.to_string()})),
        };
        let token = req.token.trim().to_string();
        let platform = req.platform;
        let result = if token.is_empty() {
            self.publish_keyring
                .delete(platform)
                .map(|_| format!("توکن {} از کیف کلید سیستم پاک شد.", platform.label_fa()))
        } else if !self.publish_keyring.available() {
            Err("کیف کلید سیستم در دسترس نیست؛ توکن رو توی فایل پروژه یا لاگ نمی‌نویسیم.".to_string())
        } else {
            self.publish_keyring.set(platform, &token).map(|_| {
                format!(
                    "توکن {} توی کیف کلید سیستم ذخیره شد؛ توی لاگ و فایل پروژه نوشته نمی‌شه.",
                    platform.label_fa()
                )
            })
        };
        self.publish_modrinth_present = self
            .publish_keyring
            .get(crate::publish::PublishPlatform::Modrinth)
            .ok()
            .flatten()
            .is_some();
        self.publish_curseforge_present = self
            .publish_keyring
            .get(crate::publish::PublishPlatform::CurseForge)
            .ok()
            .flatten()
            .is_some();
        match result {
            Ok(msg) => {
                self.publish_last_message = msg.clone();
                self.publish_response(true, msg)
            }
            Err(msg) => {
                self.publish_last_message = msg.clone();
                self.publish_response(false, msg)
            }
        }
    }

    pub(crate) fn handle_publish_dry_run(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: crate::publish::PublishDryRunRequest = match serde_json::from_str(body) {
            Ok(r) => r,
            Err(e) => return (400, json!({"error": e.to_string()})),
        };
        match crate::publish::dry_run(
            self.bus.project(),
            req.platform,
            self.export.jar_path.as_deref(),
        ) {
            Ok((dry, _)) => {
                self.publish_last_dry_run = Some(dry.clone());
                self.publish_last_message = dry.message_fa.clone();
                self.publish_response(true, dry.message_fa)
            }
            Err(msg) => {
                self.publish_last_dry_run = Some(crate::publish::PublishDryRunView {
                    platform: req.platform,
                    ok: false,
                    payload_json: String::new(),
                    payload_hash: String::new(),
                    message_fa: msg.clone(),
                });
                self.publish_last_message = msg.clone();
                self.publish_response(false, msg)
            }
        }
    }

    pub(crate) fn handle_publish_upload(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: crate::publish::PublishUploadRequest = match serde_json::from_str(body) {
            Ok(r) => r,
            Err(e) => return (400, json!({"error": e.to_string()})),
        };
        let view = self.publish_view_now();
        if let Err(msg) = crate::publish::upload_gate(&view, req.platform, req.confirm) {
            self.publish_last_upload = Some(crate::publish::PublishUploadView {
                platform: req.platform,
                confirmed: req.confirm,
                status: "blocked".to_string(),
                message_fa: msg.clone(),
            });
            self.publish_last_message = msg.clone();
            return self.publish_response(false, msg);
        }
        let token = match self.publish_keyring.get(req.platform) {
            Ok(Some(t)) => t,
            _ => {
                let msg = format!("توکن {} توی کیف کلید پیدا نشد.", req.platform.label_fa());
                self.publish_last_upload = Some(crate::publish::PublishUploadView {
                    platform: req.platform,
                    confirmed: req.confirm,
                    status: "blocked".to_string(),
                    message_fa: msg.clone(),
                });
                self.publish_last_message = msg.clone();
                return self.publish_response(false, msg);
            }
        };
        let jar = view.jar_path.clone().unwrap_or_default();
        let result = crate::publish::upload_modrinth(
            &view.modrinth_payload_json,
            std::path::Path::new(&jar),
            &token,
        );
        let (ok, status, msg) = match result {
            Ok(m) => (true, "uploaded", m),
            Err(m) => (false, "failed", m),
        };
        self.publish_last_upload = Some(crate::publish::PublishUploadView {
            platform: req.platform,
            confirmed: true,
            status: status.to_string(),
            message_fa: msg.clone(),
        });
        self.publish_last_message = msg.clone();
        self.publish_response(ok, msg)
    }

    pub(crate) fn handle_publish_screenshot(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: crate::publish::PublishScreenshotRequest = match serde_json::from_str(body) {
            Ok(r) => r,
            Err(e) => return (400, json!({"error": e.to_string()})),
        };
        match crate::publish::save_screenshot(&self.project_dir, &req.data_base64) {
            Ok(path) => {
                self.publish_screenshot_path = Some(path.clone());
                let msg = format!("اسکرین‌شات پیش‌نمایش ذخیره شد: {path}");
                self.publish_last_message = msg.clone();
                self.publish_response(true, msg)
            }
            Err(msg) => {
                self.publish_last_message = msg.clone();
                self.publish_response(false, msg)
            }
        }
    }

    pub(crate) fn handle_crash_analyze(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: crate::crash::CrashAnalyzeRequest = match serde_json::from_str(body) {
            Ok(r) => r,
            Err(e) => return (400, json!({"error": e.to_string()})),
        };
        if req.content.len() > 512 * 1024 {
            let snapshot = self.snapshot();
            return (
                200,
                serde_json::to_value(crate::crash::CrashResponse {
                    ok: false,
                    message_fa:
                        "حجم لاگ بیشتر از ۵۱۲ کیلوبایته؛ فقط چند خط آخر یا فایل crash-report رو بده."
                            .to_string(),
                    analysis: None,
                    snapshot,
                })
                .unwrap(),
            );
        }
        if req.content.trim().is_empty() {
            let snapshot = self.snapshot();
            return (
                200,
                serde_json::to_value(crate::crash::CrashResponse {
                    ok: false,
                    message_fa: "اول متن لاگ یا فایل crash-report رو بده تا تحلیل کنم.".to_string(),
                    analysis: None,
                    snapshot,
                })
                .unwrap(),
            );
        }
        let analysis = crate::crash::analyze(
            self.bus.project(),
            if req.file_name.trim().is_empty() {
                "pasted-log"
            } else {
                req.file_name.trim()
            },
            &req.content,
        );
        let msg = analysis.summary_fa.clone();
        self.crash_analysis = Some(analysis.clone());
        let snapshot = self.snapshot();
        (
            200,
            serde_json::to_value(crate::crash::CrashResponse {
                ok: true,
                message_fa: msg,
                analysis: Some(analysis),
                snapshot,
            })
            .unwrap(),
        )
    }

    pub(crate) fn handle_crash_export_bundle(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: crate::crash::CrashBundleExportRequest = serde_json::from_str(body)
            .unwrap_or(crate::crash::CrashBundleExportRequest { dir: None });
        let Some(analysis) = self.crash_analysis.clone() else {
            let snapshot = self.snapshot();
            return (
                200,
                serde_json::to_value(crate::crash::CrashBundleExportResponse {
                    ok: false,
                    message_fa: "اول یه لاگ رو تحلیل کن، بعد گزارش مشکل رو ذخیره کن.".to_string(),
                    path: None,
                    snapshot,
                })
                .unwrap(),
            );
        };
        let dir = req
            .dir
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| self.project_dir.clone());
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("crash-report.txt");
        let result = std::fs::write(&path, analysis.bundle_preview.as_bytes());
        let (ok, message_fa, path_str) = match result {
            Ok(_) => (
                true,
                format!(
                    "گزارش مشکل با مسیرها و توکن‌های پاک‌شده ذخیره شد: {}",
                    path.display()
                ),
                Some(path.to_string_lossy().to_string()),
            ),
            Err(e) => (false, format!("ذخیرهٔ گزارش مشکل نشد: {e}"), None),
        };
        let snapshot = self.snapshot();
        (
            200,
            serde_json::to_value(crate::crash::CrashBundleExportResponse {
                ok,
                message_fa,
                path: path_str,
                snapshot,
            })
            .unwrap(),
        )
    }

    pub(crate) fn handle_share_export(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: crate::share::ShareExportRequest =
            serde_json::from_str(body).unwrap_or(crate::share::ShareExportRequest {
                dir: None,
                format: None,
            });
        let format = req
            .format
            .as_deref()
            .unwrap_or("zip")
            .trim()
            .to_ascii_lowercase();
        if format != "zip" && format != "folder" {
            let snapshot = self.snapshot();
            return (
                200,
                serde_json::to_value(crate::share::ShareExportResponse {
                    ok: false,
                    message_fa: "قالب خروجی اشتراک فقط zip یا folder می‌تونه باشه.".to_string(),
                    path: None,
                    files: crate::share::file_previews(self.bus.project()),
                    snapshot,
                })
                .unwrap(),
            );
        }
        let dir = req
            .dir
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| self.project_dir.join("share"));
        match crate::share::export_share(self.bus.project(), &dir, &format) {
            Ok((path, files)) => {
                self.share_last_path = Some(path.clone());
                self.share_last_format = Some(format.clone());
                let msg = format!(
                    "بستهٔ اشتراک ساخته شد: {} ({} فایل).",
                    path,
                    crate::export::to_fa_digits(files.len())
                );
                self.share_last_message = msg.clone();
                let snapshot = self.snapshot();
                (
                    200,
                    serde_json::to_value(crate::share::ShareExportResponse {
                        ok: true,
                        message_fa: msg,
                        path: Some(path),
                        files,
                        snapshot,
                    })
                    .unwrap(),
                )
            }
            Err(msg) => {
                self.share_last_message = msg.clone();
                let snapshot = self.snapshot();
                (
                    200,
                    serde_json::to_value(crate::share::ShareExportResponse {
                        ok: false,
                        message_fa: msg,
                        path: None,
                        files: crate::share::file_previews(self.bus.project()),
                        snapshot,
                    })
                    .unwrap(),
                )
            }
        }
    }

    pub(crate) fn handle_template_apply(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: crate::share::TemplateApplyRequest = match serde_json::from_str(body) {
            Ok(r) => r,
            Err(e) => return (400, json!({"error": e.to_string()})),
        };
        let outcome = self.bus.apply(
            crate::command::Command::ApplyTemplate {
                template_id: req.template_id.clone(),
            },
            crate::command::Actor::User,
        );
        match outcome {
            Ok(applied) => {
                let msg = format!(
                    "قالب «{}» با {} شیء تازه توی یه تراکنش قابل برگشت اعمال شد.",
                    req.template_id,
                    crate::export::to_fa_digits(applied.created_nodes.len())
                );
                self.share_last_message = msg.clone();
                let snapshot = self.snapshot();
                (
                    200,
                    serde_json::to_value(crate::share::TemplateApplyResponse {
                        ok: true,
                        message_fa: msg,
                        created_ids: applied.created_nodes,
                        snapshot,
                    })
                    .unwrap(),
                )
            }
            Err(err) => {
                self.share_last_message = err.message_fa.clone();
                let snapshot = self.snapshot();
                (
                    200,
                    serde_json::to_value(crate::share::TemplateApplyResponse {
                        ok: false,
                        message_fa: err.message_fa,
                        created_ids: Vec::new(),
                        snapshot,
                    })
                    .unwrap(),
                )
            }
        }
    }

    pub(crate) fn handle_playtest_run(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: crate::playtest::PlaytestRequest = serde_json::from_str(body).unwrap_or_default();
        let dir = req
            .dir
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| crate::playtest::isolated_dir_for(&self.project_dir));
        let jar = req
            .jar_path
            .as_ref()
            .map(PathBuf::from)
            .or_else(|| self.export.jar_path.as_ref().map(PathBuf::from))
            .unwrap_or_else(|| dir.join("missing.jar"));
        let result = crate::playtest::run_preflight(self.bus.project(), &dir, &jar);
        let (ok, message_fa) = match result {
            Ok(report) => {
                let ok = report.state == "passed";
                let msg = report.summary_fa.clone();
                self.playtest_report = Some(report);
                (ok, msg)
            }
            Err(msg) => {
                self.playtest_report = Some(crate::playtest::PlaytestReport {
                    state: "failed".to_string(),
                    mode: "dev-server-asset-preflight".to_string(),
                    summary_fa: msg.clone(),
                    ..Default::default()
                });
                (false, msg)
            }
        };
        let snapshot = self.snapshot();
        let report = self.playtest_report.clone().unwrap_or_default();
        (
            200,
            serde_json::to_value(crate::playtest::PlaytestResponse {
                ok,
                message_fa,
                report,
                snapshot,
            })
            .unwrap(),
        )
    }

    pub(crate) fn handle_migration_apply(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: crate::api::MigrationApplyRequest = serde_json::from_str(body).unwrap_or_default();
        let plan = crate::migration::plan_migration(self.bus.project());
        if !plan.can_apply {
            let snapshot = self.snapshot();
            return (
                200,
                serde_json::to_value(crate::api::MigrationResponse {
                    ok: false,
                    message_fa: "این پروژه از قبل روی هدف فعلیه؛ کاری برای مهاجرت نیست."
                        .to_string(),
                    plan,
                    backup_path: None,
                    snapshot,
                })
                .unwrap(),
            );
        }
        if req.backup == Some(false) {
            let snapshot = self.snapshot();
            return (
                200,
                serde_json::to_value(crate::api::MigrationResponse {
                    ok: false,
                    message_fa: "مهاجرت بدون نسخهٔ پشتیبان انجام نمی‌شه؛ اول پشتیبان گرفته می‌شه."
                        .to_string(),
                    plan,
                    backup_path: None,
                    snapshot,
                })
                .unwrap(),
            );
        }
        let backup_path =
            match crate::migration::write_backup(&self.project_dir, self.bus.project()) {
                Ok(p) => p,
                Err(e) => {
                    let snapshot = self.snapshot();
                    return (
                        200,
                        serde_json::to_value(crate::api::MigrationResponse {
                            ok: false,
                            message_fa: format!("گرفتن نسخهٔ پشتیبان نشد: {e}"),
                            plan,
                            backup_path: None,
                            snapshot,
                        })
                        .unwrap(),
                    );
                }
            };
        let result = self.bus.apply(
            crate::command::Command::RetargetProject {
                pins: crate::migration::current_target_pins(),
            },
            crate::command::Actor::Migration,
        );
        let (ok, message_fa) = match result {
            Ok(_) => (
                true,
                "مهاجرت انجام شد و نسخهٔ پشتیبان قبلش ذخیره شد. حالا خروجی بگیر و تست سرور واقعی رو اجرا کن.".to_string(),
            ),
            Err(err) => (false, err.message_fa.clone()),
        };
        let snapshot = self.snapshot();
        (
            200,
            serde_json::to_value(crate::api::MigrationResponse {
                ok,
                message_fa,
                plan,
                backup_path: Some(backup_path),
                snapshot,
            })
            .unwrap(),
        )
    }

    pub(crate) fn handle_migration_restore(&mut self) -> (u16, serde_json::Value) {
        let backup = match crate::migration::read_backup(&self.project_dir) {
            Ok(p) => p,
            Err(e) => {
                let snapshot = self.snapshot();
                let plan = snapshot.migration_plan.clone();
                return (
                    200,
                    serde_json::to_value(crate::api::MigrationResponse {
                        ok: false,
                        message_fa: format!("نسخهٔ پشتیبان پیدا نشد یا سالم نیست: {e}"),
                        plan,
                        backup_path: None,
                        snapshot,
                    })
                    .unwrap(),
                );
            }
        };
        let backup_path = crate::migration::backup_path(&self.project_dir)
            .to_string_lossy()
            .to_string();
        let result = self.bus.apply(
            crate::command::Command::RestoreProjectBackup { project: backup },
            crate::command::Actor::Migration,
        );
        let (ok, message_fa) = match result {
            Ok(_) => (
                true,
                "نسخهٔ پشتیبان برگشت؛ هدف و محتوای قبلی پروژه برگشتن.".to_string(),
            ),
            Err(err) => (false, err.message_fa.clone()),
        };
        let snapshot = self.snapshot();
        (
            200,
            serde_json::to_value(crate::api::MigrationResponse {
                ok,
                message_fa,
                plan: snapshot.migration_plan.clone(),
                backup_path: Some(backup_path),
                snapshot,
            })
            .unwrap(),
        )
    }

    pub(crate) fn handle_export(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: crate::api::ExportRequest = match serde_json::from_str(body) {
            Ok(r) => r,
            Err(e) => {
                return (400, json!({"error": e.to_string()}));
            }
        };
        let dir = req
            .dir
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| self.default_export_dir());
        let loader = req
            .loader
            .as_deref()
            .unwrap_or("fabric")
            .trim()
            .to_ascii_lowercase();
        if loader != "fabric" && loader != "neoforge" {
            return (
                200,
                serde_json::to_value(ExportResponse {
                    ok: false,
                    message_fa: "لودر خروجی فقط می‌تونه Fabric یا NeoForge باشه.".to_string(),
                    snapshot: self.snapshot(),
                })
                .unwrap(),
            );
        }
        self.export.loader_target = loader.clone();
        match crate::export::export_project_for(
            self.bus.project(),
            &dir,
            req.confirm_overwrite,
            &loader,
        ) {
            Ok(crate::export::ExportAttempt::NeedsConfirm(plan)) => {
                self.export.pending_diff = crate::export::plan_to_diff(&plan);
                self.export.summary_fa = plan.summary_fa.clone();
                let message_fa = if plan
                    .files
                    .iter()
                    .all(|f| f.status == crate::export::FileStatus::Same)
                {
                    "همهٔ فایل‌ها مثل قبل هستن؛ چیزی برای عوض کردن نیست.".to_string()
                } else {
                    "قبل از عوض کردن فایل‌های قبلی، خلاصهٔ تغییرات رو نگاه کن و دوباره تأیید کن."
                        .to_string()
                };
                let snapshot = self.snapshot();
                (
                    200,
                    serde_json::to_value(ExportResponse {
                        ok: false,
                        message_fa,
                        snapshot,
                    })
                    .unwrap(),
                )
            }
            Ok(crate::export::ExportAttempt::Written(written)) => {
                let plan = written.plan;
                let dir_string = plan.dir.display().to_string();
                self.export.last_export_dir = Some(dir_string);
                self.export.files_changed = plan.changed + plan.new + plan.removed;
                self.export.files_same = plan.same;
                self.export.summary_fa = plan.summary_fa.clone();
                self.export.pending_diff.clear();
                let mut ok = true;
                let mut message_fa = if written.files_written == 0 {
                    "فایل‌ها از قبل به‌روز بودن؛ چیزی عوض نشد.".to_string()
                } else {
                    format!(
                        "{} فایل سورس مود ساخته شد. {}",
                        crate::export::to_fa_digits(written.files_written),
                        plan.summary_fa
                    )
                };
                if req.build {
                    self.export.build_status = "building".to_string();
                    self.export.build_message_fa = "در حال کامپایل و بسته‌بندی jar…".to_string();
                    let outcome = crate::export::run_gradle_build(
                        &plan.dir,
                        &self.bus.project().meta.mod_id,
                        600,
                    );
                    self.export.build_status = if outcome.ok {
                        "success".to_string()
                    } else {
                        "failed".to_string()
                    };
                    self.export.build_message_fa = outcome.message_fa.clone();
                    self.export.log_tail = outcome.log_tail;
                    self.export.jar_path = outcome.jar_path;
                    ok = outcome.ok;
                    message_fa = outcome.message_fa;
                } else {
                    self.export.build_status = "idle".to_string();
                    self.export.build_message_fa =
                        "سورس‌ها آماده‌ست؛ برای ساختن jar دکمهٔ «بساز» رو بزن.".to_string();
                }
                let snapshot = self.snapshot();
                (
                    200,
                    serde_json::to_value(ExportResponse {
                        ok,
                        message_fa,
                        snapshot,
                    })
                    .unwrap(),
                )
            }
            Err(fail) => {
                self.last_error = Some(crate::bus::BusError {
                    code: "export".to_string(),
                    message_fa: fail.message_fa.clone(),
                    field: None,
                    node_uuid: None,
                    detail: fail.detail,
                });
                self.export.pending_diff.clear();
                self.export.summary_fa = fail.message_fa.clone();
                let snapshot = self.snapshot();
                (
                    200,
                    serde_json::to_value(ExportResponse {
                        ok: false,
                        message_fa: fail.message_fa,
                        snapshot,
                    })
                    .unwrap(),
                )
            }
        }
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
        let mut tag_files = std::collections::BTreeMap::new();
        for (path, bytes) in crate::codegen::project_tag_files(project) {
            tag_files.insert(path, String::from_utf8_lossy(&bytes).to_string());
        }
        let mut loot_json = std::collections::BTreeMap::new();
        for table in project.loot_tables() {
            loot_json.insert(
                table.uuid.clone(),
                serde_json::to_string_pretty(&crate::loot::loot_table_json(
                    table,
                    &project.meta.mod_id,
                ))
                .unwrap_or_default(),
            );
        }
        let mut biome_json = std::collections::BTreeMap::new();
        for biome in project.biomes() {
            biome_json.insert(
                biome.uuid.clone(),
                serde_json::to_string_pretty(&crate::biome::biome_json(biome)).unwrap_or_default(),
            );
        }
        let mut feature_json = std::collections::BTreeMap::new();
        for feature in project.features() {
            let preview = serde_json::json!({
                "configured": crate::worldgen::feature_configured_json(feature),
                "placed": crate::worldgen::feature_placed_json(feature, &project.meta.mod_id),
                "summary": crate::worldgen::feature_summary(feature)
            });
            feature_json.insert(
                feature.uuid.clone(),
                serde_json::to_string_pretty(&preview).unwrap_or_default(),
            );
        }
        let mut structure_json = std::collections::BTreeMap::new();
        for structure in project.structures() {
            let files = crate::worldgen::structure_json_files(structure, &project.meta.mod_id);
            let path = crate::ir::registry_path(&structure.id).unwrap_or(&structure.id);
            let mut preview = serde_json::Map::new();
            for (name, file_path) in [
                (
                    "structure",
                    format!(
                        "data/{}/worldgen/structure/{path}.json",
                        project.meta.mod_id
                    ),
                ),
                (
                    "structure_set",
                    format!(
                        "data/{}/worldgen/structure_set/{path}.json",
                        project.meta.mod_id
                    ),
                ),
                (
                    "template_pool",
                    format!(
                        "data/{}/worldgen/template_pool/{path}/start.json",
                        project.meta.mod_id
                    ),
                ),
                (
                    "biome_tag",
                    format!(
                        "data/{}/tags/worldgen/biome/has_structure/{path}.json",
                        project.meta.mod_id
                    ),
                ),
            ] {
                if let Some(bytes) = files.get(&file_path) {
                    if let Ok(value) = serde_json::from_slice::<serde_json::Value>(bytes) {
                        preview.insert(name.to_string(), value);
                    }
                }
            }
            preview.insert(
                "template".to_string(),
                serde_json::json!({
                    "nbt": format!("data/{}/structure/{path}.nbt", project.meta.mod_id),
                    "size": structure.template_size(),
                    "blocks": structure.blocks,
                    "loot_table": structure.loot_table
                }),
            );
            preview.insert(
                "summary".to_string(),
                serde_json::Value::String(crate::worldgen::structure_summary(structure)),
            );
            structure_json.insert(
                structure.uuid.clone(),
                serde_json::to_string_pretty(&serde_json::Value::Object(preview))
                    .unwrap_or_default(),
            );
        }
        let mut enchant_json = std::collections::BTreeMap::new();
        let mut enchant_curves = std::collections::BTreeMap::new();
        for enchantment in project.enchantments() {
            enchant_json.insert(
                enchantment.uuid.clone(),
                serde_json::to_string_pretty(&crate::enchant::enchantment_json(enchantment))
                    .unwrap_or_default(),
            );
            enchant_curves.insert(
                enchantment.uuid.clone(),
                crate::enchant::cost_curve(enchantment),
            );
        }
        let mut particle_preview = std::collections::BTreeMap::new();
        for particle in project.particles() {
            particle_preview.insert(
                particle.uuid.clone(),
                crate::particle::particle_preview(project, particle),
            );
        }
        let mut sound_preview = std::collections::BTreeMap::new();
        for sound in project.sounds() {
            sound_preview.insert(
                sound.uuid.clone(),
                crate::sound::sound_preview(project, sound),
            );
        }
        let mut gui_preview = std::collections::BTreeMap::new();
        for gui in project.guis() {
            gui_preview.insert(gui.uuid.clone(), crate::gui::gui_preview(project, gui));
        }
        let mut profession_preview = std::collections::BTreeMap::new();
        for node in project.professions() {
            profession_preview.insert(
                node.uuid.clone(),
                crate::profession::profession_preview(project, node),
            );
        }
        let mut redstone_preview = std::collections::BTreeMap::new();
        for node in project.redstones() {
            redstone_preview.insert(node.uuid.clone(), crate::redstone::redstone_preview(node));
        }
        let mut machine_preview = std::collections::BTreeMap::new();
        for machine in project.machines() {
            machine_preview.insert(
                machine.uuid.clone(),
                crate::machine::machine_preview(project, machine),
            );
        }
        let mut crop_preview = std::collections::BTreeMap::new();
        for crop in project.crops() {
            crop_preview.insert(crop.uuid.clone(), crate::crop::crop_preview(crop));
        }
        let mut fluid_preview = std::collections::BTreeMap::new();
        for fluid in project.fluids() {
            fluid_preview.insert(fluid.uuid.clone(), crate::fluid::fluid_preview(fluid));
        }
        let mut command_preview = std::collections::BTreeMap::new();
        for command in project.commands() {
            command_preview.insert(
                command.uuid.clone(),
                crate::command_tree::command_preview(command),
            );
        }
        let mut advancement_preview = std::collections::BTreeMap::new();
        for advancement in project.advancements() {
            advancement_preview.insert(
                advancement.uuid.clone(),
                crate::advancement::advancement_preview(project, advancement),
            );
        }
        let mut dimension_preview = std::collections::BTreeMap::new();
        for dimension in project.dimensions() {
            dimension_preview.insert(
                dimension.uuid.clone(),
                crate::dimension::dimension_preview(project, dimension),
            );
        }
        let mut config_preview = std::collections::BTreeMap::new();
        for key in project.config_keys() {
            config_preview.insert(
                key.uuid.clone(),
                crate::config::config_preview(project, key),
            );
        }
        let mut direct_java_preview = std::collections::BTreeMap::new();
        for file in project.direct_javas() {
            direct_java_preview.insert(
                file.uuid.clone(),
                crate::direct_java::direct_java_preview(project, file),
            );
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
            target_matrix: crate::target::capability_matrix_for(self.bus.project()),
            migration_plan: crate::migration::plan_migration(self.bus.project()),
            publish: self.publish_view_now(),
            crash_analysis: self.crash_analysis.clone(),
            playtest: crate::playtest::build_view(self.playtest_report.clone(), &self.boot).0,
            playtest_note_fa: crate::playtest::build_view(self.playtest_report.clone(), &self.boot)
                .1,
            share: crate::share::build_view(
                self.bus.project(),
                self.share_last_path.clone(),
                self.share_last_format.clone(),
                self.share_last_message.clone(),
            ),
            app_name: crate::APP_NAME.to_string(),
            agent: self.agent.clone(),
            export: self.export.clone(),
            boot: self.boot.clone(),
            focus: self.focus.clone(),
            block_tags,
            loot_json,
            tag_files,
            lang_report: crate::language::lang_report(project),
            spawn_preview: crate::spawn::spawn_preview(project),
            biome_json,
            feature_json,
            structure_json,
            enchant_json,
            enchant_curves,
            particle_preview,
            sound_preview,
            gui_preview,
            machine_preview,
            redstone_preview,
            profession_preview,
            crop_preview,
            fluid_preview,
            command_preview,
            advancement_preview,
            dimension_preview,
            config_preview,
            direct_java_preview,
            import_report: self.import_report.clone(),
            standalone: self.standalone_view.clone(),
            last_error: self.last_error.clone(),
        }
    }

    pub fn refresh_standalone_view(&mut self) -> StandaloneView {
        let plan = crate::standalone::analyze_standalone(self.bus.project());
        let base = plan.view;
        let prev = std::mem::take(&mut self.standalone_view);
        self.standalone_view = StandaloneView {
            datapack_format: base.datapack_format,
            resourcepack_format: base.resourcepack_format,
            datapack_files: base.datapack_files,
            resourcepack_files: base.resourcepack_files,
            datapack_zip_name: base.datapack_zip_name,
            resourcepack_zip_name: base.resourcepack_zip_name,
            warnings: base.warnings,
            capabilities: base.capabilities,
            summary_fa: base.summary_fa,
            provenance_fa: base.provenance_fa,
            last_dir: prev.last_dir,
            last_message_fa: prev.last_message_fa,
            last_ok: prev.last_ok,
            boot: prev.boot,
        };
        self.standalone_view.clone()
    }

    fn handle_standalone_export(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: StandaloneExportRequest = serde_json::from_str(body).unwrap_or_default();
        let dir = req
            .dir
            .map(PathBuf::from)
            .unwrap_or_else(|| crate::standalone::default_standalone_dir(&self.project_dir));
        self.refresh_standalone_view();
        match crate::standalone::export_standalone(self.bus.project(), &dir, req.confirm_overwrite)
        {
            Ok(outcome) => {
                let ok = !outcome.needs_confirm;
                let message = outcome.message_fa();
                self.standalone_view.last_dir = Some(dir.display().to_string());
                self.standalone_view.last_message_fa = message.clone();
                self.standalone_view.last_ok = ok;
                (
                    200,
                    serde_json::to_value(SimpleResponse {
                        ok,
                        message_fa: message,
                        snapshot: self.snapshot(),
                    })
                    .unwrap(),
                )
            }
            Err(message) => {
                self.standalone_view.last_message_fa = message.clone();
                self.standalone_view.last_ok = false;
                (
                    200,
                    serde_json::to_value(SimpleResponse {
                        ok: false,
                        message_fa: message,
                        snapshot: self.snapshot(),
                    })
                    .unwrap(),
                )
            }
        }
    }

    fn handle_standalone_boot(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: StandaloneBootRequest = serde_json::from_str(body).unwrap_or_default();
        self.standalone_view.boot = StandaloneBootView {
            state: "running".to_string(),
            message_fa: "در حال بالا آوردن سرور وانیلا برای تست بستهٔ داده…".to_string(),
            ..StandaloneBootView::default()
        };
        let view = crate::boot::run_vanilla_datapack_boot(
            self.bus.project(),
            req.timeout_secs.unwrap_or(180),
        );
        let ok = view.state == "passed";
        let message_fa = view.message_fa.clone();
        self.standalone_view.boot = view;
        (
            200,
            serde_json::to_value(SimpleResponse {
                ok,
                message_fa,
                snapshot: self.snapshot(),
            })
            .unwrap(),
        )
    }

    pub fn load_sample_import(&mut self) {
        let bytes = include_bytes!("../../../fixtures/sample-datapack.zip");
        let report = crate::import::analyze_zip("sample-datapack.zip", bytes);
        self.import_report = Some(report);
    }

    fn handle_import_analyze(&mut self, body: &str) -> (u16, serde_json::Value) {
        let req: ImportAnalyzeRequest = match serde_json::from_str(body) {
            Ok(r) => r,
            Err(e) => {
                let msg = format!("درخواست ورود آرشیو خراب بود: {e}");
                let report = crate::import::ImportReport {
                    ok: false,
                    message_fa: msg.clone(),
                    plan: None,
                };
                self.import_report = Some(report.clone());
                return (
                    400,
                    serde_json::to_value(ImportAnalyzeResponse {
                        ok: false,
                        message_fa: msg,
                        report,
                        snapshot: self.snapshot(),
                    })
                    .unwrap(),
                );
            }
        };
        let bytes = match crate::sound::decode_base64(&req.data_base64) {
            Ok(b) => b,
            Err(_) => {
                let msg = "داده‌های فایل درست نبود (base64 خراب).".to_string();
                let report = crate::import::ImportReport {
                    ok: false,
                    message_fa: msg.clone(),
                    plan: None,
                };
                self.import_report = Some(report.clone());
                return (
                    200,
                    serde_json::to_value(ImportAnalyzeResponse {
                        ok: false,
                        message_fa: msg,
                        report,
                        snapshot: self.snapshot(),
                    })
                    .unwrap(),
                );
            }
        };
        let report = crate::import::analyze_zip(&req.file_name, &bytes);
        let ok = report.ok;
        let msg = report.message_fa.clone();
        self.import_report = Some(report.clone());
        (
            200,
            serde_json::to_value(ImportAnalyzeResponse {
                ok,
                message_fa: msg,
                report,
                snapshot: self.snapshot(),
            })
            .unwrap(),
        )
    }

    pub fn handle(&mut self, method: &str, path: &str, body: &str) -> (u16, String) {
        let clean_path = path.split('?').next().unwrap_or(path);
        let (status, value) = match (method, clean_path) {
            ("POST", p) if p.starts_with("/api/agent/") => self.handle_agent(p, body),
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
            ("POST", "/api/search") => match serde_json::from_str::<SearchRequest>(body) {
                Ok(req) => (
                    200,
                    serde_json::to_value(crate::search::search_project(
                        self.bus.project(),
                        &req.query,
                        req.kind.as_deref(),
                    ))
                    .unwrap(),
                ),
                Err(e) => (400, json!({"error": e.to_string()})),
            },
            ("POST", "/api/java/diagnose") => {
                match serde_json::from_str::<DiagnoseJavaRequest>(body) {
                    Ok(req) => {
                        let diagnostics = crate::direct_java::diagnose_java(&req.source);
                        let ok = diagnostics.iter().all(|d| d.severity != "error");
                        (
                            200,
                            serde_json::to_value(DiagnoseJavaResponse { ok, diagnostics }).unwrap(),
                        )
                    }
                    Err(e) => (400, json!({"error": e.to_string()})),
                }
            }
            ("POST", "/api/lang/preview") => match serde_json::from_str::<LangPreviewRequest>(body)
            {
                Ok(req) => (
                    200,
                    serde_json::to_value(LangPreviewResponse {
                        fa_plural: crate::language::fa_plural(&req.word),
                        fa_count: crate::language::fa_count(req.count, &req.word),
                        en_plural: crate::language::en_plural(&req.word, req.count),
                        en_count: crate::language::en_count(req.count, &req.word),
                    })
                    .unwrap(),
                ),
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
            ("POST", "/api/loot/simulate") => match serde_json::from_str::<LootSimRequest>(body) {
                Ok(req) => {
                    if let Some(table) = self.bus.project().loot_table(&req.uuid) {
                        let (total_weight, chances, drops) =
                            crate::loot::simulate(table, req.seed.unwrap_or(42));
                        let mut entries = Vec::new();
                        for (pi, pool) in table.pools.iter().enumerate() {
                            for (ei, e) in pool.entries.iter().enumerate() {
                                let pct = chances
                                    .iter()
                                    .find(|(p, i, _)| *p == pi && *i == ei)
                                    .map(|(_, _, pct)| *pct)
                                    .unwrap_or(0.0);
                                entries.push(LootSimEntry {
                                    item: e.item.clone(),
                                    weight: e.weight,
                                    chance_percent: pct,
                                    min: e.min,
                                    max: e.max,
                                    fortune_bonus: e.fortune_bonus,
                                    silk_touch: e.silk_touch,
                                    killed_by_player: e.killed_by_player,
                                });
                            }
                        }
                        let sample: Vec<LootDrop> = drops
                            .into_iter()
                            .map(|(item, count)| LootDrop { item, count })
                            .collect();
                        (
                            200,
                            serde_json::to_value(LootSimResponse {
                                ok: true,
                                message_fa: format!(
                                    "شبیه‌سازی قرعه با دانهٔ {} انجام شد؛ {} آیتم درآمد.",
                                    req.seed.unwrap_or(42),
                                    sample.len()
                                ),
                                total_weight,
                                entries,
                                sample,
                            })
                            .unwrap(),
                        )
                    } else {
                        (
                            200,
                            serde_json::to_value(LootSimResponse {
                                ok: false,
                                message_fa: "این جدول لوت پیدا نشد.".to_string(),
                                total_weight: 0,
                                entries: vec![],
                                sample: vec![],
                            })
                            .unwrap(),
                        )
                    }
                }
                Err(e) => (400, json!({"error": e.to_string()})),
            },
            ("GET", "/api/standalone/preview") => {
                let view = self.refresh_standalone_view();
                (200, serde_json::to_value(view).unwrap())
            }
            ("POST", "/api/standalone/export") => self.handle_standalone_export(body),
            ("POST", "/api/standalone/boot") => self.handle_standalone_boot(body),
            ("POST", "/api/import/analyze") => self.handle_import_analyze(body),
            ("GET", "/api/export/preview") => {
                let preview = self.export_preview();
                (200, serde_json::to_value(preview).unwrap())
            }
            ("POST", "/api/export") => self.handle_export(body),
            ("POST", "/api/migration/apply") => self.handle_migration_apply(body),
            ("POST", "/api/crash/analyze") => self.handle_crash_analyze(body),
            ("POST", "/api/crash/export") => self.handle_crash_export_bundle(body),
            ("POST", "/api/playtest/run") => self.handle_playtest_run(body),
            ("GET", "/api/gametest/report") => {
                let report = crate::gametest::evaluate(self.bus.project(), &self.boot);
                let message_fa = report.summary_fa.clone();
                (
                    200,
                    serde_json::to_value(crate::gametest::GameTestReportResponse {
                        ok: true,
                        message_fa,
                        report,
                    })
                    .unwrap(),
                )
            }
            ("GET", "/api/perf/report") => {
                let boot_ms = if self.boot.state == "passed" && self.boot.duration_ms > 0 {
                    Some(self.boot.duration_ms)
                } else {
                    None
                };
                let report = crate::perf::report(self.bus.project(), boot_ms);
                let message_fa = report.summary_fa.clone();
                (
                    200,
                    serde_json::to_value(crate::perf::PerfReportResponse {
                        ok: true,
                        message_fa,
                        report,
                    })
                    .unwrap(),
                )
            }
            ("POST", "/api/share/export") => self.handle_share_export(body),
            ("POST", "/api/templates/apply") => self.handle_template_apply(body),
            ("POST", "/api/publish/token") => self.handle_publish_token(body),
            ("POST", "/api/publish/dry-run") => self.handle_publish_dry_run(body),
            ("POST", "/api/publish/upload") => self.handle_publish_upload(body),
            ("POST", "/api/publish/screenshot") => self.handle_publish_screenshot(body),
            ("POST", "/api/migration/restore") => self.handle_migration_restore(),
            ("POST", "/api/boot/run") => {
                let req: BootRunRequest = serde_json::from_str(body).unwrap_or_default();
                let dir = req
                    .dir
                    .as_ref()
                    .map(PathBuf::from)
                    .or_else(|| self.export.last_export_dir.clone().map(PathBuf::from))
                    .unwrap_or_else(|| self.default_export_dir());
                let jar = req
                    .jar
                    .as_ref()
                    .map(PathBuf::from)
                    .or_else(|| self.export.jar_path.clone().map(PathBuf::from));
                self.boot = BootView {
                    state: "running".to_string(),
                    message_fa: "در حال بالا آوردن سرور تست Fabric…".to_string(),
                    ..BootView::default()
                };
                let view = crate::boot::run_boot_test(
                    self.bus.project(),
                    &dir,
                    jar.as_deref(),
                    req.timeout_secs.unwrap_or(180),
                );
                let ok = view.state == "passed";
                let message_fa = view.message_fa.clone();
                self.boot = view;
                (
                    200,
                    serde_json::to_value(SimpleResponse {
                        ok,
                        message_fa,
                        snapshot: self.snapshot(),
                    })
                    .unwrap(),
                )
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
        let actor = req.actor.unwrap_or(Actor::User);
        if actor == Actor::User && self.agent.running {
            self.agent_stop.store(true, Ordering::SeqCst);
            self.agent.message = "چون خودت دستی تغییر دادی، دستیار موقتاً وایساد.".to_string();
            self.agent.tool_log.push(crate::api::AgentToolLog {
                tool: "manual_pause".to_string(),
                label_fa: "توقف با ویرایش دستی".to_string(),
                ok: true,
                detail_fa: "کاربر دستی پروژه رو تغییر داد؛ دستیار متوقف شد.".to_string(),
            });
        }
        match self
            .bus
            .apply_transaction(vec![req.command], actor, req.labels.unwrap_or_default())
        {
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
        tool_log: Vec::new(),
        pending_proposal: None,
        fix_loop: AgentFixLoopView::default(),
    }
}

/// Helper used by tests to send a command through the JSON bridge surface.
pub fn parse_labels(_: &TransactionLabels) {}
