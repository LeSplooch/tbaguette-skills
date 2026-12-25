//! `atelier vault <init|save|handoff|search|read|supersede|doctor|mcp> [--dir DIR]`
//!
//! Local, human-auditable Markdown knowledge & handoff vault with:
//! - JSON-scalar frontmatter (immune to YAML multiline/colon injection),
//! - Hard-locked `trust: "unreviewed"` enum for agent writes,
//! - Symlink-safe directory validation + create-only `0o600` writes (`O_CREAT | O_EXCL`),
//! - Isolated parse errors (one bad file never crashes search or doctor),
//! - BM25-weighted offline search with superseded down-ranking,
//! - Zero-dependency JSON-RPC 2.0 stdio MCP server with bounded framing and
//!   server-bound harness identity.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::OpenOptions;
use std::io::{BufRead, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{Context, Result, anyhow, bail};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{has_flag, opt_value, positional_args};

const ALLOWED_TRUST: [&str; 3] = ["unreviewed", "verified", "superseded"];
const ALLOWED_KINDS: [&str; 2] = ["note", "handoff"];
const MAX_ID_LEN: usize = 64;
const MAX_MCP_LINE_BYTES: usize = 1024 * 1024;
static VAULT_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultEntry {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub trust: String,
    pub harness: String,
    pub created_at: String,
    pub tags: Vec<String>,
    pub superseded_by: Option<String>,
    pub body: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchHit {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub trust: String,
    pub score: f64,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct VaultDoctorReport {
    pub dir: String,
    pub valid_entries: usize,
    pub parse_errors: Vec<String>,
    pub symlink_warnings: Vec<String>,
}

fn default_vault_dir() -> PathBuf {
    if let Ok(d) = std::env::var("ATELIER_VAULT_DIR")
        && !d.trim().is_empty()
    {
        return PathBuf::from(d);
    }
    let home = crate::canvas::user_home_dir().unwrap_or_else(|| PathBuf::from("."));
    home.join(".local/state/atelier/vault")
}

/// Checks `path` using `symlink_metadata` directly so even dangling symlinks are refused.
fn ensure_path_not_symlink(path: &Path) -> Result<()> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                bail!("refusing symlinked vault path: {}", path.display());
            }
            Ok(())
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| format!("stat {}", path.display())),
    }
}

fn ensure_vault_dirs_safe(dir: &Path) -> Result<()> {
    ensure_path_not_symlink(dir)?;
    ensure_path_not_symlink(&dir.join("entries"))?;
    Ok(())
}

