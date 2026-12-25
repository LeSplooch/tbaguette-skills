//! `atelier pack [--profile core|codex-lean|pi-core|devin] [--out DIR] [--check] [--root DIR]`
//!
//! Validates `manifests/packs.json` and materializes portable curated skill
//! packs, trimming oversized SKILL.md bodies cleanly at Markdown section/block
//! boundaries to satisfy strict harness limits (such as Codex's 8,000-byte
//! per-skill prompt ceiling) without leaving broken frontmatter, open fences,
//! orphan headings, or header-only tables.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::{has_flag, opt_value, resolve_root};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackSpec {
    pub description: String,
    pub max_skill_bytes: usize,
    #[serde(default)]
    pub max_total_description_bytes: Option<usize>,
    pub skills: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PacksManifest {
    pub schema_version: u32,
    pub packs: BTreeMap<String, PackSpec>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportedSkillEntry {
    pub slug: String,
    pub bytes: usize,
    pub trimmed: bool,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportedPackManifest {
    pub profile: String,
    pub description: String,
    pub max_skill_bytes: usize,
    pub skills: Vec<ExportedSkillEntry>,
}

pub fn load_packs(root: &Path) -> Result<PacksManifest> {
    let path = root.join("manifests/packs.json");
    let text = std::fs::read_to_string(&path)
        .with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}

fn description_len(skill_md: &str) -> usize {
    let Ok((fm, _)) = atelier_core::frontmatter::parse(skill_md) else {
        return 0;
    };
    fm.get("description").map_or(0, String::len)
}

fn validate_safe_slug(slug: &str) -> Result<()> {
    if slug.is_empty()
        || slug == "."
        || slug == ".."
        || slug.contains('/')
        || slug.contains('\\')
        || !slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        bail!("unsafe skill slug {slug:?}");
    }
    Ok(())
}

/// Drops trailing orphan Markdown headings (`# ...`) and header-only tables
/// (a header + separator row with zero body rows) left at the end of a trimmed slice.
fn strip_trailing_orphans(mut s: String) -> String {
    loop {
        let trimmed = s.trim_end();
        if trimmed.len() != s.len() {
            s.truncate(trimmed.len());
        }
        let lines: Vec<&str> = s.lines().collect();
        if lines.is_empty() {
            break;
        }
        let last = lines[lines.len() - 1].trim();
        // Drop orphan heading at very end.
        if last.starts_with('#') {
            let cut = s.rfind('\n').unwrap_or(0);
            s.truncate(cut);
            continue;
        }
        // Drop header-only Markdown table (`| a | b |\n|---|---|`).
        if lines.len() >= 2
            && last.starts_with('|')
            && last.contains("---")
            && lines[lines.len() - 2].trim().starts_with('|')
        {
            let before_last = s.rfind('\n').unwrap_or(0);
            let before_hdr = s[..before_last].rfind('\n').unwrap_or(0);
            s.truncate(before_hdr);
            continue;
        }
        break;
    }
    s.trim_end().to_string()
}

/// Trims a SKILL.md cleanly on section (`## `) or blank-line block boundaries outside
/// code fences, tables, and `<EXTREMELY-IMPORTANT>` callouts while keeping YAML
/// frontmatter intact and fitting strictly within `max_bytes`.
pub fn fit_skill_bytes(slug: &str, text: &str, max_bytes: usize) -> Result<(String, bool)> {
    if text.len() <= max_bytes {
        return Ok((text.to_string(), false));
    }
    let footer = format!(
        "\n\n---\n_Lean pack extract for `{slug}` (trimmed to fit {max_bytes}-byte harness limit; full reference lives in the complete Atelier repository)._\n"
    );
    if max_bytes <= footer.len() {
        bail!(
            "max_bytes ({max_bytes}) is too small to fit lean footer ({} bytes) for {slug}",
            footer.len()
        );
    }
    let budget = max_bytes - footer.len();

    // Locate end of YAML frontmatter; never slice inside frontmatter.
    let fm_end = if let Some(rest) = text.strip_prefix("---\n") {
        rest.find("\n---\n")
            .map(|i| 4 + i + 5)
            .ok_or_else(|| anyhow!("unterminated YAML frontmatter in {slug}"))?
    } else {
        0
    };
    if fm_end > budget {
        bail!(
            "YAML frontmatter of {slug} ({fm_end} bytes) exceeds available budget ({budget} bytes)"
        );
    }

    // Walk line-by-line tracking fences, callouts, and table blocks to collect safe cut offsets.
    let mut safe_section_cuts = Vec::new();
    let mut safe_block_cuts = Vec::new();
    let mut in_fence: Option<char> = None;
    let mut in_callout = false;
    let mut offset = fm_end;
    let body = &text[fm_end..];
    let mut prev_was_table = false;

    for raw_line in body.split_inclusive('\n') {
        let line_start = offset;
        offset += raw_line.len();
        let trimmed = raw_line.trim();

        if let Some(fch) = in_fence {
            if (fch == '`' && trimmed.starts_with("```"))
                || (fch == '~' && trimmed.starts_with("~~~"))
            {
                in_fence = None;
            }
            prev_was_table = false;
            continue;
        }
        if trimmed.starts_with("```") {
            in_fence = Some('`');
            prev_was_table = false;
            continue;
        }
        if trimmed.starts_with("~~~") {
            in_fence = Some('~');
            prev_was_table = false;
            continue;
        }
        if trimmed.starts_with("<EXTREMELY-IMPORTANT") {
            in_callout = true;
        } else if trimmed.contains("</EXTREMELY-IMPORTANT>") {
            in_callout = false;
        }

        if in_callout {
            prev_was_table = false;
            continue;
        }

        if line_start > fm_end && line_start <= budget && trimmed.starts_with("## ") {
            safe_section_cuts.push(line_start);
        }
        let is_table_row = trimmed.starts_with('|');
        if trimmed.is_empty() && offset <= budget {
            safe_block_cuts.push(line_start);
        } else if prev_was_table && !is_table_row && line_start <= budget {
            safe_block_cuts.push(line_start);
        }
        prev_was_table = is_table_row;
    }

    // Prefer the largest safe block cut (which preserves complete paragraphs, tables, and
    // code blocks without breaking mid-sentence); fall back to section cut, then frontmatter end.
    let chosen_cut = safe_block_cuts
        .iter()
        .chain(safe_section_cuts.iter())
        .copied()
        .filter(|&c| c > fm_end && c <= budget)
        .max()
        .unwrap_or(fm_end);

    let mut trimmed = strip_trailing_orphans(text[..chosen_cut].to_string());
    if trimmed.len() < fm_end {
        trimmed = text[..fm_end].trim_end().to_string();
    }
    trimmed.push_str(&footer);
    if trimmed.len() > max_bytes {
        bail!(
            "trimmed {slug} still exceeds {max_bytes} bytes ({})",
            trimmed.len()
        );
    }
    Ok((trimmed, true))
}

/// Validates `manifests/packs.json` against the skills on disk.
pub fn check_packs(root: &Path) -> Result<Vec<String>> {
    let manifest = load_packs(root)?;
    let mut problems = Vec::new();
    if manifest.schema_version != 1 {
        problems.push(format!(
            "manifests/packs.json: unsupported schemaVersion {}",
            manifest.schema_version
        ));
    }
    if manifest.packs.is_empty() {
        problems.push("manifests/packs.json: defines zero packs".to_string());
    }
    let mut on_disk = BTreeSet::new();
    let skills_dir = root.join("skills");
    for entry in std::fs::read_dir(&skills_dir)?.filter_map(Result::ok) {
        if entry.path().join("SKILL.md").is_file() {
            on_disk.insert(entry.file_name().to_string_lossy().into_owned());
        }
    }

    for (name, spec) in &manifest.packs {
        if spec.skills.is_empty() {
            problems.push(format!("pack {name:?}: empty skill list"));
            continue;
        }
        let mut seen = BTreeSet::new();
        let mut total_desc = 0usize;
        for slug in &spec.skills {
            if let Err(e) = validate_safe_slug(slug) {
                problems.push(format!("pack {name:?}: {e:#}"));
                continue;
            }
            if !seen.insert(slug.as_str()) {
                problems.push(format!("pack {name:?}: duplicate skill {slug:?}"));
            }
            if !on_disk.contains(slug) {
                problems.push(format!("pack {name:?}: skill {slug:?} does not exist on disk"));
                continue;
            }
            let text = std::fs::read_to_string(skills_dir.join(slug).join("SKILL.md"))?;
            total_desc += description_len(&text);
            match fit_skill_bytes(slug, &text, spec.max_skill_bytes) {
                Ok((fitted, _)) => {
                    if fitted.len() > spec.max_skill_bytes {
                        problems.push(format!(
                            "pack {name:?}: {slug} could not fit within {} bytes (got {})",
                            spec.max_skill_bytes,
                            fitted.len()
                        ));
                    }
                    if atelier_core::frontmatter::parse(&fitted).is_err() {
                        problems.push(format!(
                            "pack {name:?}: trimmed {slug} lost valid YAML frontmatter"
                        ));
                    }
                }
                Err(e) => problems.push(format!("pack {name:?}: {e:#}")),
            }
        }
        if let Some(cap) = spec.max_total_description_bytes
            && total_desc > cap
        {
            problems.push(format!(
                "pack {name:?}: total description bytes {total_desc} exceed cap {cap}"
            ));
        }
    }

    let all_packed: BTreeSet<&str> = manifest
        .packs
        .values()
        .flat_map(|p| p.skills.iter().map(String::as_str))
        .collect();
    for cat in atelier_core::model::categories() {
        if !cat.skill_slugs.iter().any(|s| all_packed.contains(s)) {
            problems.push(format!(
                "manifests/packs.json: category {:?} has zero skills in any pack",
                cat.slug
            ));
        }
    }

    Ok(problems)
}

/// Materializes one pack profile into `out_dir`.
pub fn export_pack(root: &Path, profile: &str, out_dir: &Path) -> Result<ExportedPackManifest> {
    let manifest = load_packs(root)?;
    let spec = manifest.packs.get(profile).ok_or_else(|| {
        let names: Vec<&str> = manifest.packs.keys().map(String::as_str).collect();
        anyhow!(
            "unknown pack profile {profile:?}; expected one of: {}",
            names.join(", ")
        )
    })?;

    let skills_out = out_dir.join("skills");
    std::fs::create_dir_all(&skills_out)
        .with_context(|| format!("creating {}", skills_out.display()))?;

    let mut entries = Vec::new();
    for slug in &spec.skills {
        validate_safe_slug(slug)?;
        let src = root.join("skills").join(slug).join("SKILL.md");
        let raw = std::fs::read_to_string(&src)
            .with_context(|| format!("reading {}", src.display()))?;
        let (content, trimmed) = fit_skill_bytes(slug, &raw, spec.max_skill_bytes)?;
        let dest_dir = skills_out.join(slug);
        std::fs::create_dir_all(&dest_dir)?;
        std::fs::write(dest_dir.join("SKILL.md"), &content)?;
        let digest = format!("{:x}", Sha256::digest(content.as_bytes()));
        entries.push(ExportedSkillEntry {
            slug: slug.clone(),
            bytes: content.len(),
            trimmed,
            sha256: digest,
        });
    }

    let exported = ExportedPackManifest {
        profile: profile.to_string(),
        description: spec.description.clone(),
        max_skill_bytes: spec.max_skill_bytes,
        skills: entries,
    };
    std::fs::write(
        out_dir.join("pack-manifest.json"),
        serde_json::to_string_pretty(&exported)? + "\n",
    )?;
    Ok(exported)
}

pub fn run_pack(args: Vec<String>) -> ExitCode {
    let result = (|| -> Result<ExitCode> {
        let root = resolve_root(&args)?;
        if has_flag(&args, "check") {
            let problems = check_packs(&root)?;
            if problems.is_empty() {
                println!("packs manifest valid");
                return Ok(ExitCode::SUCCESS);
            }
            for p in problems {
                println!("FAIL  {p}");
            }
            return Ok(ExitCode::from(1));
        }
        let Some(profile) = opt_value(&args, "profile")? else {
            let manifest = load_packs(&root)?;
            println!("Available pack profiles:");
            for (name, spec) in manifest.packs {
                println!(
                    "  {:<12} ({:>2} skills, <= {:>5} bytes) — {}",
                    name,
                    spec.skills.len(),
                    spec.max_skill_bytes,
                    spec.description
                );
            }
            return Ok(ExitCode::SUCCESS);
        };
        let out = opt_value(&args, "out")?
            .map(PathBuf::from)
            .ok_or_else(|| anyhow!("--profile requires --out DIR"))?;
        let exported = export_pack(&root, &profile, &out)?;
        let trimmed_count = exported.skills.iter().filter(|s| s.trimmed).count();
        println!(
            "exported pack {:?} ({} skills, {} trimmed to <= {} bytes) -> {}",
            exported.profile,
            exported.skills.len(),
            trimmed_count,
            exported.max_skill_bytes,
            out.display()
        );
        Ok(ExitCode::SUCCESS)
    })();
    result.unwrap_or_else(|e| {
        eprintln!("atelier pack: {e:#}");
        ExitCode::from(2)
    })
}
