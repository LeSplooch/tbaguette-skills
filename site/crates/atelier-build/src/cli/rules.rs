//! `atelier rules init [--dry-run] [--out DIR] [--root DIR]`
//!
//! Detects the project's stack, recommends real compiler/linter/formatter
//! gates first (instead of prose), and emits opt-in <=1 KB micro-invariant
//! rule files without touching existing root agent configs or following symlinks.

use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Result, bail};
use serde::Serialize;

use super::{has_flag, opt_value, resolve_root};

pub const MAX_MICRO_RULE_BYTES: usize = 1024;

#[derive(Debug, Clone, Serialize)]
pub struct StackDetection {
    pub stacks: Vec<String>,
    pub tool_first_recommendations: Vec<String>,
    pub generated_files: Vec<String>,
}

pub fn detect_stacks(root: &Path) -> (Vec<String>, Vec<String>) {
    let mut stacks = Vec::new();
    let mut recs = Vec::new();
    if root.join("Cargo.toml").is_file() {
        stacks.push("rust".to_string());
        recs.push("Rust: enforce `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` in CI instead of style rules in prose.".to_string());
    }
    if root.join("tsconfig.json").is_file() || root.join("package.json").is_file() {
        stacks.push("typescript-js".to_string());
        recs.push("TypeScript/JS: enforce `tsc --noEmit` and Biome/ESLint in CI rather than repeating formatting or lint rules in prompts.".to_string());
    }
    if root.join("pyproject.toml").is_file() || root.join("ruff.toml").is_file() {
        stacks.push("python".to_string());
        recs.push("Python: enforce `ruff check`, `ruff format --check`, and `pyright`/`mypy` mechanically.".to_string());
    }
    if root.join("go.mod").is_file() {
        stacks.push("go".to_string());
        recs.push("Go: enforce `gofmt`, `go vet ./...`, and `golangci-lint` in CI.".to_string());
    }
    if stacks.is_empty() {
        stacks.push("generic".to_string());
        recs.push("Configure a fast pre-commit / CI check command first; keep prompt rules strictly for invariants tools cannot check.".to_string());
    }
    (stacks, recs)
}

fn micro_rule_templates() -> [(&'static str, &'static str); 3] {
    [
        (
            "boundaries.md",
            "# Boundary Invariants\n\n\
             - Parse untrusted input into typed domain values at the boundary; never pass raw strings past validation.\n\
             - Keep business rules authoritative on the server or core module; UI/clients render and sign only.\n\
             - Avoid widening public contracts without updating schema tests in the same commit.\n",
        ),
        (
            "testing.md",
            "# Verification Invariants\n\n\
             - Write or reproduce a failing test before fixing a bug; confirm it fails for the right reason first.\n\
             - Never delete, skip, or loosen an existing test assertion to turn a failing suite green.\n\
             - Run the workspace or dependent module tests whenever editing a shared type, parser, or schema.\n",
        ),
        (
            "security.md",
            "# Security Invariants\n\n\
             - Never commit credentials, tokens, or personal home paths; fail closed when an auth or policy check errors.\n\
             - Canonicalize user-supplied paths and verify containment before reading or writing.\n\
             - Strip inherited environment secrets when spawning external tools or subprocesses.\n",
        ),
    ]
}

fn ensure_not_symlink(path: &Path) -> Result<()> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => {
            bail!("refusing symlinked path {}", path.display())
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

pub fn init_rules(root: &Path, out_dir: &Path, dry_run: bool) -> Result<StackDetection> {
    let (stacks, recs) = detect_stacks(root);
    let templates = micro_rule_templates();
    let mut generated = Vec::new();
    ensure_not_symlink(out_dir)?;
    if !dry_run {
        std::fs::create_dir_all(out_dir)?;
    }
    for (name, body) in templates {
        if body.len() > MAX_MICRO_RULE_BYTES {
            bail!("micro-rule {name} exceeds {MAX_MICRO_RULE_BYTES} bytes");
        }
        let target = out_dir.join(name);
        // Check symlink_metadata directly so even dangling symlinks are detected and refused.
        match std::fs::symlink_metadata(&target) {
            Ok(meta) if meta.file_type().is_symlink() => {
                bail!("refusing symlink rule target {}", target.display());
            }
            Ok(_) => continue,
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        if !dry_run {
            match OpenOptions::new().write(true).create_new(true).open(&target) {
                Ok(mut f) => {
                    f.write_all(body.as_bytes())?;
                    f.sync_all()?;
                }
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        }
        generated.push(target.display().to_string());
    }
    Ok(StackDetection {
        stacks,
        tool_first_recommendations: recs,
        generated_files: generated,
    })
}

pub fn run_rules(args: Vec<String>) -> ExitCode {
    let result = (|| -> Result<ExitCode> {
        let sub = args.first().map(String::as_str).unwrap_or("");
        if sub != "init" {
            bail!("usage: atelier rules init [--dry-run] [--out DIR] [--root DIR]");
        }
        let rest = &args[1..];
        let root = resolve_root(rest)?;
        let dry_run = has_flag(rest, "dry-run");
        let out_dir = opt_value(rest, "out")?
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join(".atelier/rules"));
        let report = init_rules(&root, &out_dir, dry_run)?;
        println!("Detected stacks: {}", report.stacks.join(", "));
        println!("\nTool-first checks (prefer these over prose rules):");
        for r in &report.tool_first_recommendations {
            println!("  - {r}");
        }
        println!(
            "\nMicro-invariant rules ({} <= {} bytes each):",
            if dry_run { "dry-run, would create" } else { "created" },
            MAX_MICRO_RULE_BYTES
        );
        for f in &report.generated_files {
            println!("  - {f}");
        }
        Ok(ExitCode::SUCCESS)
    })();
    result.unwrap_or_else(|e| {
        eprintln!("atelier rules: {e:#}");
        ExitCode::from(2)
    })
}
