//! `atelier worktree <status|cleanup> [--base REF] [--apply] [--json] [--root DIR]`
//!
//! Strips `GIT_*` environment variables, inspects `git worktree list --porcelain -z`,
//! predicts conflicts non-destructively via `git merge-tree --write-tree --name-only -z`,
//! and classifies every non-main worktree strictly into `remove`, `salvage`, or `keep`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Result, bail};
use serde::Serialize;

use super::{clean_git_cmd, has_flag, opt_value, resolve_root};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RawWorktree {
    pub path: String,
    pub head: String,
    pub branch: Option<String>,
    pub bare: bool,
    pub locked: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorktreeStatus {
    pub path: String,
    pub branch: Option<String>,
    pub head: String,
    pub is_main: bool,
    pub dirty: bool,
    pub merged_into_base: bool,
    pub conflicts: Vec<String>,
    /// Strict safety classification: `"keep"`, `"salvage"`, or `"remove"`.
    pub action: String,
    pub reason: String,
}

/// Parses `git worktree list --porcelain -z` safely even with spaces in paths.
pub fn parse_porcelain_z(bytes: &[u8]) -> Vec<RawWorktree> {
    let mut out = Vec::new();
    let mut cur: Option<RawWorktree> = None;
    for chunk in bytes.split(|b| *b == 0) {
        let field = String::from_utf8_lossy(chunk);
        if field.is_empty() {
            if let Some(wt) = cur.take() {
                out.push(wt);
            }
            continue;
        }
        if let Some(path) = field.strip_prefix("worktree ") {
            if let Some(wt) = cur.take() {
                out.push(wt);
            }
            cur = Some(RawWorktree {
                path: path.to_string(),
                head: String::new(),
                branch: None,
                bare: false,
                locked: false,
            });
        } else if let Some(wt) = cur.as_mut() {
            if let Some(head) = field.strip_prefix("HEAD ") {
                wt.head = head.to_string();
            } else if let Some(branch) = field.strip_prefix("branch ") {
                wt.branch = Some(
                    branch
                        .strip_prefix("refs/heads/")
                        .unwrap_or(branch)
                        .to_string(),
                );
            } else if field == "bare" {
                wt.bare = true;
            } else if field == "locked" || field.starts_with("locked ") {
                wt.locked = true;
            }
        }
    }
    if let Some(wt) = cur {
        out.push(wt);
    }
    out
}

/// Parses `git merge-tree --write-tree --name-only -z` output for conflicted paths.
pub fn parse_merge_tree_z(exit_code: i32, bytes: &[u8]) -> Vec<String> {
    if exit_code == 0 {
        return Vec::new();
    }
    let mut fields = bytes.split(|b| *b == 0);
    // First NUL-terminated token is the tree OID.
    let _oid = fields.next();
    let mut out = Vec::new();
    for field in fields {
        if field.is_empty() {
            break;
        }
        let s = String::from_utf8_lossy(field).to_string();
        if s.starts_with("CONFLICT ") || s.starts_with("Auto-merging ") {
            break;
        }
        out.push(s);
    }
    out.sort();
    out.dedup();
    out
}

/// Pure safety classifier: ONLY clean, unlocked, non-main, non-current, merged worktrees
/// get `remove`. Dirty or unmerged worktrees get `salvage`; main/current/locked/conflicting get `keep`.
pub fn classify_worktree(
    is_main: bool,
    is_current: bool,
    locked: bool,
    dirty: bool,
    merged: bool,
    conflicts: &[String],
) -> (&'static str, String) {
    if is_main {
        return ("keep", "primary worktree".to_string());
    }
    if is_current {
        return ("keep", "currently checked-out worktree".to_string());
    }
    if locked {
        return ("keep", "worktree is locked".to_string());
    }
    if !conflicts.is_empty() {
        return (
            "keep",
            format!("{} predicted merge conflict(s) against base", conflicts.len()),
        );
    }
    if dirty {
        return ("salvage", "uncommitted edits present".to_string());
    }
    if !merged {
        return ("salvage", "contains unmerged commits".to_string());
    }
    ("remove", "clean and fully merged into base".to_string())
}

pub fn inspect_worktrees(repo: &Path, base_ref: &str) -> Result<Vec<WorktreeStatus>> {
    let list_out = clean_git_cmd(repo)
        .args(["worktree", "list", "--porcelain", "-z"])
        .output()?;
    if !list_out.status.success() {
        bail!(
            "git worktree list failed: {}",
            String::from_utf8_lossy(&list_out.stderr).trim()
        );
    }
    let raw = parse_porcelain_z(&list_out.stdout);
    let current_canon = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());

    let mut statuses = Vec::new();
    for (idx, wt) in raw.iter().enumerate() {
        let wt_path = PathBuf::from(&wt.path);
        let is_main = idx == 0;
        let is_current = wt_path
            .canonicalize()
            .is_ok_and(|c| c == current_canon);
        let dirty = if wt.bare || !wt_path.exists() {
            false
        } else {
            clean_git_cmd(&wt_path)
                .args(["status", "--porcelain=v1", "-z"])
                .output()
                .map(|o| !o.stdout.is_empty())
                .unwrap_or(true)
        };
        let merged = if wt.head.is_empty() {
            false
        } else {
            clean_git_cmd(repo)
                .args(["merge-base", "--is-ancestor", &wt.head, base_ref])
                .status()
                .is_ok_and(|s| s.success())
        };
        let conflicts = if is_main || merged || wt.head.is_empty() {
            Vec::new()
        } else {
            clean_git_cmd(repo)
                .args([
                    "merge-tree",
                    "--write-tree",
                    "--name-only",
                    "-z",
                    base_ref,
                    &wt.head,
                ])
                .output()
                .map(|o| parse_merge_tree_z(o.status.code().unwrap_or(1), &o.stdout))
                .unwrap_or_default()
        };
        let (action, reason) =
            classify_worktree(is_main, is_current, wt.locked, dirty, merged, &conflicts);
        statuses.push(WorktreeStatus {
            path: wt.path.clone(),
            branch: wt.branch.clone(),
            head: wt.head.clone(),
            is_main,
            dirty,
            merged_into_base: merged,
            conflicts,
            action: action.to_string(),
            reason,
        });
    }
    Ok(statuses)
}

