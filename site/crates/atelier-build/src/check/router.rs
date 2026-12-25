//! Builds `hooks/skill-index.tsv`, the table the per-turn hook routes a prompt
//! with (`site/atelier router`), and the gate that holds the committed table to
//! what this builds.
//!
//! A generic "does a skill cover this?" fired on every turn stopped changing
//! behaviour, and the skill listing it pointed at keeps trigger text for only
//! the most-used skills. So `hooks/route-skills.awk` checks each prompt against
//! `hooks/skill-routes.tsv`, a short hand-written list of intents, then against
//! this table, built from every skill's full `description:`, and the hook names
//! the skills that fit.
//!
//! Each line: slug TAB one-line trigger TAB term=weight,term=weight,... A term
//! is a stem_stem pair of neighbouring words. The stemmer and the stopwords live
//! both in `atelier_core::router` and in the awk script, because awk has no import;
//! plugin_hooks.rs compares them.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::process::ExitCode;
use std::sync::LazyLock;

use anyhow::{Context, Result, anyhow};
use atelier_core::router::{Table, parse_index, parse_routes, stop_words};
use regex::Regex;
use serde_json::json;

use super::{Repo, root_from};

pub use atelier_core::router::{BOILERPLATE, STOPWORDS, stem};

/// The table, relative to the repository root.
pub const INDEX_PATH: &str = "hooks/skill-index.tsv";
/// The hand-written intents, relative to the repository root.
pub const ROUTES_PATH: &str = "hooks/skill-routes.tsv";

static IGNORED: LazyLock<BTreeSet<&'static str>> = LazyLock::new(|| {
    STOPWORDS
        .split_whitespace()
        .chain(BOILERPLATE.split_whitespace())
        .collect()
});

/// The one-line description at the top of a SKILL.md.
static DESCRIPTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^description:\s*(.+)$").expect("static regex"));

/// The opening a description's blurb drops.
static USE_WHEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Use (this )?(at|when|whenever|before|after|for)\b\s*").expect("static regex")
});

/// The longest a blurb runs, in characters, before it is cut at a word.
const BLURB_LIMIT: usize = 110;

/// Stems and neighbour pairs. A stopword breaks a pair, as it does in the awk
/// script.
fn terms(text: &str) -> Vec<String> {
    let lowered = text.to_lowercase().replace('\'', "");
    let mut out = Vec::new();
    let mut previous = String::new();
    for word in lowered
        .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit()))
        .filter(|w| !w.is_empty())
    {
        if word.len() < 3 || IGNORED.contains(word) {
            previous.clear();
            continue;
        }
        let current = stem(word);
        out.push(current.clone());
        if !previous.is_empty() {
            out.push(format!("{previous}_{current}"));
        }
        previous = current;
    }
    out
}

fn description_of(skill_md: &Path) -> Result<String> {
    let text = std::fs::read_to_string(skill_md)
        .with_context(|| format!("reading {}", skill_md.display()))?;
    let found = DESCRIPTION
        .captures(&text)
        .ok_or_else(|| anyhow!("{}: no one-line description", skill_md.display()))?;
    Ok(found[1]
        .trim()
        .trim_matches(|c| c == '"' || c == '\'')
        .to_string())
}

/// The first sentence of a description, without its "Use when", cut to
/// [`BLURB_LIMIT`] at a word, and safe in a shell-built JSON string.
pub fn blurb(description: &str) -> String {
    let text = USE_WHEN.replace(description, "");
    let text = text.trim();
    // Up to the first white space that follows a `.` or a `;`.
    let mut first = text;
    let mut previous = '\0';
    for (at, c) in text.char_indices() {
        if c.is_whitespace() && (previous == '.' || previous == ';') {
            first = &text[..at];
            break;
        }
        previous = c;
    }
    let cleaned = first
        .trim_end_matches(['.', ';'])
        .replace('\t', " ")
        .replace(['"', '`'], "'")
        .replace('\\', "/");
    if cleaned.chars().count() <= BLURB_LIMIT {
        return cleaned;
    }
    let cut: String = cleaned.chars().take(BLURB_LIMIT).collect();
    let word = cut.rsplit_once(' ').map_or(cut.as_str(), |(head, _)| head);
    format!("{}...", word.trim_end_matches([',', ';', ':', ' ']))
}

