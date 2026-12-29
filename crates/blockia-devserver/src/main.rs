use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use blockia_core::bridge::Bridge;
use tiny_http::{Header, Request, Response, Server, StatusCode};

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("woff2") => "font/woff2",
        Some("json") => "application/json; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn json_response(body: String, status: u16) -> Response<std::io::Cursor<Vec<u8>>> {
    let header = Header::from_bytes(
        &b"Content-Type"[..],
        &b"application/json; charset=utf-8"[..],
    )
    .unwrap();
    Response::from_string(body)
        .with_header(header)
        .with_status_code(StatusCode(status))
}

fn find_file(dist: &Path, url_path: &str) -> Option<PathBuf> {
    let clean = url_path.trim_start_matches('/');
    if clean.contains("..") {
        return None;
    }
    let candidate = if clean.is_empty() {
        dist.join("index.html")
    } else {
        dist.join(clean)
    };
    if candidate.is_file() {
        Some(candidate)
    } else if !clean.starts_with("api/") && dist.join("index.html").is_file() {
        Some(dist.join("index.html"))
    } else {
        None
    }
}

fn main() {
    let mut port: u16 = 4173;
    let mut dist = PathBuf::from("frontend/dist");
    let mut demo = false;
    let mut food_demo = false;
    let mut tools_demo = false;
    let mut armor_demo = false;
    let mut family_demo = false;
    let mut model_demo = false;
    let mut loot_demo = false;
    let mut tag_demo = false;
    let mut tabs_demo = false;
    let mut mob_demo = false;
    let mut mob_model_demo = false;
    let mut behavior_demo = false;
    let mut spawn_demo = false;
    let mut biome_demo = false;
    let mut worldgen_demo = false;
    let mut enchant_demo = false;
    let mut effect_demo = false;
    let mut particle_demo = false;
    let mut sound_demo = false;
    let mut gui_demo = false;
    let mut machine_demo = false;
    let mut crop_demo = false;
    let mut fluid_demo = false;
    let mut command_demo = false;
    let mut advancement_demo = false;
    let mut dimension_demo = false;
    let mut config_demo = false;
    let mut java_demo = false;
    let mut fix_loop_demo = false;
    let mut import_demo = false;
    let mut standalone_demo = false;
    let mut redstone_demo = false;
    let mut profession_demo = false;
    let mut migration_demo = false;
    let mut perf_demo = false;
    let mut tutorial_demo = false;
    let mut gametest_demo = false;
    let mut crash_demo = false;
    let mut project_dir: Option<PathBuf> = None;
    let mut test_memory_keyring = false;
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--port" if i + 1 < args.len() => {
                port = args[i + 1].parse().unwrap_or(4173);
                i += 1;
            }
            "--dist" if i + 1 < args.len() => {
                dist = PathBuf::from(&args[i + 1]);
                i += 1;
            }
            "--demo" => {
                demo = true;
            }
            "--food-demo" => {
                food_demo = true;
            }
            "--tools-demo" => {
                tools_demo = true;
            }
            "--armor-demo" => {
                armor_demo = true;
            }
            "--family-demo" => {
                family_demo = true;
            }
            "--model-demo" => {
                model_demo = true;
            }
            "--loot-demo" => {
                loot_demo = true;
            }
            "--tag-demo" => {
                tag_demo = true;
            }
            "--tabs-demo" => {
                tabs_demo = true;
            }
            "--mob-demo" => {
                mob_demo = true;
            }
            "--mob-model-demo" => {
                mob_model_demo = true;
            }
            "--behavior-demo" => {
                behavior_demo = true;
            }
            "--spawn-demo" => {
                spawn_demo = true;
            }
            "--biome-demo" => {
                biome_demo = true;
            }
            "--worldgen-demo" => {
                worldgen_demo = true;
            }
            "--enchant-demo" => {
                enchant_demo = true;
            }
            "--effect-demo" => {
                effect_demo = true;
            }
            "--particle-demo" => {
                particle_demo = true;
            }
            "--sound-demo" => {
                sound_demo = true;
            }
            "--gui-demo" => {
                gui_demo = true;
            }
            "--machine-demo" => {
                machine_demo = true;
            }
            "--crop-demo" => {
                crop_demo = true;
            }
            "--fluid-demo" => {
                fluid_demo = true;
            }
            "--command-demo" => {
                command_demo = true;
            }
            "--advancement-demo" => {
                advancement_demo = true;
            }
            "--dimension-demo" => {
                dimension_demo = true;
            }
            "--config-demo" => {
                config_demo = true;
            }
            "--java-demo" => {
                java_demo = true;
            }
            "--fix-loop-demo" => {
                fix_loop_demo = true;
            }
            "--import-demo" => {
                import_demo = true;
            }
            "--standalone-demo" => {
                standalone_demo = true;
            }
            "--redstone-demo" => {
                redstone_demo = true;
            }
            "--profession-demo" => {
                profession_demo = true;
            }
            "--migration-demo" => {
                migration_demo = true;
            }
            "--perf-demo" => {
                perf_demo = true;
            }
            "--tutorial-demo" => {
                tutorial_demo = true;
            }
            "--gametest-demo" => {
                gametest_demo = true;
            }
            "--crash-demo" => {
                crash_demo = true;
            }
            "--test-memory-keyring" => {
                test_memory_keyring = true;
            }
            "--project-dir" if i + 1 < args.len() => {
                project_dir = Some(PathBuf::from(&args[i + 1]));
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    let dist = Arc::new(dist.canonicalize().unwrap_or(dist));
    let mut bridge = if crash_demo {
        Bridge::new_crash_demo()
    } else if gametest_demo {
        Bridge::new_gametest_demo()
    } else if tutorial_demo {
        Bridge::new_tutorial_demo()
    } else if perf_demo {
        Bridge::new_perf_demo()
    } else if migration_demo {
        Bridge::new_migration_demo()
    } else if profession_demo {
        Bridge::new_profession_demo()
    } else if redstone_demo {
        Bridge::new_redstone_demo()
    } else if standalone_demo {
        Bridge::new_standalone_demo()
    } else if import_demo {
        Bridge::new_import_demo()
    } else if fix_loop_demo {
        Bridge::new_fix_loop_demo()
    } else if java_demo {
        Bridge::new_java_demo()
    } else if config_demo {
        Bridge::new_config_demo()
    } else if dimension_demo {
        Bridge::new_dimension_demo()
    } else if advancement_demo {
        Bridge::new_advancement_demo()
    } else if command_demo {
        Bridge::new_command_demo()
    } else if fluid_demo {
        Bridge::new_fluid_demo()
    } else if crop_demo {
        Bridge::new_crop_demo()
    } else if machine_demo {
        Bridge::new_machine_demo()
    } else if gui_demo {
        Bridge::new_gui_demo()
    } else if sound_demo {
        Bridge::new_sound_demo()
    } else if particle_demo {
        Bridge::new_particle_demo()
    } else if effect_demo {
        Bridge::new_effect_demo()
    } else if enchant_demo {
        Bridge::new_enchant_demo()
    } else if worldgen_demo {
        Bridge::new_worldgen_demo()
    } else if biome_demo {
        Bridge::new_biome_demo()
    } else if spawn_demo {
        Bridge::new_spawn_demo()
    } else if behavior_demo {
        Bridge::new_behavior_demo()
    } else if mob_model_demo {
        Bridge::new_mob_model_demo()
    } else if mob_demo {
        Bridge::new_mob_demo()
    } else if tabs_demo {
        Bridge::new_tabs_demo()
    } else if tag_demo {
        Bridge::new_tag_demo()
    } else if loot_demo {
        Bridge::new_loot_demo()
    } else if model_demo {
        Bridge::new_model_demo()
    } else if family_demo {
        Bridge::new_family_demo()
    } else if armor_demo {
        Bridge::new_armor_demo()
    } else if tools_demo {
        Bridge::new_tools_demo()
    } else if food_demo {
        Bridge::new_food_demo()
    } else if demo {
        Bridge::new_demo()
    } else {
        Bridge::new_empty()
    };
    if let Some(dir) = project_dir {
        bridge.set_project_dir(dir);
    }
    let stop_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
    bridge.set_stop_flag(stop_flag.clone());
    if test_memory_keyring {
        bridge.set_keyring(Arc::new(blockia_core::agent::MemoryKeyring::default()));
        bridge.set_publish_keyring(Arc::new(
            blockia_core::publish::MemoryPublishKeyring::default(),
        ));
    }
    let bridge = Arc::new(Mutex::new(bridge));
    let addr = format!("127.0.0.1:{port}");
    let server = Server::http(&addr).expect("bind devserver");
    eprintln!(
        "blockia-devserver listening on http://{addr} (dist {})",
        dist.display()
    );

    for request in server.incoming_requests() {
        let dist = dist.clone();
        let bridge = bridge.clone();
        let stop_flag = stop_flag.clone();
        std::thread::spawn(move || {
            if let Err(err) = handle(request, &dist, &bridge, &stop_flag) {
                eprintln!("request error: {err}");
            }
        });
    }
}

