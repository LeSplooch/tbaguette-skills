//! `atelier doctor [--mcp] [--json] [--home DIR] [--root DIR]`
//!
//! Cross-harness environment diagnostics, dual-install detection, WSL/custom
//! config-dir resolution, secret-redacting MCP drift & unpinned-launcher audit,
//! and explicit blind-spot accounting.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

use super::{has_flag, opt_value, resolve_root};

#[derive(Debug, Clone, Serialize)]
pub struct HarnessFinding {
    pub harness: String,
    pub status: String, // "detected" | "absent" | "warning"
    pub config_path: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct McpServerAudit {
    pub server: String,
    pub source: String,
    pub command: Option<String>,
    pub unpinned_launcher: bool,
    pub redacted_env_keys: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct McpDrift {
    pub server: String,
    pub sources: Vec<String>,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DoctorReport {
    pub home: String,
    pub repo_root: String,
    pub harnesses: Vec<HarnessFinding>,
    pub dual_installs: Vec<String>,
    pub mcp_servers: Vec<McpServerAudit>,
    pub mcp_drifts: Vec<McpDrift>,
    pub blind_spots: Vec<String>,
    pub warnings: Vec<String>,
}

/// Normalizes a Windows drive path (`C:\Users\example`) to WSL `/mnt/c/Users/example`.
pub fn normalize_wsl_path(raw: &str) -> String {
    let bytes = raw.as_bytes();
    if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
    {
        let drive = (bytes[0] as char).to_ascii_lowercase();
        let rest = raw[3..].replace('\\', "/");
        return format!("/mnt/{drive}/{rest}");
    }
    raw.to_string()
}

fn running_under_wsl() -> bool {
    if !cfg!(target_os = "linux") {
        return false;
    }
    if std::env::var_os("WSL_DISTRO_NAME").is_some() || std::env::var_os("WSL_INTEROP").is_some() {
        return true;
    }
    std::fs::read_to_string("/proc/version")
        .map(|s| s.to_ascii_lowercase().contains("microsoft"))
        .unwrap_or(false)
}

/// Resolves an env-configured path without corrupting native Windows drive paths.
fn resolve_host_path(raw: &str) -> PathBuf {
    if running_under_wsl() {
        PathBuf::from(normalize_wsl_path(raw))
    } else {
        PathBuf::from(raw)
    }
}

/// Returns true if an env var, CLI flag, or JSON key likely holds a credential.
pub fn is_secret_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    [
        "token",
        "secret",
        "key",
        "password",
        "passwd",
        "auth",
        "bearer",
        "cookie",
        "credential",
        "private",
        "webhook",
        "dsn",
        "jwt",
        "pat",
        "database_url",
        "connection_string",
        "api_url",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// Redacts any secret-bearing value without printing even a single prefix character.
pub fn redact_value(key: &str, value: &str) -> String {
    if is_secret_key(key) {
        format!("[REDACTED:{}ch]", value.chars().count())
    } else {
        value.to_string()
    }
}

fn looks_like_secret_literal(val: &str) -> bool {
    if val.starts_with("${") || val.starts_with('$') {
        return false;
    }
    const PREFIXES: &[&str] = &[
        "sk-",
        "sk_",
        "pk_live_",
        "ghp_",
        "gho_",
        "ghu_",
        "ghs_",
        "github_pat_",
        "glpat-",
        "xoxb-",
        "xoxp-",
        "xoxa-",
        "AIza",
        "eyJ",
        "AKIA",
        "Bearer ",
        "Basic ",
    ];
    PREFIXES.iter().any(|p| val.starts_with(p))
}

fn redact_url_credentials(raw: &str) -> (String, bool) {
    let Some((scheme, rest)) = raw.split_once("://") else {
        return (raw.to_string(), false);
    };
    let mut changed = false;
    let mut cleaned_rest = rest.to_string();
    // Redact userinfo (`scheme://user:pass@host/...`).
    let authority_end = cleaned_rest.find('/').unwrap_or(cleaned_rest.len());
    if let Some(at) = cleaned_rest[..authority_end].rfind('@') {
        let userinfo_len = cleaned_rest[..at].chars().count();
        cleaned_rest = format!(
            "[REDACTED:{userinfo_len}ch]@{}",
            &cleaned_rest[at + 1..]
        );
        changed = true;
    }
    // Redact query parameter values whose key looks secret (`?token=...&api_key=...`).
    if let Some(qpos) = cleaned_rest.find('?') {
        let base = &cleaned_rest[..qpos];
        let query = &cleaned_rest[qpos + 1..];
        let mut new_pairs = Vec::new();
        for pair in query.split('&') {
            if let Some((k, v)) = pair.split_once('=')
                && (is_secret_key(k) || looks_like_secret_literal(v))
            {
                new_pairs.push(format!("{k}=[REDACTED:{}ch]", v.chars().count()));
                changed = true;
            } else {
                new_pairs.push(pair.to_string());
            }
        }
        cleaned_rest = format!("{base}?{}", new_pairs.join("&"));
    }
    (format!("{scheme}://{cleaned_rest}"), changed)
}

/// Scrubs credentials from MCP CLI `args` so secrets never leak into reports or JSON.
pub fn redact_args(args: &[String]) -> (Vec<String>, Vec<String>) {
    let mut safe = Vec::with_capacity(args.len());
    let mut findings = Vec::new();
    let mut i = 0usize;
    while i < args.len() {
        let a = &args[i];
        // Handle `--flag=value`.
        if let Some((flag, val)) = a.split_once('=')
            && flag.starts_with('-')
        {
            if is_secret_key(flag) || looks_like_secret_literal(val) {
                let tag = format!("[REDACTED:{}ch]", val.chars().count());
                safe.push(format!("{flag}={tag}"));
                findings.push(format!("arg:{flag}={tag}"));
                i += 1;
                continue;
            }
            let (clean_url, changed) = redact_url_credentials(val);
            if changed {
                safe.push(format!("{flag}={clean_url}"));
                findings.push(format!("arg:{flag}=[REDACTED:url]"));
                i += 1;
                continue;
            }
        }
        // Handle `-H "Authorization: Bearer ..."` or `--api-key <value>`.
        let is_header_flag = a == "-H" || a == "--header";
        if (is_header_flag || (a.starts_with('-') && is_secret_key(a))) && i + 1 < args.len() {
            let next = &args[i + 1];
            if is_header_flag {
                if let Some((hk, hv)) = next.split_once(':')
                    && (is_secret_key(hk) || looks_like_secret_literal(hv.trim()))
                {
                    let tag = format!("[REDACTED:{}ch]", hv.trim().chars().count());
                    safe.push(a.clone());
                    safe.push(format!("{hk}: {tag}"));
                    findings.push(format!("arg-header:{hk}={tag}"));
                    i += 2;
                    continue;
                }
            } else if !next.starts_with("${") {
                let tag = format!("[REDACTED:{}ch]", next.chars().count());
                safe.push(a.clone());
                safe.push(tag.clone());
                findings.push(format!("arg:{a}={tag}"));
                i += 2;
                continue;
            }
        }
        // Standalone URL with userinfo/secret query or raw secret token arg.
        let (clean_url, url_changed) = redact_url_credentials(a);
        if url_changed {
            safe.push(clean_url);
            findings.push("arg:url=[REDACTED:url]".to_string());
        } else if looks_like_secret_literal(a) {
            let tag = format!("[REDACTED:{}ch]", a.chars().count());
            safe.push(tag.clone());
            findings.push(format!("arg:literal={tag}"));
        } else {
            safe.push(a.clone());
        }
        i += 1;
    }
    (safe, findings)
}

fn is_exact_pin(ver: &str) -> bool {
    let v = ver.strip_prefix('v').unwrap_or(ver);
    // Exact 40-char git commit SHA
    if v.len() == 40 && v.chars().all(|c| c.is_ascii_hexdigit()) {
        return true;
    }
    // Exact X.Y.Z semver (optional prerelease/build suffix), rejecting floating `1` or `1.2` or `^1.2.3`.
    let core = v.split(['-', '+']).next().unwrap_or("");
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

fn is_unpinned_launcher(command: &str, args: &[String]) -> bool {
    let raw_base = Path::new(command)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(command)
        .to_ascii_lowercase();
    let cmd_base = raw_base
        .strip_suffix(".cmd")
        .or_else(|| raw_base.strip_suffix(".exe"))
        .or_else(|| raw_base.strip_suffix(".bat"))
        .unwrap_or(&raw_base);

    let (is_launcher, scan_args): (bool, &[String]) = match cmd_base {
        "npx" | "bunx" | "uvx" | "pipx" => (true, args),
        "pnpm" | "yarn" if args.first().map(String::as_str) == Some("dlx") => (true, &args[1..]),
        "uv" if args.first().map(String::as_str) == Some("run") => (true, &args[1..]),
        _ => (false, args),
    };

    if is_launcher {
        const LAUNCHER_VALUE_FLAGS: &[&str] = &[
            "-p",
            "--package",
            "--from",
            "--python",
            "--registry",
            "--with",
            "--index-url",
            "--extra-index-url",
            "--spec",
        ];
        let mut pkg: Option<&str> = None;
        let mut i = 0;
        while i < scan_args.len() {
            let a = scan_args[i].as_str();
            if a == "-p" || a == "--package" || a == "--from" {
                if let Some(val) = scan_args.get(i + 1) {
                    pkg = Some(val.as_str());
                    break;
                }
            }
            if LAUNCHER_VALUE_FLAGS.contains(&a) {
                i += 2;
                continue;
            }
            if a.starts_with('-') {
                i += 1;
                continue;
            }
            pkg = Some(a);
            break;
        }
        return match pkg {
            Some(p) => {
                if p.ends_with("@latest") || p.ends_with("@next") {
                    return true;
                }
                if let Some((left, ver)) = p.rsplit_once('@')
                    && !left.is_empty()
                {
                    return !is_exact_pin(ver);
                }
                if let Some((left, ver)) = p.split_once("==")
                    && !left.is_empty()
                {
                    return !is_exact_pin(ver);
                }
                true
            }
            None => true,
        };
    }
    args.iter().any(|a| a.contains("@latest"))
}

fn scan_mcp_json(
    path: &Path,
    label: &str,
    servers: &mut Vec<McpServerAudit>,
    blind_spots: &mut Vec<String>,
) {
    if !path.exists() {
        blind_spots.push(format!("{label}: not present ({})", path.display()));
        return;
    }
    let Ok(text) = std::fs::read_to_string(path) else {
        blind_spots.push(format!("{label}: unreadable ({})", path.display()));
        return;
    };
    let Ok(val) = serde_json::from_str::<Value>(&text) else {
        blind_spots.push(format!("{label}: invalid JSON ({})", path.display()));
        return;
    };
    let Some(map) = val.get("mcpServers").and_then(Value::as_object) else {
        return;
    };
    for (name, cfg) in map {
        let cmd = cfg.get("command").and_then(Value::as_str).map(String::from);
        let raw_args: Vec<String> = cfg
            .get("args")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default();
        let unpinned = cmd
            .as_deref()
            .is_some_and(|c| is_unpinned_launcher(c, &raw_args));
        let (safe_args, mut redacted) = redact_args(&raw_args);

        if let Some(env_obj) = cfg.get("env").and_then(Value::as_object) {
            for (k, v) in env_obj {
                if let Some(s) = v.as_str()
                    && !s.is_empty()
                    && !s.starts_with("${")
                    && (is_secret_key(k) || looks_like_secret_literal(s))
                {
                    redacted.push(format!("{k}=[REDACTED:{}ch]", s.chars().count()));
                }
            }
        }
        if let Some(hdrs) = cfg.get("headers").and_then(Value::as_object) {
            for (k, v) in hdrs {
                if let Some(s) = v.as_str()
                    && !s.is_empty()
                    && !s.starts_with("${")
                    && (is_secret_key(k) || looks_like_secret_literal(s))
                {
                    redacted.push(format!("header:{k}=[REDACTED:{}ch]", s.chars().count()));
                }
            }
        }
        let remote_url = cfg.get("url").and_then(Value::as_str).map(|u| {
            let (clean, changed) = redact_url_credentials(u);
            if changed {
                redacted.push("url=[REDACTED:url]".to_string());
            }
            clean
        });

        let command_summary = match cmd {
            Some(c) => Some(if safe_args.is_empty() {
                c
            } else {
                format!("{c} {}", safe_args.join(" "))
            }),
            None => remote_url,
        };

        servers.push(McpServerAudit {
            server: name.clone(),
            source: label.to_string(),
            command: command_summary,
            unpinned_launcher: unpinned,
            redacted_env_keys: redacted,
        });
    }
}

pub fn diagnose(home: &Path, repo_root: &Path, include_mcp: bool) -> DoctorReport {
    let claude_dir = std::env::var("CLAUDE_CONFIG_DIR")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(|s| resolve_host_path(&s))
        .unwrap_or_else(|| home.join(".claude"));
    let codex_dir = std::env::var("CODEX_HOME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(|s| resolve_host_path(&s))
        .unwrap_or_else(|| home.join(".codex"));

    let probes: Vec<(&str, PathBuf)> = vec![
        ("claude-code", claude_dir.clone()),
        ("codex", codex_dir.clone()),
        ("cursor", home.join(".cursor")),
        ("copilot", home.join(".copilot")),
        ("gemini-cli", home.join(".gemini")),
        ("antigravity", home.join(".gemini/antigravity")),
        ("hermes", home.join(".hermes")),
        ("opencode", home.join(".config/opencode")),
        ("devin", home.join(".devin")),
        ("kimi", home.join(".kimi")),
        ("windsurf", home.join(".codeium/windsurf")),
        ("cline", home.join(".cline")),
        ("roo", home.join(".roo")),
        ("pi", home.join(".pi")),
        ("qwen", home.join(".qwen")),
    ];

    let mut harnesses = Vec::new();
    let mut warnings = Vec::new();
    let mut blind_spots = Vec::new();

    for (name, path) in &probes {
        if path.exists() {
            let mut status = "detected".to_string();
            let mut detail = "config directory present".to_string();
            if *name == "codex" {
                let cache = path.join("plugins");
                if !cache.exists() {
                    detail = "CODEX_HOME present; no plugin cache dir yet (consider `atelier pack --profile codex-lean` for <=8 KB skills)".to_string();
                } else {
                    detail = "CODEX_HOME and plugin cache present (use `codex-lean` pack to avoid 8 KB truncation)".to_string();
                }
            } else if *name == "antigravity" {
                let skills_dir = path.join("skills");
                if skills_dir.exists() {
                    detail = "Antigravity global skills directory present (24 KB per-skill body limit enforced)".to_string();
                }
            } else if *name == "hermes" {
                let plugins_dir = path.join("plugins");
                if plugins_dir.exists() {
                    detail = "Hermes plugins directory present (verify `--enable` status)".to_string();
                } else {
                    status = "warning".to_string();
                    detail = "Hermes config present but plugins directory missing".to_string();
                }
            }
            harnesses.push(HarnessFinding {
                harness: (*name).to_string(),
                status,
                config_path: path.display().to_string(),
                detail,
            });
        } else {
            harnesses.push(HarnessFinding {
                harness: (*name).to_string(),
                status: "absent".to_string(),
                config_path: path.display().to_string(),
                detail: "not installed on this host".to_string(),
            });
        }
    }

    let install_candidates = [
        claude_dir.join("skills/TBaguette"),
        claude_dir.join("plugins/tbaguette-atelier"),
        home.join(".local/share/TBaguette"),
        home.join(".gemini/antigravity/skills/TBaguette"),
    ];
    let present_installs: Vec<String> = install_candidates
        .iter()
        .filter(|p| p.exists())
        .map(|p| p.display().to_string())
        .collect();
    let mut dual_installs = Vec::new();
    if present_installs.len() > 1 {
        let msg = format!(
            "multiple TBaguette installs detected ({}): risk of stale shadow copies",
            present_installs.join(", ")
        );
        warnings.push(msg);
        dual_installs = present_installs;
    }

    let mut mcp_servers = Vec::new();
    let mut mcp_drifts = Vec::new();

    if include_mcp {
        let mut mcp_files = vec![
            ("claude-user", home.join(".claude.json")),
            ("claude-project", repo_root.join(".mcp.json")),
            ("cursor-user", home.join(".cursor/mcp.json")),
            ("gemini-user", home.join(".gemini/settings.json")),
            ("windsurf-user", home.join(".codeium/windsurf/mcp_config.json")),
        ];
        if claude_dir != home.join(".claude") {
            mcp_files.push(("claude-config-dir", claude_dir.join(".claude.json")));
        }
        for (label, path) in &mcp_files {
            scan_mcp_json(path, label, &mut mcp_servers, &mut blind_spots);
        }

        let mut by_name: BTreeMap<String, Vec<&McpServerAudit>> = BTreeMap::new();
        for s in &mcp_servers {
            by_name.entry(s.server.clone()).or_default().push(s);
            if s.unpinned_launcher {
                warnings.push(format!(
                    "MCP server {:?} in {} uses an unpinned package launcher ({:?})",
                    s.server,
                    s.source,
                    s.command.as_deref().unwrap_or("")
                ));
            }
            if !s.redacted_env_keys.is_empty() {
                warnings.push(format!(
                    "MCP server {:?} in {} stores literal secret values: {}",
                    s.server,
                    s.source,
                    s.redacted_env_keys.join(", ")
                ));
            }
        }
        for (name, entries) in by_name {
            if entries.len() < 2 {
                continue;
            }
            let cmds: BTreeSet<Option<&str>> =
                entries.iter().map(|e| e.command.as_deref()).collect();
            if cmds.len() > 1 {
                let sources: Vec<String> = entries.iter().map(|e| e.source.clone()).collect();
                let detail = format!("command differs across {}", sources.join(", "));
                warnings.push(format!("MCP drift on {:?}: {detail}", name));
                mcp_drifts.push(McpDrift {
                    server: name,
                    sources,
                    detail,
                });
            }
        }
    } else {
        blind_spots.push("MCP config scan skipped (pass --mcp to audit cross-harness MCP drift and launchers)".to_string());
    }

    blind_spots.push("remote/cloud-hosted harnesses and dynamic remote MCP tool descriptions cannot be inspected offline".to_string());

    DoctorReport {
        home: home.display().to_string(),
        repo_root: repo_root.display().to_string(),
        harnesses,
        dual_installs,
        mcp_servers,
        mcp_drifts,
        blind_spots,
        warnings,
    }
}

pub fn run_doctor(args: Vec<String>) -> ExitCode {
    let result = (|| -> Result<ExitCode> {
        let root = resolve_root(&args)?;
        let home = opt_value(&args, "home")?
            .map(PathBuf::from)
            .or_else(crate::canvas::user_home_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        let include_mcp = has_flag(&args, "mcp");
        let as_json = has_flag(&args, "json");
        let report = diagnose(&home, &root, include_mcp);
        if as_json {
            println!("{}", serde_json::to_string_pretty(&report)?);
            return Ok(ExitCode::SUCCESS);
        }
        let detected: Vec<_> = report
            .harnesses
            .iter()
            .filter(|h| h.status != "absent")
            .collect();
        println!(
            "atelier doctor: {}/{} harnesses detected (home: {})",
            detected.len(),
            report.harnesses.len(),
            report.home
        );
        for h in &detected {
            println!("  [{:<8}] {:<12} {} — {}", h.status, h.harness, h.config_path, h.detail);
        }
        if !report.mcp_servers.is_empty() {
            println!("\nMCP servers audited: {}", report.mcp_servers.len());
            for s in &report.mcp_servers {
                let flag = if s.unpinned_launcher { " [UNPINNED]" } else { "" };
                println!(
                    "  - {} ({}){}: {}",
                    s.server,
                    s.source,
                    flag,
                    s.command.as_deref().unwrap_or("<remote/none>")
                );
            }
        }
        if !report.warnings.is_empty() {
            println!("\nWarnings ({}):", report.warnings.len());
            for w in &report.warnings {
                println!("  ! {w}");
            }
        }
        println!("\nBlind spots ({}):", report.blind_spots.len());
        for b in &report.blind_spots {
            println!("  - {b}");
        }
        Ok(ExitCode::SUCCESS)
    })();
    result.unwrap_or_else(|e| {
        eprintln!("atelier doctor: {e:#}");
        ExitCode::from(2)
    })
}
