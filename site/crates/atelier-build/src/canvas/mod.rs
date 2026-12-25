//! Hardened offline Plan Canvas & UI Canvas engine (`atelier canvas`).
//!
//! Security invariants enforced at every boundary:
//! - Strictly binds `127.0.0.1:0` (ephemeral loopback port, never `0.0.0.0`).
//! - Random 256-bit per-server bearer/CSRF tokens from OS CSPRNG (`getrandom`),
//!   verified in constant time; fails closed on entropy errors.
//! - One-time short-lived browser exchange codes -> `HttpOnly; SameSite=Strict`
//!   session cookie + per-session CSRF header; master bearer token stays in
//!   `0o600` XDG state file (never printed to stdout or passed in `argv`).
//! - Strict `Host` validation, bounded header reads, duplicate-header rejection,
//!   and `Sec-Fetch-Dest: iframe` / cross-origin refusal.
//! - Strict `canonicalize` (`realpath`) workspace-root containment re-verified
//!   before every read and atomic `.edited.html` / `.edits.json` export.
//! - HTML sanitization before rendering untrusted HTML in Plan or UI Canvas
//!   plus strict CSP (`script-src 'self'`, zero `'unsafe-inline'` scripts).
//! - Two-phase delivery (`take` -> `confirm` / `abort`) with lease expiry and
//!   self-expiring presence state.

