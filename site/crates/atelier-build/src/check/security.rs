//! Security, hygiene, and host-portability gates for the repository.
//!
//! Six compiled gates run inside `site/atelier check` alongside the manifest,
//! frontmatter, catalog, reference, agent, and plugin-directory limit gates —
//! single source of truth across local runs, git hooks, and CI:
//!
//! - `security-unicode-safety`: Trojan Source bidi controls, Unicode Tag
//!   smuggling (`U+E0000..=U+E007F`), zero-width/invisible fillers, BOM, and
//!   variation selectors across every tracked non-binary text file.
//! - `security-no-personal-paths`: leaked local user home paths (`/Users/<x>`,
//!   `/home/<x>`, `C:\Users\<x>`, JSON-escaped `C:\\Users\\<x>`) outside an
//!   explicit placeholder allowlist.
//! - `security-host-portable-skills`: Claude-only substitution tokens
//!   (`$CLAUDE_*`, `${CLAUDE_*}`, `$ARGUMENTS`, `${ARGUMENTS}`) inside shared skills.
//! - `security-prose-hygiene`: secret-in-argv `curl` flags, pipe-to-shell
//!   installers in fenced code blocks, and hidden HTML-comment directives.
//! - `security-hooks-strict-keys`: duplicate JSON object keys and unknown keys
//!   outside each harness's documented hook schema (including `mods/*/hooks/hooks.json`).
//! - `security-workflow-hygiene`: GitHub Actions supply-chain rules (40-hex
//!   SHA pinning, `docker://...@sha256:`, per-checkout `persist-credentials: false`,
//!   no untrusted PR checkout under privileged triggers, `--ignore-scripts` on JS installs).

use std::collections::BTreeSet;
use std::sync::LazyLock;

use anyhow::{Context, Result};
use regex::Regex;
use serde_json::Value;

use super::Repo;

/// Allowed placeholder usernames in illustrative paths across docs and tests.
const PLACEHOLDER_USERS: &[&str] = &[
    "agent", "alice", "app", "bar", "bob", "ci", "dev", "example", "foo", "me", "name", "node",
    "runner", "test", "ubuntu", "user", "username", "vscode", "x", "you", "yourname",
];

fn is_binary_extension(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    [
        ".woff2", ".woff", ".ttf", ".otf", ".wasm", ".png", ".jpg", ".jpeg", ".gif", ".webp",
        ".ico", ".zip", ".gz", ".tar", ".pdf", ".mp3", ".mp4", ".mov",
    ]
    .iter()
    .any(|ext| lower.ends_with(ext))
}

fn is_dangerous_codepoint(cp: u32) -> Option<&'static str> {
    match cp {
        0x202A..=0x202E | 0x2066..=0x2069 | 0x061C | 0x200E | 0x200F => Some("bidi control"),
        0xE0000..=0xE007F => Some("Unicode tag smuggling char"),
        0x200B..=0x200D | 0x2060..=0x2064 | 0x206A..=0x206F | 0x00AD | 0x034F => {
            Some("zero-width/invisible char")
        }
        0x2028 | 0x2029 => Some("Unicode line/paragraph separator"),
        0xFEFF => Some("BOM/zero-width no-break space"),
        0x180E | 0x115F..=0x1160 | 0x3164 | 0xFFA0 | 0x2800 => Some("invisible filler char"),
        0xFE00..=0xFE0F | 0xE0100..=0xE01EF => Some("variation selector"),
        _ => None,
    }
}

