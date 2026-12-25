//! Wave 1 tests: hardened offline Plan Canvas & UI Canvas loopback server,
//! bearer/CSRF & cross-origin rejection, DNS rebinding Host validation,
//! duplicate-header/Transfer-Encoding rejection, HTML XSS sanitization,
//! strict CSP without unsafe-inline scripts, single-use code exchange,
//! realpath workspace containment, two-phase delivery with lease expiry,
//! self-expiring presence, and UI Canvas sha256-guarded atomic export.

use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;

use atelier_build::canvas::{
    self, CLAIM_LEASE_MS, CanvasMode, DeliveryQueue, PresenceTracker, assets, sanitize_canvas_html,
    server, sha256_bytes,
};
use serde_json::{Value, json};
use tempfile::TempDir;

fn raw_http_with_host(
    port: u16,
    host: Option<&str>,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    body: &str,
) -> (u16, String, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect loopback");
    let mut req = format!("{method} {path} HTTP/1.1\r\n");
    if let Some(h) = host {
        req.push_str(&format!("Host: {h}\r\n"));
    }
    req.push_str(&format!("Content-Length: {}\r\nConnection: close\r\n", body.len()));
    for (k, v) in extra_headers {
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    req.push_str("\r\n");
    req.push_str(body);
    stream.write_all(req.as_bytes()).unwrap();
    let mut resp = String::new();
    stream.read_to_string(&mut resp).unwrap();
    let (head, body_part) = resp.split_once("\r\n\r\n").unwrap_or((&resp, ""));
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(500);
    (status, head.to_string(), body_part.to_string())
}

fn raw_http(
    port: u16,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    body: &str,
) -> (u16, String, String) {
    let host = format!("127.0.0.1:{port}");
    raw_http_with_host(port, Some(&host), method, path, extra_headers, body)
}

#[test]
fn canvas_html_is_offline_has_no_inline_scripts_and_zero_postmessage_listeners() {
    for mode in [CanvasMode::Plan, CanvasMode::Ui] {
        let html = assets::shell_html(mode);
        assert!(!html.contains("https://"), "{mode:?} must not load external CDN resources");
        assert!(!html.contains("http://"), "{mode:?} must not load external HTTP resources");
        assert!(
            !html.contains("<script>"),
            "{mode:?} must serve JS from same-origin static script, not inline <script>"
        );
        assert!(
            !html.contains("addEventListener('message'")
                && !html.contains("addEventListener(\"message\""),
            "{mode:?} must never accept iframe postMessage approvals"
        );
    }
    for js in [assets::PLAN_CANVAS_JS, assets::UI_CANVAS_JS] {
        assert!(!js.contains("https://") && !js.contains("http://"));
        assert!(!js.contains("addEventListener('message'"));
        assert!(js.contains("window.fetch.bind(window)"));
    }
}

#[test]
fn canvas_html_sanitizer_strips_xss_vectors_and_preserves_safe_markup() {
    let hostile = r#"<!doctype html><html><body>
        <h1>Safe Title</h1>
        <script>alert('xss')</script>
        <img src="x" onerror="document.getElementById('btn-approve').click()">
        <a href="  JaVaScRiPt:alert(1)">bad link</a>
        <a href="https://example.com" onclick="steal()">ok link</a>
        <iframe src="https://evil.example"></iframe>
        <style>.ok { color: red; } @import url('https://evil.example/x.css'); .bad { width: expression(alert(1)); }</style>
    </body></html>"#;
    let clean = sanitize_canvas_html(hostile);
    assert!(clean.contains("<h1>Safe Title</h1>"));
    assert!(!clean.to_ascii_lowercase().contains("<script"));
    assert!(!clean.to_ascii_lowercase().contains("onerror"));
    assert!(!clean.to_ascii_lowercase().contains("onclick"));
    assert!(!clean.to_ascii_lowercase().contains("javascript:"));
    assert!(!clean.to_ascii_lowercase().contains("<iframe"));
    assert!(!clean.to_ascii_lowercase().contains("@import"));
    assert!(!clean.to_ascii_lowercase().contains("expression("));
}

#[test]
fn workspace_containment_rejects_traversal_and_symlink_escape() {
    let tmp = TempDir::new().unwrap();
    let ws = tmp.path().join("ws");
    let outside = tmp.path().join("outside");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(ws.join("plan.md"), "# Plan\n").unwrap();
    fs::write(outside.join("secret.md"), "top secret\n").unwrap();

    assert!(canvas::resolve_contained_file(&ws, &[], std::path::Path::new("plan.md")).is_ok());
    assert!(canvas::resolve_contained_file(&ws, &[], std::path::Path::new("../outside/secret.md")).is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let escape = ws.join("escape.md");
        symlink(outside.join("secret.md"), &escape).unwrap();
        assert!(canvas::resolve_contained_file(&ws, &[], std::path::Path::new("escape.md")).is_err());
    }
}

#[test]
fn loopback_plan_canvas_enforces_host_csp_headers_exchange_auth_and_two_phase_delivery() {
    let tmp = TempDir::new().unwrap();
    let plan = tmp.path().join("plan.md");
    fs::write(&plan, "# Rollout Plan\n\nStep 1: Verify checks.\n").unwrap();
    let state_file = tmp.path().join("canvas-state.json");

    let mut handle = server::start_server(
        CanvasMode::Plan,
        tmp.path().to_path_buf(),
        vec![],
        plan.canonicalize().unwrap(),
        Some(state_file.clone()),
    )
    .unwrap();
    let port = handle.port;
    let bearer = format!("Bearer {}", handle.token);
    assert_eq!(handle.token.len(), 64, "256-bit hex bearer token required");

    // 1. Shell serves with strict CSP (no unsafe-inline scripts!) and external /canvas-plan.js.
    let (code, head, html) = raw_http(port, "GET", "/", &[], "");
    assert_eq!(code, 200);
    assert!(head.contains("Content-Security-Policy: default-src 'none'; script-src 'self';"));
    assert!(head.contains("X-Frame-Options: DENY"));
    assert!(html.contains("/canvas-plan.js"));
    let (code, _, js) = raw_http(port, "GET", "/canvas-plan.js", &[], "");
    assert_eq!(code, 200);
    assert!(js.contains("nativeFetch"));

    // 2. DNS rebinding / invalid Host header -> 403.
    let (code, _, _) = raw_http_with_host(port, Some("evil.example:9999"), "GET", "/", &[], "");
    assert_eq!(code, 403);
    let (code, _, _) = raw_http_with_host(port, None, "GET", "/", &[], "");
    assert_eq!(code, 403);

    // 3. Duplicate Origin or Transfer-Encoding -> 400.
    let (code, _, _) = raw_http(
        port,
        "POST",
        "/api/feedback",
        &[
            ("Authorization", &bearer),
            ("Origin", "https://evil.example"),
            ("Origin", &format!("http://127.0.0.1:{port}")),
        ],
        r#"{"verdict":"approve"}"#,
    );
    assert_eq!(code, 400);
    let (code, _, _) = raw_http(
        port,
        "POST",
        "/api/feedback",
        &[("Authorization", &bearer), ("Transfer-Encoding", "chunked")],
        "",
    );
    assert_eq!(code, 400);

    // 4. Invalid JSON on /api/take returns 400 (never silently defaults).
    let (code, _, _) = raw_http(port, "POST", "/api/take", &[("Authorization", &bearer)], "{bad");
    assert_eq!(code, 400);

    // 5. /api/export-ui is refused in Plan mode (400).
    let (code, _, _) = raw_http(
        port,
        "POST",
        "/api/export-ui",
        &[("Authorization", &bearer)],
        r#"{"sourceSha256":"a","editedHtml":"<b>x</b>"}"#,
    );
    assert_eq!(code, 400);

    // 6. Single-use exchange code issues HttpOnly cookie + CSRF token; second use fails 401.
    let ex_url = handle.issue_exchange_url().unwrap();
    let code_val = ex_url.split("#code=").nth(1).unwrap();
    let (code, ex_head, ex_body) = raw_http(
        port,
        "POST",
        "/api/exchange",
        &[],
        &json!({ "code": code_val }).to_string(),
    );
    assert_eq!(code, 200);
    assert!(ex_head.contains("HttpOnly; SameSite=Strict"));
    let cookie_pair = ex_head
        .lines()
        .find(|l| l.starts_with("Set-Cookie: "))
        .unwrap()
        .strip_prefix("Set-Cookie: ")
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    let csrf = serde_json::from_str::<Value>(&ex_body).unwrap()["csrf"]
        .as_str()
        .unwrap()
        .to_string();

    // Browser cookie + CSRF accesses /api/doc cleanly.
    let (code, _, doc_body) = raw_http(
        port,
        "GET",
        "/api/doc",
        &[("Cookie", cookie_pair), ("X-Canvas-Csrf", &csrf)],
        "",
    );
    assert_eq!(code, 200);
    assert!(doc_body.contains("Rollout Plan"));

    // Reusing single-use exchange code fails 401.
    let (code, _, _) = raw_http(
        port,
        "POST",
        "/api/exchange",
        &[],
        &json!({ "code": code_val }).to_string(),
    );
    assert_eq!(code, 401);

    // 7. Missing/wrong bearer, cross-origin, and iframe mutations refused.
    assert_eq!(raw_http(port, "GET", "/api/doc", &[], "").0, 401);
    assert_eq!(
        raw_http(port, "GET", "/api/doc", &[("Authorization", "Bearer wrong")], "").0,
        401
    );
    assert_eq!(
        raw_http(
            port,
            "POST",
            "/api/feedback",
            &[("Authorization", &bearer), ("Origin", "https://evil.example")],
            r#"{"verdict":"approve"}"#,
        )
        .0,
        403
    );
    assert_eq!(
        raw_http(
            port,
            "POST",
            "/api/feedback",
            &[("Authorization", &bearer), ("Sec-Fetch-Dest", "iframe")],
            r#"{"verdict":"approve"}"#,
        )
        .0,
        403
    );

    // 8. Two-phase take / abort / take / confirm + lease expiry.
    assert_eq!(
        raw_http(
            port,
            "POST",
            "/api/feedback",
            &[("Authorization", &bearer)],
            r#"{"verdict":"request_changes","summary":"Add rollback step","annotations":[{"id":"a1","selector":"p[0]","quote":"Step 1","comment":"clarify"}]}"#,
        )
        .0,
        200
    );
    let (_, _, take1_body) = raw_http(port, "POST", "/api/take", &[("Authorization", &bearer)], r#"{"claimId":"c1"}"#);
    assert_eq!(serde_json::from_str::<Value>(&take1_body).unwrap()["items"].as_array().unwrap().len(), 1);
    let (_, _, take2_body) = raw_http(port, "POST", "/api/take", &[("Authorization", &bearer)], r#"{"claimId":"c2"}"#);
    assert_eq!(serde_json::from_str::<Value>(&take2_body).unwrap()["items"].as_array().unwrap().len(), 0);
    assert_eq!(raw_http(port, "POST", "/api/abort", &[("Authorization", &bearer)], r#"{"claimId":"c1"}"#).0, 200);
    let (_, _, take3_body) = raw_http(port, "POST", "/api/take", &[("Authorization", &bearer)], r#"{"claimId":"c3"}"#);
    assert_eq!(serde_json::from_str::<Value>(&take3_body).unwrap()["items"].as_array().unwrap().len(), 1);
    assert_eq!(raw_http(port, "POST", "/api/confirm", &[("Authorization", &bearer)], r#"{"claimId":"c3"}"#).0, 200);
    let (_, _, pend_body) = raw_http(port, "GET", "/api/pending", &[("Authorization", &bearer)], "");
    assert_eq!(serde_json::from_str::<Value>(&pend_body).unwrap()["pending"].as_array().unwrap().len(), 0);

    handle.stop();
}

#[test]
fn ui_canvas_sanitizes_html_exports_atomically_and_reclaims_expired_leases() {
    let tmp = TempDir::new().unwrap();
    let page = tmp.path().join("mockup.html");
    let orig = "<html><body><h1>Hello</h1><img src=x onerror=\"alert(1)\"></body></html>\n";
    fs::write(&page, orig).unwrap();
    let orig_sha = sha256_bytes(orig.as_bytes());

    let mut handle = server::start_server(
        CanvasMode::Ui,
        tmp.path().to_path_buf(),
        vec![],
        page.canonicalize().unwrap(),
        None,
    )
    .unwrap();
    let bearer = format!("Bearer {}", handle.token);

    // /api/doc strips onerror XSS vector from untrusted UI HTML.
    let (code, _, doc_body) = raw_http(handle.port, "GET", "/api/doc", &[("Authorization", &bearer)], "");
    assert_eq!(code, 200);
    let doc_json: Value = serde_json::from_str(&doc_body).unwrap();
    assert!(!doc_json["html"].as_str().unwrap().contains("onerror"));
    assert!(doc_json["html"].as_str().unwrap().contains("<h1>Hello</h1>"));

    // Stale sourceSha256 rejected with 409 Conflict.
    let (code, _, _) = raw_http(
        handle.port,
        "POST",
        "/api/export-ui",
        &[("Authorization", &bearer)],
        &json!({
            "sourceSha256": "0000000000000000000000000000000000000000000000000000000000000000",
            "editedHtml": "<html><body><h1>Changed</h1></body></html>",
            "operations": [{"op":"text","value":"Changed"}]
        })
        .to_string(),
    );
    assert_eq!(code, 409);

    // Matching sourceSha256 writes atomic .edited.html + .edits.json cleanly.
    let (code, _, body) = raw_http(
        handle.port,
        "POST",
        "/api/export-ui",
        &[("Authorization", &bearer)],
        &json!({
            "sourceSha256": orig_sha,
            "editedHtml": "<html><body><h1>Changed</h1></body></html>",
            "operations": [{"op":"text","value":"Changed"}]
        })
        .to_string(),
    );
    assert_eq!(code, 200, "{body}");
    let edited_html = fs::read_to_string(tmp.path().join("mockup.edited.html")).unwrap();
    assert!(edited_html.contains(&format!("data-source-sha256=\"{orig_sha}\"")));
    assert!(edited_html.contains("Changed"));
    let edits_json: Value =
        serde_json::from_str(&fs::read_to_string(tmp.path().join("mockup.edits.json")).unwrap())
            .unwrap();
    assert_eq!(edits_json["sourceSha256"], orig_sha);

    // Self-expiring presence test
    let mut tracker = PresenceTracker::default();
    tracker.set("Reviewing...".to_string(), 5_000, 10_000);
    assert!(tracker.active(14_999).is_some());
    assert!(tracker.active(15_001).is_none());

    // DeliveryQueue lease expiration test (crashed consumer doesn't strand items forever).
    let mut q = DeliveryQueue::default();
    q.push("approve".to_string(), "LGTM".to_string(), vec![]);
    assert_eq!(q.take_at("crashed", 1_000).len(), 1);
    assert_eq!(q.take_at("other", 1_000 + CLAIM_LEASE_MS - 1).len(), 0);
    assert_eq!(q.take_at("recovery", 1_000 + CLAIM_LEASE_MS).len(), 1);

    handle.stop();
}