pub fn init_vault(dir: &Path) -> Result<()> {
    ensure_vault_dirs_safe(dir)?;
    std::fs::create_dir_all(dir.join("entries"))
        .with_context(|| format!("creating {}", dir.display()))?;
    ensure_vault_dirs_safe(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
        let _ = std::fs::set_permissions(dir.join("entries"), std::fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

fn slugify_title(raw: &str, max_len: usize) -> String {
    let mut out: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    while out.contains("--") {
        out = out.replace("--", "-");
    }
    let trimmed = out.trim_matches('-').to_string();
    let base = if trimmed.is_empty() {
        "entry".to_string()
    } else {
        trimmed
    };
    base.chars()
        .take(max_len)
        .collect::<String>()
        .trim_end_matches('-')
        .to_string()
}

/// Strictly validates a caller-supplied vault ID without truncating or mutating it.
pub fn validate_id(raw: &str) -> Result<String> {
    let s = raw.trim();
    if s.is_empty() || s.len() > MAX_ID_LEN {
        bail!("invalid vault entry id {raw:?}: must be 1..={MAX_ID_LEN} characters");
    }
    if !s
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        bail!("invalid vault entry id {raw:?}: only [a-z0-9_-] allowed");
    }
    Ok(s.to_string())
}

/// Renders an entry with strictly JSON-encoded frontmatter scalars so newlines,
/// colons, or `---` inside titles/tags can never inject forged metadata keys.
pub fn render_entry(entry: &VaultEntry) -> Result<String> {
    if !ALLOWED_TRUST.contains(&entry.trust.as_str()) {
        bail!("invalid trust value {:?}", entry.trust);
    }
    if !ALLOWED_KINDS.contains(&entry.kind.as_str()) {
        bail!("invalid kind {:?}", entry.kind);
    }
    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!("id: {}\n", serde_json::to_string(&entry.id)?));
    out.push_str(&format!("kind: {}\n", serde_json::to_string(&entry.kind)?));
    out.push_str(&format!("title: {}\n", serde_json::to_string(&entry.title)?));
    out.push_str(&format!("trust: {}\n", serde_json::to_string(&entry.trust)?));
    out.push_str(&format!("harness: {}\n", serde_json::to_string(&entry.harness)?));
    out.push_str(&format!("created_at: {}\n", serde_json::to_string(&entry.created_at)?));
    out.push_str(&format!("tags: {}\n", serde_json::to_string(&entry.tags)?));
    out.push_str(&format!(
        "superseded_by: {}\n",
        serde_json::to_string(&entry.superseded_by)?
    ));
    out.push_str("---\n\n");
    out.push_str(entry.body.trim_end());
    out.push('\n');
    Ok(out)
}

/// Parses strictly JSON-scalar frontmatter + body.
pub fn parse_entry(text: &str) -> Result<VaultEntry> {
    let rest = text
        .strip_prefix("---\n")
        .ok_or_else(|| anyhow!("missing opening frontmatter delimiter"))?;
    let (head, body) = rest
        .split_once("\n---\n")
        .ok_or_else(|| anyhow!("missing closing frontmatter delimiter"))?;
    let mut fields: BTreeMap<String, Value> = BTreeMap::new();
    for line in head.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let (k, raw_v) = line
            .split_once(':')
            .ok_or_else(|| anyhow!("malformed frontmatter line: {line:?}"))?;
        let val: Value = serde_json::from_str(raw_v.trim())
            .with_context(|| format!("frontmatter key {k:?} is not valid JSON scalar"))?;
        if fields.insert(k.trim().to_string(), val).is_some() {
            bail!("duplicate frontmatter key {k:?}");
        }
    }
    let str_field = |k: &str| -> Result<String> {
        fields
            .get(k)
            .and_then(Value::as_str)
            .map(String::from)
            .ok_or_else(|| anyhow!("missing or non-string field {k:?}"))
    };
    let id = str_field("id")?;
    let kind = str_field("kind")?;
    let title = str_field("title")?;
    let trust = str_field("trust")?;
    let harness = str_field("harness")?;
    let created_at = str_field("created_at")?;
    if !ALLOWED_TRUST.contains(&trust.as_str()) {
        bail!("unsupported trust enum value {trust:?}");
    }
    if !ALLOWED_KINDS.contains(&kind.as_str()) {
        bail!("unsupported kind {kind:?}");
    }
    let tags = fields
        .get("tags")
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("missing tags array"))?
        .iter()
        .map(|v| {
            v.as_str()
                .map(String::from)
                .ok_or_else(|| anyhow!("non-string tag"))
        })
        .collect::<Result<Vec<_>>>()?;
    let superseded_by = match fields.get("superseded_by") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(_) => bail!("invalid superseded_by field"),
    };
    Ok(VaultEntry {
        id,
        kind,
        title,
        trust,
        harness,
        created_at,
        tags,
        superseded_by,
        body: body.trim_start_matches('\n').to_string(),
    })
}

/// Writes a new file strictly create-only (`O_CREAT | O_EXCL` never follows symlinks) with mode `0o600`.
fn write_create_only_private(path: &Path, content: &str) -> Result<()> {
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts
        .open(path)
        .with_context(|| format!("create-only write {}", path.display()))?;
    f.write_all(content.as_bytes())?;
    f.sync_all()?;
    Ok(())
}