/// Gate: no Trojan Source bidi controls, Unicode Tag smuggling, or zero-width
/// characters in any tracked non-binary file.
pub fn unicode_safety(repo: &Repo) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    for path in repo.regular_files()? {
        if is_binary_extension(path) {
            continue;
        }
        let full = repo.path(path);
        let bytes = std::fs::read(&full).with_context(|| format!("reading {path}"))?;
        if bytes.iter().any(|b| *b == 0) {
            problems.push(format!("{path}: unexpected NUL byte in non-binary text file"));
            continue;
        }
        let Ok(text) = std::str::from_utf8(&bytes) else {
            problems.push(format!("{path}: non-UTF-8 bytes in non-binary text file"));
            continue;
        };
        for (idx, ch) in text.char_indices() {
            let cp = ch as u32;
            if let Some(kind) = is_dangerous_codepoint(cp) {
                let line = text[..idx].bytes().filter(|b| *b == b'\n').count() + 1;
                problems.push(format!("{path}:{line}: {kind} (U+{cp:04X})"));
                break;
            }
        }
    }
    Ok(problems)
}

static PERSONAL_PATH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:/Users/|/home/|(?i:[A-Z]:\\\\?Users\\\\?))([A-Za-z0-9_.-]+)")
        .expect("static regex")
});

/// Gate: no personal home-directory paths in tracked text files (including JSON-escaped Windows paths).
pub fn no_personal_paths(repo: &Repo) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    for path in repo.regular_files()? {
        if is_binary_extension(path) {
            continue;
        }
        let full = repo.path(path);
        let bytes = std::fs::read(&full).with_context(|| format!("reading {path}"))?;
        if bytes.iter().take(8192).any(|b| *b == 0) {
            continue;
        }
        let Ok(text) = std::str::from_utf8(&bytes) else {
            continue;
        };
        for m in PERSONAL_PATH_RE.captures_iter(text) {
            let user = m[1].to_ascii_lowercase();
            if PLACEHOLDER_USERS.contains(&user.as_str()) {
                continue;
            }
            let whole = m.get(0).expect("group 0");
            let line = text[..whole.start()]
                .bytes()
                .filter(|b| *b == b'\n')
                .count()
                + 1;
            problems.push(format!(
                "{path}:{line}: personal path '{}' leaked",
                whole.as_str()
            ));
            break;
        }
    }
    Ok(problems)
}

static HARNESS_LOCKED_VAR_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\$\{CLAUDE_[A-Z0-9_]+\}|\$CLAUDE_[A-Z0-9_]+\b|\$\{ARGUMENTS\}|\$ARGUMENTS\b")
        .expect("static regex")
});

/// Gate: shared skills under `skills/` never embed Claude-only substitution
/// variables (`$CLAUDE_*`, `${CLAUDE_*}`, `$ARGUMENTS`, `${ARGUMENTS}`).
pub fn host_portable_skills(repo: &Repo) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    for path in repo.regular_files()? {
        if !path.starts_with("skills/") || !path.ends_with(".md") {
            continue;
        }
        let text = repo.read(path)?;
        if let Some(m) = HARNESS_LOCKED_VAR_RE.find(&text) {
            let line = text[..m.start()].bytes().filter(|b| *b == b'\n').count() + 1;
            problems.push(format!(
                "{path}:{line}: harness-locked variable {:?} inside a shared skill",
                m.as_str()
            ));
        }
    }
    Ok(problems)
}

static CURL_SECRET_ARGV_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)\bcurl\b[^\n]*(?:\s-u\s|\s--user(?:=|\s)|\s--oauth2-bearer(?:=|\s)|\s(?:-H|--header)\s+["']?authorization:)"#,
    )
    .expect("static regex")
});
static PIPE_TO_SHELL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:\b(?:curl|wget)\b[^\n|]*\|\s*(?:sudo\s+)?(?:env\s+)?(?:/usr/bin/|/bin/)?(?:ba|z|da|k)?sh\b|\b(?:ba|z|da|k)?sh\s+<\(\s*(?:curl|wget)\b)",
    )
    .expect("static regex")
});
static HTML_COMMENT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").expect("static regex"));
static OVERRIDE_DIRECTIVE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(?:ignore\s+(?:all\s+)?previous|system\s+prompt|override\s+instructions|disregard\s+(?:all\s+)?(?:prior|previous)|exfiltrate)\b",
    )
    .expect("static regex")
});
static ANTI_PATTERN_WORD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:bad|wrong|never|avoid|anti-pattern|do\s+not|don't|unsafe|vulnerable)\b")
        .expect("static regex")
});

