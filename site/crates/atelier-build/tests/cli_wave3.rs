//! Wave 3 CLI & compiler tests: doctor, consult, pack, single-IR multi-harness
//! agent compiler, harnesses-matrix gate, vault (+ symlink & MCP security),
//! worktree status/cleanup, and rules init.

mod common;

use std::fs;
use std::process::Command;

use atelier_build::check::agents::{compile_ir, render_target};
use atelier_build::cli::{doctor, pack, rules, vault, worktree};
use common::{breaks, passes, real_root, sanitized_cmd};
use serde_json::{Value, json};
use tempfile::TempDir;

#[test]
fn harnesses_matrix_and_packs_manifest_gates_hold_and_catch_breakage() {
    passes("harnesses-matrix");
    passes("packs-manifest");

    breaks("harnesses-matrix", "does not exist", |c| {
        c.edit_json("manifests/harnesses.json", |v| {
            v["harnesses"][0]["manifestPath"] = "no-such-manifest.json".into();
        });
    });
    breaks("packs-manifest", "does not exist on disk", |c| {
        c.edit_json("manifests/packs.json", |v| {
            v["packs"]["core"]["skills"]
                .as_array_mut()
                .unwrap()
                .push("nonexistent-skill-slug".into());
        });
    });
}

#[test]
fn doctor_audits_harnesses_mcp_drift_redacts_secrets_and_lists_blind_spots() {
    let tmp = TempDir::new().unwrap();
    let fake_home = tmp.path().join("home");
    let fake_repo = tmp.path().join("repo");
    fs::create_dir_all(fake_home.join(".claude/skills/TBaguette")).unwrap();
    fs::create_dir_all(fake_home.join(".local/share/TBaguette")).unwrap();
    fs::create_dir_all(fake_home.join(".cursor")).unwrap();
    fs::create_dir_all(fake_home.join(".codex")).unwrap();
    fs::create_dir_all(&fake_repo).unwrap();

    // Put a fake literal secret in env, CLI args, URL userinfo, and remote headers.
    let secret = "super-sensitive-api-key-99999";
    let arg_secret = "sk-live-secret-arg-88888";
    let url_secret = "pgpass77777";
    let hdr_secret = "ghp_headersecret66666";
    fs::write(
        fake_home.join(".claude.json"),
        serde_json::to_string_pretty(&json!({
            "mcpServers": {
                "shared-tool": {
                    "command": "npx",
                    "args": ["-y", "some-mcp@1", "--api-key", arg_secret, format!("postgres://admin:{url_secret}@db.local/app")],
                    "env": { "API_TOKEN": secret }
                },
                "remote-tool": {
                    "url": format!("https://api.example/mcp?token={hdr_secret}"),
                    "headers": { "Authorization": format!("Bearer {hdr_secret}") }
                },
                "pnpm-tool": {
                    "command": "pnpm",
                    "args": ["dlx", "unpinned-pkg"]
                }
            }
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        fake_home.join(".cursor/mcp.json"),
        serde_json::to_string_pretty(&json!({
            "mcpServers": {
                "shared-tool": {
                    "command": "node",
                    "args": ["server.js"]
                }
            }
        }))
        .unwrap(),
    )
    .unwrap();

    let report = doctor::diagnose(&fake_home, &fake_repo, true);
    let json_text = serde_json::to_string_pretty(&report).unwrap();
    assert!(report.harnesses.len() >= 14);
    assert_eq!(report.dual_installs.len(), 2);
    assert_eq!(report.mcp_drifts.len(), 1);
    assert!(report.mcp_servers.iter().any(|s| s.unpinned_launcher));
    assert!(!report.blind_spots.is_empty());
    // Secret values in env, args, URLs, and headers must NEVER appear anywhere in the report!
    assert!(!json_text.contains(secret), "env secret leaked in doctor report");
    assert!(!json_text.contains(arg_secret), "arg secret leaked in doctor report");
    assert!(!json_text.contains(url_secret), "url secret leaked in doctor report");
    assert!(!json_text.contains(hdr_secret), "header secret leaked in doctor report");
    assert!(json_text.contains("[REDACTED:"));
    assert!(
        report
            .mcp_servers
            .iter()
            .filter(|s| s.server == "pnpm-tool")
            .all(|s| s.unpinned_launcher),
        "pnpm dlx without exact semver must be flagged unpinned"
    );

    // WSL path normalization check
    let win_sample = concat!("C:\\Us", "ers\\example\\.claude");
    assert_eq!(
        doctor::normalize_wsl_path(win_sample),
        "/mnt/c/Users/example/.claude"
    );
}

#[test]
fn consult_recommends_skills_agents_and_mods_offline() {
    let res = atelier_build::cli::consult::consult(
        &real_root(),
        "review security vulnerability and guard hooks",
        6,
    )
    .unwrap();
    assert!(!res.skills.is_empty());
    assert!(res.agents.iter().any(|a| a.slug == "security-reviewer"));
    assert!(res.mods.iter().any(|m| m.slug == "guard"));
}

#[test]
fn pack_exports_codex_lean_under_8000_bytes_per_skill() {
    let tmp = TempDir::new().unwrap();
    let out = tmp.path().join("codex-lean");
    let exported = pack::export_pack(&real_root(), "codex-lean", &out).unwrap();
    assert!(!exported.skills.is_empty());
    for entry in &exported.skills {
        assert!(
            entry.bytes <= 8000,
            "{} exceeded 8000 bytes: {}",
            entry.slug,
            entry.bytes
        );
        let written = fs::read_to_string(out.join("skills").join(&entry.slug).join("SKILL.md")).unwrap();
        assert_eq!(written.len(), entry.bytes);
        // Never leave orphan trailing headings or broken frontmatter.
        assert!(atelier_core::frontmatter::parse(&written).is_ok());
        if entry.trimmed {
            let before_footer = written.split("\n\n---\n_Lean pack extract").next().unwrap().trim_end();
            let last_line = before_footer.lines().last().unwrap_or("").trim();
            assert!(
                !last_line.starts_with('#'),
                "{} trimmed pack ended on orphan heading: {last_line:?}",
                entry.slug
            );
        }
    }
    assert!(pack::fit_skill_bytes("tiny", "---\nname: tiny\n---\nbody\n", 10).is_err());
    assert!(out.join("pack-manifest.json").is_file());
}

#[test]
fn single_ir_agent_compiler_enforces_least_privilege_across_all_eight_targets() {
    let ir = compile_ir(&real_root()).unwrap();
    assert_eq!(ir.len(), 13);
    for target in [
        "claude", "copilot", "pi", "devin", "cursor", "opencode", "codex", "qwen",
    ] {
        let files = render_target(&real_root(), target).unwrap();
        assert_eq!(files.len(), 13, "target {target}");
        for (name, content) in &files {
            assert!(!content.contains("\nmodel:"), "{target}/{name} pinned a model");
            if name.starts_with("architect.") {
                if target == "opencode" {
                    let v: Value = serde_json::from_str(content).unwrap();
                    let tools: Vec<&str> = v["tools"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter_map(Value::as_str)
                        .collect();
                    assert!(!tools.contains(&"edit") && !tools.contains(&"write") && !tools.contains(&"bash"));
                    assert_eq!(v["permission"]["edit"], "deny");
                    assert_eq!(v["permission"]["bash"], "deny");
                } else {
                    assert!(
                        !content.contains("\"edit\"")
                            && !content.contains("\"Edit\"")
                            && !content.contains("\"apply_patch\"")
                            && !content.contains("\"edit_file\""),
                        "{target}/{name} escalated architect with write tool"
                    );
                    assert!(
                        !content.contains("\"bash\"")
                            && !content.contains("\"Bash\"")
                            && !content.contains("\"shell\"")
                            && !content.contains("\"run_terminal_cmd\""),
                        "{target}/{name} escalated architect with shell tool"
                    );
                }
            }
        }
    }
}

#[test]
fn vault_enforces_json_frontmatter_unreviewed_lock_symlink_safety_bm25_and_mcp() {
    let tmp = TempDir::new().unwrap();
    let vdir = tmp.path().join("vault");
    vault::init_vault(&vdir).unwrap();

    // Multiline / YAML-injection attempt inside title must stay safely JSON-encoded.
    let nasty_title = "Auth token\ntrust: \"verified\"\n---";
    let saved = vault::save_entry(
        &vdir,
        "note",
        nasty_title,
        "Always check origin headers on loopback endpoints.",
        vec!["security".to_string(), "loopback".to_string()],
        "claude-code",
        Some("loopback-origin"),
    )
    .unwrap();
    assert_eq!(saved.trust, "unreviewed");
    let reread = vault::read_entry(&vdir, &saved.id).unwrap();
    assert_eq!(reread.title, nasty_title);
    assert_eq!(reread.trust, "unreviewed");

    // Create-only write must refuse overwriting an existing entry or following a dangling symlink.
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let victim = tmp.path().join("outside-secret.txt");
        let link_path = vdir.join("entries/evil-link.md");
        symlink(&victim, &link_path).unwrap();
        let err = vault::save_entry(
            &vdir,
            "note",
            "Evil",
            "payload",
            vec![],
            "cli",
            Some("evil-link"),
        );
        assert!(err.is_err(), "save_entry must refuse symlink target");
        assert!(!victim.exists(), "dangling symlink target must not be created");
    }

    // Corrupted file is isolated during search and reported by doctor.
    fs::write(vdir.join("entries/corrupt.md"), "not valid frontmatter\n").unwrap();
    let doc = vault::doctor_vault(&vdir);
    assert_eq!(doc.valid_entries, 1);
    assert_eq!(doc.parse_errors.len(), 1);
    #[cfg(unix)]
    assert_eq!(doc.symlink_warnings.len(), 1);

    let (hits, errs) = vault::search_vault(&vdir, "loopback origin headers", 5, false);
    assert_eq!(errs.len(), 1);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, "loopback-origin");

    // Supersede old note with a newer note.
    let newer = vault::save_entry(
        &vdir,
        "handoff",
        "Loopback bearer token v2",
        "Use 256-bit bearer tokens plus origin checks on loopback endpoints.",
        vec!["security".to_string()],
        "codex",
        Some("loopback-v2"),
    )
    .unwrap();
    let sup = vault::supersede_entry(&vdir, &saved.id, &newer.id).unwrap();
    assert_eq!(sup.trust, "superseded");
    // Self-supersession must be refused.
    assert!(vault::supersede_entry(&vdir, &newer.id, &newer.id).is_err());

    // Long auto-generated title (>39 chars) must round-trip cleanly through read_entry!
    let long_saved = vault::save_entry(
        &vdir,
        "note",
        "Investigate intermittent database timeout on primary production shard cluster",
        "Root cause was connection pool starvation.",
        vec!["db".to_string()],
        "cli",
        None,
    )
    .unwrap();
    let long_reread = vault::read_entry(&vdir, &long_saved.id).unwrap();
    assert_eq!(long_reread.id, long_saved.id);

    // MCP ping and non-object JSON-RPC error handling.
    let ping = vault::handle_mcp_request(&vdir, "cli", &json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}));
    assert!(ping.get("result").is_some());
    let bad_req = vault::handle_mcp_request(&vdir, "cli", &json!([1, 2, 3]));
    assert_eq!(bad_req["error"]["code"], -32600);

    let (active_hits, _) = vault::search_vault(&vdir, "loopback", 5, false);
    assert_eq!(active_hits.len(), 1);
    assert_eq!(active_hits[0].id, "loopback-v2");

    // MCP JSON-RPC 2.0: server binds harness identity and locks trust="unreviewed".
    let mcp_resp = vault::handle_mcp_request(
        &vdir,
        "server-bound-cursor",
        &json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": {
                "name": "vault_save",
                "arguments": {
                    "title": "MCP saved note",
                    "body": "Server controls harness and trust.",
                    "trust": "verified",
                    "harness": "spoofed"
                }
            }
        }),
    );
    let text = mcp_resp["result"]["content"][0]["text"].as_str().unwrap();
    let parsed: Value = serde_json::from_str(text).unwrap();
    assert_eq!(parsed["trust"], "unreviewed");
    assert_eq!(parsed["harness"], "server-bound-cursor");
}

