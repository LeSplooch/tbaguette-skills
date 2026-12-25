//! Zero-dependency hardened loopback HTTP server (`127.0.0.1:0`) for Plan
//! Canvas and UI Canvas.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, UNIX_EPOCH};

use anyhow::{Context, Result};
use atelier_core::markdown::{self, RenderCtx};
use chrono::Utc;
use serde_json::{Value, json};

use super::{
    Annotation, CanvasMode, CanvasSessionFile, DeliveryQueue, PresenceTracker, assets,
    atomic_write_private, ct_eq, export_ui_edits, generate_token, now_ms, parse_headers,
    sha256_bytes,
};

const MAX_BODY_BYTES: usize = 4 * 1024 * 1024;
const CSP_HEADER: &str = "default-src 'none'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; frame-src 'none'; frame-ancestors 'none'; base-uri 'none'";

struct ServerState {
    mode: CanvasMode,
    port: u16,
    token: String,
    workspace_root: PathBuf,
    _allow_dirs: Vec<PathBuf>,
    target_canon: PathBuf,
    state_file: Option<PathBuf>,
    queue: Mutex<DeliveryQueue>,
    presence: Mutex<PresenceTracker>,
    stop: AtomicBool,
}

pub struct CanvasHandle {
    pub port: u16,
    pub token: String,
    state: Arc<ServerState>,
    thread: Option<JoinHandle<()>>,
}

impl CanvasHandle {
    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// URL with fragment-only bearer bootstrap (`#token=...` is never sent over HTTP).
    pub fn auth_url(&self) -> String {
        format!("http://127.0.0.1:{}/#token={}", self.port, self.token)
    }

    pub fn stop(&mut self) {
        self.state.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(("127.0.0.1", self.port));
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }

    pub fn wait(mut self) {
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for CanvasHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn start_server(
    mode: CanvasMode,
    workspace_root: PathBuf,
    allow_dirs: Vec<PathBuf>,
    target_canon: PathBuf,
    state_file: Option<PathBuf>,
) -> Result<CanvasHandle> {
    // Strictly loopback ephemeral port.
    let listener = TcpListener::bind("127.0.0.1:0").context("binding loopback 127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let token = generate_token();
    listener.set_nonblocking(true)?;

    let state = Arc::new(ServerState {
        mode,
        port,
        token: token.clone(),
        workspace_root: workspace_root.clone(),
        _allow_dirs: allow_dirs,
        target_canon: target_canon.clone(),
        state_file: state_file.clone(),
        queue: Mutex::new(DeliveryQueue::default()),
        presence: Mutex::new(PresenceTracker::default()),
        stop: AtomicBool::new(false),
    });

    persist_state_file(&state);

    let bg = Arc::clone(&state);
    let thread = thread::spawn(move || {
        while !bg.stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _peer)) => {
                    let st = Arc::clone(&bg);
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
                    thread::spawn(move || {
                        let _ = handle_connection(stream, &st);
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(20));
                }
                Err(_) => break,
            }
        }
    });

    Ok(CanvasHandle {
        port,
        token,
        state,
        thread: Some(thread),
    })
}

fn persist_state_file(state: &ServerState) {
    let Some(ref path) = state.state_file else {
        return;
    };
    let pending_count = state.queue.lock().map(|q| q.pending_count()).unwrap_or(0);
    let sf = CanvasSessionFile {
        mode: state.mode,
        url: format!("http://127.0.0.1:{}/#token={}", state.port, state.token),
        port: state.port,
        token: state.token.clone(),
        target_file: state.target_canon.display().to_string(),
        workspace_root: state.workspace_root.display().to_string(),
        started_at: Utc::now().to_rfc3339(),
        pending_count,
    };
    if let Ok(text) = serde_json::to_string_pretty(&sf) {
        let _ = atomic_write_private(path, (text + "\n").as_bytes());
    }
}

fn send_response(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    content_type: &str,
    body: &[u8],
) -> Result<()> {
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         Content-Security-Policy: {CSP_HEADER}\r\n\
         X-Content-Type-Options: nosniff\r\n\
         X-Frame-Options: DENY\r\n\
         Referrer-Policy: no-referrer\r\n\
         Cache-Control: no-store\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()?;
    Ok(())
}

fn send_json(stream: &mut TcpStream, status: u16, reason: &str, val: &Value) -> Result<()> {
    let body = serde_json::to_vec(val)?;
    send_response(stream, status, reason, "application/json; charset=utf-8", &body)
}