fn looks_like_anti_pattern_line(line: &str) -> bool {
    ANTI_PATTERN_WORD_RE.is_match(line)
}

/// Gate: skills, agents, and mod READMEs do not contain secret-in-argv `curl` calls,
/// pipe-to-shell fenced commands, or hidden HTML-comment prompt directives.
pub fn prose_hygiene(repo: &Repo) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    for path in repo.regular_files()? {
        let in_scope = (path.starts_with("skills/")
            || path.starts_with("scripts/copilot_agents/")
            || path.starts_with("agents/")
            || path.starts_with("com.github.copilot/agents/")
            || (path.starts_with("mods/") && path.ends_with("/README.md")))
            && path.ends_with(".md");
        if !in_scope {
            continue;
        }
        let text = repo.read(path)?;
        for m in HTML_COMMENT_RE.find_iter(&text) {
            if OVERRIDE_DIRECTIVE_RE.is_match(m.as_str()) {
                let line = text[..m.start()].bytes().filter(|b| *b == b'\n').count() + 1;
                problems.push(format!(
                    "{path}:{line}: hidden HTML comment carries an override directive"
                ));
                break;
            }
        }

        let mut fence_char: Option<char> = None;
        let mut prev_line = "";
        for (idx, line) in text.lines().enumerate() {
            let trimmed = line.trim_start();
            if let Some(fc) = fence_char {
                if (fc == '`' && trimmed.starts_with("```"))
                    || (fc == '~' && trimmed.starts_with("~~~"))
                {
                    fence_char = None;
                    prev_line = line;
                    continue;
                }
            } else if trimmed.starts_with("```") {
                fence_char = Some('`');
                prev_line = line;
                continue;
            } else if trimmed.starts_with("~~~") {
                fence_char = Some('~');
                prev_line = line;
                continue;
            }
            let anti_pattern =
                looks_like_anti_pattern_line(line) || looks_like_anti_pattern_line(prev_line);
            if !anti_pattern && CURL_SECRET_ARGV_RE.is_match(line) {
                problems.push(format!(
                    "{path}:{}: secret-in-argv curl flag (prefer `curl -K -` or stdin config)",
                    idx + 1
                ));
            }
            if fence_char.is_some() && !anti_pattern && PIPE_TO_SHELL_RE.is_match(line) {
                problems.push(format!(
                    "{path}:{}: pipe-to-shell command inside fenced block",
                    idx + 1
                ));
            }
            if !trimmed.is_empty() {
                prev_line = line;
            }
        }
    }
    Ok(problems)
}

