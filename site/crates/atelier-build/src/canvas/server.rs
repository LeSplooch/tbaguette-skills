//! Zero-dependency hardened loopback HTTP server (`127.0.0.1:0`) for Plan
//! Canvas and UI Canvas.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow};
use atelier_core::markdown::{self, RenderCtx};
use chrono::Utc;
use serde_json::{Value, json};

use super::{
    Annotation, CanvasMode, CanvasSessionFile, DeliveryQueue, PresenceTracker, assets,
    atomic_write_private, ct_eq, export_ui_edits, generate_token, now_ms, parse_headers_strict,
    resolve_contained_file, sanitize_canvas_html, sha256_bytes,
};

const MAX_HEADER_BYTES: usize = 32 * 1024;
const MAX_BODY_BYTES: usize = 4 * 1024 * 1024;
const MAX_CONCURRENT_CONNS: usize = 32;
const EXCHANGE_CODE_TTL_MS: u64 = 60_000;

/// Strict CSP: zero `'unsafe-inline'` in `script-src`; all canvas JS served from
/// same-origin static routes (`/canvas-plan.js`, `/canvas-ui.js`).
const CSP_HEADER: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; frame-src 'none'; frame-ancestors 'none'; base-uri 'none'";

struct BrowserSession {
    cookie_token: String,
    csrf_token: String,
}

struct ServerState {
    mode: CanvasMode,
    port: u16,
    token: String,
    workspace_root: PathBuf,
    allow_dirs: Vec<PathBuf>,
    target_canon: PathBuf,
    state_file: Option<PathBuf>,
    queue: Mutex<DeliveryQueue>,
    presence: Mutex<PresenceTracker>,
    exchange_codes: Mutex<BTreeMap<String, u64>>,
    browser_sessions: Mutex<Vec<BrowserSession>>,
    active_conns: AtomicUsize,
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