/// Saves a note or handoff, locking `trust` strictly to `"unreviewed"`.
/// Generated IDs cap the title slug at 39 chars so `{slug}-{8hex}` is always `<= 48` chars
/// and passes `validate_id` verbatim on every subsequent read or supersede.
pub fn save_entry(
    dir: &Path,
    kind: &str,
    title: &str,
    body: &str,
    tags: Vec<String>,
    harness: &str,
    explicit_id: Option<&str>,
) -> Result<VaultEntry> {
    init_vault(dir)?;
    let now = Utc::now().to_rfc3339();
    let id = match explicit_id {
        Some(custom) => validate_id(&slugify_title(custom, MAX_ID_LEN))?,
        None => {
            let mut h = Sha256::new();
            h.update(now.as_bytes());
            h.update(title.as_bytes());
            h.update(body.as_bytes());
            let short = format!("{:x}", h.finalize());
            let prefix = slugify_title(title, 39);
            let candidate = if prefix.is_empty() {
                format!("entry-{}", &short[..8])
            } else {
                format!("{prefix}-{}", &short[..8])
            };
            validate_id(&candidate)?
        }
    };
    let entry = VaultEntry {
        id: id.clone(),
        kind: kind.to_string(),
        title: title.to_string(),
        // Hard-locked enum: automated saves can never self-certify as "verified".
        trust: "unreviewed".to_string(),
        harness: harness.to_string(),
        created_at: now,
        tags,
        superseded_by: None,
        body: body.to_string(),
    };
    let rendered = render_entry(&entry)?;
    ensure_vault_dirs_safe(dir)?;
    let target = dir.join("entries").join(format!("{id}.md"));
    write_create_only_private(&target, &rendered)?;
    Ok(entry)
}

fn load_all_isolated(dir: &Path) -> (Vec<VaultEntry>, Vec<String>, Vec<String>) {
    let mut entries = Vec::new();
    let mut parse_errors = Vec::new();
    let mut symlinks = Vec::new();
    if let Err(e) = ensure_vault_dirs_safe(dir) {
        symlinks.push(format!("{e:#}"));
        return (entries, parse_errors, symlinks);
    }
    let entries_dir = dir.join("entries");
    let Ok(rd) = std::fs::read_dir(&entries_dir) else {
        return (entries, parse_errors, symlinks);
    };
    let mut paths: Vec<PathBuf> = rd.filter_map(Result::ok).map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        match std::fs::symlink_metadata(&path) {
            Ok(meta) if meta.file_type().is_symlink() => {
                symlinks.push(format!("refused symlink entry: {}", path.display()));
                continue;
            }
            Err(e) => {
                parse_errors.push(format!("{}: {e}", path.display()));
                continue;
            }
            Ok(_) => {}
        }
        match std::fs::read_to_string(&path).and_then(|t| {
            parse_entry(&t).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
        }) {
            Ok(entry) => entries.push(entry),
            Err(e) => parse_errors.push(format!("{}: {e}", path.display())),
        }
    }
    (entries, parse_errors, symlinks)
}

pub fn read_entry(dir: &Path, id: &str) -> Result<VaultEntry> {
    ensure_vault_dirs_safe(dir)?;
    let clean = validate_id(id)?;
    let path = dir.join("entries").join(format!("{clean}.md"));
    let meta = std::fs::symlink_metadata(&path)
        .with_context(|| format!("vault entry {clean:?} not found"))?;
    if meta.file_type().is_symlink() {
        bail!("refusing symlink vault entry: {}", path.display());
    }
    let text = std::fs::read_to_string(&path)?;
    parse_entry(&text)
}