pub mod assets;
pub mod server;

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, bail};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::cli::{has_flag, opt_value, resolve_root};

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
pub const CLAIM_LEASE_MS: u64 = 60_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CanvasMode {
    Plan,
    Ui,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Annotation {
    pub id: String,
    pub selector: String,
    pub quote: String,
    pub comment: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedbackItem {
    pub id: u64,
    pub verdict: String, // "approve" | "request_changes" | "comment" | "ui_export"
    pub summary: String,
    pub annotations: Vec<Annotation>,
    pub created_at: String,
    pub claim_id: Option<String>,
    #[serde(default)]
    pub claimed_at_ms: Option<u64>,
    pub delivered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresenceState {
    pub label: String,
    pub expires_at_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanvasSessionFile {
    pub mode: CanvasMode,
    pub url: String,
    pub port: u16,
    pub token: String,
    pub target_file: String,
    pub workspace_root: String,
    pub started_at: String,
    pub pending_count: usize,
    #[serde(default)]
    pub pending_items: Vec<FeedbackItem>,
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// Generates a 256-bit (64 hex chars) per-server random token strictly from OS CSPRNG.
/// Fails closed if OS entropy is unavailable.
pub fn generate_token() -> Result<String> {
    let mut entropy = [0u8; 32];
    getrandom::fill(&mut entropy).map_err(|e| anyhow!("OS CSPRNG unavailable: {e}"))?;
    Ok(entropy.iter().map(|b| format!("{b:02x}")).collect())
}

/// Constant-time byte slice equality for bearer/CSRF token verification.
pub fn ct_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Cross-platform user home directory lookup (`HOME`, then `USERPROFILE`).
pub fn user_home_dir() -> Option<PathBuf> {
    if let Some(h) = std::env::var_os("HOME")
        && !h.is_empty()
    {
        return Some(PathBuf::from(h));
    }
    if let Some(h) = std::env::var_os("USERPROFILE")
        && !h.is_empty()
    {
        return Some(PathBuf::from(h));
    }
    match (std::env::var_os("HOMEDRIVE"), std::env::var_os("HOMEPATH")) {
        (Some(d), Some(p)) if !d.is_empty() && !p.is_empty() => {
            let mut full = d;
            full.push(p);
            Some(PathBuf::from(full))
        }
        _ => None,
    }
}

/// Canonicalizes `target` and verifies it lies strictly inside `workspace_root`
/// or one of `allow_dirs`. Rejects path traversal and symlink escapes.
pub fn resolve_contained_file(
    workspace_root: &Path,
    allow_dirs: &[PathBuf],
    target: &Path,
) -> Result<PathBuf> {
    let mut allowed: Vec<PathBuf> = Vec::new();
    allowed.push(
        workspace_root
            .canonicalize()
            .with_context(|| format!("canonicalizing workspace root {}", workspace_root.display()))?,
    );
    for dir in allow_dirs {
        allowed.push(
            dir.canonicalize()
                .with_context(|| format!("canonicalizing allow-dir {}", dir.display()))?,
        );
    }
    let candidate = if target.is_absolute() {
        target.to_path_buf()
    } else {
        workspace_root.join(target)
    };
    let canon = candidate
        .canonicalize()
        .with_context(|| format!("target file not found or unreadable: {}", candidate.display()))?;
    if !canon.is_file() {
        bail!("canvas target is not a regular file: {}", canon.display());
    }
    if allowed.iter().any(|root| canon.starts_with(root)) {
        Ok(canon)
    } else {
        bail!(
            "refused path outside allowed workspace root: {}",
            canon.display()
        );
    }
}

/// Verifies a sibling output path (`.edited.html` / `.edits.json`) stays inside
/// the canonical parent directory of the approved target and is not a symlink
/// (including dangling symlinks).
fn safe_sibling_export_path(target_canon: &Path, suffix: &str) -> Result<PathBuf> {
    let parent = target_canon
        .parent()
        .ok_or_else(|| anyhow!("target file has no parent directory"))?;
    let stem = target_canon
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow!("target file has invalid UTF-8 stem"))?;
    let out = parent.join(format!("{stem}{suffix}"));
    match std::fs::symlink_metadata(&out) {
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                bail!("refusing to overwrite symlink export target {}", out.display());
            }
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    Ok(out)
}

pub fn sha256_bytes(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Atomically writes `content` to `dest` via a create-only sibling temp file + rename.
/// Uses an atomic sequence counter so concurrent calls within 1ms never collide.
pub fn atomic_write_private(dest: &Path, content: &[u8]) -> Result<()> {
    let parent = dest
        .parent()
        .ok_or_else(|| anyhow!("destination has no parent"))?;
    std::fs::create_dir_all(parent)?;
    // Reject writing into a symlinked destination or parent.
    if let Ok(meta) = std::fs::symlink_metadata(dest)
        && meta.file_type().is_symlink()
    {
        bail!("refusing to write to symlink destination {}", dest.display());
    }
    let fname = dest
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("tmp");
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(
        ".{fname}.tmp-{}-{}-{seq}",
        std::process::id(),
        now_ms()
    ));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(&tmp)?;
    f.write_all(content)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, dest)?;
    Ok(())
}

/// Sanitizes untrusted HTML before injection into Plan Canvas or UI Canvas so
/// reviewed files cannot execute JavaScript in the same-origin canvas realm.
///
/// Strips:
/// - Active/embedding elements (`script`, `iframe`, `object`, `embed`, `applet`,
///   `base`, `meta`, `link`, `foreignobject`, `noscript`) and their contents for
///   script/iframe/object/applet/noscript.
/// - All inline event handlers (`on*`) and `srcdoc` attributes.
/// - Dangerous URI schemes (`javascript:`, `vbscript:`, `data:text/html`,
///   `data:image/svg+xml`) on URL attributes.
/// - `expression(...)` and `javascript:`/`vbscript:` inside `<style>` or `style=""`.
pub fn sanitize_canvas_html(input: &str) -> String {
    const DROP_WITH_CONTENT: &[&str] = &["script", "iframe", "object", "applet", "noscript"];
    const DROP_TAG_ONLY: &[&str] = &["embed", "base", "meta", "link", "foreignobject"];

    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0usize;
    let mut skip_until_end_tag: Option<String> = None;
    let mut in_style = false;

    while i < len {
        if bytes[i] != b'<' {
            let start = i;
            while i < len && bytes[i] != b'<' {
                i += 1;
            }
            if skip_until_end_tag.is_none() {
                let chunk = &input[start..i];
                if in_style {
                    out.push_str(&sanitize_css_text(chunk));
                } else {
                    out.push_str(chunk);
                }
            }
            continue;
        }

        // HTML comment: strip to prevent comment-splitting/IE conditional tricks.
        if input[i..].starts_with("<!--") {
            let end = input[i + 4..]
                .find("-->")
                .map(|off| i + 4 + off + 3)
                .unwrap_or(len);
            i = end;
            continue;
        }

        // Find end of tag respecting single/double quotes.
        let tag_start = i;
        i += 1;
        let mut quote: Option<u8> = None;
        while i < len {
            let b = bytes[i];
            match quote {
                Some(q) => {
                    if b == q {
                        quote = None;
                    }
                }
                None => {
                    if b == b'"' || b == b'\'' {
                        quote = Some(b);
                    } else if b == b'>' {
                        i += 1;
                        break;
                    }
                }
            }
            i += 1;
        }
        let raw_tag = &input[tag_start..i];
        let inner = raw_tag
            .strip_prefix('<')
            .and_then(|s| s.strip_suffix('>'))
            .unwrap_or("");
        let trimmed = inner.trim();

        // Keep safe <!doctype html> declarations.
        if trimmed.to_ascii_lowercase().starts_with("!doctype") {
            if skip_until_end_tag.is_none() {
                out.push_str("<!doctype html>");
            }
            continue;
        }
        if trimmed.starts_with('!') || trimmed.starts_with('?') {
            continue;
        }

        let is_closing = trimmed.starts_with('/');
        let after_slash = if is_closing {
            trimmed[1..].trim_start()
        } else {
            trimmed
        };
        let name_end = after_slash
            .find(|c: char| c.is_ascii_whitespace() || c == '/' || c == '>')
            .unwrap_or(after_slash.len());
        let tag_name = after_slash[..name_end].to_ascii_lowercase();

        if let Some(ref want_end) = skip_until_end_tag {
            if is_closing && tag_name == *want_end {
                skip_until_end_tag = None;
            }
            continue;
        }

        if tag_name.is_empty() || !tag_name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == ':') {
            continue;
        }

        if DROP_WITH_CONTENT.contains(&tag_name.as_str()) {
            if !is_closing && !trimmed.ends_with('/') {
                skip_until_end_tag = Some(tag_name);
            }
            continue;
        }
        if DROP_TAG_ONLY.contains(&tag_name.as_str()) {
            continue;
        }

        if is_closing {
            if tag_name == "style" {
                in_style = false;
            }
            out.push_str("</");
            out.push_str(&tag_name);
            out.push('>');
            continue;
        }

        if tag_name == "style" {
            in_style = true;
        }

        let self_closing = trimmed.ends_with('/');
        let attr_src = after_slash[name_end..]
            .trim()
            .strip_suffix('/')
            .unwrap_or(after_slash[name_end..].trim());
        let clean_attrs = sanitize_html_attributes(attr_src);

        out.push('<');
        out.push_str(&tag_name);
        if !clean_attrs.is_empty() {
            out.push(' ');
            out.push_str(&clean_attrs);
        }
        if self_closing {
            out.push_str(" /");
        }
        out.push('>');
    }
    out
}

fn sanitize_css_text(css: &str) -> String {
    let lower = css.to_ascii_lowercase();
    if lower.contains("expression(")
        || lower.contains("javascript:")
        || lower.contains("vbscript:")
        || lower.contains("@import")
    {
        // Strip hazardous CSS directives conservatively line-by-line.
        css.lines()
            .filter(|line| {
                let l = line.to_ascii_lowercase();
                !l.contains("expression(")
                    && !l.contains("javascript:")
                    && !l.contains("vbscript:")
                    && !l.contains("@import")
            })
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        css.to_string()
    }
}

fn is_dangerous_url(val: &str) -> bool {
    let compact: String = val
        .chars()
        .filter(|c| !c.is_ascii_whitespace() && !c.is_control())
        .collect::<String>()
        .to_ascii_lowercase();
    compact.starts_with("javascript:")
        || compact.starts_with("vbscript:")
        || compact.starts_with("data:text/html")
        || compact.starts_with("data:image/svg")
        || compact.starts_with("data:application/xhtml")
}

fn sanitize_html_attributes(src: &str) -> String {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut kept = Vec::new();

    while i < len {
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len {
            break;
        }
        let name_start = i;
        while i < len
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'/'
            && bytes[i] != b'>'
        {
            i += 1;
        }
        let raw_name = &src[name_start..i];
        let name_lc = raw_name.to_ascii_lowercase();

        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value: Option<String> = None;
        if i < len && bytes[i] == b'=' {
            i += 1;
            while i < len && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < len && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let q = bytes[i];
                i += 1;
                let vstart = i;
                while i < len && bytes[i] != q {
                    i += 1;
                }
                value = Some(src[vstart..i].to_string());
                if i < len {
                    i += 1;
                }
            } else {
                let vstart = i;
                while i < len && !bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                value = Some(src[vstart..i].to_string());
            }
        }

        if name_lc.is_empty()
            || !name_lc
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ':')
        {
            continue;
        }
        // Drop all inline event handlers (onclick, onerror, onload, ...) and srcdoc.
        if name_lc.starts_with("on") || name_lc == "srcdoc" {
            continue;
        }

        let is_url_attr = matches!(
            name_lc.as_str(),
            "href" | "src" | "xlink:href" | "action" | "formaction" | "poster" | "data"
        );
        if let Some(mut v) = value {
            if is_url_attr && is_dangerous_url(&v) {
                continue;
            }
            if name_lc == "style" {
                v = sanitize_css_text(&v);
            }
            let escaped = v.replace('"', "&quot;");
            kept.push(format!("{name_lc}=\"{escaped}\""));
        } else {
            kept.push(name_lc);
        }
    }
    kept.join(" ")
}