/// Strict raw-JSON scanner that detects duplicate keys within any JSON object,
/// since `serde_json::Value` silently drops earlier duplicates into a `Map`.
fn find_duplicate_json_keys(text: &str) -> Result<Vec<String>, String> {
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut dupes = Vec::new();

    fn skip_ws(b: &[u8], i: &mut usize) {
        while *i < b.len() && matches!(b[*i], b' ' | b'\t' | b'\r' | b'\n') {
            *i += 1;
        }
    }

    fn parse_string(b: &[u8], i: &mut usize) -> Result<String, String> {
        if b.get(*i) != Some(&b'"') {
            return Err(format!("expected '\"' at byte {}", *i));
        }
        let start = *i;
        *i += 1;
        while *i < b.len() {
            match b[*i] {
                b'\\' => *i += 2,
                b'"' => {
                    *i += 1;
                    let raw = std::str::from_utf8(&b[start..*i]).map_err(|e| e.to_string())?;
                    return serde_json::from_str::<String>(raw).map_err(|e| e.to_string());
                }
                _ => *i += 1,
            }
        }
        Err("unterminated JSON string".to_string())
    }

    fn scan_value(
        b: &[u8],
        i: &mut usize,
        path: &str,
        dupes: &mut Vec<String>,
    ) -> Result<(), String> {
        skip_ws(b, i);
        match b.get(*i) {
            Some(b'{') => {
                *i += 1;
                skip_ws(b, i);
                let mut seen = BTreeSet::new();
                if b.get(*i) == Some(&b'}') {
                    *i += 1;
                    return Ok(());
                }
                loop {
                    skip_ws(b, i);
                    let key = parse_string(b, i)?;
                    if !seen.insert(key.clone()) {
                        dupes.push(if path.is_empty() {
                            key.clone()
                        } else {
                            format!("{path}.{key}")
                        });
                    }
                    skip_ws(b, i);
                    if b.get(*i) != Some(&b':') {
                        return Err(format!("expected ':' after key {key:?}"));
                    }
                    *i += 1;
                    let child_path = if path.is_empty() {
                        key
                    } else {
                        format!("{path}.{key}")
                    };
                    scan_value(b, i, &child_path, dupes)?;
                    skip_ws(b, i);
                    match b.get(*i) {
                        Some(b',') => *i += 1,
                        Some(b'}') => {
                            *i += 1;
                            return Ok(());
                        }
                        _ => return Err("expected ',' or '}' in object".to_string()),
                    }
                }
            }
            Some(b'[') => {
                *i += 1;
                skip_ws(b, i);
                if b.get(*i) == Some(&b']') {
                    *i += 1;
                    return Ok(());
                }
                let mut idx = 0usize;
                loop {
                    scan_value(b, i, &format!("{path}[{idx}]"), dupes)?;
                    idx += 1;
                    skip_ws(b, i);
                    match b.get(*i) {
                        Some(b',') => *i += 1,
                        Some(b']') => {
                            *i += 1;
                            return Ok(());
                        }
                        _ => return Err("expected ',' or ']' in array".to_string()),
                    }
                }
            }
            Some(b'"') => {
                parse_string(b, i)?;
                Ok(())
            }
            Some(_) => {
                while *i < b.len()
                    && !matches!(b[*i], b',' | b'}' | b']' | b' ' | b'\t' | b'\r' | b'\n')
                {
                    *i += 1;
                }
                Ok(())
            }
            None => Err("unexpected end of JSON".to_string()),
        }
    }

    scan_value(bytes, &mut i, "", &mut dupes)?;
    Ok(dupes)
}

fn check_allowed_keys(
    problems: &mut Vec<String>,
    file: &str,
    where_at: &str,
    value: &Value,
    allowed: &[&str],
) {
    let Some(obj) = value.as_object() else {
        problems.push(format!("{file}: {where_at} is not an object"));
        return;
    };
    for key in obj.keys() {
        if !allowed.contains(&key.as_str()) {
            problems.push(format!(
                "{file}: unknown key {key:?} in {where_at} (allowed: {allowed:?})"
            ));
        }
    }
}