pub fn supersede_entry(dir: &Path, old_id: &str, new_id: &str) -> Result<VaultEntry> {
    ensure_vault_dirs_safe(dir)?;
    let clean_old = validate_id(old_id)?;
    let clean_new = validate_id(new_id)?;
    if clean_old == clean_new {
        bail!("refusing self-supersession: old_id and new_id are identical ({clean_old:?})");
    }
    let mut old = read_entry(dir, &clean_old)?;
    let _new = read_entry(dir, &clean_new)?;
    old.trust = "superseded".to_string();
    old.superseded_by = Some(clean_new);
    let rendered = render_entry(&old)?;
    let entries_dir = dir.join("entries");
    let seq = VAULT_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = entries_dir.join(format!(".{clean_old}.tmp-{}-{seq}", std::process::id()));
    write_create_only_private(&tmp, &rendered)?;
    let target = entries_dir.join(format!("{clean_old}.md"));
    if std::fs::symlink_metadata(&target)?.file_type().is_symlink() {
        let _ = std::fs::remove_file(&tmp);
        bail!("refusing to replace symlink target {}", target.display());
    }
    std::fs::rename(&tmp, &target)?;
    Ok(old)
}

fn tokenize_terms(text: &str) -> Vec<String> {
    text.to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| w.len() >= 2)
        .map(String::from)
        .collect()
}

/// Offline BM25-weighted search across title, tags, and body; superseded notes are down-ranked.
pub fn search_vault(
    dir: &Path,
    query: &str,
    limit: usize,
    include_superseded: bool,
) -> (Vec<SearchHit>, Vec<String>) {
    let (entries, parse_errors, _) = load_all_isolated(dir);
    let q_terms: BTreeSet<String> = tokenize_terms(query).into_iter().collect();
    if q_terms.is_empty() {
        return (Vec::new(), parse_errors);
    }

    let docs: Vec<(&VaultEntry, Vec<String>)> = entries
        .iter()
        .filter(|e| include_superseded || e.trust != "superseded")
        .map(|e| {
            let mut terms = Vec::new();
            for _ in 0..3 {
                terms.extend(tokenize_terms(&e.title));
                for tag in &e.tags {
                    terms.extend(tokenize_terms(tag));
                }
            }
            terms.extend(tokenize_terms(&e.body));
            (e, terms)
        })
        .collect();

    let n = docs.len() as f64;
    if n == 0.0 {
        return (Vec::new(), parse_errors);
    }
    let avg_dl = docs.iter().map(|(_, t)| t.len() as f64).sum::<f64>() / n;
    let k1 = 1.5;
    let b = 0.75;

    let mut df: BTreeMap<&str, usize> = BTreeMap::new();
    for term in &q_terms {
        let count = docs
            .iter()
            .filter(|(_, terms)| terms.iter().any(|t| t == term))
            .count();
        df.insert(term.as_str(), count);
    }

    let mut hits = Vec::new();
    for (entry, terms) in &docs {
        let dl = terms.len() as f64;
        let mut score = 0.0f64;
        for term in &q_terms {
            let tf = terms.iter().filter(|t| *t == term).count() as f64;
            if tf == 0.0 {
                continue;
            }
            let doc_freq = *df.get(term.as_str()).unwrap_or(&0) as f64;
            let idf = ((n - doc_freq + 0.5) / (doc_freq + 0.5) + 1.0).ln();
            score += idf * ((tf * (k1 + 1.0)) / (tf + k1 * (1.0 - b + b * (dl / avg_dl.max(1.0)))));
        }
        if score > 0.0 {
            if entry.trust == "superseded" {
                score *= 0.25;
            }
            let snippet: String = entry
                .body
                .lines()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("")
                .chars()
                .take(140)
                .collect();
            hits.push(SearchHit {
                id: entry.id.clone(),
                kind: entry.kind.clone(),
                title: entry.title.clone(),
                trust: entry.trust.clone(),
                score: (score * 1000.0).round() / 1000.0,
                snippet,
            });
        }
    }
    hits.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.id.cmp(&b.id))
    });
    hits.truncate(limit);
    (hits, parse_errors)
}