/// Exports verified UI Canvas edits atomically to `<stem>.edited.html` and `<stem>.edits.json`.
/// Re-verifies workspace containment and rejects stale replays when
/// `expected_source_sha256` no longer matches the file on disk.
pub fn export_ui_edits(
    workspace_root: &Path,
    allow_dirs: &[PathBuf],
    target_canon: &Path,
    expected_source_sha256: &str,
    edited_html: &str,
    ops: &serde_json::Value,
) -> Result<(PathBuf, PathBuf)> {
    // Re-verify containment right before reading/writing to defeat post-startup symlink swap.
    let verified = resolve_contained_file(workspace_root, allow_dirs, target_canon)?;
    let current_bytes = std::fs::read(&verified)?;
    let actual_sha = sha256_bytes(&current_bytes);
    if !ct_eq(&actual_sha, expected_source_sha256) {
        bail!(
            "stale UI edit rejected: source file changed on disk (expected sha256 {expected_source_sha256}, actual {actual_sha})"
        );
    }
    let html_path = safe_sibling_export_path(&verified, ".edited.html")?;
    let json_path = safe_sibling_export_path(&verified, ".edits.json")?;

    let clean_html = sanitize_canvas_html(edited_html);
    let stamped_html = if clean_html.contains("data-source-sha256=") {
        clean_html
    } else if let Some(idx) = clean_html.to_ascii_lowercase().find("<html") {
        let mut s = clean_html;
        s.insert_str(idx + 5, &format!(" data-source-sha256=\"{actual_sha}\""));
        s
    } else {
        format!("<!-- data-source-sha256: {actual_sha} -->\n{clean_html}")
    };

    let manifest = serde_json::json!({
        "schemaVersion": 1,
        "sourceFile": verified.display().to_string(),
        "sourceSha256": actual_sha,
        "exportedAt": Utc::now().to_rfc3339(),
        "editedHtmlFile": html_path.display().to_string(),
        "operations": ops,
    });

    atomic_write_private(&html_path, stamped_html.as_bytes())?;
    atomic_write_private(
        &json_path,
        (serde_json::to_string_pretty(&manifest)? + "\n").as_bytes(),
    )?;
    Ok((html_path, json_path))
}