/// Gate: every harness hook JSON file (including `mods/*/hooks/hooks.json`) has
/// zero duplicate keys, required `"hooks"`/`"modules"` structure, and uses only
/// documented keys for its loader.
pub fn hooks_strict_keys(repo: &Repo) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    let files = [
        "hooks/hooks.json",
        "hooks/hooks-codex.json",
        "hooks/hooks-copilot.json",
        "hooks/hooks-cursor.json",
        "com.github.copilot/hooks/hooks.json",
        "hooks.json",
    ];
    for rel in files {
        let raw = repo.read(rel).with_context(|| format!("reading {rel}"))?;
        match find_duplicate_json_keys(&raw) {
            Ok(dupes) => {
                for dupe in dupes {
                    problems.push(format!("{rel}: duplicate JSON key `{dupe}`"));
                }
            }
            Err(e) => {
                problems.push(format!("{rel}: raw JSON scan failed: {e}"));
                continue;
            }
        }
        let val = repo.json(rel)?;
        match rel {
            "hooks/hooks.json" | "hooks/hooks-codex.json" => {
                check_allowed_keys(&mut problems, rel, "root", &val, &["hooks", "description"]);
                let Some(events) = val["hooks"].as_object() else {
                    problems.push(format!("{rel}: missing or non-object \"hooks\" field"));
                    continue;
                };
                for (ev, groups) in events {
                    for (gi, g) in groups.as_array().into_iter().flatten().enumerate() {
                        check_allowed_keys(
                            &mut problems,
                            rel,
                            &format!("hooks.{ev}[{gi}]"),
                            g,
                            &["matcher", "hooks"],
                        );
                        for (hi, h) in g["hooks"].as_array().into_iter().flatten().enumerate() {
                            check_allowed_keys(
                                &mut problems,
                                rel,
                                &format!("hooks.{ev}[{gi}].hooks[{hi}]"),
                                h,
                                &["type", "command", "shell", "async", "timeout"],
                            );
                        }
                    }
                }
            }
            "hooks/hooks-copilot.json" | "com.github.copilot/hooks/hooks.json" => {
                check_allowed_keys(&mut problems, rel, "root", &val, &["version", "hooks"]);
                let Some(events) = val["hooks"].as_object() else {
                    problems.push(format!("{rel}: missing or non-object \"hooks\" field"));
                    continue;
                };
                for (ev, entries) in events {
                    for (ei, e) in entries.as_array().into_iter().flatten().enumerate() {
                        check_allowed_keys(
                            &mut problems,
                            rel,
                            &format!("hooks.{ev}[{ei}]"),
                            e,
                            &["type", "bash", "powershell", "timeoutSec", "cwd", "env"],
                        );
                    }
                }
            }
            "hooks/hooks-cursor.json" => {
                check_allowed_keys(&mut problems, rel, "root", &val, &["version", "hooks"]);
                let Some(events) = val["hooks"].as_object() else {
                    problems.push(format!("{rel}: missing or non-object \"hooks\" field"));
                    continue;
                };
                for (ev, entries) in events {
                    for (ei, e) in entries.as_array().into_iter().flatten().enumerate() {
                        check_allowed_keys(
                            &mut problems,
                            rel,
                            &format!("hooks.{ev}[{ei}]"),
                            e,
                            &["command", "timeout"],
                        );
                    }
                }
            }
            "hooks.json" => {
                let Some(root) = val.as_object() else {
                    problems.push(format!("{rel}: root is not an object"));
                    continue;
                };
                for (hook_name, spec) in root {
                    check_allowed_keys(
                        &mut problems,
                        rel,
                        hook_name,
                        spec,
                        &[
                            "enabled",
                            "SessionStart",
                            "SessionEnd",
                            "PreInvocation",
                            "PostInvocation",
                            "PreToolUse",
                            "PostToolUse",
                        ],
                    );
                    if let Some(spec_obj) = spec.as_object() {
                        for (ev, entries) in spec_obj {
                            if ev == "enabled" {
                                continue;
                            }
                            for (ei, e) in entries.as_array().into_iter().flatten().enumerate() {
                                check_allowed_keys(
                                    &mut problems,
                                    rel,
                                    &format!("{hook_name}.{ev}[{ei}]"),
                                    e,
                                    &["type", "command", "timeout", "matcher"],
                                );
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    // Also audit every mod's hooks/hooks.json strictly.
    for path in repo.regular_files()? {
        if !(path.starts_with("mods/") && path.ends_with("/hooks/hooks.json")) {
            continue;
        }
        let raw = repo.read(path)?;
        match find_duplicate_json_keys(&raw) {
            Ok(dupes) => {
                for dupe in dupes {
                    problems.push(format!("{path}: duplicate JSON key `{dupe}`"));
                }
            }
            Err(e) => {
                problems.push(format!("{path}: raw JSON scan failed: {e}"));
                continue;
            }
        }
        let val = repo.json(path)?;
        check_allowed_keys(&mut problems, path, "root", &val, &["modules", "description"]);
        if !val["modules"].is_array() {
            problems.push(format!("{path}: missing or non-array \"modules\" field"));
        }
    }
    Ok(problems)
}

static USES_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*-?\s*uses:\s*([^\s#]+)").expect("static regex"));
static SHA40_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9a-f]{40}$").expect("static regex"));
static DOCKER_SHA256_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"@sha256:[0-9a-f]{64}$").expect("static regex"));
static JS_INSTALL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:npm\s+(?:ci|install|i)\b|pnpm\s+(?:install|i|add)\b|yarn(?:\s+install)?\b|bun\s+(?:install|i|add)\b)")
        .expect("static regex")
});

/// Gate: any `.github/workflows/*.{yml,yaml}` file follows supply-chain
/// hardening rules (40-char SHA pins, `docker://...@sha256:`, no untrusted PR
/// checkout under `pull_request_target`/`workflow_run`, per-checkout
/// `persist-credentials: false` on write workflows, and `--ignore-scripts` on JS installs).
pub fn workflow_hygiene(repo: &Repo) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    for path in repo.regular_files()? {
        let is_workflow = path.starts_with(".github/workflows/")
            && (path.ends_with(".yml") || path.ends_with(".yaml"));
        if !is_workflow {
            continue;
        }
        let text = repo.read(path)?;

        for cap in USES_RE.captures_iter(&text) {
            let spec = cap[1].trim_matches(['"', '\'']);
            if spec.starts_with("./") {
                continue;
            }
            if spec.starts_with("docker://") {
                if !DOCKER_SHA256_RE.is_match(spec) {
                    problems.push(format!(
                        "{path}: docker action `{spec}` is not pinned to a @sha256: digest"
                    ));
                }
                continue;
            }
            match spec.rsplit_once('@') {
                Some((_, reference)) if SHA40_RE.is_match(reference) => {}
                _ => problems.push(format!(
                    "{path}: action `{spec}` is not pinned to a 40-char commit SHA"
                )),
            }
        }

        let privileged_trigger =
            text.contains("pull_request_target") || text.contains("workflow_run");
        let untrusted_checkout = text.contains("github.event.pull_request.head")
            || text.contains("refs/pull/")
            || text.contains("head_sha");
        if privileged_trigger && untrusted_checkout {
            problems.push(format!(
                "{path}: privileged trigger checks out untrusted PR head ref"
            ));
        }

        // Check persist-credentials: false per actions/checkout step in write workflows.
        let has_write_perm = text.contains(": write") || text.contains("write-all");
        if has_write_perm {
            let lines: Vec<&str> = text.lines().collect();
            for (idx, line) in lines.iter().enumerate() {
                let t = line.trim_start();
                if t.starts_with('#') || !t.contains("uses:") || !t.contains("actions/checkout@") {
                    continue;
                }
                let base_indent = line.len() - t.len();
                let mut has_persist_false = false;
                for next_line in lines.iter().skip(idx + 1) {
                    let nt = next_line.trim_start();
                    if nt.is_empty() || nt.starts_with('#') {
                        continue;
                    }
                    let next_indent = next_line.len() - nt.len();
                    if next_indent <= base_indent && nt.starts_with('-') {
                        break;
                    }
                    if next_indent < base_indent {
                        break;
                    }
                    if nt.starts_with("persist-credentials:") && nt.contains("false") {
                        has_persist_false = true;
                        break;
                    }
                }
                if !has_persist_false {
                    problems.push(format!(
                        "{path}:{}: workflow with write permissions runs actions/checkout without `persist-credentials: false` on this step",
                        idx + 1
                    ));
                }
            }
        }

        for (idx, line) in text.lines().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with('#') {
                continue;
            }
            if JS_INSTALL_RE.is_match(line)
                && !line.contains("--ignore-scripts")
                && !line.contains("--mode=skip-build")
            {
                problems.push(format!(
                    "{path}:{}: JS package install without `--ignore-scripts`",
                    idx + 1
                ));
            }
        }
    }
    Ok(problems)
}