fn origin_allowed(origin: &str, port: u16) -> bool {
    origin == format!("http://127.0.0.1:{port}") || origin == format!("http://localhost:{port}")
}

fn check_api_auth(
    headers: &std::collections::BTreeMap<String, String>,
    state: &ServerState,
    is_mutation: bool,
) -> Result<(), (u16, &'static str, &'static str)> {
    // Reject cross-origin requests explicitly.
    if let Some(origin) = headers.get("origin")
        && !origin_allowed(origin, state.port)
    {
        return Err((403, "Forbidden", "cross-origin request refused"));
    }
    // Reject iframe-originated feedback or approval attempts explicitly.
    if is_mutation {
        if let Some(dest) = headers.get("sec-fetch-dest")
            && dest.eq_ignore_ascii_case("iframe")
        {
            return Err((403, "Forbidden", "iframe-originated mutations are refused"));
        }
        if let Some(src) = headers.get("x-canvas-source")
            && src.eq_ignore_ascii_case("iframe")
        {
            return Err((403, "Forbidden", "iframe-originated mutations are refused"));
        }
    }
    let Some(auth) = headers.get("authorization") else {
        return Err((401, "Unauthorized", "missing bearer token"));
    };
    let Some(tok) = auth.strip_prefix("Bearer ") else {
        return Err((401, "Unauthorized", "invalid authorization scheme"));
    };
    if !ct_eq(tok.trim(), &state.token) {
        return Err((401, "Unauthorized", "invalid bearer token"));
    }
    Ok(())
}

