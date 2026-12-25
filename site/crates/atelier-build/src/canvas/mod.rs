//! Hardened offline Plan Canvas & UI Canvas engine (`atelier canvas`).
//!
//! Security invariants enforced at every boundary:
//! - Strictly binds `127.0.0.1:0` (ephemeral loopback port, never `0.0.0.0`).
//! - Random 256-bit per-server bearer/CSRF token verified in constant time.
//! - Strict `canonicalize` (`realpath`) workspace-root containment for reads
//!   and atomic `.edited.html` / `.edits.json` exports.
//! - Zero iframe `postMessage` approval/send path; `Sec-Fetch-Dest: iframe`
//!   rejected on mutating endpoints.
//! - 100% offline / zero external CDN links with strict CSP headers.
//! - Two-phase durable delivery (`take` -> `confirm` / `abort`) and
//!   self-expiring presence state.

pub mod assets;
pub mod server;

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, bail};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::cli::{has_flag, opt_value, resolve_root};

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
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// Generates a 256-bit (64 hex chars) per-server random token from OS entropy.
pub fn generate_token() -> String {
    let mut entropy = [0u8; 32];
    #[cfg(unix)]
    {
        if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
            use std::io::Read;
            if f.read_exact(&mut entropy).is_ok() {
                return entropy.iter().map(|b| format!("{b:02x}")).collect();
            }
        }
    }
    // Fallback mixing high-resolution clock, PID, and stack pointer hashed with SHA-256.
    let mut h = Sha256::new();
    h.update(now_ms().to_le_bytes());
    h.update(std::process::id().to_le_bytes());
    let stack_addr = (&entropy as *const [u8; 32]) as usize;
    h.update(stack_addr.to_le_bytes());
    format!("{:x}", h.finalize())
}

/// Constant-time byte slice equality for bearer token verification.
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
/// the canonical parent directory of the approved target and is not a symlink.
fn safe_sibling_export_path(target_canon: &Path, suffix: &str) -> Result<PathBuf> {
    let parent = target_canon
        .parent()
        .ok_or_else(|| anyhow!("target file has no parent directory"))?;
    let stem = target_canon
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow!("target file has invalid UTF-8 stem"))?;
    let out = parent.join(format!("{stem}{suffix}"));
    if out.exists()
        && std::fs::symlink_metadata(&out)?.file_type().is_symlink()
    {
        bail!("refusing to overwrite symlink export target {}", out.display());
    }
    Ok(out)
}