/// One term's weight: a term in the skill's name counts most, then one in its
/// trigger, then one only in what it "Covers".
fn weigh(slug: &str, description: &str) -> BTreeMap<String, u32> {
    let (trigger, covers) = description
        .split_once(" Covers ")
        .unwrap_or((description, ""));
    let mut weights = BTreeMap::new();
    for term in terms(trigger) {
        weights.insert(term, 2);
    }
    for term in terms(covers) {
        weights.entry(term).or_insert(1);
    }
    for term in terms(&slug.replace('-', " ")) {
        weights.insert(term, 3);
    }
    weights
}

/// The table, from the skills under `root`.
pub fn build(root: &Path) -> Result<String> {
    let dir = root.join("skills");
    let mut skills: Vec<(String, String)> = Vec::new();
    for entry in std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
        let path = entry?.path();
        let skill_md = path.join("SKILL.md");
        if skill_md.is_file() {
            let slug = path
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| anyhow!("{}: not UTF-8", path.display()))?
                .to_string();
            skills.push((slug, description_of(&skill_md)?));
        }
    }
    skills.sort();

    let per_skill: Vec<BTreeMap<String, u32>> = skills
        .iter()
        .map(|(slug, description)| weigh(slug, description))
        .collect();
    let mut df: HashMap<&str, usize> = HashMap::new();
    for weights in &per_skill {
        for term in weights.keys() {
            *df.entry(term).or_default() += 1;
        }
    }
    let n = skills.len() as f64;
    let mut table = String::new();
    for ((slug, description), weights) in skills.iter().zip(&per_skill) {
        let scored: Vec<String> = weights
            .iter()
            // A pair only. Measured on 565 real prompts, single words matched
            // 84% of them, "Continue" included, and most of those matches were
            // noise.
            .filter(|(term, _)| term.contains('_') && df[term.as_str()] as f64 <= n / 20.0)
            .map(|(term, base)| {
                let rarity = (n / df[term.as_str()] as f64).ln();
                (
                    term,
                    (f64::from(*base) * rarity * 10.0).round_ties_even() as i64,
                )
            })
            .filter(|(_, weight)| *weight > 0)
            .map(|(term, weight)| format!("{term}={weight}"))
            .collect();
        table.push_str(&format!(
            "{slug}\t{}\t{}\n",
            blurb(description),
            scored.join(",")
        ));
    }
    Ok(table)
}

/// The hook's tables as the landing page's card fetches them: routes as `[slug, pattern]`,
/// each skill's terms and weights, and the stopwords. Errs when a route uses more of POSIX
/// ERE than the card's matcher reads, naming it, rather than publishing a card that would
/// disagree with the hook.
pub fn site_table(root: &Path) -> Result<String> {
    let read = |rel: &str| {
        let path = root.join(rel);
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))
    };
    let (routes, index) = (read(ROUTES_PATH)?, read(INDEX_PATH)?);
    Table::from_hook_files(&routes, &index).map_err(|e| anyhow!("{ROUTES_PATH}: {e}"))?;
    let index: BTreeMap<String, BTreeMap<String, u32>> = parse_index(&index)
        .into_iter()
        .map(|(slug, weights)| (slug, weights.into_iter().collect()))
        .collect();
    let table = json!({
        "routes": parse_routes(&routes),
        "index": index,
        "stop": stop_words(),
    });
    Ok(table.to_string())
}

/// Gate: the committed table is what [`build`] writes.
pub fn fresh(repo: &Repo) -> Result<Vec<String>> {
    let built = build(&repo.root)?;
    let committed = std::fs::read_to_string(repo.path(INDEX_PATH)).unwrap_or_default();
    Ok(if committed == built {
        Vec::new()
    } else {
        vec![format!("{INDEX_PATH} is stale: run site/atelier router")]
    })
}

