//! Headless Fabric server boot test (docs/09). Downloads the official Fabric
//! installer/server artifacts into a cache (never into the repo), stages a
//! fresh temporary world, runs the exported mod jar on a real Fabric server,
//! sends console commands to assert registered ids + recipes, and archives the
//! full log.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::api::BootView;
use crate::ir::{ModProject, Node};

const INSTALLER_URL: &str =
    "https://maven.fabricmc.net/net/fabricmc/fabric-installer/2.0.1/fabric-installer-2.0.1.jar";
const FABRIC_API_FILE: &str = "fabric-api-0.170.1+26.4.1.jar";
const FABRIC_API_URL: &str = "https://maven.fabricmc.net/net/fabricmc/fabric-api/fabric-api/0.170.1+26.4.1/fabric-api-0.170.1+26.4.1.jar";

pub struct LogScan {
    pub done_seen: bool,
    pub mod_loaded: bool,
    pub recipe_error: bool,
    pub loot_error: bool,
    pub tag_error: bool,
    pub fatal_errors: Vec<String>,
}

/// Pure log assertion scanner (unit-tested; real boot writes the full log).
pub fn scan_log_text(lines: &[String], mod_id: &str) -> LogScan {
    let mut scan = LogScan {
        done_seen: false,
        mod_loaded: false,
        recipe_error: false,
        loot_error: false,
        tag_error: false,
        fatal_errors: Vec::new(),
    };
    let loaded_marker = format!("Loaded {mod_id} ");
    let mod_line = format!("- {mod_id} ");
    for line in lines {
        if line.contains("Done (") {
            scan.done_seen = true;
        }
        if line.contains(&loaded_marker) || line.trim_start().starts_with(&mod_line) {
            scan.mod_loaded = true;
        }
        let lower = line.to_ascii_lowercase();
        if lower.contains("failed to parse") && lower.contains("recipe")
            || lower.contains("errors in registry minecraft:recipe")
            || lower.contains("failed to load registries")
            || lower.contains("couldn't parse recipe")
            || lower.contains("parsing error loading recipe")
        {
            scan.recipe_error = lower.contains("recipe") || lower.contains("registries");
        }
        if lower.contains("loot table")
            && (lower.contains("failed")
                || lower.contains("couldn't parse")
                || lower.contains("parsing error")
                || lower.contains("errors in registry"))
        {
            scan.loot_error = true;
        }
        if lower.contains("tag")
            && (lower.contains("failed")
                || lower.contains("couldn't parse")
                || lower.contains("parsing error"))
            && (lower.contains("minecraft:tag")
                || lower.contains("tags/")
                || lower.contains("tag "))
        {
            scan.tag_error = true;
        }
        if line.contains("Mixin apply failed")
            || line.contains("Failed to start the minecraft server")
            || line.contains("Could not execute entrypoint")
        {
            scan.fatal_errors.push(line.clone());
        }
    }
    scan
}

fn cache_dir() -> PathBuf {
    std::env::var_os("BLOCKIA_BOOT_CACHE")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("blockia-boot-cache"))
}

fn run_capture(mut cmd: Command, timeout: Duration) -> Result<(bool, String), String> {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("spawn failed: {e}"))?;
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let output = child
                    .wait_with_output()
                    .map_err(|e| format!("wait_with_output: {e}"))?;
                let mut text = String::from_utf8_lossy(&output.stdout).to_string();
                text.push_str(&String::from_utf8_lossy(&output.stderr));
                return Ok((status.success(), text));
            }
            Ok(None) => {
                if Instant::now() > deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("timeout".to_string());
                }
                thread::sleep(Duration::from_millis(150));
            }
            Err(e) => return Err(format!("try_wait: {e}")),
        }
    }
}

fn download(url: &str, dest: &Path) -> Result<(), String> {
    if dest.is_file() && fs::metadata(dest).map(|m| m.len() > 0).unwrap_or(false) {
        return Ok(());
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    let tmp = dest.with_extension("download");
    let mut cmd = Command::new("curl");
    cmd.args([
        "-fsSL",
        "--retry",
        "3",
        "--retry-delay",
        "5",
        "-o",
        &tmp.to_string_lossy(),
        url,
    ]);
    let (ok, text) = run_capture(cmd, Duration::from_secs(180))?;
    if !ok {
        let _ = fs::remove_file(&tmp);
        return Err(format!("download failed for {url}: {}", text.trim()));
    }
    fs::rename(&tmp, dest).map_err(|e| format!("rename {}: {e}", dest.display()))
}

struct BootCache {
    installer: PathBuf,
    fabric_api: PathBuf,
    template: PathBuf,
}

fn ensure_cache() -> Result<BootCache, String> {
    let cache = cache_dir();
    fs::create_dir_all(&cache).map_err(|e| format!("mkdir cache: {e}"))?;
    let installer = cache.join("fabric-installer-2.0.1.jar");
    let fabric_api = cache.join(FABRIC_API_FILE);
    download(INSTALLER_URL, &installer)?;
    download(FABRIC_API_URL, &fabric_api)?;
    let template = cache.join(format!(
        "template-{}-{}",
        crate::TARGET_MINECRAFT,
        crate::TARGET_LOADER
    ));
    if !template.join("fabric-server-launch.jar").is_file() {
        fs::create_dir_all(&template).map_err(|e| format!("mkdir template: {e}"))?;
        let mut cmd = Command::new("java");
        cmd.args([
            "-jar",
            &installer.to_string_lossy(),
            "server",
            "-mcversion",
            crate::TARGET_MINECRAFT,
            "-loader",
            crate::TARGET_LOADER,
            "-downloadMinecraft",
            "-dir",
            &template.to_string_lossy(),
        ]);
        let (ok, text) = run_capture(cmd, Duration::from_secs(420))?;
        if !ok || !template.join("fabric-server-launch.jar").is_file() {
            return Err(format!(
                "Fabric installer failed: {}",
                text.lines().rev().take(6).collect::<Vec<_>>().join(" | ")
            ));
        }
    }
    Ok(BootCache {
        installer,
        fabric_api,
        template,
    })
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .unwrap_or(25565)
}

fn link_or_copy(src: &Path, dst: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(src, dst)
            .map_err(|e| format!("symlink {} -> {}: {e}", dst.display(), src.display()))
    }
    #[cfg(not(unix))]
    {
        fs::copy(src, dst)
            .map(|_| ())
            .map_err(|e| format!("copy {} -> {}: {e}", dst.display(), src.display()))
    }
}

fn find_jar(export_dir: &Path, mod_id: &str) -> Option<PathBuf> {
    let libs = export_dir.join("build/libs");
    let entries = fs::read_dir(libs).ok()?;
    let mut jars: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.ends_with(".jar")
                && !name.ends_with("-sources.jar")
                && !name.ends_with("-dev.jar")
                && !name.ends_with("-javadoc.jar")
        })
        .collect();
    jars.sort();
    jars.iter()
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with(&format!("{mod_id}-")))
                .unwrap_or(false)
        })
        .cloned()
        .or_else(|| jars.last().cloned())
}

fn parse_first_float(text: &str) -> Option<f32> {
    let body = text.rsplit_once(':').map(|(_, b)| b).unwrap_or(text);
    let mut token = String::new();
    let mut started = false;
    for ch in body.chars() {
        if ch.is_ascii_digit() || ch == '.' || (ch == '-' && !started) {
            token.push(ch);
            started = true;
        } else if started {
            break;
        }
    }
    token.parse::<f32>().ok()
}

fn failed(
    message_fa: impl Into<String>,
    log_lines: Vec<String>,
    log_path: Option<String>,
) -> BootView {
    BootView {
        state: "failed".to_string(),
        message_fa: message_fa.into(),
        log_lines,
        log_path,
        ..BootView::default()
    }
}

