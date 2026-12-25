//! User-facing single-binary Rust CLI subcommands (`doctor`, `consult`,
//! `pack`, `vault`, `worktree`, `rules`).

pub mod consult;
pub mod doctor;
pub mod pack;
pub mod rules;
pub mod vault;
pub mod worktree;

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result, anyhow};

/// Returns the value of `--<flag>` when supplied, or `None`.
pub fn opt_value(args: &[String], flag: &str) -> Result<Option<String>> {
    let long = format!("--{flag}");
    let prefix = format!("--{flag}=");
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if let Some(v) = arg.strip_prefix(&prefix) {
            return Ok(Some(v.to_string()));
        }
        if arg == &long {
            let next = args
                .get(i + 1)
                .ok_or_else(|| anyhow!("{long} requires a value"))?;
            return Ok(Some(next.clone()));
        }
        i += 1;
    }
    Ok(None)
}

pub fn has_flag(args: &[String], flag: &str) -> bool {
    let long = format!("--{flag}");
    args.iter().any(|a| a == &long)
}

/// Extracts positional arguments while skipping known `--flag value` pairs.
pub fn positional_args(args: &[String], value_flags: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--" {
            out.extend(args[i + 1..].iter().cloned());
            break;
        }
        if value_flags.contains(&a.as_str()) {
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

/// Resolves `--root DIR`, falling back to git toplevel (with `GIT_*` stripped) or cwd.
pub fn resolve_root(args: &[String]) -> Result<PathBuf> {
    if let Some(dir) = opt_value(args, "root")? {
        return Ok(PathBuf::from(dir));
    }
    let mut cmd = Command::new("git");
    for key in STRIPPED_GIT_ENV {
        cmd.env_remove(key);
    }
    let out = cmd.args(["rev-parse", "--show-toplevel"]).output();
    if let Ok(o) = out
        && o.status.success()
    {
        let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
        if !s.is_empty() {
            return Ok(PathBuf::from(s));
        }
    }
    std::env::current_dir().context("reading current directory")
}

/// Environment variables stripped before invoking git subprocesses so parent
/// worktree/index state cannot hijack target repository inspection.
pub const STRIPPED_GIT_ENV: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_PREFIX",
    "GIT_SUPER_PREFIX",
];

pub fn clean_git_cmd(repo: &std::path::Path) -> Command {
    let mut cmd = Command::new("git");
    for key in STRIPPED_GIT_ENV {
        cmd.env_remove(key);
    }
    cmd.arg("-C").arg(repo);
    cmd
}