/// `atelier-build router [--check|--eval]`: writes the table, with `--check`
/// exits 1 if the committed one is stale, or with `--eval` runs the locked
/// direct + held-out paraphrase + negative benchmark corpus.
pub fn run_router(args: Vec<String>) -> ExitCode {
    let result = (|| -> Result<ExitCode> {
        let root = root_from(&args)?;
        if args.iter().any(|a| a == "--check") {
            return Ok(match fresh(&Repo::new(&root))?.first() {
                None => ExitCode::SUCCESS,
                Some(problem) => {
                    println!("{problem}");
                    ExitCode::from(1)
                }
            });
        }
        if args.iter().any(|a| a == "--eval") {
            let report = eval_corpus(&root)?;
            println!("{}", report.summary());
            return Ok(if report.passed() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            });
        }
        let path = root.join(INDEX_PATH);
        std::fs::write(&path, build(&root)?)
            .with_context(|| format!("writing {}", path.display()))?;
        Ok(ExitCode::SUCCESS)
    })();
    result.unwrap_or_else(|error| {
        eprintln!("atelier-build router: {error:#}");
        ExitCode::from(2)
    })
}

/// Locked evaluation corpus: direct prompts, held-out natural-language
/// paraphrases (avoiding literal skill slugs), and ordinary negative prompts
/// that must produce zero skill routes.
pub struct EvalCase {
    pub prompt: &'static str,
    pub expected: &'static [&'static str],
}

pub const DIRECT_CASES: &[EvalCase] = &[
    EvalCase {
        prompt: "Fix the merge conflict on this branch right now",
        expected: &["resolving-merge-conflicts"],
    },
    EvalCase {
        prompt: "We have a flaky test that passes on rerun",
        expected: &["flaky-test-triage"],
    },
    EvalCase {
        prompt: "Help me read this stack trace from a segfault",
        expected: &["reading-stack-traces"],
    },
    EvalCase {
        prompt: "The server has a memory leak and gets oom killed",
        expected: &["finding-resource-leaks"],
    },
    EvalCase {
        prompt: "This endpoint is too slow and feels sluggish under load",
        expected: &["performance-profiling"],
    },
    EvalCase {
        prompt: "Please do a security review and threat model for auth",
        expected: &["threat-modeling"],
    },
    EvalCase {
        prompt: "We need to rotate leaked api keys and private keys",
        expected: &["secrets-hygiene"],
    },
    EvalCase {
        prompt: "Let us write release notes and changelog for this version",
        expected: &["writing-release-notes"],
    },
    EvalCase {
        prompt: "Help me run a code review on this branch diff",
        expected: &["reviewing-code-deeply"],
    },
    EvalCase {
        prompt: "Let us add a test first before fixing this endpoint",
        expected: &["writing-the-failing-test-first"],
    },
    EvalCase {
        prompt: "Redesign the dashboard layout with a dark theme",
        expected: &["formidable"],
    },
    EvalCase {
        prompt: "Write a handoff note so this work can survive compaction",
        expected: &["checkpointing-long-runs"],
    },
    EvalCase {
        prompt: "Check if the new dependencies need an upgrade today",
        expected: &["upgrading-dependencies"],
    },
    EvalCase {
        prompt: "We need a database migration and backfill for orders",
        expected: &["data-migrations"],
    },
    EvalCase {
        prompt: "Run this watcher every 5 minutes to monitor deploys",
        expected: &["automating-repetition"],
    },
    EvalCase {
        prompt: "Run autonomously overnight until all checks are green",
        expected: &["bounding-autonomous-work"],
    },
    EvalCase {
        prompt: "What are we missing in the big picture for this project",
        expected: &["clairvoyance"],
    },
    EvalCase {
        prompt: "Verify that everything actually works before calling it done",
        expected: &["confirming-before-claiming-done"],
    },
    EvalCase {
        prompt: "Split these unrelated working tree edits into atomic commits",
        expected: &["atomic-commits"],
    },
    EvalCase {
        prompt: "Set up a prompt engineering pipeline for our ai assistant",
        expected: &["building-llm-features"],
    },
];