fn handle(
    mut request: Request,
    dist: &Path,
    bridge: &Arc<Mutex<Bridge>>,
    stop_flag: &Arc<std::sync::atomic::AtomicBool>,
) -> Result<(), Box<dyn std::error::Error>> {
    let url = request.url().split('?').next().unwrap_or("/").to_string();
    let method = request.method().as_str().to_string();

    if url.starts_with("/api/") {
        let mut body = String::new();
        if method == "POST" {
            request.as_reader().read_to_string(&mut body)?;
        }
        // Stop must be observable while the agent worker holds the bridge lock.
        if method == "POST" && url == "/api/agent/stop" {
            stop_flag.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        let (status, json) = {
            let mut guard = bridge.lock().map_err(|_| "bridge lock poisoned")?;
            guard.handle(&method, &url, &body)
        };
        request.respond(json_response(json, status))?;
        return Ok(());
    }

    if method == "POST" {
        request.respond(Response::empty(StatusCode(404)))?;
        return Ok(());
    }

    match find_file(dist, &url) {
        Some(file) => {
            let bytes = fs::read(&file)?;
            let header =
                Header::from_bytes(&b"Content-Type"[..], content_type(&file).as_bytes()).unwrap();
            request.respond(Response::from_data(bytes).with_header(header))?;
        }
        None => {
            request.respond(
                Response::from_string("frontend/dist not built").with_status_code(StatusCode(404)),
            )?;
        }
    }
    Ok(())
}