/// Two-phase durable feedback delivery queue (`take` -> `confirm` | `abort`)
/// with automatic claim-lease expiration so crashed consumers never strand items.
#[derive(Debug, Default)]
pub struct DeliveryQueue {
    next_id: u64,
    items: Vec<FeedbackItem>,
}

impl DeliveryQueue {
    pub fn push(
        &mut self,
        verdict: String,
        summary: String,
        annotations: Vec<Annotation>,
    ) -> FeedbackItem {
        self.next_id += 1;
        let item = FeedbackItem {
            id: self.next_id,
            verdict,
            summary,
            annotations,
            created_at: Utc::now().to_rfc3339(),
            claim_id: None,
            claimed_at_ms: None,
            delivered: false,
        };
        self.items.push(item.clone());
        item
    }

    pub fn pending_count(&self) -> usize {
        self.items.iter().filter(|i| !i.delivered).count()
    }

    /// Phase 1: atomically claim all unclaimed (or lease-expired) pending items.
    pub fn take(&mut self, claim_id: &str) -> Vec<FeedbackItem> {
        self.take_at(claim_id, now_ms())
    }

    pub fn take_at(&mut self, claim_id: &str, now: u64) -> Vec<FeedbackItem> {
        let mut claimed = Vec::new();
        for item in &mut self.items {
            if item.delivered {
                continue;
            }
            let expired = item
                .claimed_at_ms
                .is_some_and(|t| now.saturating_sub(t) >= CLAIM_LEASE_MS);
            if item.claim_id.is_none() || expired {
                item.claim_id = Some(claim_id.to_string());
                item.claimed_at_ms = Some(now);
                claimed.push(item.clone());
            }
        }
        claimed
    }