pub fn doctor_vault(dir: &Path) -> VaultDoctorReport {
    let (entries, parse_errors, symlink_warnings) = load_all_isolated(dir);
    VaultDoctorReport {
        dir: dir.display().to_string(),
        valid_entries: entries.len(),
        parse_errors,
        symlink_warnings,
    }
}

/// Handles one JSON-RPC 2.0 request for the zero-dependency stdio MCP server.
/// Harness identity is server-bound (never trusted from client tool arguments).
pub fn handle_mcp_request(dir: &Path, server_harness: &str, req: &Value) -> Value {
    if !req.is_object() {
        return json!({
            "jsonrpc": "2.0",
            "id": Value::Null,
            "error": { "code": -32600, "message": "Invalid Request: expected JSON object" }
        });
    }
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    let Some(method) = req.get("method").and_then(Value::as_str) else {
        return json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32600, "message": "Invalid Request: missing string method" }
        });
    };
    match method {
        "ping" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {}
        }),
        "initialize" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": "2024-11-05",
                "serverInfo": { "name": "atelier-vault", "version": "1.0.0" },
                "capabilities": { "tools": {} }
            }
        }),
        "tools/list" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "tools": [
                    {
                        "name": "vault_search",
                        "description": "Search local Atelier vault notes and handoffs offline via BM25.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "query": { "type": "string" },
                                "limit": { "type": "integer" },
                                "include_superseded": { "type": "boolean" }
                            },
                            "required": ["query"]
                        }
                    },
                    {
                        "name": "vault_read",
                        "description": "Read one vault entry by id.",
                        "inputSchema": {
                            "type": "object",
                            "properties": { "id": { "type": "string" } },
                            "required": ["id"]
                        }
                    },
                    {
                        "name": "vault_save",
                        "description": "Save a new unreviewed note in the local vault (server binds harness and locks trust=unreviewed).",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "title": { "type": "string" },
                                "body": { "type": "string" },
                                "tags": { "type": "array", "items": { "type": "string" } },
                                "kind": { "type": "string", "enum": ["note", "handoff"] }
                            },
                            "required": ["title", "body"]
                        }
                    },
                    {
                        "name": "vault_doctor",
                        "description": "Inspect vault integrity and list isolated parse or symlink errors.",
                        "inputSchema": { "type": "object", "properties": {} }
                    }
                ]
            }
        }),
        "tools/call" => {
            let params = req.get("params").cloned().unwrap_or(Value::Null);
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(Value::Null);
            let outcome: Result<Value> = match name {
                "vault_search" => {
                    let q = args.get("query").and_then(Value::as_str).unwrap_or("");
                    let lim = args.get("limit").and_then(Value::as_u64).unwrap_or(8) as usize;
                    let inc = args
                        .get("include_superseded")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    let (hits, errs) = search_vault(dir, q, lim.clamp(1, 50), inc);
                    Ok(json!({ "hits": hits, "isolated_parse_errors": errs.len() }))
                }
                "vault_read" => {
                    let entry_id = args.get("id").and_then(Value::as_str).unwrap_or("");
                    read_entry(dir, entry_id).map(|e| json!(e))
                }
                "vault_save" => (|| -> Result<Value> {
                    let title = args
                        .get("title")
                        .and_then(Value::as_str)
                        .ok_or_else(|| anyhow!("title is required"))?;
                    let body = args
                        .get("body")
                        .and_then(Value::as_str)
                        .ok_or_else(|| anyhow!("body is required"))?;
                    let kind = match args.get("kind").and_then(Value::as_str) {
                        Some("handoff") => "handoff",
                        _ => "note",
                    };
                    let tags: Vec<String> = args
                        .get("tags")
                        .and_then(Value::as_array)
                        .map(|a| {
                            a.iter()
                                .filter_map(Value::as_str)
                                .map(String::from)
                                .collect()
                        })
                        .unwrap_or_default();
                    save_entry(dir, kind, title, body, tags, server_harness, None)
                        .map(|e| json!(e))
                })(),
                "vault_doctor" => Ok(json!(doctor_vault(dir))),
                other => Err(anyhow!("unknown tool {other:?}")),
            };
            match outcome {
                Ok(val) => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "content": [{ "type": "text", "text": serde_json::to_string_pretty(&val).unwrap_or_default() }]
                    }
                }),
                Err(e) => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "isError": true,
                        "content": [{ "type": "text", "text": format!("{e:#}") }]
                    }
                }),
            }
        }
        other => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32601, "message": format!("method not found: {other}") }
        }),
    }
}