fn send_command(
    stdin: &mut impl Write,
    rx: &mpsc::Receiver<String>,
    log_lines: &mut Vec<String>,
    command: &str,
    timeout: Duration,
) -> Option<String> {
    if writeln!(stdin, "{command}").is_err() || stdin.flush().is_err() {
        return None;
    }
    let deadline = Instant::now() + timeout;
    let mut last_chat: Option<String> = None;
    while Instant::now() < deadline {
        match rx.recv_timeout(Duration::from_millis(150)) {
            Ok(line) => {
                log_lines.push(line.clone());
                if let Some(rest) = line.split("System chat: ").nth(1) {
                    last_chat = Some(rest.trim().to_string());
                    // Most console command responses arrive as system chat.
                    if !rest.trim().is_empty() {
                        return last_chat;
                    }
                } else if line.contains("has the following entity data")
                    || line.contains("Unable to get")
                    || line.contains("No entity was found")
                    || line.contains("Found no elements")
                    || line.contains("Unknown or incomplete command")
                    || line.contains("Unknown item")
                    || line.contains("Unknown block")
                {
                    return Some(line);
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    last_chat
}

fn sorted_ids(project: &ModProject, kind: &str) -> Vec<String> {
    let mut ids: Vec<String> = project
        .nodes
        .values()
        .filter_map(|n| match (kind, n) {
            ("block", Node::Block(b)) => Some(b.id.clone()),
            ("item", Node::Item(i)) => Some(i.id.clone()),
            ("recipe", Node::Recipe(r)) => Some(r.id.clone()),
            ("mob", Node::Mob(m)) => Some(m.id.clone()),
            _ => None,
        })
        .collect();
    if kind == "item" {
        for armor in project.armor_sets() {
            for (_, id) in armor.piece_ids() {
                ids.push(id);
            }
        }
        for egg in project.spawn_egg_item_ids() {
            ids.push(egg);
        }
    }
    ids.sort();
    ids.dedup();
    ids
}

fn summon_armor_stand_holding(
    stdin: &mut impl Write,
    rx: &mpsc::Receiver<String>,
    log_lines: &mut Vec<String>,
    x: i32,
    z: i32,
    tag: &str,
    item_id: &str,
) -> bool {
    let _ = send_command(
        stdin,
        rx,
        log_lines,
        &format!("setblock {x} 100 {z} minecraft:stone"),
        Duration::from_secs(30),
    );
    let summon = send_command(
        stdin,
        rx,
        log_lines,
        &format!(
            "summon armor_stand {x} 101 {z} {{NoGravity:1b,Tags:[\"{tag}\"],equipment:{{mainhand:{{id:\"{item_id}\",count:1}}}}}}"
        ),
        Duration::from_secs(30),
    )
    .unwrap_or_default();
    summon.contains("Summoned")
}

fn item_predicate_check(
    stdin: &mut impl Write,
    rx: &mpsc::Receiver<String>,
    log_lines: &mut Vec<String>,
    selector: &str,
    predicate: &str,
) -> String {
    let mut response = String::new();
    for attempt in 0..15 {
        response = send_command(
            stdin,
            rx,
            log_lines,
            &format!("execute if items entity {selector} {predicate}"),
            Duration::from_secs(30),
        )
        .unwrap_or_default();
        if !response.contains("No entity was found") {
            break;
        }
        if attempt < 14 {
            thread::sleep(Duration::from_millis(200));
        }
    }
    response
}

/// Run the exported jar on a fresh headless Fabric server and assert that the
/// server reaches Done, the mod loads, every registered id resolves, recipes
/// load, and the server shuts down cleanly.
fn run_machine_reload_phase(
    work: &Path,
    machine_pos: (i32, i32, i32),
    output_item: &str,
    log_lines: &mut Vec<String>,
) -> (bool, bool) {
    let (mx, my, mz) = machine_pos;
    let mut child = match Command::new("java")
        .args([
            "-Xmx1G",
            "-Dblockia.bootProbe=true",
            "-jar",
            "fabric-server-launch.jar",
            "nogui",
        ])
        .current_dir(work)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            log_lines.push(format!("reload spawn java failed: {e}"));
            return (false, false);
        }
    };
    let (tx, rx) = mpsc::channel::<String>();
    if let Some(stdout) = child.stdout.take() {
        let tx2 = tx.clone();
        thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                let _ = tx2.send(line);
            }
        });
    }
    if let Some(stderr) = child.stderr.take() {
        let tx2 = tx.clone();
        thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines().map_while(Result::ok) {
                let _ = tx2.send(format!("[stderr] {line}"));
            }
        });
    }
    drop(tx);
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut done = false;
    while Instant::now() < deadline {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(line) => {
                let is_done = line.contains("Done (");
                log_lines.push(line);
                if is_done {
                    done = true;
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    if !done {
        let _ = child.kill();
        let _ = child.wait();
        log_lines.push("machine reload: server did not reach Done".to_string());
        return (false, false);
    }
    let Some(mut stdin) = child.stdin.take() else {
        log_lines.push("machine reload: missing stdin".to_string());
        return (false, false);
    };
    let _ = send_command(
        &mut stdin,
        &rx,
        log_lines,
        "forceload add 0 0",
        Duration::from_secs(30),
    );
    thread::sleep(Duration::from_millis(700));
    let mut persisted = String::new();
    for _ in 0..12u32 {
        persisted = send_command(
            &mut stdin,
            &rx,
            log_lines,
            &format!("data get block {mx} {my} {mz}"),
            Duration::from_secs(30),
        )
        .unwrap_or_default();
        if persisted.contains(output_item) {
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }
    let persistence_ok = persisted.contains(output_item);
    // Hopper below pulls the persisted output into a chest below it.
    let _ = send_command(
        &mut stdin,
        &rx,
        log_lines,
        &format!("setblock {} {} {} minecraft:stone", mx, my - 3, mz),
        Duration::from_secs(30),
    );
    let _ = send_command(
        &mut stdin,
        &rx,
        log_lines,
        &format!(
            "setblock {} {} {} minecraft:hopper[facing=down,enabled=true]",
            mx,
            my - 1,
            mz
        ),
        Duration::from_secs(30),
    );
    let _ = send_command(
        &mut stdin,
        &rx,
        log_lines,
        &format!("setblock {} {} {} minecraft:chest", mx, my - 2, mz),
        Duration::from_secs(30),
    );
    thread::sleep(Duration::from_millis(2600));
    let mut chest = String::new();
    for _ in 0..24u32 {
        chest = send_command(
            &mut stdin,
            &rx,
            log_lines,
            &format!("data get block {mx} {} {mz}", my - 2),
            Duration::from_secs(30),
        )
        .unwrap_or_default();
        if chest.contains(output_item) {
            break;
        }
        thread::sleep(Duration::from_millis(350));
    }
    let hopper_ok = chest.contains(output_item);
    let _ = writeln!(stdin, "stop");
    let _ = stdin.flush();
    drop(stdin);
    let exit_deadline = Instant::now() + Duration::from_secs(45);
    loop {
        while let Ok(line) = rx.try_recv() {
            log_lines.push(line);
        }
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() > exit_deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                thread::sleep(Duration::from_millis(150));
            }
            Err(_) => break,
        }
    }
    (persistence_ok, hopper_ok)
}

pub fn run_boot_test(
    project: &ModProject,
    export_dir: &Path,
    jar_override: Option<&Path>,
    timeout_secs: u64,
) -> BootView {
    let started = Instant::now();
    let mod_id = &project.meta.mod_id;
    let jar = match jar_override {
        Some(path) if path.is_file() => path.to_path_buf(),
        _ => match find_jar(export_dir, mod_id) {
            Some(path) => path,
            None => {
                return failed(
                    "فایل jar پیدا نشد؛ اول با «بساز و jar بگیر» خروجی رو بساز.",
                    Vec::new(),
                    None,
                );
            }
        },
    };
    let cache = match ensure_cache() {
        Ok(cache) => cache,
        Err(err) => {
            return failed(
                "دانلود ابزار سرور تست نشد. اینترنت رو چک کن و دوباره امتحان کن.",
                vec![format!("boot cache error: {err}")],
                None,
            );
        }
    };
    let _ = &cache.installer;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let work = std::env::temp_dir().join(format!("blockia-boot-{}-{stamp}", std::process::id()));
    if let Err(e) = fs::create_dir_all(work.join("mods")) {
        return failed(
            "ساختن پوشهٔ تست سرور نشد.",
            vec![format!("mkdir work: {e}")],
            None,
        );
    }
    let log_path = work.join("boot.log");
    let log_path_string = log_path.display().to_string();

    let stage_result = (|| -> Result<BootView, String> {
        for name in ["server.jar", "libraries", "fabric-server-launch.jar"] {
            let src = cache.template.join(name);
            let dst = work.join(name);
            if !src.exists() {
                return Err(format!("missing cached server file {name}"));
            }
            link_or_copy(&src, &dst)?;
        }
        let jar_name = jar
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("mod.jar");
        fs::copy(&jar, work.join("mods").join(jar_name))
            .map_err(|e| format!("copy mod jar: {e}"))?;
        fs::copy(&cache.fabric_api, work.join("mods").join("fabric-api.jar"))
            .map_err(|e| format!("copy fabric api: {e}"))?;
        fs::write(work.join("eula.txt"), "eula=true\n").map_err(|e| format!("write eula: {e}"))?;
        let port = free_port();
        let props = format!(
            "online-mode=false\nserver-port={port}\nmax-players=1\nview-distance=4\nsimulation-distance=4\nspawn-protection=0\nlevel-seed=blockia\nlevel-name=world\nmotd=Blockia Boot Test\nenable-status=false\nsync-chunk-writes=false\n"
        );
        fs::write(work.join("server.properties"), props)
            .map_err(|e| format!("write server.properties: {e}"))?;

        let mut child = Command::new("java")
            .args([
                "-Xmx1G",
                "-Dblockia.bootProbe=true",
                "-jar",
                "fabric-server-launch.jar",
                "nogui",
            ])
            .current_dir(&work)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("spawn java: {e}"))?;
        let (tx, rx) = mpsc::channel::<String>();
        if let Some(stdout) = child.stdout.take() {
            let tx2 = tx.clone();
            thread::spawn(move || {
                let reader = BufReader::new(stdout);
                for line in reader.lines().map_while(Result::ok) {
                    let _ = tx2.send(line);
                }
            });
        }
        if let Some(stderr) = child.stderr.take() {
            let tx2 = tx.clone();
            thread::spawn(move || {
                let reader = BufReader::new(stderr);
                for line in reader.lines().map_while(Result::ok) {
                    let _ = tx2.send(format!("[stderr] {line}"));
                }
            });
        }
        drop(tx);

        let mut log_lines: Vec<String> = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(timeout_secs.max(30));
        let mut done_seen = false;
        while Instant::now() < deadline {
            match rx.recv_timeout(Duration::from_millis(200)) {
                Ok(line) => {
                    let is_done = line.contains("Done (");
                    log_lines.push(line);
                    if is_done {
                        done_seen = true;
                        break;
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        if !done_seen {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::write(&log_path, log_lines.join("\n"));
            let mut view = failed(
                "سرور تست تا رسیدن به مرحلهٔ Done بالا نیومد؛ لاگ رو نگاه کن.",
                log_lines.iter().rev().take(80).rev().cloned().collect(),
                Some(log_path_string.clone()),
            );
            view.duration_ms = started.elapsed().as_millis() as u64;
            return Ok(view);
        }

        let mut stdin = child.stdin.take().ok_or("missing stdin")?;
        let _ = send_command(
            &mut stdin,
            &rx,
            &mut log_lines,
            "forceload add 0 0",
            Duration::from_secs(30),
        );
        thread::sleep(Duration::from_millis(700));
        let blocks = sorted_ids(project, "block");
        let items = sorted_ids(project, "item");
        let recipes = sorted_ids(project, "recipe");
        let mut registries_ok = true;
        let mut recipe_commands_ok = true;
        let mut components_ok = true;
        let mut mobs_ok = true;
        let mut worldgen_ok = true;
        let mut enchantments_ok = true;
        let mut effects_ok = true;
        let mut sounds_ok = true;
        let mut machines_ok = true;
        let mut redstones_ok = true;
        let mut professions_ok = true;
        let mut crops_ok = true;
        let mut fluids_ok = true;
        let mut commands_ok = true;
        let mut advancements_ok = true;
        let mut dimensions_ok = true;
        let mut config_ok = true;
        let mut machine_reload_spec: Option<(i32, i32, i32, String)> = None;
        let mut failures: Vec<String> = Vec::new();
        let mut coord = 0i32;
        for id in &blocks {
            let x = (coord % 7) * 2;
            let z = ((coord / 7) % 7) * 2;
            coord += 1;
            let response = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {x} 100 {z} {id}"),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let ok = response.contains("Changed the block") || response.contains("Successfully");
            if !ok {
                registries_ok = false;
                failures.push(format!("{id}: {}", response.trim()));
            }
        }
        for id in &items {
            let x = (coord % 7) * 2;
            let z = ((coord / 7) % 7) * 2;
            coord += 1;
            let response = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("summon item {x} 100 {z} {{Item:{{id:\"{id}\",count:1}}}}"),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let ok = response.contains("Summoned");
            if !ok {
                registries_ok = false;
                failures.push(format!("{id}: {}", response.trim()));
            }
        }
        // Enchantment harness: apply each data-driven enchantment to a held
        // item on a summoned mob via /enchant and assert the enchantment id
        // appears in the entity's item data.
        let mut ench_index = 0usize;
        for enchantment in project.enchantments() {
            let tag = format!("blockia_ench_{ench_index}");
            ench_index += 1;
            let wear_armor = enchantment.slots.iter().any(|s| {
                matches!(
                    s,
                    crate::ir::EnchantSlot::Armor
                        | crate::ir::EnchantSlot::Head
                        | crate::ir::EnchantSlot::Chest
                        | crate::ir::EnchantSlot::Legs
                        | crate::ir::EnchantSlot::Feet
                )
            });
            let item = if wear_armor {
                "minecraft:diamond_chestplate"
            } else {
                "minecraft:diamond_sword"
            };
            let x = (coord % 7) * 2;
            let z = ((coord / 7) % 7) * 2;
            coord += 1;
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {x} 100 {z} minecraft:stone"),
                Duration::from_secs(30),
            );
            let mut summon = String::new();
            let mut exists = String::new();
            for attempt in 0..5u32 {
                summon = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!(
                        "summon zombie {x} 101 {z} {{NoGravity:1b,Tags:[\"{tag}\"],equipment:{{mainhand:{{id:\"{item}\",count:1}}}}}}"
                    ),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if !summon.contains("Summoned") {
                    thread::sleep(Duration::from_millis(400));
                    continue;
                }
                for _ in 0..8u32 {
                    exists = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        &format!("execute if entity @e[tag={tag},limit=1]"),
                        Duration::from_secs(30),
                    )
                    .unwrap_or_default();
                    if exists.contains("Test passed") {
                        break;
                    }
                    thread::sleep(Duration::from_millis(250));
                }
                if exists.contains("Test passed") {
                    break;
                }
                let _ = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("kill @e[tag={tag}]"),
                    Duration::from_secs(30),
                );
                if attempt < 4 {
                    thread::sleep(Duration::from_millis(400));
                }
            }
            let level = enchantment.max_level.clamp(1, 2);
            let mut applied = String::new();
            let mut data = String::new();
            for attempt in 0..5u32 {
                applied = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("enchant @e[tag={tag},limit=1] {} {level}", enchantment.id),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                data = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("data get entity @e[tag={tag},limit=1] equipment"),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if data.contains(&enchantment.id) {
                    break;
                }
                if attempt < 4 {
                    thread::sleep(Duration::from_millis(400));
                }
            }
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("kill @e[tag={tag}]"),
                Duration::from_secs(30),
            );
            let applied_ok = summon.contains("Summoned")
                && exists.contains("Test passed")
                && (applied.contains("Enchanted")
                    || applied.contains("Applied")
                    || applied.to_ascii_lowercase().contains("enchant"));
            if !applied_ok || !data.contains(&enchantment.id) {
                enchantments_ok = false;
                failures.push(format!(
                    "{}: enchant apply/data failed ({} | {})",
                    enchantment.id,
                    applied.trim(),
                    data.trim()
                ));
            }
        }
        // Mob-effect harness: apply each custom effect to a summoned mob,
        // assert it appears in active_effects and (for tick effects) observe
        // health change from real server ticking.
        let mut effect_index = 0usize;
        for effect in project.effects() {
            let tag = format!("blockia_effect_{effect_index}");
            effect_index += 1;
            let x = (coord % 7) * 2;
            let z = ((coord / 7) % 7) * 2;
            coord += 1;
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {x} 100 {z} minecraft:stone"),
                Duration::from_secs(30),
            );
            let mut summon = String::new();
            let mut exists = String::new();
            for attempt in 0..5u32 {
                summon = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("summon zombie {x} 101 {z} {{NoGravity:1b,Tags:[\"{tag}\"]}}"),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if !summon.contains("Summoned") {
                    thread::sleep(Duration::from_millis(400));
                    continue;
                }
                for _ in 0..8u32 {
                    exists = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        &format!("execute if entity @e[tag={tag},limit=1]"),
                        Duration::from_secs(30),
                    )
                    .unwrap_or_default();
                    if exists.contains("Test passed") {
                        break;
                    }
                    thread::sleep(Duration::from_millis(250));
                }
                if exists.contains("Test passed") {
                    break;
                }
                let _ = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("kill @e[tag={tag}]"),
                    Duration::from_secs(30),
                );
                if attempt < 4 {
                    thread::sleep(Duration::from_millis(400));
                }
            }
            if effect.tick_action == crate::ir::EffectTickAction::Heal {
                let _ = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("damage @e[tag={tag},limit=1] 6 minecraft:generic"),
                    Duration::from_secs(30),
                );
            }
            let before_resp = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("data get entity @e[tag={tag},limit=1] Health"),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let before_hp = parse_first_float(&before_resp);
            let applied = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("effect give @e[tag={tag},limit=1] {} 10 0", effect.id),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let active = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("data get entity @e[tag={tag},limit=1] active_effects"),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let applied_ok = applied.contains("Applied")
                || applied.contains("Gave")
                || applied.to_ascii_lowercase().contains("success");
            let active_ok = active.contains(&effect.id);
            let mut tick_ok = true;
            if effect.tick_action != crate::ir::EffectTickAction::None {
                thread::sleep(Duration::from_millis(1600));
                let after_resp = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("data get entity @e[tag={tag},limit=1] Health"),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                let after_hp = parse_first_float(&after_resp);
                tick_ok = match (effect.tick_action, before_hp, after_hp) {
                    (crate::ir::EffectTickAction::Heal, Some(b), Some(a)) => a > b,
                    (crate::ir::EffectTickAction::Harm, Some(b), Some(a)) => a < b,
                    (crate::ir::EffectTickAction::Harm, Some(_), None) => true,
                    _ => false,
                };
            }
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("kill @e[tag={tag}]"),
                Duration::from_secs(30),
            );
            if !exists.contains("Test passed") || !applied_ok || !active_ok || !tick_ok {
                effects_ok = false;
                failures.push(format!(
                    "{}: effect failed (summon={} applied={} active={} tick={} before={:?} activeData={})",
                    effect.id,
                    summon.trim(),
                    applied.trim(),
                    active.trim(),
                    tick_ok,
                    before_hp,
                    active.trim()
                ));
            }
        }
        // Worldgen feature harness: place each generated ore placed feature in a
        // controlled stone box and replace-count the ore block to prove real
        // generation in the loaded world (fails if data/placements are wrong).
        let ore_features: Vec<&crate::ir::FeatureNode> = project
            .features()
            .into_iter()
            .filter(|f| f.feature_kind == crate::ir::FeatureKind::Ore)
            .collect();
        if !ore_features.is_empty() {
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "fill 0 0 0 15 60 15 minecraft:stone",
                Duration::from_secs(30),
            );
            // Let the server tick once so the OCEAN_FLOOR_WG heightmap used by
            // OreFeature::place sees the filled stone box.
            thread::sleep(Duration::from_millis(500));
            for feature in ore_features {
                let mut placed = String::new();
                for attempt in 0..8u32 {
                    let _ = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        &format!(
                            "fill 0 0 0 15 60 15 minecraft:stone replace {}",
                            feature.replace.trim()
                        ),
                        Duration::from_secs(30),
                    );
                    let ready = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        "execute if block 6 37 6 minecraft:stone if block 10 37 10 minecraft:stone if block 6 43 10 minecraft:stone if block 10 43 6 minecraft:stone if block 8 40 8 minecraft:stone",
                        Duration::from_secs(30),
                    )
                    .unwrap_or_default();
                    if !ready.contains("Test passed") {
                        thread::sleep(Duration::from_millis(250));
                        continue;
                    }
                    placed = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        &format!("place feature {} 8 40 8", feature.id),
                        Duration::from_secs(30),
                    )
                    .unwrap_or_default();
                    if placed.contains("Placed") {
                        break;
                    }
                    if attempt < 7 {
                        thread::sleep(Duration::from_millis(250));
                    }
                }
                let replaced = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!(
                        "fill 0 0 0 15 60 15 minecraft:air replace {}",
                        feature.block.trim()
                    ),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if !placed.contains("Placed") || !replaced.contains("Successfully filled") {
                    worldgen_ok = false;
                    failures.push(format!(
                        "{}: ore feature didn't generate ({} | {})",
                        feature.id,
                        placed.trim(),
                        replaced.trim()
                    ));
                }
            }
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "fill 0 0 0 15 60 15 minecraft:air",
                Duration::from_secs(30),
            );
        }
        // Mob assertions: summon each mob, verify it exists and attributes
        // registered with the expected max health (and friendly cleanup).
        let mut mob_index = 0usize;
        for mob in project.mobs() {
            let tag = format!("blockia_mob_{mob_index}");
            mob_index += 1;
            let x = (coord % 7) * 2;
            let z = ((coord / 7) % 7) * 2;
            coord += 1;
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {x} 100 {z} minecraft:stone"),
                Duration::from_secs(30),
            );
            // Summon with retries + polling: on a freshly loading server the
            // entity tick can lag behind the console reply, so "No entity was
            // found" right after a successful summon is not a real failure.
            let mut summon = String::new();
            let mut exists = String::new();
            for attempt in 0..6u32 {
                summon = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!(
                        "summon {} {x} 101 {z} {{NoGravity:1b,Tags:[\"{tag}\"]}}",
                        mob.id
                    ),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if !summon.contains("Summoned") {
                    thread::sleep(Duration::from_millis(400));
                    continue;
                }
                for _ in 0..8u32 {
                    exists = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        &format!("execute if entity @e[tag={tag},limit=1]"),
                        Duration::from_secs(30),
                    )
                    .unwrap_or_default();
                    if exists.contains("Test passed") {
                        break;
                    }
                    thread::sleep(Duration::from_millis(250));
                }
                if exists.contains("Test passed") {
                    break;
                }
                // Entity disappeared (e.g. killed by world tick); clear and re-summon.
                let _ = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("kill @e[tag={tag}]"),
                    Duration::from_secs(30),
                );
                if attempt < 5 {
                    thread::sleep(Duration::from_millis(500));
                }
            }
            if !summon.contains("Summoned") {
                mobs_ok = false;
                failures.push(format!("{}: mob summon failed ({})", mob.id, summon.trim()));
                continue;
            }
            if !exists.contains("Test passed") {
                mobs_ok = false;
                failures.push(format!("{}: mob entity missing", mob.id));
                continue;
            }
            let expected = format!("{:.1}", mob.max_health);
            let mut attr = String::new();
            let mut attr_ok = false;
            for _ in 0..10u32 {
                attr = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("attribute @e[tag={tag},limit=1] minecraft:max_health get"),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                attr_ok = !attr.contains("Unknown")
                    && !attr.contains("Can't")
                    && !attr.contains("No entity")
                    && (attr.contains(&expected) || attr.contains(&mob.max_health.to_string()));
                if attr_ok {
                    break;
                }
                thread::sleep(Duration::from_millis(300));
            }
            if !attr_ok {
                mobs_ok = false;
                failures.push(format!(
                    "{}: max_health check failed ({})",
                    mob.id,
                    attr.trim()
                ));
            }
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("kill @e[tag={tag}]"),
                Duration::from_secs(30),
            );
        }
        // Food component assertions: every FoodProfile item is placed on an
        // armor stand and matched with the real item-predicate component
        // checks (nutrition, saturation, always-edible, consumable, remainder).
        let food_profiles: Vec<&crate::ir::FoodProfileNode> = project
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::FoodProfile(f) => Some(f),
                _ => None,
            })
            .collect();
        for (index, food) in food_profiles.iter().enumerate() {
            let Some(Node::Item(item)) = project.nodes.get(&food.item_uuid) else {
                components_ok = false;
                failures.push(format!("{}: food item missing", food.item_uuid));
                continue;
            };
            let x = (coord % 7) * 2;
            let z = ((coord / 7) % 7) * 2;
            coord += 1;
            let tag = format!("blockia_food_{index}");
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {x} 100 {z} minecraft:stone"),
                Duration::from_secs(30),
            );
            let summon = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "summon armor_stand {x} 101 {z} {{NoGravity:1b,Tags:[\"{tag}\"],equipment:{{mainhand:{{id:\"{}\",count:1}}}}}}",
                    item.id
                ),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            if !summon.contains("Summoned") {
                components_ok = false;
                failures.push(format!("{}: armor stand summon failed", item.id));
                continue;
            }
            let selector =
                format!("@e[type=minecraft:armor_stand,tag={tag},limit=1] weapon.mainhand");
            let sat = format!("{:?}", food.saturation);
            let sat = if sat.contains('.') {
                format!("{sat}f")
            } else {
                format!("{sat}.0f")
            };
            let checks = [
                format!(
                    "{}[food={{nutrition:{},saturation:{},can_always_eat:{}}}]",
                    item.id, food.hunger, sat, food.always_edible
                ),
                format!("{}[minecraft:consumable]", item.id),
                format!("{}[minecraft:use_remainder]", item.id),
            ];
            let check_count = if food.container_return.is_some() {
                3
            } else {
                2
            };
            for predicate in checks.iter().take(check_count) {
                let response =
                    item_predicate_check(&mut stdin, &rx, &mut log_lines, &selector, predicate);
                if !response.contains("Test passed") {
                    components_ok = false;
                    failures.push(format!(
                        "{}: component check failed for {predicate} ({})",
                        item.id,
                        response.trim()
                    ));
                }
            }
        }
        // Tool/weapon assertions: custom tier material values become real
        // durability/tool/weapon components, and projectile presets boot.
        let tool_profiles: Vec<&crate::ir::ToolProfileNode> = project
            .nodes
            .values()
            .filter_map(|n| match n {
                Node::ToolProfile(t) => Some(t),
                _ => None,
            })
            .collect();
        for (index, tool) in tool_profiles.iter().enumerate() {
            let Some(Node::Item(item)) = project.nodes.get(&tool.item_uuid) else {
                components_ok = false;
                failures.push(format!("{}: tool item missing", tool.item_uuid));
                continue;
            };
            let x = (coord % 7) * 2;
            let z = ((coord / 7) % 7) * 2;
            coord += 1;
            let tag = format!("blockia_tool_{index}");
            if !summon_armor_stand_holding(&mut stdin, &rx, &mut log_lines, x, z, &tag, &item.id) {
                components_ok = false;
                failures.push(format!("{}: tool armor stand summon failed", item.id));
                continue;
            }
            let selector =
                format!("@e[type=minecraft:armor_stand,tag={tag},limit=1] weapon.mainhand");
            let mut checks = vec![format!(
                "{}[minecraft:max_damage={}]",
                item.id, tool.durability
            )];
            if tool.tool_kind.is_projectile() {
                checks.push(item.id.clone());
            } else {
                checks.push(format!("{}[minecraft:tool]", item.id));
                checks.push(format!("{}[minecraft:weapon]", item.id));
            }
            for predicate in &checks {
                let response =
                    item_predicate_check(&mut stdin, &rx, &mut log_lines, &selector, predicate);
                if !response.contains("Test passed") {
                    components_ok = false;
                    failures.push(format!(
                        "{}: tool check failed for {predicate} ({})",
                        item.id,
                        response.trim()
                    ));
                }
            }
        }
        // Armor assertions: all four derived pieces exist with the configured
        // max damage and equippable component on the real server.
        let armor_sets: Vec<&crate::ir::ArmorSetNode> = project.armor_sets();
        for (set_index, armor) in armor_sets.iter().enumerate() {
            let durability_base = 15i32;
            for (piece, id) in armor.piece_ids() {
                let factor = match piece {
                    crate::ir::ArmorPiece::Helmet => 11,
                    crate::ir::ArmorPiece::Chestplate => 16,
                    crate::ir::ArmorPiece::Leggings => 15,
                    crate::ir::ArmorPiece::Boots => 13,
                };
                let x = (coord % 7) * 2;
                let z = ((coord / 7) % 7) * 2;
                coord += 1;
                let tag = format!("blockia_armor_{set_index}_{}", piece.suffix());
                if !summon_armor_stand_holding(&mut stdin, &rx, &mut log_lines, x, z, &tag, &id) {
                    components_ok = false;
                    failures.push(format!("{id}: armor stand summon failed"));
                    continue;
                }
                let selector =
                    format!("@e[type=minecraft:armor_stand,tag={tag},limit=1] weapon.mainhand");
                let checks = [
                    format!("{}[minecraft:max_damage={}]", id, durability_base * factor),
                    format!("{}[minecraft:equippable]", id),
                ];
                for predicate in &checks {
                    let response =
                        item_predicate_check(&mut stdin, &rx, &mut log_lines, &selector, predicate);
                    if !response.contains("Test passed") {
                        components_ok = false;
                        failures.push(format!(
                            "{id}: armor check failed for {predicate} ({})",
                            response.trim()
                        ));
                    }
                }
            }
        }
        // Sound harness: every music disc preset must resolve as a real item
        // with its jukebox_playable component at runtime.
        let mut disc_index = 0usize;
        for sound in project.sounds() {
            if !sound.music_disc {
                continue;
            }
            let disc_id = crate::sound::disc_item_id(project, sound);
            let tag = format!("blockia_disc_{disc_index}");
            disc_index += 1;
            let x = (coord % 7) * 2;
            let z = ((coord / 7) % 7) * 2;
            coord += 1;
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {x} 100 {z} minecraft:stone"),
                Duration::from_secs(30),
            );
            let response = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "summon item {x} 101 {z} {{Tags:[\"{tag}\"],Item:{{id:\"{disc_id}\",count:1}}}}"
                ),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let mut data = String::new();
            for _ in 0..5u32 {
                data = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("data get entity @e[tag={tag},limit=1] Item.id"),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if data.contains(&disc_id) {
                    break;
                }
                thread::sleep(Duration::from_millis(200));
            }
            if !response.contains("Summoned") || !data.contains(&disc_id) {
                sounds_ok = false;
                failures.push(format!(
                    "{disc_id}: music disc failed ({} | {})",
                    response.trim(),
                    data.trim()
                ));
            }
        }
        // Config harness: generated ModConfig defaults must match the IR, and
        // an invalid config file must be clamped with log notes.
        let config_keys = project.config_keys();
        if !config_keys.is_empty() {
            let defaults_expected = config_keys
                .iter()
                .map(|k| {
                    format!(
                        "{}={}",
                        k.key.trim(),
                        crate::config::config_default_normalized(k)
                    )
                })
                .collect::<Vec<_>>()
                .join(";");
            let defaults_response = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "/blockia_config_probe defaults",
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let expected_defaults = format!("Blockia config values {defaults_expected}");
            let summary_expected = config_keys
                .iter()
                .map(|k| crate::config::config_summary(k))
                .collect::<Vec<_>>()
                .join(";");
            let wrote_defaults = log_lines
                .iter()
                .any(|l| l.contains("Blockia config wrote defaults"));
            let summary_logged = log_lines
                .iter()
                .any(|l| l.contains(&format!("Blockia config: {summary_expected}")));
            let clamp_response = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "/blockia_config_probe clamp",
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let clamped_expected = config_keys
                .iter()
                .map(|k| {
                    let value = match k.value_type {
                        crate::ir::ConfigValueType::Int | crate::ir::ConfigValueType::Float => {
                            crate::config::trim_float(k.max_value)
                        }
                        _ => crate::config::config_default_normalized(k),
                    };
                    format!("{}={}", k.key.trim(), value)
                })
                .collect::<Vec<_>>()
                .join(";");
            let expected_clamped = format!("Blockia config clamped values {clamped_expected}");
            let clamp_logged = log_lines
                .iter()
                .any(|l| l.contains("Blockia config clamped "));
            if !defaults_response.contains(&expected_defaults)
                || !summary_logged
                || !wrote_defaults
                || !clamp_response.contains(&expected_clamped)
                || !clamp_logged
            {
                config_ok = false;
                failures.push(format!(
                    "config failed (defaultsResponse={} expectedDefaults={} summaryLogged={} wroteDefaults={} clampResponse={} expectedClamped={} clampLogged={})",
                    defaults_response.trim(),
                    expected_defaults,
                    summary_logged,
                    wrote_defaults,
                    clamp_response.trim(),
                    expected_clamped,
                    clamp_logged
                ));
            }
        }
        // Machine harness: place each processing machine, verify comparator off,
        // insert input + fuel through /item replace, wait for processing, assert
        // output in block data and comparator energized, then save for reload.
        let machine_list: Vec<&crate::ir::MachineNode> = project.machines();
        // Advancement harness: the bundled boot probe creates a FakePlayer and
        // fires the configured trigger so the real advancement JSON must load,
        // grant criteria and apply xp/recipe rewards (no direct grant bypass).
        for advancement in project.advancements() {
            let response = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "/blockia_probe {} {} {}",
                    advancement.id,
                    advancement.trigger_kind.as_str(),
                    advancement.trigger_target
                ),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let expected = format!(
                "Blockia advancement {}: done=true recipes=true",
                advancement.id
            );
            if !response.contains(&expected) {
                advancements_ok = false;
                failures.push(format!(
                    "{}: advancement not granted ({})",
                    advancement.id,
                    response.trim()
                ));
            }
        }
        // Dimension harness: execute a real command inside each custom
        // dimension to prove the dimension JSON loaded and the level exists.
        for dimension in project.dimensions() {
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("execute in {} run forceload add 0 0", dimension.id),
                Duration::from_secs(30),
            );
            let y = dimension.min_y + (dimension.height / 2).clamp(1, dimension.height.max(1) - 1);
            let mut placed = String::new();
            for _ in 0..12 {
                placed = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!(
                        "execute in {} run setblock 0 {} 0 minecraft:stone",
                        dimension.id, y
                    ),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if placed.contains("Changed") {
                    break;
                }
                thread::sleep(Duration::from_millis(300));
            }
            let checked = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "execute in {} if block 0 {} 0 minecraft:stone",
                    dimension.id, y
                ),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            if !placed.contains("Changed") || !checked.contains("Test passed") {
                dimensions_ok = false;
                failures.push(format!(
                    "{}: dimension did not load or accept commands ({} | {})",
                    dimension.id,
                    placed.trim(),
                    checked.trim()
                ));
            }
        }
        if !machine_list.is_empty() {
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "forceload add 0 0",
                Duration::from_secs(30),
            );
        }
        for (mi, machine) in machine_list.iter().enumerate() {
            if machine.preset == crate::ir::MachinePreset::Chest {
                continue;
            }
            let Some(process) = machine.processes.first() else {
                continue;
            };
            let x = 2 + (mi as i32) * 4;
            let y = 100;
            let z = 2;
            let placed = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {x} {y} {z} {}", machine.id),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            if !placed.contains("Changed") && !placed.contains("Successfully") {
                machines_ok = false;
                failures.push(format!(
                    "{}: machine block not placed ({})",
                    machine.id,
                    placed.trim()
                ));
                continue;
            }
            let cx = x - 1;
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {cx} {} {z} minecraft:stone", y - 1),
                Duration::from_secs(30),
            );
            let comp = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {cx} {y} {z} minecraft:comparator[facing=east,mode=compare,powered=false]"),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            if !comp.contains("Changed") && !comp.contains("Successfully") {
                machines_ok = false;
                failures.push(format!(
                    "{}: comparator not placed ({})",
                    machine.id,
                    comp.trim()
                ));
                continue;
            }
            let off_check = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("execute if block {cx} {y} {z} minecraft:comparator[powered=false]"),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let input_resp = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "item replace block {x} {y} {z} container.{} with {} {}",
                    machine.input_slot, process.input_item, process.input_count
                ),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let mut fuel_resp = String::from("(no fuel)");
            if let Some(fuel_slot) = machine.fuel_slot {
                fuel_resp = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!(
                        "item replace block {x} {y} {z} container.{fuel_slot} with {} 1",
                        machine.fuel_item
                    ),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
            }
            let wait_deadline = Instant::now() + Duration::from_secs(18);
            let mut data = String::new();
            while Instant::now() < wait_deadline {
                data = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("data get block {x} {y} {z}"),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if data.contains(&process.output_item) {
                    break;
                }
                thread::sleep(Duration::from_millis(250));
            }
            let power_deadline = Instant::now() + Duration::from_secs(4);
            let mut power_check = String::new();
            while Instant::now() < power_deadline {
                power_check = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("execute if block {cx} {y} {z} minecraft:comparator[powered=true]"),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if power_check.contains("Test passed") {
                    break;
                }
                thread::sleep(Duration::from_millis(180));
            }
            let output_ok = data.contains(&process.output_item);
            let comparator_ok =
                off_check.contains("Test passed") && power_check.contains("Test passed");
            let input_ok = input_resp.contains("Replaced")
                || input_resp.contains("Changed")
                || input_resp.contains("Successfully")
                || input_resp.to_ascii_lowercase().contains("slot");
            let fuel_ok = machine.fuel_slot.is_none()
                || fuel_resp.contains("Replaced")
                || fuel_resp.contains("Changed")
                || fuel_resp.contains("Successfully")
                || fuel_resp.to_ascii_lowercase().contains("slot");
            if !(input_ok && fuel_ok && output_ok && comparator_ok) {
                machines_ok = false;
                failures.push(format!(
                    "{}: machine failed (in={:?} fuel={:?} out={} cmpOff={} cmpOn={} data={})",
                    machine.id,
                    input_resp.trim(),
                    fuel_resp.trim(),
                    output_ok,
                    off_check.contains("Test passed"),
                    power_check.contains("Test passed"),
                    data.trim()
                ));
            } else if machine.persistence && machine_reload_spec.is_none() {
                machine_reload_spec = Some((x, y, z, process.output_item.clone()));
            }
        }
        // Crop harness: farmland placement, dispenser-applied bonemeal with
        // configured stage jump, natural random-tick growth under high random
        // tick speed, per-stage loot drops via /loot insert, and survival rules.
        let crop_list: Vec<&crate::ir::CropNode> = project.crops();
        if !crop_list.is_empty() {
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "gamerule random_tick_speed 0",
                Duration::from_secs(30),
            );
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "fill 4 101 2 14 116 14 minecraft:air",
                Duration::from_secs(30),
            );
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "time set day",
                Duration::from_secs(30),
            );
        }
        for (ci, crop) in crop_list.iter().enumerate() {
            let x = 8 + ((ci % 2) as i32) * 4;
            let z = 8 + ((ci / 2) as i32) * 4;
            let y = 100;
            let max_age = crop.max_age() as i32;
            let placed_farm = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {x} {} {z} minecraft:farmland[moisture=7]", y - 1),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let placed_crop = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {x} {y} {z} {}[age=0]", crop.id),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            if !(placed_farm.contains("Changed") || placed_farm.contains("Successfully"))
                || !(placed_crop.contains("Changed") || placed_crop.contains("Successfully"))
            {
                crops_ok = false;
                failures.push(format!(
                    "{}: crop/farmland not placed ({} | {})",
                    crop.id,
                    placed_farm.trim(),
                    placed_crop.trim()
                ));
                continue;
            }
            // Bonemeal through a dispenser directly above the crop.
            let mut bonemeal_ok = true;
            if crop.bonemeal {
                let _ = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!(
                        "setblock {x} {} {z} minecraft:dispenser[facing=down]",
                        y + 1
                    ),
                    Duration::from_secs(30),
                );
                let _ = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!(
                        "item replace block {x} {} {z} container.0 with minecraft:bone_meal 4",
                        y + 1
                    ),
                    Duration::from_secs(30),
                );
                let cycles = ((max_age + crop.bonemeal_stages as i32 - 1)
                    / crop.bonemeal_stages.max(1) as i32)
                    .clamp(1, 4);
                for cycle in 0..cycles {
                    let rb = format!("setblock {} {} {z} minecraft:redstone_block", x + 1, y + 1);
                    let _ = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        &rb,
                        Duration::from_secs(30),
                    );
                    thread::sleep(Duration::from_millis(650));
                    let _ = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        &format!("setblock {} {} {z} minecraft:air", x + 1, y + 1),
                        Duration::from_secs(30),
                    );
                    let expected = ((cycle + 1) * crop.bonemeal_stages as i32).min(max_age);
                    let mut matched = false;
                    for _ in 0..8u32 {
                        let check = send_command(
                            &mut stdin,
                            &rx,
                            &mut log_lines,
                            &format!("execute if block {x} {y} {z} {}[age={expected}]", crop.id),
                            Duration::from_secs(30),
                        )
                        .unwrap_or_default();
                        if check.contains("Test passed") {
                            matched = true;
                            break;
                        }
                        thread::sleep(Duration::from_millis(150));
                    }
                    if !matched {
                        bonemeal_ok = false;
                        failures.push(format!(
                            "{}: bonemeal cycle {cycle} did not reach age {expected}",
                            crop.id
                        ));
                        break;
                    }
                }
                let _ = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("setblock {x} {} {z} minecraft:air", y + 1),
                    Duration::from_secs(30),
                );
            }
            // Natural growth on a fresh crop. Keep random ticks frozen until
            // the age=0 placement is verified, then accelerate ticks so the
            // readiness check cannot race with the first growth tick.
            let gx = x + 2;
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("fill {gx} {} {z} {gx} 255 {z} minecraft:air", y + 1),
                Duration::from_secs(30),
            );
            // Irrigate the farmland (water adjacent) so it cannot dry out and
            // turn to dirt while random ticks are accelerated; otherwise the
            // crop can be uprooted before any age increment is observed.
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {} {} {} minecraft:water", gx + 1, y - 1, z),
                Duration::from_secs(30),
            );
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "weather clear",
                Duration::from_secs(30),
            );
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "time set day",
                Duration::from_secs(30),
            );
            let growth_farm = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {gx} {} {z} minecraft:farmland[moisture=7]", y - 1),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let growth_place = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {gx} {y} {z} {}[age=0]", crop.id),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let growth_ready = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("execute if block {gx} {y} {z} {}[age=0]", crop.id),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "gamerule random_tick_speed 1000",
                Duration::from_secs(30),
            );
            let mut growth_ok = false;
            let growth_deadline = Instant::now() + Duration::from_secs(30);
            while Instant::now() < growth_deadline {
                for age in 1..=max_age {
                    let check = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        &format!("execute if block {gx} {y} {z} {}[age={age}]", crop.id),
                        Duration::from_secs(30),
                    )
                    .unwrap_or_default();
                    if check.contains("Test passed") {
                        growth_ok = true;
                        break;
                    }
                }
                if growth_ok {
                    break;
                }
                thread::sleep(Duration::from_millis(250));
            }
            let growth_farmland = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("execute if block {gx} {} {z} minecraft:farmland", y - 1),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            growth_ok = growth_ok
                && growth_place.contains("Changed")
                && growth_farm.contains("Changed")
                && growth_ready.contains("Test passed")
                && growth_farmland.contains("Test passed");
            // Freeze random ticks before placing the drop-test crops so a
            // fresh age-0 crop cannot grow to a drop-less stage mid-test.
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "gamerule random_tick_speed 0",
                Duration::from_secs(30),
            );
            // Per-stage drops via /loot insert into two chests.
            let chest_pos = (x + 4, y, z + 2);
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "setblock {} {} {} minecraft:stone",
                    chest_pos.0,
                    y - 1,
                    chest_pos.2
                ),
                Duration::from_secs(30),
            );
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "setblock {} {} {} minecraft:chest",
                    chest_pos.0, chest_pos.1, chest_pos.2
                ),
                Duration::from_secs(30),
            );
            let chest_pos2 = (x + 4, y, z - 1);
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "setblock {} {} {} minecraft:stone",
                    chest_pos2.0,
                    y - 1,
                    chest_pos2.2
                ),
                Duration::from_secs(30),
            );
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "setblock {} {} {} minecraft:chest",
                    chest_pos2.0, chest_pos2.1, chest_pos2.2
                ),
                Duration::from_secs(30),
            );
            // Fresh age-0 crop at (x, y, z+2) and mature crop at (gx, y, z+2).
            let young_z = z + 2;
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "setblock {x} {} {young_z} minecraft:farmland[moisture=7]",
                    y - 1
                ),
                Duration::from_secs(30),
            );
            let young_resp = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {x} {y} {young_z} {}[age=0]", crop.id),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let mature_resp = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {gx} {y} {young_z} {}[age={max_age}]", crop.id),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let loot_young = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "loot insert {} {} {} mine {x} {y} {young_z} minecraft:stick",
                    chest_pos.0, chest_pos.1, chest_pos.2
                ),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let loot_mature = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "loot insert {} {} {} mine {gx} {y} {young_z} minecraft:stick",
                    chest_pos2.0, chest_pos2.1, chest_pos2.2
                ),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let chest_young = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "data get block {} {} {}",
                    chest_pos.0, chest_pos.1, chest_pos.2
                ),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let chest_mature = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "data get block {} {} {}",
                    chest_pos2.0, chest_pos2.1, chest_pos2.2
                ),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let mature_drops: Vec<&crate::ir::CropDrop> = crop
                .drops
                .iter()
                .filter(|d| d.stage == max_age as u8 && d.chance >= 0.999)
                .collect();
            let young_drops: Vec<&crate::ir::CropDrop> = crop
                .drops
                .iter()
                .filter(|d| d.stage == 0 && d.chance >= 0.999)
                .collect();
            let mature_ok = !mature_drops.is_empty()
                && mature_drops.iter().all(|d| chest_mature.contains(&d.item));
            let mature_only: Vec<&crate::ir::CropDrop> = mature_drops
                .iter()
                .copied()
                .filter(|m| !young_drops.iter().any(|y| y.item == m.item))
                .collect();
            let young_ok = young_drops.iter().all(|d| chest_young.contains(&d.item))
                && !mature_only.is_empty()
                && mature_only.iter().all(|d| !chest_young.contains(&d.item));
            let drops_ok = mature_ok
                && young_ok
                && young_resp.contains("Changed")
                && mature_resp.contains("Changed")
                && !loot_young.contains("error")
                && !loot_mature.contains("error");
            if !(bonemeal_ok && growth_ok && drops_ok) {
                crops_ok = false;
                failures.push(format!(
                    "{}: crop failed (bonemeal={bonemeal_ok} growth={growth_ok} drops={drops_ok} matureChest={} youngChest={} lootY={:?} lootM={:?})",
                    crop.id,
                    chest_mature.trim(),
                    chest_young.trim(),
                    loot_young.trim(),
                    loot_mature.trim()
                ));
            }
        }
        if !crop_list.is_empty() {
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "gamerule random_tick_speed 3",
                Duration::from_secs(30),
            );
        }
        // Fluid harness: place source via LiquidBlock, verify level 0, wait
        // for horizontal flow spread, verify dispenser bucket pickup and
        // bucket placement back into a fluid source.
        let fluid_list: Vec<&crate::ir::FluidNode> = project.fluids();
        if !fluid_list.is_empty() {
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "fill 18 101 18 34 112 34 minecraft:air",
                Duration::from_secs(30),
            );
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "fill 18 99 18 34 99 34 minecraft:stone",
                Duration::from_secs(30),
            );
        }
        for (fi, fluid) in fluid_list.iter().enumerate() {
            let base_x = 20 + (fi as i32) * 2;
            let base_z = 20 + (fi as i32) * 2;
            let y = 100;
            let sx = base_x + 4;
            let sz = base_z + 4;
            let source = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {sx} {y} {sz} {}", fluid.id),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let placed_ok = source.contains("Changed") || source.contains("Successfully");
            let mut source_ok = false;
            for _ in 0..8u32 {
                let check = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("execute if block {sx} {y} {sz} {}[level=0]", fluid.id),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if check.contains("Test passed") {
                    source_ok = true;
                    break;
                }
                thread::sleep(Duration::from_millis(150));
            }
            let mut flow_ok = false;
            let flow_deadline = Instant::now() + Duration::from_secs(10);
            while Instant::now() < flow_deadline {
                let check_x = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("execute if block {} {y} {sz} {}", sx + 1, fluid.id),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                let check_z = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("execute if block {sx} {y} {} {}", sz + 1, fluid.id),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if check_x.contains("Test passed") || check_z.contains("Test passed") {
                    flow_ok = true;
                    break;
                }
                thread::sleep(Duration::from_millis(250));
            }
            // Dispenser with empty bucket picks up the source into the mod bucket.
            let dx = sx - 1;
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {dx} {y} {sz} minecraft:dispenser[facing=east]"),
                Duration::from_secs(30),
            );
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("item replace block {dx} {y} {sz} container.0 with minecraft:bucket"),
                Duration::from_secs(30),
            );
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {} {y} {sz} minecraft:redstone_block", dx - 1),
                Duration::from_secs(30),
            );
            let mut pickup_ok = false;
            for _ in 0..16u32 {
                let data = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("data get block {dx} {y} {sz}"),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if data.contains(&fluid.bucket_item) {
                    pickup_ok = true;
                    break;
                }
                thread::sleep(Duration::from_millis(250));
            }
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {} {y} {sz} minecraft:air", dx - 1),
                Duration::from_secs(30),
            );
            // Dispenser with the mod bucket places a fluid source in front.
            // Clear residual flowing fluid from the first test first.
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("fill 18 {y} 18 34 {} 34 minecraft:air", y + 3),
                Duration::from_secs(30),
            );
            let px = base_x + 8;
            let pz = base_z + 4;
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {px} {y} {pz} minecraft:dispenser[facing=east]"),
                Duration::from_secs(30),
            );
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {} {y} {pz} minecraft:air", px + 1),
                Duration::from_secs(30),
            );
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "item replace block {px} {y} {pz} container.0 with {}",
                    fluid.bucket_item
                ),
                Duration::from_secs(30),
            );
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {} {y} {pz} minecraft:redstone_block", px - 1),
                Duration::from_secs(30),
            );
            let mut place_ok = false;
            for _ in 0..16u32 {
                let check = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("execute if block {} {y} {pz} {}", px + 1, fluid.id),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if check.contains("Test passed") {
                    place_ok = true;
                    break;
                }
                thread::sleep(Duration::from_millis(250));
            }
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {} {y} {pz} minecraft:air", px - 1),
                Duration::from_secs(30),
            );
            if !(placed_ok && source_ok && flow_ok && pickup_ok && place_ok) {
                fluids_ok = false;
                failures.push(format!(
                    "{}: fluid failed (placed={placed_ok} source={source_ok} flow={flow_ok} pickup={pickup_ok} place={place_ok})",
                    fluid.id
                ));
            }
        }
        // Custom command harness: execute a message/sum branch with valid args
        // and assert a Persian argument error is printed for a bad number.
        for command in project.commands() {
            let mut tested = 0usize;
            for branch in &command.branches {
                if tested >= 2 {
                    break;
                }
                let mut parts = vec![command.literal.clone(), branch.literal.clone()];
                let mut int_arg: Option<usize> = None;
                let mut simple = true;
                for arg in &branch.arguments {
                    match arg.kind {
                        crate::ir::CommandArgKind::Integer => {
                            if int_arg.is_none() {
                                int_arg = Some(parts.len());
                            }
                            parts.push(arg.min.to_string());
                        }
                        crate::ir::CommandArgKind::String => {
                            parts.push(
                                arg.choices
                                    .first()
                                    .cloned()
                                    .unwrap_or_else(|| "test".to_string()),
                            );
                        }
                        _ => {
                            simple = false;
                            break;
                        }
                    }
                }
                if !simple {
                    continue;
                }
                let line = format!("/{}", parts.join(" "));
                let response = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &line,
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                let ok = !response.is_empty()
                    && !response.contains("Unknown or incomplete")
                    && !response.contains("Incorrect argument")
                    && !response.contains("Unknown command");
                if !ok {
                    commands_ok = false;
                    failures.push(format!(
                        "{}: command `{line}` did not run ({})",
                        command.id, response
                    ));
                }
                if let Some(idx) = int_arg {
                    let mut bad = parts.clone();
                    bad[idx] = "abc".to_string();
                    let bad_line = format!("/{}", bad.join(" "));
                    let bad_response = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        &bad_line,
                        Duration::from_secs(30),
                    )
                    .unwrap_or_default();
                    let persian_error = bad_response.contains("عدد")
                        && bad_response
                            .chars()
                            .any(|c| ('\u{0600}'..='\u{06FF}').contains(&c));
                    if !persian_error {
                        commands_ok = false;
                        failures.push(format!(
                            "{}: bad number error not Persian ({})",
                            command.id, bad_response
                        ));
                    }
                }
                tested += 1;
            }
        }
        // Profession/trade harness: place the custom workstation and run the
        // generated probe that asserts every trade / trade_set / profession /
        // POI key loaded into the real server registries.
        if !project.professions().is_empty() {
            let mut expected_keys = 0usize;
            let mut total_keys = 0usize;
            for (idx, prof) in project.professions().iter().enumerate() {
                if prof.profession_kind == crate::ir::ProfessionKind::Villager {
                    let x = 2 + (idx as i32 % 4) * 3;
                    let _ = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        &format!("setblock {x} 100 10 {}", prof.workstation_block.trim()),
                        Duration::from_secs(30),
                    );
                    expected_keys += 1; // profession key
                    expected_keys += 1; // POI key
                    let mut levels: Vec<u8> =
                        prof.trades.iter().filter_map(|t| t.pool.level()).collect();
                    levels.sort();
                    levels.dedup();
                    expected_keys += levels.len(); // trade_set keys
                    expected_keys += prof
                        .trades
                        .iter()
                        .filter(|t| !t.pool.is_wandering())
                        .count();
                } else {
                    expected_keys += prof.trades.iter().filter(|t| t.pool.is_wandering()).count();
                }
                total_keys += prof.trades.len();
            }
            let _ = total_keys;
            let probe = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "blockia_profession_probe",
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let expected_piece =
                format!("Blockia professions probe: {expected_keys}/{expected_keys}");
            let log_ok = log_lines
                .iter()
                .any(|l| l.contains("Blockia professions:") && l.contains("firecraft:ember_smith"));
            let mut villager_ok = true;
            if let Some(prof) = project
                .professions()
                .iter()
                .find(|p| p.profession_kind == crate::ir::ProfessionKind::Villager)
            {
                let tag = "blockia_profession_villager";
                // Give the summoned villager some XP: vanilla ResetProfession
                // resets a profession at level 1 with 0 XP when no job-site
                // memory is present yet, which made the readback race tick order.
                let mut summon = String::new();
                let mut data = String::new();
                for attempt in 0..6u32 {
                    summon = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        &format!(
                            "summon villager 2 101 10 {{NoGravity:1b,PersistenceRequired:1b,Tags:[\"{tag}\"],VillagerData:{{type:\"minecraft:plains\",profession:\"{}\",level:1}},VillagerDataFinalized:1b,Xp:10}}",
                            prof.id
                        ),
                        Duration::from_secs(30),
                    )
                    .unwrap_or_default();
                    if !summon.contains("Summoned") {
                        thread::sleep(Duration::from_millis(400));
                        continue;
                    }
                    let mut exists = String::new();
                    for _ in 0..8u32 {
                        exists = send_command(
                            &mut stdin,
                            &rx,
                            &mut log_lines,
                            &format!("execute if entity @e[tag={tag},limit=1]"),
                            Duration::from_secs(30),
                        )
                        .unwrap_or_default();
                        if exists.contains("Test passed") {
                            break;
                        }
                        thread::sleep(Duration::from_millis(250));
                    }
                    if exists.contains("Test passed") {
                        for _ in 0..8u32 {
                            data = send_command(
                                &mut stdin,
                                &rx,
                                &mut log_lines,
                                &format!(
                                    "data get entity @e[tag={tag},limit=1] VillagerData.profession"
                                ),
                                Duration::from_secs(30),
                            )
                            .unwrap_or_default();
                            if data.contains(&prof.id) {
                                break;
                            }
                            thread::sleep(Duration::from_millis(250));
                        }
                    }
                    if summon.contains("Summoned") && data.contains(&prof.id) {
                        break;
                    }
                    let _ = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        &format!("kill @e[tag={tag}]"),
                        Duration::from_secs(30),
                    );
                    if attempt < 5 {
                        thread::sleep(Duration::from_millis(500));
                    }
                }
                let _ = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("kill @e[tag={tag}]"),
                    Duration::from_secs(30),
                );
                villager_ok = summon.contains("Summoned") && data.contains(&prof.id);
                if !villager_ok {
                    failures.push(format!(
                        "{}: villager profession summon failed ({} | {})",
                        prof.id,
                        summon.trim(),
                        data.trim()
                    ));
                }
            }
            if !probe.contains(&expected_piece) || !log_ok || !villager_ok {
                professions_ok = false;
                failures.push(format!(
                    "profession probe failed (wanted={} got={} log={} villager={})",
                    expected_piece,
                    probe.trim(),
                    log_ok,
                    villager_ok
                ));
            }
        }
        // Redstone harness: place a lever next to a lamp, toggle the lever,
        // and assert the lamp lights only with sufficient real signal.
        let redstone_nodes = project.redstones();
        let lever_node = redstone_nodes
            .iter()
            .find(|r| r.preset == crate::ir::RedstonePreset::Lever)
            .copied();
        let lamp_node = redstone_nodes
            .iter()
            .find(|r| r.preset == crate::ir::RedstonePreset::Lamp)
            .copied();
        if let (Some(lever), Some(lamp)) = (lever_node, lamp_node) {
            let lx = 4;
            let ly = 120;
            let lz = 4;
            let mx = 5;
            // Solid support under/behind the lever so it never pops off.
            for (sx, sy, sz) in [(lx, ly - 1, lz), (lx, ly, lz + 1), (lx, ly + 1, lz)] {
                let _ = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("setblock {sx} {sy} {sz} minecraft:stone"),
                    Duration::from_secs(30),
                );
            }
            let placed_lever = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {lx} {ly} {lz} {}", lever.id),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let placed_lamp = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {mx} {ly} {lz} {}", lamp.id),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let off_state = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("execute if block {mx} {ly} {lz} {}[lit=false]", lamp.id),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let powered_on = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "setblock {lx} {ly} {lz} {}[face=wall,facing=north,powered=true]",
                    lever.id
                ),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            // Nudge an adjacent block so the lamp definitely receives a
            // neighborChanged update even if setblock only schedules state.
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {} {} {} minecraft:stone", mx + 1, ly, lz),
                Duration::from_secs(30),
            );
            thread::sleep(Duration::from_millis(450));
            let mut on_state = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("execute if block {mx} {ly} {lz} {}[lit=true]", lamp.id),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            if !on_state.contains("Test passed") {
                let _ = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("setblock {} {} {} minecraft:air", mx + 1, ly, lz),
                    Duration::from_secs(30),
                );
                thread::sleep(Duration::from_millis(350));
                on_state = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("execute if block {mx} {ly} {lz} {}[lit=true]", lamp.id),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
            }
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "setblock {lx} {ly} {lz} {}[face=wall,facing=north,powered=false]",
                    lever.id
                ),
                Duration::from_secs(30),
            );
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("setblock {} {} {} minecraft:air", mx + 1, ly, lz),
                Duration::from_secs(30),
            );
            thread::sleep(Duration::from_millis(1200));
            let off_again = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("execute if block {mx} {ly} {lz} {}[lit=false]", lamp.id),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let lever_ok =
                placed_lever.contains("Changed") || placed_lever.contains("Successfully");
            let lamp_ok = placed_lamp.contains("Changed") || placed_lamp.contains("Successfully");
            if !lever_ok
                || !lamp_ok
                || !powered_on.contains("Changed")
                || !off_state.contains("Test passed")
                || !on_state.contains("Test passed")
                || !off_again.contains("Test passed")
            {
                redstones_ok = false;
                failures.push(format!(
                    "redstone lever/lamp failed (lever={} lamp={} off={} onCmd={} onState={} offAgain={})",
                    placed_lever.trim(),
                    placed_lamp.trim(),
                    off_state.trim(),
                    powered_on.trim(),
                    on_state.trim(),
                    off_again.trim()
                ));
            }
        }
        if !machine_list.is_empty() {
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "save-all flush",
                Duration::from_secs(30),
            );
        }
        for id in &recipes {
            let response = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("recipe give @a {id}"),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            // A loaded recipe parses the id first and then reports no player;
            // an unknown recipe reports "Can't find element".
            let ok = !response.contains("Can't find element")
                && !response.contains("Unknown")
                && !response.is_empty();
            if !ok {
                recipe_commands_ok = false;
                failures.push(format!("{id}: {}", response.trim()));
            }
        }
        let _ = writeln!(stdin, "stop");
        let _ = stdin.flush();
        drop(stdin);

        let exit_deadline = Instant::now() + Duration::from_secs(45);
        let mut exit_ok = false;
        loop {
            while let Ok(line) = rx.try_recv() {
                log_lines.push(line);
            }
            match child.try_wait() {
                Ok(Some(status)) => {
                    exit_ok = status.success();
                    break;
                }
                Ok(None) => {
                    if Instant::now() > exit_deadline {
                        let _ = child.kill();
                        let _ = child.wait();
                        break;
                    }
                    thread::sleep(Duration::from_millis(150));
                }
                Err(_) => break,
            }
        }
        if let Some((mx, my, mz, out_item)) = machine_reload_spec.clone() {
            let (persist_ok, hopper_ok) =
                run_machine_reload_phase(&work, (mx, my, mz), &out_item, &mut log_lines);
            if !persist_ok {
                machines_ok = false;
                failures.push("machine persistence failed after server restart".to_string());
            }
            if !hopper_ok {
                machines_ok = false;
                failures.push("machine hopper extraction failed".to_string());
            }
        }
        let _ = fs::write(&log_path, log_lines.join("\n"));
        let scan = scan_log_text(&log_lines, mod_id);
        let mut guis_ok = true;
        let expected_gui_entries: Vec<String> = project
            .guis()
            .into_iter()
            .map(|g| crate::gui::gui_summary(project, g))
            .collect();
        if !expected_gui_entries.is_empty() {
            let line = log_lines.iter().rev().find(|l| l.contains("Blockia guis:"));
            let mut entries: Vec<String> = Vec::new();
            if let Some(line) = line {
                let body = line
                    .split_once("Blockia guis:")
                    .map(|(_, b)| b.trim())
                    .unwrap_or("");
                entries = body
                    .split(';')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            }
            let mut a = entries.clone();
            let mut b = expected_gui_entries.clone();
            a.sort();
            b.sort();
            if a != b {
                guis_ok = false;
                failures.push(format!(
                    "gui log entries mismatch: got {:?} expected {:?}",
                    entries, expected_gui_entries
                ));
            }
        }
        let clean_shutdown = exit_ok
            && log_lines
                .iter()
                .any(|l| l.contains("Stopping server") || l.contains("Stopping the server"));
        let recipe_ok = recipe_commands_ok
            && !scan.recipe_error
            && !scan.loot_error
            && !scan.tag_error
            && scan.fatal_errors.is_empty();
        let mod_loaded = scan.mod_loaded;
        let passed = scan.done_seen
            && mod_loaded
            && registries_ok
            && recipe_ok
            && components_ok
            && mobs_ok
            && worldgen_ok
            && enchantments_ok
            && effects_ok
            && sounds_ok
            && guis_ok
            && machines_ok
            && redstones_ok
            && professions_ok
            && crops_ok
            && fluids_ok
            && commands_ok
            && advancements_ok
            && dimensions_ok
            && config_ok
            && clean_shutdown;
        let mut message_fa = if passed {
            format!(
                "تست واقعی سرور درست بود: سرور بالا اومد، {} آیتم و {} بلوک شناخته شدن، {} دستور ساخت لود شد و سرور تمیز خاموش شد.",
                crate::export::to_fa_digits(items.len()),
                crate::export::to_fa_digits(blocks.len()),
                crate::export::to_fa_digits(recipes.len())
            )
        } else {
            let mut problems = Vec::new();
            if !mod_loaded {
                problems.push("مود لود نشد".to_string());
            }
            if !registries_ok {
                problems.push("شناسه‌های ثبت‌شده پیدا نشدن".to_string());
            }
            if !recipe_ok {
                problems.push("دستور ساخت درست لود نشد".to_string());
            }
            if !components_ok {
                problems.push("اطلاعات غذا/کامپوننت آیتم‌ها درست نبود".to_string());
            }
            if !mobs_ok {
                problems.push("موجودها یا خاصیت‌هاشون درست ثبت نشدن".to_string());
            }
            if !worldgen_ok {
                problems.push("فیچر دنیا (سنگ معدن/درخت/گل) توی دنیا ساخته نشد".to_string());
            }
            if !enchantments_ok {
                problems.push("طلسم‌ها لود یا روی آیتم اعمال نشدن".to_string());
            }
            if !effects_ok {
                problems.push("افکت‌ها اعمال یا تیک نخوردن".to_string());
            }
            if !sounds_ok {
                problems.push("آیتم دیسک موسیقی یا صدای مود درست ساخته نشد".to_string());
            }
            if !guis_ok {
                problems.push("صفحه‌های رابط درست ثبت یا گزارش نشدن".to_string());
            }
            if !machines_ok {
                problems.push(
                    "ماشین‌ها پردازش، مقایسه‌گر، ذخیره‌سازی یا هاپر رو درست انجام ندادن".to_string(),
                );
            }
            if !fluids_ok {
                problems.push("مایع ثبت نشد، جاری نشد یا سطل و بلوکش درست کار نکردن".to_string());
            }
            if !redstones_ok {
                problems.push("اهرم/چراغ ردستون سیگنال درست ندادن".to_string());
            }
            if !professions_ok {
                problems.push("شغل یا معامله‌های روستایی توی سرور لود نشدن".to_string());
            }
            if !dimensions_ok {
                problems.push("بعد سفارشی لود نشد یا دستور توش اجرا نشد".to_string());
            }
            if !clean_shutdown {
                problems.push("سرور تمیز خاموش نشد".to_string());
            }
            if problems.is_empty() {
                format!("تست سرور کامل نشد: {}", failures.join("؛ "))
            } else {
                format!("تست سرور مشکل داشت: {}", problems.join("، "))
            }
        };
        if !failures.is_empty() {
            message_fa.push_str(&format!(" ({})", failures.join("; ")));
        }
        Ok(BootView {
            state: if passed { "passed" } else { "failed" }.to_string(),
            message_fa,
            done_seen: scan.done_seen,
            mod_loaded,
            registries_ok,
            recipe_ok,
            components_ok,
            mobs_ok,
            worldgen_ok,
            enchantments_ok,
            effects_ok,
            sounds_ok,
            guis_ok,
            machines_ok,
            redstones_ok,
            professions_ok,
            crops_ok,
            fluids_ok,
            commands_ok,
            advancements_ok,
            dimensions_ok,
            config_ok,
            clean_shutdown,
            log_lines: log_lines.iter().rev().take(120).rev().cloned().collect(),
            log_path: Some(log_path_string.clone()),
            duration_ms: started.elapsed().as_millis() as u64,
        })
    })();
    stage_result.unwrap_or_else(|err| {
        failed(
            "اجرای سرور تست شروع نشد؛ جزئیات فنی توی لاگه.",
            vec![format!("boot error: {err}")],
            Some(log_path_string.clone()),
        )
    })
}