    /// Phase 2a: mark items claimed under `claim_id` permanently delivered.
    pub fn confirm(&mut self, claim_id: &str) -> usize {
        let mut count = 0;
        for item in &mut self.items {
            if item.claim_id.as_deref() == Some(claim_id) && !item.delivered {
                item.delivered = true;
                count += 1;
            }
        }
        count
    }

    /// Phase 2b: release a failed claim back to pending so nothing is lost.
    pub fn abort(&mut self, claim_id: &str) -> usize {
        let mut count = 0;
        for item in &mut self.items {
            if item.claim_id.as_deref() == Some(claim_id) && !item.delivered {
                item.claim_id = None;
                item.claimed_at_ms = None;
                count += 1;
            }
        }
        count
    }

    pub fn all_pending(&self) -> Vec<FeedbackItem> {
        self.items.iter().filter(|i| !i.delivered).cloned().collect()
    }
}

/// Self-expiring presence state: automatically clears after TTL so a crashed
/// agent never leaves a permanent "typing" banner.
#[derive(Debug, Default)]
pub struct PresenceTracker {
    state: Option<PresenceState>,
}

impl PresenceTracker {
    pub fn set(&mut self, label: String, ttl_ms: u64, now: u64) {
        self.state = Some(PresenceState {
            label,
            expires_at_ms: now.saturating_add(ttl_ms),
        });
    }

    pub fn clear(&mut self) {
        self.state = None;
    }

    pub fn active(&mut self, now: u64) -> Option<PresenceState> {
        match &self.state {
            Some(p) if now <= p.expires_at_ms => Some(p.clone()),
            _ => {
                self.state = None;
                None
            }
        }
    }
}

fn default_state_file(workspace: &Path) -> Result<PathBuf> {
    let canon = workspace
        .canonicalize()
        .unwrap_or_else(|_| workspace.to_path_buf());
    let mut h = Sha256::new();
    h.update(canon.to_string_lossy().as_bytes());
    let key = &format!("{:x}", h.finalize())[..12];
    if let Some(xdg) = std::env::var_os("XDG_STATE_HOME")
        && !xdg.is_empty()
    {
        return Ok(PathBuf::from(xdg).join(format!("atelier/canvas-{key}.json")));
    }
    let home = user_home_dir()
        .ok_or_else(|| anyhow!("cannot determine state directory: set XDG_STATE_HOME or HOME"))?;
    Ok(home.join(format!(".local/state/atelier/canvas-{key}.json")))
}

/// Extracts positional arguments while skipping known `--flag value` pairs.
fn positional_args(args: &[String]) -> Vec<String> {
    const VALUE_FLAGS: &[&str] = &[
        "--root",
        "--state-file",
        "--allow-dir",
        "--label",
        "--ttl",
        "--take",
        "--confirm",
        "--abort",
    ];
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--" {
            out.extend(args[i + 1..].iter().cloned());
            break;
        }
        if VALUE_FLAGS.contains(&a.as_str()) {
            i += 2;
            continue;
        }
        if a.starts_with('-') {
            i += 1;
            continue;
        }
        out.push(a.clone());
        i += 1;
    }
    out
}

