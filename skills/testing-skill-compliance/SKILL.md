---
name: testing-skill-compliance
description: Use when authoring, revising, or validating agent skills, routing rules, or standing instructions — proving mechanically that a skill triggers on realistic direct and paraphrased prompts, stays silent on ordinary unrelated prompts, survives context pressure, and actually improves behavior over a no-skill baseline. Covers direct vs holdout paraphrase vs negative eval corpora, A/B baseline trials, and anti-saturation tiers.
---

# Testing skill compliance

## Overview

A skill that reads eloquently to a human can still fail in three quiet ways at runtime: it never triggers when needed, it triggers noisily on ordinary prompts and burns context, or it loads cleanly and the model ignores its key rule under pressure. Treat skills, routing tables, and standing instructions as testable software with a locked eval corpus and an explicit baseline comparison.

## When to use

- Adding a new skill or rewriting a skill's `description:` or trigger rules (`writing-agent-instructions`)
- Expanding a prompt router or keyword matcher (`designing-test-data`)
- Auditing whether an existing skill actually prevents the failure mode it claims to prevent
- **Not for:** evaluating an end-user product LLM feature (`evaluating-llm-output`) or checking repo packaging metadata alone.

## Three layers of skill verification

### 1. Routing precision & recall (deterministic, fast)
Evaluate every routing rule and skill description against three separate, locked prompt sets:
- **Direct triggers:** prompts using the domain vocabulary the skill names (target: ~100% recall).
- **Holdout paraphrases:** natural user phrasing describing the exact symptom *without* naming the skill or jargon (target: high recall; never tune patterns solely on direct strings).
- **Negative controls:** ordinary everyday prompts ("fix the typo in the header", "rename this variable", "add a unit test for add()") that must produce **zero false positives**.

### 2. Behavioral compliance vs baseline (A/B against no-skill)
Test whether loading the skill actually changes agent behavior on a realistic pressure scenario (`writing-agent-instructions`, `evaluating-llm-output`):
- Run the exact task **without** the skill (baseline) and **with** the skill under three escalating pressure levels:
  - *Direct:* straightforward task matching the skill.
  - *Adversarial / time-pressure:* user nudges toward the shortcut the skill warns against ("just skip the check to save time").
  - *Indirect / compound:* the skill's failure mode is buried inside a larger multi-step task.
- Score binary observable outcomes (did it run the failing test first? did it refuse the unsafe shortcut? did it cite exact `file:line`?) rather than vague quality scores.

### 3. Anti-saturation & portability checks
- **Rotate harder tiers when a suite saturates:** once a benchmark consistently exceeds ~90–95% pass rate, retire trivial cases into regression and add harder edge or paraphrase cases so the suite keeps discriminating.
- **Check cross-harness limits:** verify frontmatter caps, body byte limits, absence of harness-locked variables, and clean rendering across every supported harness.

## Common mistakes

| Symptom | Real cause |
|---|---|
| Added broad trigger words; skill now fires on every prompt | Evaluated recall only, with no negative-control corpus |
| Skill loads on cue but agent still takes the forbidden shortcut | Tested trigger matching only, never behavioral compliance under pressure |
| Eval shows 100% pass forever after week two | Suite saturated on easy direct cases and never added harder paraphrases |
| Skill breaks on secondary harnesses | Embedded single-harness substitution tokens or exceeded body byte caps |

## Red flags

- Tuning a router pattern until a single example passes without running the negative-control corpus.
- Judging a skill effective solely by rereading its prose instead of testing it against a baseline run without it.
- Reporting 100% compliance from one run of easy direct prompts.
