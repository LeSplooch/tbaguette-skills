//! `atelier consult "<query>" [--limit N] [--json] [--root DIR]`
//!
//! Fast (<5 ms) offline recommender across skills, specialist agents, and mods.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;

use anyhow::{Result, bail};
use atelier_core::router::Table;
use serde::Serialize;

use super::{has_flag, opt_value, resolve_root};
use crate::repo;

#[derive(Debug, Clone, Serialize)]
pub struct Recommendation {
    pub kind: &'static str, // "skill" | "agent" | "mod"
    pub slug: String,
    pub score: u32,
    pub summary: String,
    pub invoke: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConsultResult {
    pub query: String,
    pub skills: Vec<Recommendation>,
    pub agents: Vec<Recommendation>,
    pub mods: Vec<Recommendation>,
}

fn tokenize(text: &str) -> BTreeSet<String> {
    text.to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| w.len() >= 2)
        .map(String::from)
        .collect()
}

fn score_text(query_tokens: &BTreeSet<String>, slug: &str, text: &str) -> u32 {
    let slug_tokens = tokenize(&slug.replace('-', " "));
    let body_tokens = tokenize(text);
    let mut score = 0u32;
    for q in query_tokens {
        if slug_tokens.contains(q) {
            score += 6;
        } else if slug_tokens.iter().any(|t| t.starts_with(q) || q.starts_with(t)) && q.len() >= 4 {
            score += 3;
        }
        if body_tokens.contains(q) {
            score += 2;
        }
    }
    score
}

pub fn consult(root: &Path, query: &str, limit: usize) -> Result<ConsultResult> {
    let q_tokens = tokenize(query);
    let mut skills_out: Vec<Recommendation> = Vec::new();

    // 1. Router exact/symptom matches get a strong boost, then lexical overlap over all skills.
    let mut router_hits: BTreeSet<String> = BTreeSet::new();
    let routes_tsv = std::fs::read_to_string(root.join("hooks/skill-routes.tsv")).unwrap_or_default();
    let index_tsv = std::fs::read_to_string(root.join("hooks/skill-index.tsv")).unwrap_or_default();
    if let Ok(table) = Table::from_hook_files(&routes_tsv, &index_tsv) {
        for hit in table.route(query).names() {
            router_hits.insert(hit.to_string());
        }
    }

    let skills = repo::load_skills(root)?;
    for (_slug, s) in skills {
        let mut score = score_text(&q_tokens, &s.slug, &s.description);
        if router_hits.contains(&s.slug) {
            score += 20;
        }
        if score > 0 {
            skills_out.push(Recommendation {
                kind: "skill",
                invoke: format!("tbaguette-atelier:{}", s.slug),
                slug: s.slug,
                score,
                summary: s.description.chars().take(160).collect(),
            });
        }
    }
    skills_out.sort_by(|a, b| b.score.cmp(&a.score).then(a.slug.cmp(&b.slug)));
    skills_out.truncate(limit);

    // 2. Specialist agents from scripts/copilot_agents/*.md
    let mut agents_out: Vec<Recommendation> = Vec::new();
    let agents_dir = root.join("scripts/copilot_agents");
    if agents_dir.is_dir() {
        for entry in std::fs::read_dir(&agents_dir)?.filter_map(Result::ok) {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let slug = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_string();
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let desc = text
                .lines()
                .find_map(|l| l.strip_prefix("description:").map(|d| d.trim().to_string()))
                .unwrap_or_default();
            let score = score_text(&q_tokens, &slug, &desc);
            if score > 0 {
                agents_out.push(Recommendation {
                    kind: "agent",
                    invoke: format!("agents/{slug}.md"),
                    slug,
                    score,
                    summary: desc.chars().take(160).collect(),
                });
            }
        }
    }
    agents_out.sort_by(|a, b| b.score.cmp(&a.score).then(a.slug.cmp(&b.slug)));
    agents_out.truncate(limit.min(5));

    // 3. Mods from mods/*/.claude-plugin/plugin.json
    let mut mods_out: Vec<Recommendation> = Vec::new();
    let mods_dir = root.join("mods");
    if mods_dir.is_dir() {
        for entry in std::fs::read_dir(&mods_dir)?.filter_map(Result::ok) {
            let manifest_path = entry.path().join(".claude-plugin/plugin.json");
            if !manifest_path.is_file() {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&manifest_path) else {
                continue;
            };
            let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
                continue;
            };
            let slug = v["name"].as_str().unwrap_or_default().to_string();
            let desc = v["description"].as_str().unwrap_or_default().to_string();
            let score = score_text(&q_tokens, &slug, &desc);
            if score > 0 {
                mods_out.push(Recommendation {
                    kind: "mod",
                    invoke: format!("/plugin install {slug} --marketplace LeSplooch/tbaguette-skills"),
                    slug,
                    score,
                    summary: desc.chars().take(160).collect(),
                });
            }
        }
    }
    mods_out.sort_by(|a, b| b.score.cmp(&a.score).then(a.slug.cmp(&b.slug)));
    mods_out.truncate(limit.min(4));

    Ok(ConsultResult {
        query: query.to_string(),
        skills: skills_out,
        agents: agents_out,
        mods: mods_out,
    })
}

pub fn run_consult(args: Vec<String>) -> ExitCode {
    let result = (|| -> Result<ExitCode> {
        let root = resolve_root(&args)?;
        let as_json = has_flag(&args, "json");
        let limit = opt_value(&args, "limit")?
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(6)
            .clamp(1, 25);

        // Positional query tokens (ignoring known options and their values)
        let mut query_parts = Vec::new();
        let mut i = 0;
        while i < args.len() {
            let a = &args[i];
            if a == "--json" {
                i += 1;
            } else if a == "--root" || a == "--limit" {
                i += 2;
            } else if a.starts_with("--root=") || a.starts_with("--limit=") {
                i += 1;
            } else {
                query_parts.push(a.as_str());
                i += 1;
            }
        }
        let query = query_parts.join(" ");
        if query.trim().is_empty() {
            bail!("usage: atelier consult \"<query>\" [--limit N] [--json] [--root DIR]");
        }

        let res = consult(&root, &query, limit)?;
        if as_json {
            println!("{}", serde_json::to_string_pretty(&res)?);
            return Ok(ExitCode::SUCCESS);
        }
        println!("Recommendations for: {:?}\n", res.query);
        if !res.skills.is_empty() {
            println!("Skills:");
            for r in &res.skills {
                println!("  - {:<36} [score {:>2}] {}", r.slug, r.score, r.summary);
            }
        }
        if !res.agents.is_empty() {
            println!("\nSpecialist agents:");
            for r in &res.agents {
                println!("  - {:<24} [score {:>2}] {}", r.slug, r.score, r.summary);
            }
        }
        if !res.mods.is_empty() {
            println!("\nRuntime mods:");
            for r in &res.mods {
                println!("  - {:<12} [score {:>2}] {}", r.slug, r.score, r.summary);
            }
        }
        if res.skills.is_empty() && res.agents.is_empty() && res.mods.is_empty() {
            println!("No direct matches. Try describing the symptom or workflow.");
        }
        Ok(ExitCode::SUCCESS)
    })();
    result.unwrap_or_else(|e| {
        eprintln!("atelier consult: {e:#}");
        ExitCode::from(2)
    })
}
