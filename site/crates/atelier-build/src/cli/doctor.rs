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

/// Normalizes a WSL path (`/mnt/c/Users/example`) or Windows drive path
/// (`C:\Users\example`) cleanly when running across WSL/Windows boundaries.
pub fn normalize_wsl_path(raw: &str) -> String {
    let bytes = raw.as_bytes();
    if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/') {
        let drive = (bytes[0] as char).to_ascii_lowercase();
        let rest = raw[3..].replace('\\', "/");
        return format!("/mnt/{drive}/{rest}");
    }
    raw.to_string()
}

/// Returns true if an env var or JSON key likely holds a credential and must be redacted.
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

fn is_unpinned_launcher(command: &str, args: &[String]) -> bool {
    let cmd_base = Path::new(command)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(command);
    let is_launcher = matches!(cmd_base, "npx" | "bunx" | "uvx" | "pipx");
    if is_launcher {
        // Pinned if an arg carries an explicit semver or git SHA (`pkg@1.2.3`), unpinned if `@latest` or bare package.
        let pkg = args.iter().find(|a| !a.starts_with('-'));
        return match pkg {
            Some(p) => {
                p.ends_with("@latest")
                    || p.ends_with("@next")
                    || !p.rsplit_once('@').is_some_and(|(left, ver)| {
                        !left.is_empty() && ver.chars().next().is_some_and(|c| c.is_ascii_digit())
                    })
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
        let args: Vec<String> = cfg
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
            .is_some_and(|c| is_unpinned_launcher(c, &args));
        let mut redacted = Vec::new();
        if let Some(env_obj) = cfg.get("env").and_then(Value::as_object) {
            for (k, v) in env_obj {
                if let Some(s) = v.as_str()
                    && is_secret_key(k)
                    && !s.is_empty()
                    && !s.starts_with("${")
                {
                    redacted.push(format!("{k}={}", redact_value(k, s)));
                }
            }
        }
        servers.push(McpServerAudit {
            server: name.clone(),
            source: label.to_string(),
            command: cmd.map(|c| {
                if args.is_empty() {
                    c
                } else {
                    format!("{c} {}", args.join(" "))
                }
            }),
            unpinned_launcher: unpinned,
            redacted_env_keys: redacted,
        });
    }
}

pub fn diagnose(home: &Path, repo_root: &Path, include_mcp: bool) -> DoctorReport {
    let claude_dir = std::env::var("CLAUDE_CONFIG_DIR")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(|s| PathBuf::from(normalize_wsl_path(&s)))
        .unwrap_or_else(|| home.join(".claude"));
    let codex_dir = std::env::var("CODEX_HOME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(|s| PathBuf::from(normalize_wsl_path(&s)))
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

    // Dual-install detection for TBaguette across common skill/plugin paths.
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
        warnings.push(msg.clone());
        dual_installs = present_installs;
    }

    let mut mcp_servers = Vec::new();
    let mut mcp_drifts = Vec::new();

    if include_mcp {
        let mcp_files = [
            ("claude-user", home.join(".claude.json")),
            ("claude-project", repo_root.join(".mcp.json")),
            ("cursor-user", home.join(".cursor/mcp.json")),
            ("gemini-user", home.join(".gemini/settings.json")),
            ("windsurf-user", home.join(".codeium/windsurf/mcp_config.json")),
        ];
        for (label, path) in &mcp_files {
            scan_mcp_json(path, label, &mut mcp_servers, &mut blind_spots);
        }

        // Cross-harness drift check for MCP servers appearing in more than one config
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
                    "MCP server {:?} in {} stores literal secret env values: {}",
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
                let detail = format!(
                    "command differs across {}",
                    sources.join(", ")
                );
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
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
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