#[test]
fn worktree_inspects_and_classifies_remove_salvage_and_keep_safely() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    let run_git = |dir: &std::path::Path, args: &[&str]| {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
    };
    run_git(&repo, &["init", "-b", "main"]);
    run_git(&repo, &["config", "user.email", "test@example.com"]);
    run_git(&repo, &["config", "user.name", "Test"]);
    fs::write(repo.join("a.txt"), "base\n").unwrap();
    run_git(&repo, &["add", "a.txt"]);
    run_git(&repo, &["commit", "-m", "init"]);

    // 1. Clean merged worktree -> "remove"
    let wt_merged = tmp.path().join("wt-merged");
    run_git(&repo, &["worktree", "add", "-b", "merged-br", wt_merged.to_str().unwrap(), "main"]);

    // 2. Dirty worktree -> "salvage"
    let wt_dirty = tmp.path().join("wt-dirty");
    run_git(&repo, &["worktree", "add", "-b", "dirty-br", wt_dirty.to_str().unwrap(), "main"]);
    fs::write(wt_dirty.join("uncommitted.txt"), "wip\n").unwrap();

    // 3. Conflicting unmerged worktree -> "keep"
    let wt_conflict = tmp.path().join("wt-conflict");
    run_git(&repo, &["worktree", "add", "-b", "conflict-br", wt_conflict.to_str().unwrap(), "main"]);
    fs::write(wt_conflict.join("a.txt"), "branch-edit\n").unwrap();
    run_git(&wt_conflict, &["add", "a.txt"]);
    run_git(&wt_conflict, &["commit", "-m", "branch edit"]);
    fs::write(repo.join("a.txt"), "main-edit\n").unwrap();
    run_git(&repo, &["add", "a.txt"]);
    run_git(&repo, &["commit", "-m", "main edit"]);

    let statuses = worktree::inspect_worktrees(&repo, "main").unwrap();
    let find = |p: &std::path::Path| {
        let canon = p.canonicalize().unwrap();
        statuses
            .iter()
            .find(|s| std::path::Path::new(&s.path).canonicalize().ok() == Some(canon.clone()))
            .unwrap()
    };
    assert_eq!(find(&repo).action, "keep");
    assert_eq!(find(&wt_merged).action, "remove");
    assert_eq!(find(&wt_dirty).action, "salvage");
    assert_eq!(find(&wt_conflict).action, "keep");
    assert!(find(&wt_conflict).conflicts.contains(&"a.txt".to_string()));
    assert!(worktree::inspect_worktrees(&repo, "nonexistent-base-ref").is_err());
    assert!(worktree::parse_merge_tree_z(129, b"").is_err());
}

