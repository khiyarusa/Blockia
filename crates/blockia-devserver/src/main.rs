use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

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
    } else if dist.join("index.html").is_file() {
        Some(dist.join("index.html"))
    } else {
        None
    }
}

fn main() {
    let mut port: u16 = 4173;
    let mut dist = PathBuf::from("frontend/dist");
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
            _ => {}
        }
        i += 1;
    }
    let dist = Arc::new(dist.canonicalize().unwrap_or(dist));
    let addr = format!("127.0.0.1:{port}");
    let server = Server::http(&addr).expect("bind devserver");
    eprintln!(
        "blockia-devserver listening on http://{addr} (dist {})",
        dist.display()
    );

    for request in server.incoming_requests() {
        if let Err(err) = handle(request, &dist) {
            eprintln!("request error: {err}");
        }
    }
}

fn handle(request: Request, dist: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let url = request.url().split('?').next().unwrap_or("/").to_string();
    if url == "/api/health" {
        let body = serde_json::json!({
            "ok": true,
            "app": blockia_core::APP_NAME,
            "target": blockia_core::target_summary(),
            "irVersion": blockia_core::IR_VERSION,
        })
        .to_string();
        request.respond(json_response(body, 200))?;
        return Ok(());
    }

    if url == "/api/snapshot" {
        let body = serde_json::json!({ "stage": 0, "message": "هیچ پروژه‌ای باز نیست" }).to_string();
        request.respond(json_response(body, 200))?;
        return Ok(());
    }

    if request.method().as_str() == "POST" {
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