pub const PARAPHRASE_CASES: &[EvalCase] = &[
    EvalCase {
        prompt: "Users are seeing checkout failures right now in production and losing orders",
        expected: &["responding-to-incidents"],
    },
    EvalCase {
        prompt: "Two workers sometimes overwrite the same row when requests arrive together",
        expected: &["debugging-concurrency"],
    },
    EvalCase {
        prompt: "The webhook fires twice when the provider times out and charges customers twice",
        expected: &["designing-for-idempotency"],
    },
    EvalCase {
        prompt: "Clients keep hitting 429 and retry storms are saturating our queue",
        expected: &["rate-limiting-and-backpressure"],
    },
    EvalCase {
        prompt: "Boolean flags like isPaid isShipped and isCancelled allow impossible combinations",
        expected: &["modeling-state-machines"],
    },
    EvalCase {
        prompt: "After saving profile settings users still see stale data for five minutes",
        expected: &["caching-strategy"],
    },
    EvalCase {
        prompt: "It worked last Tuesday and broke sometime in the last forty commits",
        expected: &["bisecting-failures"],
    },
    EvalCase {
        prompt: "Should we delete this helper or could external callers still rely on it",
        expected: &["deleting-code"],
    },
    EvalCase {
        prompt: "Let us record why we chose Postgres over SQLite so nobody re-argues it",
        expected: &["writing-adrs"],
    },
    EvalCase {
        prompt: "Before dropping this table can we recover if something goes wrong",
        expected: &["deciding-reversibility"],
    },
    EvalCase {
        prompt: "Our CI pipeline takes twenty five minutes and caches miss every run",
        expected: &["designing-ci-pipelines"],
    },
    EvalCase {
        prompt: "Can you check whether the rendered animation and audio actually look and sound right",
        expected: &["verifying-perceptual-output"],
    },
    EvalCase {
        prompt: "We just inherited this repository and nobody on the team wrote it",
        expected: &["orienting-in-unfamiliar-code"],
    },
    EvalCase {
        prompt: "How long will this feature realistically take to ship next sprint",
        expected: &["estimating-effort"],
    },
    EvalCase {
        prompt: "Keep your replies super short and terse to save context tokens",
        expected: &["crouton"],
    },
    EvalCase {
        prompt: "Should we merge these two nearly identical helpers or keep them separate",
        expected: &["judging-duplication"],
    },
    EvalCase {
        prompt: "Where we left off in our previous conversation on this branch",
        expected: &["recovering-agent-context"],
    },
    EvalCase {
        prompt: "Review these PR comments from a reviewer before we apply them",
        expected: &["verifying-review-feedback"],
    },
    EvalCase {
        prompt: "A user uploaded a file with weird path traversal characters in the filename",
        expected: &["handling-untrusted-input"],
    },
    EvalCase {
        prompt: "Redact bearer tokens and customer emails from structured error logs",
        expected: &["redacting-sensitive-output"],
    },
];

pub const NEGATIVE_CASES: &[&str] = &[
    "Continue",
    "Yes, deploy it",
    "add a comment to this function",
    "create a branch for this",
    "read the whole file and tell me what it does",
    "draw the call graph for this module",
    "whats the theme of this essay",
    "make a cheat sheet for git commands",
    "move all the imports to the top of the file",
    "update all the tests to use the helper",
    "rename the local variable i to index",
    "format this json file with two spaces",
    "print the current git status output",
    "list the files inside the src folder",
    "show me lines ten through forty of main",
];

#[derive(Debug)]
pub struct EvalReport {
    pub direct_hits: usize,
    pub direct_total: usize,
    pub paraphrase_hits: usize,
    pub paraphrase_total: usize,
    pub negative_fps: Vec<(String, Vec<String>)>,
    pub misses: Vec<String>,
}

impl EvalReport {
    pub fn passed(&self) -> bool {
        let direct_ok = self.direct_hits * 100 >= self.direct_total * 90;
        let para_ok = self.paraphrase_hits * 100 >= self.paraphrase_total * 75;
        direct_ok && para_ok && self.negative_fps.is_empty()
    }