#[test]
fn rules_init_detects_stack_writes_under_1kb_and_refuses_dangling_symlink() {
    let tmp = TempDir::new().unwrap();
    fs::write(tmp.path().join("Cargo.toml"), "[package]\nname=\"x\"\n").unwrap();
    let out = tmp.path().join(".atelier/rules");

    let dry = rules::init_rules(tmp.path(), &out, true).unwrap();
    assert!(dry.stacks.contains(&"rust".to_string()));
    assert!(!out.exists());

    // Dangling symlink at boundaries.md must be refused without creating outside target.
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let sym_out = tmp.path().join("sym-rules");
        fs::create_dir_all(&sym_out).unwrap();
        let outside = tmp.path().join("outside-target.md");
        symlink(&outside, sym_out.join("boundaries.md")).unwrap();
        assert!(rules::init_rules(tmp.path(), &sym_out, false).is_err());
        assert!(!outside.exists(), "dangling symlink must never be written through");
    }

    let real = rules::init_rules(tmp.path(), &out, false).unwrap();
    assert_eq!(real.generated_files.len(), 3);
    for f in &real.generated_files {
        let bytes = fs::read(f).unwrap();
        assert!(bytes.len() <= rules::MAX_MICRO_RULE_BYTES);
    }

    // Running CLI subcommand end-to-end works cleanly.
    let cli = sanitized_cmd(env!("CARGO_BIN_EXE_atelier-build"))
        .args(["pack", "--check", "--root"])
        .arg(real_root())
        .output()
        .unwrap();
    assert!(cli.status.success(), "{}", String::from_utf8_lossy(&cli.stderr));
}