fn handle_connection(mut stream: TcpStream, state: &ServerState) -> Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut raw_head = String::new();
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        raw_head.push_str(&line);
        if raw_head.len() > 32 * 1024 {
            return send_json(&mut stream, 431, "Request Header Fields Too Large", &json!({"error": "headers too large"}));
        }
    }
    let first_line = raw_head.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_path = parts.next().unwrap_or("/");
    let path = raw_path.split('?').next().unwrap_or("/");
    let headers = parse_headers(&raw_head);

    let content_len: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    if content_len > MAX_BODY_BYTES {
        return send_json(&mut stream, 413, "Payload Too Large", &json!({"error": "body exceeds 4 MiB"}));
    }
    let mut body = vec![0u8; content_len];
    if content_len > 0 {
        reader.read_exact(&mut body)?;
    }

    if method == "GET" && (path == "/" || path == "/index.html") {
        let html = assets::shell_html(state.mode);
        return send_response(
            &mut stream,
            200,
            "OK",
            "text/html; charset=utf-8",
            html.as_bytes(),
        );
    }

    if path.starts_with("/api/") {
        let is_mutation = method != "GET";
        if let Err((code, reason, msg)) = check_api_auth(&headers, state, is_mutation) {
            return send_json(&mut stream, code, reason, &json!({ "error": msg }));
        }
    }

    match (method, path) {
        ("GET", "/api/doc") => {
            let bytes = std::fs::read(&state.target_canon)?;
            let sha = sha256_bytes(&bytes);
            let mtime_ms = std::fs::metadata(&state.target_canon)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_millis() as u64);
            let text = String::from_utf8_lossy(&bytes).into_owned();
            let html = match state.mode {
                CanvasMode::Plan => {
                    if state.target_canon.extension().and_then(|e| e.to_str()) == Some("html") {
                        text.clone()
                    } else {
                        let empty = std::collections::BTreeSet::new();
                        let ctx = RenderCtx {
                            known_slugs: &empty,
                            base_path: "",
                            link_slugs: false,
                            current_slug: None,
                            relative_anchors: None,
                            heading_id_prefix: "",
                        };
                        markdown::render(&text, &ctx)
                    }
                }
                CanvasMode::Ui => text.clone(),
            };
            let presence = state
                .presence
                .lock()
                .ok()
                .and_then(|mut p| p.active(now_ms()));
            let pending_count = state.queue.lock().map(|q| q.pending_count()).unwrap_or(0);
            send_json(
                &mut stream,
                200,
                "OK",
                &json!({
                    "mode": state.mode,
                    "path": state.target_canon.display().to_string(),
                    "sha256": sha,
                    "mtime_ms": mtime_ms,
                    "html": html,
                    "presence": presence,
                    "pending_count": pending_count,
                }),
            )
        }
        ("GET", "/api/pending") => {
            let items = state
                .queue
                .lock()
                .map(|q| q.all_pending())
                .unwrap_or_default();
            send_json(&mut stream, 200, "OK", &json!({ "pending": items }))
        }
        ("POST", "/api/feedback") => {
            let v: Value = match serde_json::from_slice(&body) {
                Ok(val) => val,
                Err(_) => return send_json(&mut stream, 400, "Bad Request", &json!({"error": "invalid JSON"})),
            };
            let verdict = v["verdict"].as_str().unwrap_or("comment").to_string();
            if !matches!(verdict.as_str(), "approve" | "request_changes" | "comment" | "ui_export") {
                return send_json(&mut stream, 400, "Bad Request", &json!({"error": "invalid verdict"}));
            }
            let summary = v["summary"].as_str().unwrap_or("").to_string();
            let annotations: Vec<Annotation> = v
                .get("annotations")
                .and_then(|a| serde_json::from_value(a.clone()).ok())
                .unwrap_or_default();
            let item = state
                .queue
                .lock()
                .map_err(|_| anyhow::anyhow!("queue lock poisoned"))?
                .push(verdict, summary, annotations);
            persist_state_file(state);
            send_json(&mut stream, 200, "OK", &serde_json::to_value(item)?)
        }
        ("POST", "/api/take") => {
            let v: Value = serde_json::from_slice(&body).unwrap_or_default();
            let claim_id = v["claimId"].as_str().unwrap_or("default-claim");
            let items = state
                .queue
                .lock()
                .map_err(|_| anyhow::anyhow!("queue lock poisoned"))?
                .take(claim_id);
            persist_state_file(state);
            send_json(&mut stream, 200, "OK", &json!({ "claimId": claim_id, "items": items }))
        }
        ("POST", "/api/confirm") => {
            let v: Value = serde_json::from_slice(&body).unwrap_or_default();
            let claim_id = v["claimId"].as_str().unwrap_or("");
            let count = state
                .queue
                .lock()
                .map_err(|_| anyhow::anyhow!("queue lock poisoned"))?
                .confirm(claim_id);
            persist_state_file(state);
            send_json(&mut stream, 200, "OK", &json!({ "confirmed": count }))
        }
        ("POST", "/api/abort") => {
            let v: Value = serde_json::from_slice(&body).unwrap_or_default();
            let claim_id = v["claimId"].as_str().unwrap_or("");
            let count = state
                .queue
                .lock()
                .map_err(|_| anyhow::anyhow!("queue lock poisoned"))?
                .abort(claim_id);
            persist_state_file(state);
            send_json(&mut stream, 200, "OK", &json!({ "aborted": count }))
        }
        ("POST", "/api/typing") => {
            let v: Value = serde_json::from_slice(&body).unwrap_or_default();
            let label = v["label"].as_str().unwrap_or("Agent working...").to_string();
            let ttl_ms = v["ttlMs"].as_u64().unwrap_or(12_000).min(120_000);
            if let Ok(mut p) = state.presence.lock() {
                p.set(label.clone(), ttl_ms, now_ms());
            }
            send_json(&mut stream, 200, "OK", &json!({ "label": label, "ttlMs": ttl_ms }))
        }
        ("POST", "/api/export-ui") => {
            let v: Value = match serde_json::from_slice(&body) {
                Ok(val) => val,
                Err(_) => return send_json(&mut stream, 400, "Bad Request", &json!({"error": "invalid JSON"})),
            };
            let source_sha = v["sourceSha256"].as_str().unwrap_or("");
            let edited_html = v["editedHtml"].as_str().unwrap_or("");
            let ops = v.get("operations").cloned().unwrap_or_else(|| json!([]));
            match export_ui_edits(&state.target_canon, source_sha, edited_html, &ops) {
                Ok((html_path, json_path)) => {
                    let _ = state.queue.lock().map(|mut q| {
                        q.push(
                            "ui_export".to_string(),
                            format!(
                                "Exported UI edits to {} and {}",
                                html_path.display(),
                                json_path.display()
                            ),
                            Vec::new(),
                        )
                    });
                    persist_state_file(state);
                    send_json(
                        &mut stream,
                        200,
                        "OK",
                        &json!({
                            "editedHtmlFile": html_path.display().to_string(),
                            "editsJsonFile": json_path.display().to_string(),
                        }),
                    )
                }
                Err(e) => send_json(&mut stream, 409, "Conflict", &json!({ "error": format!("{e:#}") })),
            }
        }
        ("POST", "/api/stop") => {
            state.stop.store(true, Ordering::SeqCst);
            send_json(&mut stream, 200, "OK", &json!({ "stopped": true }))
        }
        _ => send_json(&mut stream, 404, "Not Found", &json!({ "error": "not found" })),
    }
}