/// Stage 43 deliverable: boot the standalone datapack zip on a real
/// vanilla-profile server (official server.jar, no mods, fresh temp world),
/// verify it is enabled, reloads, advancements load without validation
/// problems, and included enchantments/features/dimensions actually work.
pub fn run_vanilla_datapack_boot(
    project: &ModProject,
    timeout_secs: u64,
) -> crate::api::StandaloneBootView {
    use crate::api::StandaloneBootView;
    let started = Instant::now();
    let plan = crate::standalone::analyze_standalone(project);
    let zip_name = plan.view.datapack_zip_name.clone();
    let mut view = StandaloneBootView {
        state: "running".to_string(),
        pack_zip_name: zip_name.clone(),
        ..StandaloneBootView::default()
    };
    let cache = match ensure_cache() {
        Ok(c) => c,
        Err(err) => {
            view.state = "failed".to_string();
            view.message_fa =
                "دانلود ابزار سرور تست نشد. اینترنت را چک کن و دوباره امتحان کن.".to_string();
            view.log_lines = vec![format!("vanilla boot cache error: {err}")];
            view.duration_ms = started.elapsed().as_millis() as u64;
            return view;
        }
    };
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let work = std::env::temp_dir().join(format!(
        "blockia-standalone-boot-{}-{stamp}",
        std::process::id()
    ));
    let log_path = work.join("boot.log");
    let log_path_string = log_path.display().to_string();
    let result = (|| -> Result<StandaloneBootView, String> {
        fs::create_dir_all(work.join("world/datapacks")).map_err(|e| format!("mkdir work: {e}"))?;
        for name in ["server.jar", "libraries"] {
            let src = cache.template.join(name);
            if !src.exists() {
                return Err(format!("missing cached server file {name}"));
            }
            link_or_copy(&src, &work.join(name))?;
        }
        fs::write(
            work.join("world/datapacks").join(&zip_name),
            &plan.datapack_zip,
        )
        .map_err(|e| format!("write datapack zip: {e}"))?;
        fs::write(work.join("eula.txt"), "eula=true\n").map_err(|e| format!("write eula: {e}"))?;
        let port = free_port();
        let props = format!(
            "online-mode=false\nserver-port={port}\nmax-players=1\nview-distance=4\nsimulation-distance=4\nspawn-protection=0\nlevel-seed=blockia\nlevel-name=world\nmotd=Blockia Standalone Test\nenable-status=false\nsync-chunk-writes=false\n"
        );
        fs::write(work.join("server.properties"), props)
            .map_err(|e| format!("write server.properties: {e}"))?;
        let mut child = Command::new("java")
            .args(["-Xmx1G", "-jar", "server.jar", "nogui"])
            .current_dir(&work)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("spawn java: {e}"))?;
        let (tx, rx) = mpsc::channel::<String>();
        if let Some(stdout) = child.stdout.take() {
            let tx2 = tx.clone();
            thread::spawn(move || {
                let reader = BufReader::new(stdout);
                for line in reader.lines().map_while(Result::ok) {
                    let _ = tx2.send(line);
                }
            });
        }
        if let Some(stderr) = child.stderr.take() {
            let tx2 = tx.clone();
            thread::spawn(move || {
                let reader = BufReader::new(stderr);
                for line in reader.lines().map_while(Result::ok) {
                    let _ = tx2.send(format!("[stderr] {line}"));
                }
            });
        }
        drop(tx);
        let mut log_lines: Vec<String> = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(timeout_secs.max(60));
        let mut done_seen = false;
        while Instant::now() < deadline {
            match rx.recv_timeout(Duration::from_millis(200)) {
                Ok(line) => {
                    let is_done = line.contains("Done (");
                    log_lines.push(line);
                    if is_done {
                        done_seen = true;
                        break;
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        if !done_seen {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::write(&log_path, log_lines.join("\n"));
            let message_fa =
                "سرور وانیلا تا رسیدن به مرحلهٔ Done بالا نیومد؛ لاگ را نگاه کن.".to_string();
            return Ok(StandaloneBootView {
                state: "failed".to_string(),
                message_fa,
                pack_zip_name: zip_name.clone(),
                log_lines: log_lines.iter().rev().take(100).rev().cloned().collect(),
                log_path: Some(log_path_string.clone()),
                duration_ms: started.elapsed().as_millis() as u64,
                ..StandaloneBootView::default()
            });
        }
        let mut stdin = child.stdin.take().ok_or("missing stdin")?;
        // Verify the pack is enabled (world/datapacks packs are enabled by
        // default on a fresh world; enable explicitly if not).
        let list = send_command(
            &mut stdin,
            &rx,
            &mut log_lines,
            "datapack list enabled",
            Duration::from_secs(30),
        )
        .unwrap_or_default();
        let mut datapack_enabled = list.contains(&zip_name);
        if !datapack_enabled {
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("datapack enable \"file/{zip_name}\""),
                Duration::from_secs(30),
            );
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "reload",
                Duration::from_secs(30),
            );
            thread::sleep(Duration::from_millis(2500));
            let list_again = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "datapack list enabled",
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            datapack_enabled = list_again.contains(&zip_name);
            let _ = list_again;
        }
        let reload = send_command(
            &mut stdin,
            &rx,
            &mut log_lines,
            "reload",
            Duration::from_secs(30),
        )
        .unwrap_or_default();
        let reloaded = reload.contains("Reloading!") && !reload.contains("Reload failed");
        thread::sleep(Duration::from_millis(2500));
        let adv_count = log_lines.iter().find_map(|line| {
            let rest = line.split("Loaded ").nth(1)?;
            if !rest.contains(" advancements") {
                return None;
            }
            rest.split_whitespace().next()?.parse::<u32>().ok()
        });
        let advancements_loaded = adv_count.map(|n| n > 1919).unwrap_or(false);
        // Enchantments: apply each included enchantment to a real held item.
        let mut enchantments_ok = true;
        let mut failures: Vec<String> = Vec::new();
        let _ = send_command(
            &mut stdin,
            &rx,
            &mut log_lines,
            "forceload add 0 0",
            Duration::from_secs(30),
        );
        thread::sleep(Duration::from_millis(500));
        for (index, ench_id) in plan.included.enchantments.iter().enumerate() {
            let Some(ench) = project
                .enchantments()
                .into_iter()
                .find(|e| e.id == *ench_id)
            else {
                continue;
            };
            let tag = format!("blockia_standalone_ench_{index}");
            let x = (index as i32 % 4) * 3;
            let summon = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!(
                    "summon zombie {x} 101 0 {{NoGravity:1b,Tags:[\"{tag}\"],equipment:{{mainhand:{{id:\"minecraft:iron_sword\",count:1}}}}}}"
                ),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            let level = ench.max_level.clamp(1, 2);
            let mut applied = String::new();
            let mut data = String::new();
            for attempt in 0..5u32 {
                applied = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("enchant @e[tag={tag},limit=1] {} {level}", ench.id),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                data = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!("data get entity @e[tag={tag},limit=1] equipment"),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if data.contains(&ench.id) {
                    break;
                }
                if attempt < 4 {
                    thread::sleep(Duration::from_millis(350));
                }
            }
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("kill @e[tag={tag}]"),
                Duration::from_secs(30),
            );
            let applied_ok = summon.contains("Summoned")
                && (applied.contains("Enchanted")
                    || applied.contains("Applied")
                    || applied.to_ascii_lowercase().contains("enchant"));
            if !applied_ok || !data.contains(&ench.id) {
                enchantments_ok = false;
                failures.push(format!(
                    "{}: enchant failed ({} | {})",
                    ench.id,
                    applied.trim(),
                    data.trim()
                ));
            }
        }
        // Features: place each included vanilla ore feature inside a stone box.
        let mut features_ok = true;
        let ore_features: Vec<&crate::ir::FeatureNode> = project
            .features()
            .into_iter()
            .filter(|f| {
                f.feature_kind == crate::ir::FeatureKind::Ore
                    && plan.included.features.contains(&f.id)
                    && f.block.trim().starts_with("minecraft:")
                    && f.replace.trim().starts_with("minecraft:")
            })
            .collect();
        if !ore_features.is_empty() {
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                "fill 0 0 0 15 60 15 minecraft:stone",
                Duration::from_secs(30),
            );
            thread::sleep(Duration::from_millis(600));
            for feature in ore_features {
                let mut placed = String::new();
                for attempt in 0..8u32 {
                    let _ = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        &format!(
                            "fill 0 0 0 15 60 15 minecraft:stone replace {}",
                            feature.replace.trim()
                        ),
                        Duration::from_secs(30),
                    );
                    let ready = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        "execute if block 6 37 6 minecraft:stone if block 10 37 10 minecraft:stone if block 6 43 10 minecraft:stone if block 10 43 6 minecraft:stone if block 8 40 8 minecraft:stone",
                        Duration::from_secs(30),
                    )
                    .unwrap_or_default();
                    if !ready.contains("Test passed") {
                        thread::sleep(Duration::from_millis(250));
                        continue;
                    }
                    placed = send_command(
                        &mut stdin,
                        &rx,
                        &mut log_lines,
                        &format!("place feature {} 8 40 8", feature.id),
                        Duration::from_secs(30),
                    )
                    .unwrap_or_default();
                    if placed.contains("Placed") {
                        break;
                    }
                    if attempt < 7 {
                        thread::sleep(Duration::from_millis(250));
                    }
                }
                let replaced = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!(
                        "fill 0 0 0 15 60 15 minecraft:air replace {}",
                        feature.block.trim()
                    ),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                let _ = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    "fill 0 0 0 15 60 15 minecraft:air",
                    Duration::from_secs(30),
                );
                if !placed.contains("Placed") || !replaced.contains("Successfully filled") {
                    features_ok = false;
                    failures.push(format!(
                        "{}: feature did not place ({} | {})",
                        feature.id,
                        placed.trim(),
                        replaced.trim()
                    ));
                }
            }
        }
        // Dimensions: execute a real command inside each included dimension.
        let mut dimensions_ok = true;
        for dim_id in &plan.included.dimensions {
            let Some(dim) = project.dimensions().into_iter().find(|d| d.id == *dim_id) else {
                continue;
            };
            let _ = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("execute in {} run forceload add 0 0", dim.id),
                Duration::from_secs(30),
            );
            let y = dim.min_y + (dim.height / 2).clamp(1, dim.height.max(1) - 1);
            let mut placed = String::new();
            for _ in 0..12 {
                placed = send_command(
                    &mut stdin,
                    &rx,
                    &mut log_lines,
                    &format!(
                        "execute in {} run setblock 0 {} 0 minecraft:stone",
                        dim.id, y
                    ),
                    Duration::from_secs(30),
                )
                .unwrap_or_default();
                if placed.contains("Changed") {
                    break;
                }
                thread::sleep(Duration::from_millis(300));
            }
            let checked = send_command(
                &mut stdin,
                &rx,
                &mut log_lines,
                &format!("execute in {} if block 0 {} 0 minecraft:stone", dim.id, y),
                Duration::from_secs(30),
            )
            .unwrap_or_default();
            if !placed.contains("Changed") || !checked.contains("Test passed") {
                dimensions_ok = false;
                failures.push(format!(
                    "{}: dimension failed ({} | {})",
                    dim.id,
                    placed.trim(),
                    checked.trim()
                ));
            }
        }
        let _ = writeln!(stdin, "stop");
        let _ = stdin.flush();
        drop(stdin);
        let exit_deadline = Instant::now() + Duration::from_secs(45);
        let mut exit_ok = false;
        loop {
            while let Ok(line) = rx.try_recv() {
                log_lines.push(line);
            }
            match child.try_wait() {
                Ok(Some(status)) => {
                    exit_ok = status.success();
                    break;
                }
                Ok(None) => {
                    if Instant::now() > exit_deadline {
                        let _ = child.kill();
                        let _ = child.wait();
                        break;
                    }
                    thread::sleep(Duration::from_millis(150));
                }
                Err(_) => break,
            }
        }
        let _ = fs::write(&log_path, log_lines.join("\n"));
        let lower = log_lines.join("\n").to_ascii_lowercase();
        let clean_log = !lower.contains("failed to parse")
            && !lower.contains("couldn't parse")
            && !lower.contains("found validation problems in advancement")
            && !lower.contains("errors in registry")
            && !lower.contains("failed to load registries")
            && !lower.contains("failed to load datapack")
            && !lower.contains("failed to start the minecraft server");
        let clean_shutdown = exit_ok
            && log_lines
                .iter()
                .any(|l| l.contains("Stopping server") || l.contains("Stopping the server"));
        let passed = datapack_enabled
            && reloaded
            && advancements_loaded
            && enchantments_ok
            && features_ok
            && dimensions_ok
            && clean_log
            && clean_shutdown;
        let message_fa = if passed {
            "تست سرور وانیلا درست بود: بستهٔ داده فعال شد، reload جواب داد، دستاورد/طلسم/فیچر/بعد لود شدن و سرور تمیز خاموش شد.".to_string()
        } else {
            let mut problems = Vec::new();
            if !datapack_enabled {
                problems.push("بستهٔ داده فعال نشد".to_string());
            }
            if !reloaded {
                problems.push("reload انجام نشد".to_string());
            }
            if !advancements_loaded {
                problems.push("دستاوردها لود نشدن".to_string());
            }
            if !enchantments_ok {
                problems.push("طلسم روی آیتم اعمال نشد".to_string());
            }
            if !features_ok {
                problems.push("فیچر در دنیا ساخته نشد".to_string());
            }
            if !dimensions_ok {
                problems.push("بعد سفارشی لود نشد".to_string());
            }
            if !clean_log {
                problems.push("لاگ سرور خطای پارس داشت".to_string());
            }
            if !clean_shutdown {
                problems.push("سرور تمیز خاموش نشد".to_string());
            }
            if !failures.is_empty() {
                problems.push(failures.join("؛ "));
            }
            format!("تست سرور وانیلا مشکل داشت: {}", problems.join("، "))
        };
        let _ = failures;
        Ok(StandaloneBootView {
            state: if passed { "passed" } else { "failed" }.to_string(),
            message_fa,
            done_seen,
            datapack_enabled,
            reloaded,
            advancements_loaded,
            enchantments_ok,
            features_ok,
            dimensions_ok,
            clean_log,
            clean_shutdown,
            pack_zip_name: zip_name.clone(),
            log_lines: log_lines.iter().rev().take(120).rev().cloned().collect(),
            log_path: Some(log_path_string.clone()),
            duration_ms: started.elapsed().as_millis() as u64,
        })
    })();
    match result {
        Ok(view) => view,
        Err(err) => {
            view.state = "failed".to_string();
            view.message_fa = "اجرای سرور وانیلا شروع نشد؛ جزئیات فنی توی لاگه.".to_string();
            view.log_lines = vec![format!("vanilla boot error: {err}")];
            view.log_path = Some(log_path_string);
            view.duration_ms = started.elapsed().as_millis() as u64;
            view
        }
    }
}