    /// Issues a single-use short-lived (60 s) browser bootstrap URL (`#code=...`)
    /// so the master bearer token never enters process `argv` or browser URLs.
    pub fn issue_exchange_url(&self) -> Result<String> {
        let code = issue_exchange_code(&self.state)?;
        Ok(format!("http://127.0.0.1:{}/#code={code}", self.port))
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

struct ConnGuard<'a>(&'a AtomicUsize);
impl Drop for ConnGuard<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

fn issue_exchange_code(state: &ServerState) -> Result<String> {
    let code = generate_token()?;
    let expires = now_ms().saturating_add(EXCHANGE_CODE_TTL_MS);
    let mut map = state
        .exchange_codes
        .lock()
        .map_err(|_| anyhow!("exchange_codes lock poisoned"))?;
    let now = now_ms();
    map.retain(|_, exp| *exp >= now);
    map.insert(code.clone(), expires);
    Ok(code)
}

pub fn start_server(
    mode: CanvasMode,
    workspace_root: PathBuf,
    allow_dirs: Vec<PathBuf>,
    target_canon: PathBuf,
    state_file: Option<PathBuf>,
) -> Result<CanvasHandle> {
    let listener = TcpListener::bind("127.0.0.1:0").context("binding loopback 127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let token = generate_token()?;
    listener.set_nonblocking(true)?;

    let state = Arc::new(ServerState {
        mode,
        port,
        token: token.clone(),
        workspace_root,
        allow_dirs,
        target_canon,
        state_file,
        queue: Mutex::new(DeliveryQueue::default()),
        presence: Mutex::new(PresenceTracker::default()),
        exchange_codes: Mutex::new(BTreeMap::new()),
        browser_sessions: Mutex::new(Vec::new()),
        active_conns: AtomicUsize::new(0),
        stop: AtomicBool::new(false),
    });

    persist_state_file(&state)?;

    let bg = Arc::clone(&state);
    let thread = thread::spawn(move || {
        while !bg.stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut stream, _peer)) => {
                    let prev = bg.active_conns.fetch_add(1, Ordering::SeqCst);
                    if prev >= MAX_CONCURRENT_CONNS {
                        bg.active_conns.fetch_sub(1, Ordering::SeqCst);
                        let _ = send_json(
                            &mut stream,
                            503,
                            "Service Unavailable",
                            &json!({"error": "too many concurrent connections"}),
                            None,
                        );
                        continue;
                    }
                    let st = Arc::clone(&bg);
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
                    thread::spawn(move || {
                        let _guard = ConnGuard(&st.active_conns);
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

fn persist_state_file(state: &ServerState) -> Result<()> {
    let Some(ref path) = state.state_file else {
        return Ok(());
    };
    let pending_items = state
        .queue
        .lock()
        .map(|q| q.all_pending())
        .unwrap_or_default();
    let sf = CanvasSessionFile {
        mode: state.mode,
        url: format!("http://127.0.0.1:{}/", state.port),
        port: state.port,
        token: state.token.clone(),
        target_file: state.target_canon.display().to_string(),
        workspace_root: state.workspace_root.display().to_string(),
        started_at: Utc::now().to_rfc3339(),
        pending_count: pending_items.len(),
        pending_items,
    };
    let text = serde_json::to_string_pretty(&sf)?;
    atomic_write_private(path, (text + "\n").as_bytes())
}

fn send_response(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    content_type: &str,
    body: &[u8],
    extra_header: Option<&str>,
) -> Result<()> {
    let extra = extra_header.map(|h| format!("{h}\r\n")).unwrap_or_default();
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         Content-Security-Policy: {CSP_HEADER}\r\n\
         X-Content-Type-Options: nosniff\r\n\
         X-Frame-Options: DENY\r\n\
         Referrer-Policy: no-referrer\r\n\
         Cache-Control: no-store\r\n\
         {extra}\
         Connection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()?;
    Ok(())
}

fn send_json(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    val: &Value,
    extra_header: Option<&str>,
) -> Result<()> {
    let body = serde_json::to_vec(val)?;
    send_response(
        stream,
        status,
        reason,
        "application/json; charset=utf-8",
        &body,
        extra_header,
    )
}

fn host_allowed(host: &str, port: u16) -> bool {
    let h = host.trim().to_ascii_lowercase();
    h == format!("127.0.0.1:{port}") || h == format!("localhost:{port}")
}

fn origin_allowed(origin: &str, port: u16) -> bool {
    origin == format!("http://127.0.0.1:{port}") || origin == format!("http://localhost:{port}")
}

fn extract_cookie<'a>(cookie_header: &'a str, name: &str) -> Option<&'a str> {
    for part in cookie_header.split(';') {
        if let Some((k, v)) = part.trim().split_once('=')
            && k.trim() == name
        {
            return Some(v.trim());
        }
    }
    None
}

fn check_origin_and_frame(
    headers: &BTreeMap<String, String>,
    state: &ServerState,
    is_mutation: bool,
) -> Result<(), (u16, &'static str, &'static str)> {
    if let Some(origin) = headers.get("origin")
        && !origin_allowed(origin, state.port)
    {
        return Err((403, "Forbidden", "cross-origin request refused"));
    }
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
    Ok(())
}

fn check_api_auth(
    headers: &BTreeMap<String, String>,
    state: &ServerState,
    is_mutation: bool,
) -> Result<(), (u16, &'static str, &'static str)> {
    check_origin_and_frame(headers, state, is_mutation)?;

    // Path 1: Bearer token (CLI / automated callers).
    if let Some(auth) = headers.get("authorization") {
        let Some(tok) = auth.strip_prefix("Bearer ") else {
            return Err((401, "Unauthorized", "invalid authorization scheme"));
        };
        if ct_eq(tok.trim(), &state.token) {
            return Ok(());
        }
        return Err((401, "Unauthorized", "invalid bearer token"));
    }

    // Path 2: Browser HttpOnly session cookie + X-Canvas-Csrf header.
    if let (Some(cookie_hdr), Some(csrf_hdr)) =
        (headers.get("cookie"), headers.get("x-canvas-csrf"))
        && let Some(sess_tok) = extract_cookie(cookie_hdr, "atelier_canvas")
        && let Ok(sessions) = state.browser_sessions.lock()
        && sessions
            .iter()
            .any(|s| ct_eq(sess_tok, &s.cookie_token) && ct_eq(csrf_hdr.trim(), &s.csrf_token))
    {
        return Ok(());
    }

    Err((401, "Unauthorized", "missing or invalid credentials"))
}

/// Reads strictly up to `MAX_HEADER_BYTES` looking for `\r\n\r\n` or `\n\n`,
/// returning `(raw_head, already_read_body_prefix)`. Immune to unbounded
/// single-line OOM attacks.
fn read_bounded_head(stream: &mut TcpStream) -> Result<(String, Vec<u8>), (u16, &'static str, &'static str)> {
    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    let split_pos: Option<(usize, usize)> = loop {
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break Some((pos, 4));
        }
        if let Some(pos) = buf.windows(2).position(|w| w == b"\n\n") {
            break Some((pos, 2));
        }
        if buf.len() > MAX_HEADER_BYTES {
            return Err((431, "Request Header Fields Too Large", "headers exceed 32 KiB"));
        }
        let n = stream
            .read(&mut chunk)
            .map_err(|_| (400, "Bad Request", "failed reading request"))?;
        if n == 0 {
            break None;
        }
        buf.extend_from_slice(&chunk[..n]);
    };
    let Some((head_end, sep_len)) = split_pos else {
        return Err((400, "Bad Request", "incomplete HTTP headers"));
    };
    if head_end > MAX_HEADER_BYTES {
        return Err((431, "Request Header Fields Too Large", "headers exceed 32 KiB"));
    }
    let head = std::str::from_utf8(&buf[..head_end])
        .map_err(|_| (400, "Bad Request", "non-UTF-8 HTTP headers"))?
        .to_string();
    let tail = buf[head_end + sep_len..].to_vec();
    Ok((head, tail))
}

fn parse_json_body(body: &[u8]) -> Result<Value, (u16, &'static str, &'static str)> {
    serde_json::from_slice(body).map_err(|_| (400, "Bad Request", "invalid JSON body"))
}

fn handle_connection(mut stream: TcpStream, state: &ServerState) -> Result<()> {
    let (raw_head, body_prefix) = match read_bounded_head(&mut stream) {
        Ok(res) => res,
        Err((code, reason, msg)) => return send_json(&mut stream, code, reason, &json!({"error": msg}), None),
    };

    let first_line = raw_head.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_path = parts.next().unwrap_or("/");
    let path = raw_path.split('?').next().unwrap_or("/");

    let headers = match parse_headers_strict(&raw_head) {
        Ok(h) => h,
        Err(e) => {
            return send_json(
                &mut stream,
                400,
                "Bad Request",
                &json!({"error": format!("{e:#}")}),
                None,
            );
        }
    };

    // Enforce Host header strictly against DNS rebinding on every request.
    match headers.get("host") {
        Some(h) if host_allowed(h, state.port) => {}
        _ => {
            return send_json(
                &mut stream,
                403,
                "Forbidden",
                &json!({"error": "invalid or missing Host header"}),
                None,
            );
        }
    }

    // Refuse Transfer-Encoding (chunked smuggling) outright.
    if headers.contains_key("transfer-encoding") {
        return send_json(
            &mut stream,
            400,
            "Bad Request",
            &json!({"error": "Transfer-Encoding is not supported"}),
            None,
        );
    }

    let content_len: usize = match headers.get("content-length") {
        None => 0,
        Some(raw) => match raw.parse::<usize>() {
            Ok(n) => n,
            Err(_) => {
                return send_json(
                    &mut stream,
                    400,
                    "Bad Request",
                    &json!({"error": "invalid Content-Length"}),
                    None,
                );
            }
        },
    };
    if content_len > MAX_BODY_BYTES {
        return send_json(
            &mut stream,
            413,
            "Payload Too Large",
            &json!({"error": "body exceeds 4 MiB"}),
            None,
        );
    }

    let mut body = Vec::with_capacity(content_len);
    if body_prefix.len() >= content_len {
        body.extend_from_slice(&body_prefix[..content_len]);
    } else {
        body.extend_from_slice(&body_prefix);
        let remaining = content_len - body.len();
        let mut rest_buf = vec![0u8; remaining];
        if stream.read_exact(&mut rest_buf).is_err() {
            return send_json(
                &mut stream,
                400,
                "Bad Request",
                &json!({"error": "truncated request body"}),
                None,
            );
        }
        body.extend_from_slice(&rest_buf);
    }

    // Static shell & same-origin JS bundles (zero inline scripts!).
    if method == "GET" && (path == "/" || path == "/index.html") {
        let html = assets::shell_html(state.mode);
        return send_response(
            &mut stream,
            200,
            "OK",
            "text/html; charset=utf-8",
            html.as_bytes(),
            None,
        );
    }
    if method == "GET" && path == "/canvas-plan.js" {
        return send_response(
            &mut stream,
            200,
            "OK",
            "application/javascript; charset=utf-8",
            assets::PLAN_CANVAS_JS.as_bytes(),
            None,
        );
    }
    if method == "GET" && path == "/canvas-ui.js" {
        return send_response(
            &mut stream,
            200,
            "OK",
            "application/javascript; charset=utf-8",
            assets::UI_CANVAS_JS.as_bytes(),
            None,
        );
    }

    // One-time browser code exchange (does not require prior cookie/bearer).
    if method == "POST" && path == "/api/exchange" {
        if let Err((code, reason, msg)) = check_origin_and_frame(&headers, state, true) {
            return send_json(&mut stream, code, reason, &json!({ "error": msg }), None);
        }
        let v = match parse_json_body(&body) {
            Ok(val) => val,
            Err((code, reason, msg)) => return send_json(&mut stream, code, reason, &json!({"error": msg}), None),
        };
        let Some(code) = v["code"].as_str() else {
            return send_json(&mut stream, 400, "Bad Request", &json!({"error": "missing code"}), None);
        };
        let now = now_ms();
        let valid = {
            let Ok(mut codes) = state.exchange_codes.lock() else {
                return send_json(&mut stream, 500, "Internal Server Error", &json!({"error": "lock poisoned"}), None);
            };
            codes.retain(|_, exp| *exp >= now);
            let matched = codes.keys().find(|k| ct_eq(k, code)).cloned();
            if let Some(k) = matched {
                codes.remove(&k);
                true
            } else {
                false
            }
        };
        if !valid {
            return send_json(&mut stream, 401, "Unauthorized", &json!({"error": "invalid or expired exchange code"}), None);
        }
        let cookie_tok = generate_token()?;
        let csrf_tok = generate_token()?;
        if let Ok(mut sessions) = state.browser_sessions.lock() {
            if sessions.len() >= 16 {
                sessions.remove(0);
            }
            sessions.push(BrowserSession {
                cookie_token: cookie_tok.clone(),
                csrf_token: csrf_tok.clone(),
            });
        }
        let set_cookie = format!("Set-Cookie: atelier_canvas={cookie_tok}; HttpOnly; SameSite=Strict; Path=/");
        return send_json(
            &mut stream,
            200,
            "OK",
            &json!({ "csrf": csrf_tok }),
            Some(&set_cookie),
        );
    }

    if path.starts_with("/api/") {
        let is_mutation = method != "GET";
        if let Err((code, reason, msg)) = check_api_auth(&headers, state, is_mutation) {
            return send_json(&mut stream, code, reason, &json!({ "error": msg }), None);
        }
    }

    match (method, path) {
        // Mint a fresh single-use browser code (requires master Bearer auth).
        ("POST", "/api/exchange-code") => {
            let code = issue_exchange_code(state)?;
            send_json(&mut stream, 200, "OK", &json!({ "code": code }), None)
        }
        ("GET", "/api/doc") => {
            // Re-verify workspace containment before every read to defeat TOCTOU symlink swaps.
            let verified = match resolve_contained_file(
                &state.workspace_root,
                &state.allow_dirs,
                &state.target_canon,
            ) {
                Ok(p) => p,
                Err(e) => {
                    return send_json(
                        &mut stream,
                        403,
                        "Forbidden",
                        &json!({ "error": format!("{e:#}") }),
                        None,
                    );
                }
            };
            let bytes = std::fs::read(&verified)?;
            let sha = sha256_bytes(&bytes);
            let mtime_ms = std::fs::metadata(&verified)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_millis() as u64);
            let text = String::from_utf8_lossy(&bytes).into_owned();
            let raw_html = match state.mode {
                CanvasMode::Plan => {
                    if verified.extension().and_then(|e| e.to_str()) == Some("html") {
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
            let html = sanitize_canvas_html(&raw_html);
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
                    "path": verified.display().to_string(),
                    "sha256": sha,
                    "mtime_ms": mtime_ms,
                    "html": html,
                    "presence": presence,
                    "pending_count": pending_count,
                }),
                None,
            )
        }
        ("GET", "/api/pending") => {
            let items = state
                .queue
                .lock()
                .map(|q| q.all_pending())
                .unwrap_or_default();
            send_json(&mut stream, 200, "OK", &json!({ "pending": items }), None)
        }
        ("POST", "/api/feedback") => {
            let v = match parse_json_body(&body) {
                Ok(val) => val,
                Err((code, reason, msg)) => return send_json(&mut stream, code, reason, &json!({"error": msg}), None),
            };
            let verdict = v["verdict"].as_str().unwrap_or("comment").to_string();
            if !matches!(
                verdict.as_str(),
                "approve" | "request_changes" | "comment" | "ui_export"
            ) {
                return send_json(&mut stream, 400, "Bad Request", &json!({"error": "invalid verdict"}), None);
            }
            let summary = v["summary"].as_str().unwrap_or("").to_string();
            let annotations: Vec<Annotation> = v
                .get("annotations")
                .and_then(|a| serde_json::from_value(a.clone()).ok())
                .unwrap_or_default();
            let item = state
                .queue
                .lock()
                .map_err(|_| anyhow!("queue lock poisoned"))?
                .push(verdict, summary, annotations);
            let _ = persist_state_file(state);
            send_json(&mut stream, 200, "OK", &serde_json::to_value(item)?, None)
        }
        ("POST", "/api/take") => {
            let v = match parse_json_body(&body) {
                Ok(val) => val,
                Err((code, reason, msg)) => return send_json(&mut stream, code, reason, &json!({"error": msg}), None),
            };
            let Some(claim_id) = v["claimId"].as_str().filter(|s| !s.is_empty()) else {
                return send_json(&mut stream, 400, "Bad Request", &json!({"error": "missing claimId"}), None);
            };
            let items = state
                .queue
                .lock()
                .map_err(|_| anyhow!("queue lock poisoned"))?
                .take(claim_id);
            let _ = persist_state_file(state);
            send_json(
                &mut stream,
                200,
                "OK",
                &json!({ "claimId": claim_id, "items": items }),
                None,
            )
        }
        ("POST", "/api/confirm") => {
            let v = match parse_json_body(&body) {
                Ok(val) => val,
                Err((code, reason, msg)) => return send_json(&mut stream, code, reason, &json!({"error": msg}), None),
            };
            let Some(claim_id) = v["claimId"].as_str().filter(|s| !s.is_empty()) else {
                return send_json(&mut stream, 400, "Bad Request", &json!({"error": "missing claimId"}), None);
            };
            let count = state
                .queue
                .lock()
                .map_err(|_| anyhow!("queue lock poisoned"))?
                .confirm(claim_id);
            let _ = persist_state_file(state);
            send_json(&mut stream, 200, "OK", &json!({ "confirmed": count }), None)
        }
        ("POST", "/api/abort") => {
            let v = match parse_json_body(&body) {
                Ok(val) => val,
                Err((code, reason, msg)) => return send_json(&mut stream, code, reason, &json!({"error": msg}), None),
            };
            let Some(claim_id) = v["claimId"].as_str().filter(|s| !s.is_empty()) else {
                return send_json(&mut stream, 400, "Bad Request", &json!({"error": "missing claimId"}), None);
            };
            let count = state
                .queue
                .lock()
                .map_err(|_| anyhow!("queue lock poisoned"))?
                .abort(claim_id);
            let _ = persist_state_file(state);
            send_json(&mut stream, 200, "OK", &json!({ "aborted": count }), None)
        }
        ("POST", "/api/typing") => {
            let v = match parse_json_body(&body) {
                Ok(val) => val,
                Err((code, reason, msg)) => return send_json(&mut stream, code, reason, &json!({"error": msg}), None),
            };
            let label = v["label"].as_str().unwrap_or("Agent working...").to_string();
            let ttl_ms = v["ttlMs"].as_u64().unwrap_or(12_000).min(120_000);
            if let Ok(mut p) = state.presence.lock() {
                p.set(label.clone(), ttl_ms, now_ms());
            }
            send_json(
                &mut stream,
                200,
                "OK",
                &json!({ "label": label, "ttlMs": ttl_ms }),
                None,
            )
        }
        ("POST", "/api/export-ui") => {
            if state.mode != CanvasMode::Ui {
                return send_json(
                    &mut stream,
                    400,
                    "Bad Request",
                    &json!({ "error": "UI export is only allowed in UI canvas mode" }),
                    None,
                );
            }
            let v = match parse_json_body(&body) {
                Ok(val) => val,
                Err((code, reason, msg)) => return send_json(&mut stream, code, reason, &json!({"error": msg}), None),
            };
            let source_sha = v["sourceSha256"].as_str().unwrap_or("");
            let edited_html = v["editedHtml"].as_str().unwrap_or("");
            let ops = v.get("operations").cloned().unwrap_or_else(|| json!([]));
            match export_ui_edits(
                &state.workspace_root,
                &state.allow_dirs,
                &state.target_canon,
                source_sha,
                edited_html,
                &ops,
            ) {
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
                    let _ = persist_state_file(state);
                    send_json(
                        &mut stream,
                        200,
                        "OK",
                        &json!({
                            "editedHtmlFile": html_path.display().to_string(),
                            "editsJsonFile": json_path.display().to_string(),
                        }),
                        None,
                    )
                }
                Err(e) => send_json(
                    &mut stream,
                    409,
                    "Conflict",
                    &json!({ "error": format!("{e:#}") }),
                    None,
                ),
            }
        }
        ("POST", "/api/stop") => {
            state.stop.store(true, Ordering::SeqCst);
            send_json(&mut stream, 200, "OK", &json!({ "stopped": true }), None)
        }
        _ => send_json(&mut stream, 404, "Not Found", &json!({ "error": "not found" }), None),
    }
}