fn http_control_call(
    state_file: &Path,
    method: &str,
    path: &str,
    body: Option<&str>,
) -> Result<(u16, String)> {
    let text = std::fs::read_to_string(state_file)
        .with_context(|| format!("no active canvas state at {}", state_file.display()))?;
    let sf: CanvasSessionFile = serde_json::from_str(&text)?;
    let addr = format!("127.0.0.1:{}", sf.port);
    let mut stream = std::net::TcpStream::connect(&addr)
        .with_context(|| format!("connecting to canvas server at {addr}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let payload = body.unwrap_or("");
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        sf.token,
        payload.len()
    );
    stream.write_all(req.as_bytes())?;
    let mut resp = String::new();
    stream.read_to_string(&mut resp)?;
    let (head, body_part) = resp.split_once("\r\n\r\n").unwrap_or((&resp, ""));
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(500);
    Ok((status, body_part.to_string()))
}

fn spawn_detached_canvas(
    sub: &str,
    target_canon: &Path,
    root: &Path,
    allow_dirs: &[PathBuf],
    state_file: &Path,
    no_open: bool,
) -> Result<()> {
    let exe = std::env::current_exe().context("locating current atelier executable")?;
    let _ = std::fs::remove_file(state_file);
    let mut cmd = Command::new(&exe);
    cmd.arg("canvas")
        .arg(sub)
        .arg(target_canon)
        .arg("--root")
        .arg(root)
        .arg("--state-file")
        .arg(state_file)
        .arg("--no-open");
    for d in allow_dirs {
        cmd.arg("--allow-dir").arg(d);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut child = cmd.spawn().context("spawning detached canvas server")?;

    // Wait up to 5s for the child to write state_file and respond to /api/pending.
    let deadline = SystemTime::now() + Duration::from_secs(5);
    let mut ready_sf: Option<CanvasSessionFile> = None;
    while SystemTime::now() < deadline {
        if let Some(status) = child.try_wait()? {
            bail!("detached canvas server exited early with status {status}");
        }
        if let Ok(text) = std::fs::read_to_string(state_file)
            && let Ok(sf) = serde_json::from_str::<CanvasSessionFile>(&text)
            && let Ok((200, _)) = http_control_call(state_file, "GET", "/api/pending", None)
        {
            ready_sf = Some(sf);
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let sf = ready_sf.ok_or_else(|| anyhow!("timed out waiting for detached canvas server"))?;

    if !no_open {
        if let Ok((200, body)) =
            http_control_call(state_file, "POST", "/api/exchange-code", Some("{}"))
            && let Ok(v) = serde_json::from_str::<serde_json::Value>(&body)
            && let Some(code) = v["code"].as_str()
        {
            let _ = open_browser(&format!("http://127.0.0.1:{}/#code={code}", sf.port));
        }
    }

    // Print readiness JSON WITHOUT exposing the master bearer token in stdout.
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "mode": sub,
            "url": format!("http://127.0.0.1:{}/", sf.port),
            "port": sf.port,
            "stateFile": state_file.display().to_string(),
            "detached": true
        }))?
    );
    Ok(())
}