pub fn run_worktree(args: Vec<String>) -> ExitCode {
    let result = (|| -> Result<ExitCode> {
        let sub = args.first().map(String::as_str).unwrap_or("status");
        let rest = if args.is_empty() { &[][..] } else { &args[1..] };
        let root = resolve_root(rest)?;
        let base_ref = opt_value(rest, "base")?.unwrap_or_else(|| "HEAD".to_string());
        let as_json = has_flag(rest, "json");
        let apply = has_flag(rest, "apply");

        match sub {
            "status" | "cleanup" => {
                let items = inspect_worktrees(&root, &base_ref)?;
                if sub == "cleanup" && apply {
                    let mut removed = Vec::new();
                    for item in &items {
                        if item.action != "remove" {
                            continue;
                        }
                        let out = clean_git_cmd(&root)
                            .args(["worktree", "remove", &item.path])
                            .output()?;
                        if out.status.success() {
                            removed.push(item.path.clone());
                        } else {
                            eprintln!(
                                "skipped {}: {}",
                                item.path,
                                String::from_utf8_lossy(&out.stderr).trim()
                            );
                        }
                    }
                    if as_json {
                        println!("{}", serde_json::to_string_pretty(&removed)?);
                    } else {
                        println!("removed {} merged clean worktree(s).", removed.len());
                    }
                    return Ok(ExitCode::SUCCESS);
                }
                if as_json {
                    println!("{}", serde_json::to_string_pretty(&items)?);
                    return Ok(ExitCode::SUCCESS);
                }
                for item in &items {
                    println!(
                        "[{:<7}] {} ({}) — {}",
                        item.action,
                        item.path,
                        item.branch.as_deref().unwrap_or("detached"),
                        item.reason
                    );
                }
                if sub == "cleanup" {
                    let removable = items.iter().filter(|i| i.action == "remove").count();
                    println!("\ndry-run: {removable} worktree(s) eligible for removal. Pass --apply to remove only `remove`-classified worktrees.");
                }
            }
            other => bail!("usage: atelier worktree <status|cleanup> [--base REF] [--apply] [--json] [--root DIR] (got {other:?})"),
        }
        Ok(ExitCode::SUCCESS)
    })();
    result.unwrap_or_else(|e| {
        eprintln!("atelier worktree: {e:#}");
        ExitCode::from(2)
    })
}
