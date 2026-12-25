//! Wave 1 tests: hardened offline Plan Canvas & UI Canvas loopback server,
//! bearer/CSRF & cross-origin rejection, iframe approval rejection, realpath
//! workspace containment, zero-CDN/offline CSP headers, two-phase delivery,
//! self-expiring presence, and UI Canvas sha256-guarded atomic export.

use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;

use atelier_build::canvas::{
    self, CanvasMode, DeliveryQueue, PresenceTracker, assets, server, sha256_bytes,
};
use serde_json::{Value, json};
use tempfile::TempDir;

fn raw_http(
    port: u16,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    body: &str,
) -> (u16, String, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect loopback");
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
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

#[test]
fn canvas_html_is_100_percent_offline_and_has_zero_postmessage_listeners() {
    for mode in [CanvasMode::Plan, CanvasMode::Ui] {
        let html = assets::shell_html(mode);
        assert!(!html.contains("https://"), "{mode:?} must not load external CDN resources");
        assert!(!html.contains("http://"), "{mode:?} must not load external HTTP resources");
        assert!(
            !html.contains("addEventListener('message'")
                && !html.contains("addEventListener(\"message\""),
            "{mode:?} must never accept iframe postMessage approvals"
        );
    }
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

    // Legitimate file inside workspace passes.
    assert!(canvas::resolve_contained_file(&ws, &[], std::path::Path::new("plan.md")).is_ok());

    // Parent traversal rejected.
    let trav = canvas::resolve_contained_file(&ws, &[], std::path::Path::new("../outside/secret.md"));
    assert!(trav.is_err(), "parent traversal must be rejected");

    // Symlink escape rejected.
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let escape = ws.join("escape.md");
        symlink(outside.join("secret.md"), &escape).unwrap();
        let res = canvas::resolve_contained_file(&ws, &[], std::path::Path::new("escape.md"));
        assert!(res.is_err(), "symlink outside workspace must be rejected");
    }
}

#[test]
fn loopback_plan_canvas_enforces_auth_origin_iframe_rejection_csp_and_two_phase_delivery() {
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

    // 1. Shell serves with strict CSP and X-Frame-Options: DENY.
    let (code, head, html) = raw_http(port, "GET", "/", &[], "");
    assert_eq!(code, 200);
    assert!(head.contains("Content-Security-Policy: default-src 'none'"));
    assert!(head.contains("X-Frame-Options: DENY"));
    assert!(html.contains("Atelier Plan Canvas"));

    // 2. Missing or wrong bearer token -> 401.
    let (code, _, _) = raw_http(port, "GET", "/api/doc", &[], "");
    assert_eq!(code, 401);
    let (code, _, _) = raw_http(port, "GET", "/api/doc", &[("Authorization", "Bearer wrong")], "");
    assert_eq!(code, 401);

    // 3. Cross-origin Origin header -> 403 even with valid bearer token.
    let (code, _, _) = raw_http(
        port,
        "POST",
        "/api/feedback",
        &[
            ("Authorization", &bearer),
            ("Origin", "https://evil.example"),
        ],
        r#"{"verdict":"approve","summary":"spoof"}"#,
    );
    assert_eq!(code, 403);

    // 4. Iframe-originated approval -> 403 even with valid bearer token.
    let (code, _, _) = raw_http(
        port,
        "POST",
        "/api/feedback",
        &[
            ("Authorization", &bearer),
            ("Sec-Fetch-Dest", "iframe"),
        ],
        r#"{"verdict":"approve","summary":"iframe spoof"}"#,
    );
    assert_eq!(code, 403);

    // 5. Authenticated /api/doc returns rendered markdown + sha256.
    let (code, _, body) = raw_http(port, "GET", "/api/doc", &[("Authorization", &bearer)], "");
    assert_eq!(code, 200);
    let doc: Value = serde_json::from_str(&body).unwrap();
    assert!(doc["html"].as_str().unwrap().contains("Rollout Plan"));
    assert_eq!(doc["sha256"].as_str().unwrap().len(), 64);

    // 6. Authenticated feedback submission -> two-phase take/abort/take/confirm.
    let (code, _, _) = raw_http(
        port,
        "POST",
        "/api/feedback",
        &[("Authorization", &bearer)],
        r#"{"verdict":"request_changes","summary":"Add rollback step","annotations":[{"id":"a1","selector":"p[0]","quote":"Step 1","comment":"clarify"}]}"#,
    );
    assert_eq!(code, 200);

    let (code, _, take1_body) = raw_http(
        port,
        "POST",
        "/api/take",
        &[("Authorization", &bearer)],
        r#"{"claimId":"c1"}"#,
    );
    assert_eq!(code, 200);
    let take1: Value = serde_json::from_str(&take1_body).unwrap();
    assert_eq!(take1["items"].as_array().unwrap().len(), 1);

    // Second concurrent take while claimed gets 0 items (no double delivery!).
    let (_, _, take2_body) = raw_http(
        port,
        "POST",
        "/api/take",
        &[("Authorization", &bearer)],
        r#"{"claimId":"c2"}"#,
    );
    let take2: Value = serde_json::from_str(&take2_body).unwrap();
    assert_eq!(take2["items"].as_array().unwrap().len(), 0);

    // Abort c1 returns the item back to pending so nothing is lost.
    let (code, _, _) = raw_http(
        port,
        "POST",
        "/api/abort",
        &[("Authorization", &bearer)],
        r#"{"claimId":"c1"}"#,
    );
    assert_eq!(code, 200);

    // Take again + confirm permanently clears pending queue.
    let (_, _, take3_body) = raw_http(
        port,
        "POST",
        "/api/take",
        &[("Authorization", &bearer)],
        r#"{"claimId":"c3"}"#,
    );
    assert_eq!(
        serde_json::from_str::<Value>(&take3_body).unwrap()["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let (code, _, _) = raw_http(
        port,
        "POST",
        "/api/confirm",
        &[("Authorization", &bearer)],
        r#"{"claimId":"c3"}"#,
    );
    assert_eq!(code, 200);
    let (_, _, pend_body) = raw_http(port, "GET", "/api/pending", &[("Authorization", &bearer)], "");
    assert_eq!(
        serde_json::from_str::<Value>(&pend_body).unwrap()["pending"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    handle.stop();
}

#[test]
fn ui_canvas_exports_atomically_with_sha256_replay_guard_and_expiring_presence() {
    let tmp = TempDir::new().unwrap();
    let page = tmp.path().join("mockup.html");
    let orig = "<html><body><h1>Hello</h1></body></html>\n";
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

    // Queue unit sanity
    let mut q = DeliveryQueue::default();
    q.push("approve".to_string(), "LGTM".to_string(), vec![]);
    assert_eq!(q.pending_count(), 1);
    handle.stop();
}