    pub fn summary(&self) -> String {
        let mut out = format!(
            "router eval: direct {}/{} ({:.0}%), holdout paraphrase {}/{} ({:.0}%), negative false positives {}/{}",
            self.direct_hits,
            self.direct_total,
            100.0 * self.direct_hits as f64 / self.direct_total.max(1) as f64,
            self.paraphrase_hits,
            self.paraphrase_total,
            100.0 * self.paraphrase_hits as f64 / self.paraphrase_total.max(1) as f64,
            self.negative_fps.len(),
            NEGATIVE_CASES.len(),
        );
        for (prompt, got) in &self.negative_fps {
            out.push_str(&format!("\n  FP  {prompt:?} -> {got:?}"));
        }
        for miss in &self.misses {
            out.push_str(&format!("\n  MISS {miss}"));
        }
        out
    }
}

pub fn eval_corpus(root: &Path) -> Result<EvalReport> {
    let routes = std::fs::read_to_string(root.join(ROUTES_PATH))
        .with_context(|| format!("reading {ROUTES_PATH}"))?;
    let index = build(root)?;
    let table = Table::from_hook_files(&routes, &index).map_err(|e| anyhow!("{ROUTES_PATH}: {e}"))?;

    let mut direct_hits = 0;
    let mut paraphrase_hits = 0;
    let mut misses = Vec::new();

    for case in DIRECT_CASES {
        let got = table.route(case.prompt);
        let names = got.names();
        if case.expected.iter().any(|e| names.iter().any(|n| n == e)) {
            direct_hits += 1;
        } else {
            misses.push(format!(
                "[direct] {:?}: expected one of {:?}, got {:?}",
                case.prompt, case.expected, names
            ));
        }
    }
    for case in PARAPHRASE_CASES {
        let got = table.route(case.prompt);
        let names = got.names();
        if case.expected.iter().any(|e| names.iter().any(|n| n == e)) {
            paraphrase_hits += 1;
        } else {
            misses.push(format!(
                "[paraphrase] {:?}: expected one of {:?}, got {:?}",
                case.prompt, case.expected, names
            ));
        }
    }

    let mut negative_fps = Vec::new();
    for prompt in NEGATIVE_CASES {
        let got = table.route(prompt);
        if !got.names().is_empty() {
            negative_fps.push(((*prompt).to_string(), got.names().to_vec()));
        }
    }

    Ok(EvalReport {
        direct_hits,
        direct_total: DIRECT_CASES.len(),
        paraphrase_hits,
        paraphrase_total: PARAPHRASE_CASES.len(),
        negative_fps,
        misses,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stopword_breaks_a_pair_and_apostrophes_vanish() {
        assert_eq!(
            terms("Don't flush the cache layers"),
            vec![
                "dont",
                "flush",
                "dont_flush",
                "cache",
                "layer",
                "cache_layer"
            ]
        );
    }

    #[test]
    fn a_blurb_loses_its_opening_and_keeps_its_first_sentence() {
        assert_eq!(
            blurb("Use when a test flakes. Covers retries; and more."),
            "a test flakes"
        );
        assert_eq!(blurb("Use for x; then y."), "x");
        assert_eq!(
            blurb("Whenever the \"tab\"\tis `here`"),
            "Whenever the 'tab' is 'here'"
        );
    }

    #[test]
    fn a_long_blurb_is_cut_at_a_word_counted_in_characters() {
        let long = format!("{} tail", "é".repeat(108));
        assert_eq!(blurb(&long), format!("{}...", "é".repeat(108)));
    }

    #[test]
    fn the_name_outweighs_the_trigger_and_the_trigger_the_covers() {
        let weights = weigh(
            "flaky-tests",
            "flaky tests rerun quickly Covers rerun quickly and more words",
        );
        assert_eq!(weights["flaky_test"], 3);
        assert_eq!(weights["rerun_quickly"], 2);
        assert_eq!(weights["word"], 1);
    }
}
