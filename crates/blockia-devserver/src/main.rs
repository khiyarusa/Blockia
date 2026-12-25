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
    let mut project_dir: Option<PathBuf> = None;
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
            "--project-dir" if i + 1 < args.len() => {
                project_dir = Some(PathBuf::from(&args[i + 1]));
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    let dist = Arc::new(dist.canonicalize().unwrap_or(dist));
    let mut bridge = if demo {
        Bridge::new_demo()
    } else {
        Bridge::new_empty()
    };
    if let Some(dir) = project_dir {
        bridge.set_project_dir(dir);
    }
    let bridge = Arc::new(Mutex::new(bridge));
    let addr = format!("127.0.0.1:{port}");
    let server = Server::http(&addr).expect("bind devserver");
    eprintln!(
        "blockia-devserver listening on http://{addr} (dist {})",
        dist.display()
    );

    for request in server.incoming_requests() {
        if let Err(err) = handle(request, &dist, &bridge) {
            eprintln!("request error: {err}");
        }
    }
}

fn handle(
    mut request: Request,
    dist: &Path,
    bridge: &Arc<Mutex<Bridge>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let url = request.url().split('?').next().unwrap_or("/").to_string();
    let method = request.method().as_str().to_string();

    if url.starts_with("/api/") {
        let mut body = String::new();
        if method == "POST" {
            request.as_reader().read_to_string(&mut body)?;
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