/// Reads a single newline-delimited line capped at `MAX_MCP_LINE_BYTES` to prevent OOM.
fn read_bounded_line<R: BufRead>(reader: &mut R) -> Result<Option<Result<String, &'static str>>> {
    let mut buf = Vec::new();
    let n = reader
        .by_ref()
        .take((MAX_MCP_LINE_BYTES + 1) as u64)
        .read_until(b'\n', &mut buf)?;
    if n == 0 {
        return Ok(None);
    }
    if buf.len() > MAX_MCP_LINE_BYTES {
        // Drain until next newline so the next message starts cleanly.
        let mut discard = Vec::new();
        while !buf.ends_with(b"\n") {
            discard.clear();
            let more = reader.by_ref().take(8192).read_until(b'\n', &mut discard)?;
            if more == 0 || discard.ends_with(b"\n") {
                break;
            }
        }
        return Ok(Some(Err("request line exceeds 1 MiB limit")));
    }
    let text = String::from_utf8(buf).map_err(|_| anyhow!("invalid UTF-8 on MCP stdin"))?;
    Ok(Some(Ok(text)))
}

const VAULT_VALUE_FLAGS: &[&str] = &[
    "--dir",
    "--harness",
    "--title",
    "--body",
    "--tags",
    "--id",
    "--query",
    "--limit",
];

