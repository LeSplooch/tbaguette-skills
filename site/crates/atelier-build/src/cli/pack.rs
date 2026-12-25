//! `atelier pack [--profile core|codex-lean|pi-core|devin] [--out DIR] [--check] [--root DIR]`
//!
//! Validates `manifests/packs.json` and materializes portable curated skill
//! packs, trimming oversized SKILL.md bodies cleanly to satisfy strict
//! harness limits (such as Codex's 8,000-byte per-skill prompt ceiling).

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

/// Trims a SKILL.md cleanly on a section/line boundary so the full file fits
/// strictly within `max_bytes` while preserving frontmatter intact.
pub fn fit_skill_bytes(slug: &str, text: &str, max_bytes: usize) -> (String, bool) {
    if text.len() <= max_bytes {
        return (text.to_string(), false);
    }
    let footer = format!(
        "\n\n---\n_Lean pack extract for `{slug}` (trimmed to fit {max_bytes}-byte harness limit; full reference lives in the complete Atelier repository)._\n"
    );
    let budget = max_bytes.saturating_sub(footer.len());
    // Cut at the last newline within UTF-8 char boundary <= budget.
    let mut end = budget.min(text.len());
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    let slice = &text[..end];
    let cut = slice.rfind('\n').unwrap_or(end);
    let mut trimmed = text[..cut].trim_end().to_string();
    trimmed.push_str(&footer);
    debug_assert!(trimmed.len() <= max_bytes);
    (trimmed, true)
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
            if !seen.insert(slug.as_str()) {
                problems.push(format!("pack {name:?}: duplicate skill {slug:?}"));
            }
            if !on_disk.contains(slug) {
                problems.push(format!("pack {name:?}: skill {slug:?} does not exist on disk"));
                continue;
            }
            let text = std::fs::read_to_string(skills_dir.join(slug).join("SKILL.md"))?;
            total_desc += description_len(&text);
            let (fitted, _) = fit_skill_bytes(slug, &text, spec.max_skill_bytes);
            if fitted.len() > spec.max_skill_bytes {
                problems.push(format!(
                    "pack {name:?}: {slug} could not fit within {} bytes (got {})",
                    spec.max_skill_bytes,
                    fitted.len()
                ));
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

    // Ensure every declared category in atelier-core has at least one skill represented across the packs.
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
    let spec = manifest
        .packs
        .get(profile)
        .ok_or_else(|| {
            let names: Vec<&str> = manifest.packs.keys().map(String::as_str).collect();
            anyhow!("unknown pack profile {profile:?}; expected one of: {}", names.join(", "))
        })?;

    let skills_out = out_dir.join("skills");
    std::fs::create_dir_all(&skills_out)
        .with_context(|| format!("creating {}", skills_out.display()))?;

    let mut entries = Vec::new();
    for slug in &spec.skills {
        let src = root.join("skills").join(slug).join("SKILL.md");
        let raw = std::fs::read_to_string(&src)
            .with_context(|| format!("reading {}", src.display()))?;
        let (content, trimmed) = fit_skill_bytes(slug, &raw, spec.max_skill_bytes);
        if content.len() > spec.max_skill_bytes {
            bail!(
                "pack {profile:?}: {slug} exceeded maxSkillBytes {} ({})",
                spec.max_skill_bytes,
                content.len()
            );
        }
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