pub fn sha256_bytes(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Atomically writes `content` to `dest` via a create-only sibling temp file + rename.
pub fn atomic_write_private(dest: &Path, content: &[u8]) -> Result<()> {
    let parent = dest
        .parent()
        .ok_or_else(|| anyhow!("destination has no parent"))?;
    std::fs::create_dir_all(parent)?;
    let fname = dest
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("tmp");
    let tmp = parent.join(format!(".{fname}.tmp-{}-{}", std::process::id(), now_ms()));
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

/// Exports verified UI Canvas edits atomically to `<stem>.edited.html` and `<stem>.edits.json`.
/// Rejects stale replays when `expected_source_sha256` no longer matches the file on disk.
pub fn export_ui_edits(
    target_canon: &Path,
    expected_source_sha256: &str,
    edited_html: &str,
    ops: &serde_json::Value,
) -> Result<(PathBuf, PathBuf)> {
    let current_bytes = std::fs::read(target_canon)?;
    let actual_sha = sha256_bytes(&current_bytes);
    if !ct_eq(&actual_sha, expected_source_sha256) {
        bail!(
            "stale UI edit rejected: source file changed on disk (expected sha256 {expected_source_sha256}, actual {actual_sha})"
        );
    }
    let html_path = safe_sibling_export_path(target_canon, ".edited.html")?;
    let json_path = safe_sibling_export_path(target_canon, ".edits.json")?;

    // Stamp data-source-sha256 onto the exported HTML cleanly.
    let stamped_html = if edited_html.contains("data-source-sha256=") {
        edited_html.to_string()
    } else if let Some(idx) = edited_html.find("<html") {
        let mut s = edited_html.to_string();
        s.insert_str(idx + 5, &format!(" data-source-sha256=\"{actual_sha}\""));
        s
    } else {
        format!("<!-- data-source-sha256: {actual_sha} -->\n{edited_html}")
    };

    let manifest = serde_json::json!({
        "schemaVersion": 1,
        "sourceFile": target_canon.display().to_string(),
        "sourceSha256": actual_sha,
        "exportedAt": Utc::now().to_rfc3339(),
        "editedHtmlFile": html_path.display().to_string(),
        "operations": ops,
    });

    atomic_write_private(&html_path, stamped_html.as_bytes())?;
    atomic_write_private(&json_path, (serde_json::to_string_pretty(&manifest)? + "\n").as_bytes())?;
    Ok((html_path, json_path))
}

/// Two-phase durable feedback delivery queue (`take` -> `confirm` | `abort`).
#[derive(Debug, Default)]
pub struct DeliveryQueue {
    next_id: u64,
    items: Vec<FeedbackItem>,
}

impl DeliveryQueue {
    pub fn push(&mut self, verdict: String, summary: String, annotations: Vec<Annotation>) -> FeedbackItem {
        self.next_id += 1;
        let item = FeedbackItem {
            id: self.next_id,
            verdict,
            summary,
            annotations,
            created_at: Utc::now().to_rfc3339(),
            claim_id: None,
            delivered: false,
        };
        self.items.push(item.clone());
        item
    }

    pub fn pending_count(&self) -> usize {
        self.items.iter().filter(|i| !i.delivered).count()
    }

    /// Phase 1: atomically claim all unclaimed pending items under `claim_id`.
    pub fn take(&mut self, claim_id: &str) -> Vec<FeedbackItem> {
        let mut claimed = Vec::new();
        for item in &mut self.items {
            if !item.delivered && item.claim_id.is_none() {
                item.claim_id = Some(claim_id.to_string());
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

fn default_state_file(workspace: &Path) -> PathBuf {
    let mut h = Sha256::new();
    h.update(workspace.to_string_lossy().as_bytes());
    let key = &format!("{:x}", h.finalize())[..12];
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    home.join(format!(".local/state/atelier/canvas-{key}.json"))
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
    let payload = body.unwrap_or("");
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        sf.token,
        payload.len()
    );
    stream.write_all(req.as_bytes())?;
    let mut resp = String::new();
    std::io::Read::read_to_string(&mut stream, &mut resp)?;
    let (head, body_part) = resp.split_once("\r\n\r\n").unwrap_or((&resp, ""));
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(500);
    Ok((status, body_part.to_string()))
}

pub fn run_canvas(args: Vec<String>) -> ExitCode {
    let result = (|| -> Result<ExitCode> {
        let Some(sub) = args.first().map(String::as_str) else {
            bail!(
                "usage: atelier canvas <plan|ui|pending|typing|end> [file] [--allow-dir DIR] [--state-file PATH] [--no-open]"
            );
        };
        let rest = &args[1..];
        let root = resolve_root(rest)?;
        let state_file = opt_value(rest, "state-file")?
            .map(PathBuf::from)
            .unwrap_or_else(|| default_state_file(&root));

        match sub {
            "plan" | "ui" => {
                let mode = if sub == "plan" {
                    CanvasMode::Plan
                } else {
                    CanvasMode::Ui
                };
                let target_arg = rest
                    .iter()
                    .find(|a| !a.starts_with('-'))
                    .ok_or_else(|| anyhow!("usage: atelier canvas {sub} <file> [--allow-dir DIR] [--state-file PATH] [--no-open]"))?;
                let mut allow_dirs = Vec::new();
                if let Some(d) = opt_value(rest, "allow-dir")? {
                    allow_dirs.push(PathBuf::from(d));
                }
                let canon_target = resolve_contained_file(&root, &allow_dirs, Path::new(target_arg))?;
                let no_open = has_flag(rest, "no-open");
                let handle = server::start_server(
                    mode,
                    root.clone(),
                    allow_dirs,
                    canon_target,
                    Some(state_file.clone()),
                )?;
                let url = handle.auth_url();
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "mode": sub,
                        "url": url,
                        "port": handle.port,
                        "stateFile": state_file.display().to_string()
                    }))?
                );
                if !no_open {
                    let _ = open_browser(&url);
                }
                handle.wait();
            }
            "pending" => {
                if let Some(claim_id) = opt_value(rest, "take")? {
                    let body = serde_json::json!({ "claimId": claim_id }).to_string();
                    let (_code, out) = http_control_call(&state_file, "POST", "/api/take", Some(&body))?;
                    println!("{out}");
                } else if let Some(claim_id) = opt_value(rest, "confirm")? {
                    let body = serde_json::json!({ "claimId": claim_id }).to_string();
                    let (_code, out) = http_control_call(&state_file, "POST", "/api/confirm", Some(&body))?;
                    println!("{out}");
                } else if let Some(claim_id) = opt_value(rest, "abort")? {
                    let body = serde_json::json!({ "claimId": claim_id }).to_string();
                    let (_code, out) = http_control_call(&state_file, "POST", "/api/abort", Some(&body))?;
                    println!("{out}");
                } else {
                    let (_code, out) = http_control_call(&state_file, "GET", "/api/pending", None)?;
                    println!("{out}");
                }
            }
            "typing" => {
                let label = opt_value(rest, "label")?.unwrap_or_else(|| "Agent working...".to_string());
                let ttl_secs: u64 = opt_value(rest, "ttl")?
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(12);
                let body = serde_json::json!({ "label": label, "ttlMs": ttl_secs * 1000 }).to_string();
                let (_code, out) = http_control_call(&state_file, "POST", "/api/typing", Some(&body))?;
                println!("{out}");
            }
            "end" | "stop" => {
                let (_code, out) = http_control_call(&state_file, "POST", "/api/stop", Some("{}"))?;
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
        let mut c = std::process::Command::new("xdg-open");
        c.arg(url);
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = std::process::Command::new("open");
        c.arg(url);
        c
    };
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "start", "", url]);
        c
    };
    let _ = cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    Ok(())
}

/// Parses HTTP headers case-insensitively into a map.
pub fn parse_headers(raw_head: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for line in raw_head.lines().skip(1) {
        if let Some((k, v)) = line.split_once(':') {
            map.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    map
}