pub fn run_vault(args: Vec<String>) -> ExitCode {
    let result = (|| -> Result<ExitCode> {
        let Some(sub) = args.first().map(String::as_str) else {
            bail!(
                "usage: atelier vault <init|save|handoff|search|read|supersede|doctor|mcp> [--dir DIR]"
            );
        };
        let rest = &args[1..];
        let dir = opt_value(rest, "dir")?
            .map(PathBuf::from)
            .unwrap_or_else(default_vault_dir);
        let as_json = has_flag(rest, "json");
        let server_harness = opt_value(rest, "harness")?
            .or_else(|| std::env::var("ATELIER_HARNESS").ok())
            .unwrap_or_else(|| "cli".to_string());
        let pos = positional_args(rest, VAULT_VALUE_FLAGS);

        match sub {
            "init" => {
                init_vault(&dir)?;
                println!("initialized vault at {}", dir.display());
            }
            "save" | "handoff" => {
                let kind = if sub == "handoff" { "handoff" } else { "note" };
                let title = opt_value(rest, "title")?
                    .ok_or_else(|| anyhow!("--title is required"))?;
                let body = opt_value(rest, "body")?
                    .ok_or_else(|| anyhow!("--body is required"))?;
                let tags: Vec<String> = opt_value(rest, "tags")?
                    .map(|t| {
                        t.split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect()
                    })
                    .unwrap_or_default();
                let explicit_id = opt_value(rest, "id")?;
                let entry = save_entry(
                    &dir,
                    kind,
                    &title,
                    &body,
                    tags,
                    &server_harness,
                    explicit_id.as_deref(),
                )?;
                if as_json {
                    println!("{}", serde_json::to_string_pretty(&entry)?);
                } else {
                    println!("saved {} {} (trust: {})", entry.kind, entry.id, entry.trust);
                }
            }
            "read" => {
                let id = pos
                    .first()
                    .ok_or_else(|| anyhow!("usage: atelier vault read <id> [--dir DIR]"))?;
                let entry = read_entry(&dir, id)?;
                if as_json {
                    println!("{}", serde_json::to_string_pretty(&entry)?);
                } else {
                    println!("{}", render_entry(&entry)?);
                }
            }
            "search" => {
                let query = opt_value(rest, "query")?
                    .or_else(|| pos.first().cloned())
                    .ok_or_else(|| anyhow!("usage: atelier vault search <query> [--dir DIR]"))?;
                let include_superseded = has_flag(rest, "include-superseded");
                let limit = opt_value(rest, "limit")?
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(10);
                let (hits, parse_errors) = search_vault(&dir, &query, limit, include_superseded);
                if as_json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&json!({
                            "hits": hits,
                            "isolated_parse_errors": parse_errors
                        }))?
                    );
                } else {
                    for h in &hits {
                        println!(
                            "{:<32} [{:<10} {:>6.3}] {} — {}",
                            h.id, h.trust, h.score, h.title, h.snippet
                        );
                    }
                    if !parse_errors.is_empty() {
                        eprintln!(
                            "warning: skipped {} malformed vault file(s) (run `atelier vault doctor`)",
                            parse_errors.len()
                        );
                    }
                }
            }
            "supersede" => {
                if pos.len() < 2 {
                    bail!("usage: atelier vault supersede <old-id> <new-id> [--dir DIR]");
                }
                let updated = supersede_entry(&dir, &pos[0], &pos[1])?;
                println!(
                    "superseded {} -> {}",
                    updated.id,
                    updated.superseded_by.as_deref().unwrap_or("")
                );
            }
            "doctor" => {
                let report = doctor_vault(&dir);
                if as_json {
                    println!("{}", serde_json::to_string_pretty(&report)?);
                } else {
                    println!(
                        "vault doctor ({}): {} valid entries, {} parse errors, {} symlink warnings",
                        report.dir,
                        report.valid_entries,
                        report.parse_errors.len(),
                        report.symlink_warnings.len()
                    );
                    for e in &report.parse_errors {
                        println!("  [parse]   {e}");
                    }
                    for s in &report.symlink_warnings {
                        println!("  [symlink] {s}");
                    }
                }
            }
            "mcp" => {
                init_vault(&dir)?;
                let stdin = std::io::stdin();
                let mut reader = stdin.lock();
                let mut stdout = std::io::stdout().lock();
                while let Some(line_res) = read_bounded_line(&mut reader)? {
                    let line = match line_res {
                        Ok(l) => l,
                        Err(msg) => {
                            let err = json!({
                                "jsonrpc": "2.0",
                                "id": Value::Null,
                                "error": { "code": -32600, "message": msg }
                            });
                            writeln!(stdout, "{err}")?;
                            stdout.flush()?;
                            continue;
                        }
                    };
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let req: Value = match serde_json::from_str(trimmed) {
                        Ok(v) => v,
                        Err(e) => {
                            let err = json!({
                                "jsonrpc": "2.0",
                                "id": Value::Null,
                                "error": { "code": -32700, "message": format!("parse error: {e}") }
                            });
                            writeln!(stdout, "{err}")?;
                            stdout.flush()?;
                            continue;
                        }
                    };
                    // Notifications (`notifications/*` or missing `id`) expect no reply.
                    let is_notification = req
                        .get("method")
                        .and_then(Value::as_str)
                        .is_some_and(|m| m.starts_with("notifications/"))
                        || (req.is_object() && req.get("id").is_none());
                    if is_notification {
                        continue;
                    }
                    let resp = handle_mcp_request(&dir, &server_harness, &req);
                    writeln!(stdout, "{resp}")?;
                    stdout.flush()?;
                }
            }
            other => bail!("unknown vault subcommand {other:?}"),
        }
        Ok(ExitCode::SUCCESS)
    })();
    result.unwrap_or_else(|e| {
        eprintln!("atelier vault: {e:#}");
        ExitCode::from(2)
    })
}