/// Project summary used by the boot test messages/tests.
pub fn project_registry_counts(project: &ModProject) -> BTreeMap<&'static str, usize> {
    let mut counts = BTreeMap::new();
    counts.insert("item", sorted_ids(project, "item").len());
    counts.insert("block", sorted_ids(project, "block").len());
    counts.insert("recipe", sorted_ids(project, "recipe").len());
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<String> {
        text.lines().map(|l| l.to_string()).collect()
    }

    #[test]
    fn scan_detects_success_markers() {
        let log = lines(
            "Loading 3 mods:\n\t- firecraft 1.0.0\n[main/INFO]: Loaded firecraft 1.0.0\n[Server thread/INFO]: Done (2.6s)!\n",
        );
        let scan = scan_log_text(&log, "firecraft");
        assert!(scan.done_seen);
        assert!(scan.mod_loaded);
        assert!(!scan.recipe_error);
        assert!(!scan.loot_error);
        assert!(!scan.tag_error);
        assert!(scan.fatal_errors.is_empty());
    }

    #[test]
    fn scan_detects_recipe_and_fatal_errors() {
        let log = lines(
            "> Errors in registry minecraft:recipe:\n>> Errors in element firecraft:thing:\n[main/ERROR]: Could not execute entrypoint stage 'main'\n",
        );
        let scan = scan_log_text(&log, "firecraft");
        assert!(scan.recipe_error);
        assert_eq!(scan.fatal_errors.len(), 1);
        assert!(!scan.done_seen);
        assert!(!scan.mod_loaded);
    }
}