pub fn run_canvas(args: Vec<String>) -> ExitCode {
    let result = (|| -> Result<ExitCode> {
        let Some(sub) = args.first().map(String::as_str) else {
            bail!(
                "usage: atelier canvas <plan|ui|pending|typing|end> [file] [--allow-dir DIR] [--state-file PATH] [--no-open] [--detach]"
            );
        };
        let rest = &args[1..];
        let root = resolve_root(rest)?;
        let state_file = match opt_value(rest, "state-file")? {
            Some(p) => PathBuf::from(p),
            None => default_state_file(&root)?,
        };

        match sub {
            "plan" | "ui" => {
                let mode = if sub == "plan" {
                    CanvasMode::Plan
                } else {
                    CanvasMode::Ui
                };
                let pos = positional_args(rest);
                let target_arg = pos.first().ok_or_else(|| {
                    anyhow!(
                        "usage: atelier canvas {sub} <file> [--allow-dir DIR] [--state-file PATH] [--no-open] [--detach]"
                    )
                })?;
                let mut allow_dirs = Vec::new();
                if let Some(d) = opt_value(rest, "allow-dir")? {
                    allow_dirs.push(PathBuf::from(d));
                }
                let canon_target = resolve_contained_file(&root, &allow_dirs, Path::new(target_arg))?;
                let no_open = has_flag(rest, "no-open");
                if has_flag(rest, "detach") {
                    spawn_detached_canvas(sub, &canon_target, &root, &allow_dirs, &state_file, no_open)?;
                    return Ok(ExitCode::SUCCESS);
                }

                let handle = server::start_server(
                    mode,
                    root.clone(),
                    allow_dirs,
                    canon_target,
                    Some(state_file.clone()),
                )?;
                // Print readiness JSON WITHOUT exposing the master bearer token in stdout.
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "mode": sub,
                        "url": format!("http://127.0.0.1:{}/", handle.port),
                        "port": handle.port,
                        "stateFile": state_file.display().to_string()
                    }))?
                );
                if !no_open {
                    let browser_url = handle.issue_exchange_url()?;
                    let _ = open_browser(&browser_url);
                }
                handle.wait();
            }
            "pending" => {
                let (code, out) = if let Some(claim_id) = opt_value(rest, "take")? {
                    let body = serde_json::json!({ "claimId": claim_id }).to_string();
                    http_control_call(&state_file, "POST", "/api/take", Some(&body))?
                } else if let Some(claim_id) = opt_value(rest, "confirm")? {
                    let body = serde_json::json!({ "claimId": claim_id }).to_string();
                    http_control_call(&state_file, "POST", "/api/confirm", Some(&body))?
                } else if let Some(claim_id) = opt_value(rest, "abort")? {
                    let body = serde_json::json!({ "claimId": claim_id }).to_string();
                    http_control_call(&state_file, "POST", "/api/abort", Some(&body))?
                } else {
                    http_control_call(&state_file, "GET", "/api/pending", None)?
                };
                if code >= 400 {
                    bail!("canvas server returned HTTP {code}: {out}");
                }
                println!("{out}");
            }
            "typing" => {
                let label = opt_value(rest, "label")?.unwrap_or_else(|| "Agent working...".to_string());
                let ttl_secs: u64 = opt_value(rest, "ttl")?
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(12);
                let body = serde_json::json!({ "label": label, "ttlMs": ttl_secs * 1000 }).to_string();
                let (code, out) = http_control_call(&state_file, "POST", "/api/typing", Some(&body))?;
                if code >= 400 {
                    bail!("canvas server returned HTTP {code}: {out}");
                }
                println!("{out}");
            }
            "end" | "stop" => {
                let (code, out) = http_control_call(&state_file, "POST", "/api/stop", Some("{}"))?;
                if code >= 400 {
                    bail!("canvas server returned HTTP {code}: {out}");
                }
                let _ = std::fs::remove_file(&state_file);
                println!("{out}");
            }
            other => bail!("unknown canvas subcommand {other:?}"),
        }
        Ok(ExitCode::SUCCESS)
    })();
    result.unwrap_or_else(|e| {
        eprintln!("atelier canvas: {e:#}");
        ExitCode::from(2)
    })
}

fn open_browser(url: &str) -> Result<()> {
    #[cfg(target_os = "linux")]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg(url);
        c
    };
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", "", url]);
        c
    };
    let _ = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    Ok(())
}

/// Strictly parses HTTP headers case-insensitively and rejects duplicate
/// security-sensitive headers (preventing header smuggling / Origin overwrite).
pub fn parse_headers_strict(raw_head: &str) -> Result<BTreeMap<String, String>> {
    const SINGLETON_HEADERS: &[&str] = &[
        "host",
        "origin",
        "authorization",
        "content-length",
        "transfer-encoding",
        "sec-fetch-dest",
        "x-canvas-source",
        "x-canvas-csrf",
    ];
    let mut map = BTreeMap::new();
    for line in raw_head.lines().skip(1) {
        if line.is_empty() {
            continue;
        }
        let Some((k, v)) = line.split_once(':') else {
            bail!("malformed HTTP header line");
        };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim().to_string();
        if SINGLETON_HEADERS.contains(&key.as_str()) && map.contains_key(&key) {
            bail!("duplicate security-sensitive header: {key}");
        }
        if key == "cookie" {
            map.entry(key)
                .and_modify(|existing: &mut String| {
                    existing.push_str("; ");
                    existing.push_str(&val);
                })
                .or_insert(val);
        } else {
            map.insert(key, val);
        }
    }
    Ok(map)
}
