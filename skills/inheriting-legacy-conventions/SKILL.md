---
name: inheriting-legacy-conventions
description: Use when joining or modifying a mature or legacy codebase where style, idioms, directory layout, error handling, testing patterns, or build conventions differ from modern defaults — distinguishing load-bearing house conventions from accidental historical fossils before writing new code. Covers sampling recent commits over oldest files, matching local idioms, avoiding gratuitous style wars, and documenting deliberate transitions.
---

# Inheriting legacy conventions

## Overview

In an established codebase, consistency with the live house style beats importing your favorite newer pattern into one corner of the tree. Half-migrated repos — three HTTP clients, two error wrappers, four test styles — are almost always created by well-meaning contributors who introduced a "cleaner" pattern for one feature without migrating the rest. Match the codebase's living conventions unless a deliberate migration is approved.

## When to use

- Writing new modules, tests, or endpoints in an existing repo with non-standard or older conventions
- Seeing two or more conflicting patterns in the same codebase and deciding which one new code should follow
- Feeling tempted to "modernize" style, libraries, or layout alongside an unrelated feature or bug fix
- **Not for:** general first-pass orientation (`orienting-in-unfamiliar-code`), investigating why one odd line exists (`code-archaeology`), or executing an approved migration (`incremental-migration`).

## Separate living conventions from fossils

Old repositories accumulate strata. Copying the oldest file you find often clones a deprecated pattern; inventing a brand-new pattern adds a fourth stratum.

1. **Sample recent merged commits, not random old files.** Run `git log -n 20 --stat` and inspect recent features written by active maintainers. Recent merges show the *current* direction; 5-year-old files show history.
2. **Check enforced tooling first.** Linters, formatters, compiler flags, CI workflows, and type configs state the non-negotiable conventions (`orienting-in-unfamiliar-code`). Never override or disable them to match personal taste.
3. **Check whether divergence is a deliberate migration in progress.** Look for ADRs, deprecation comments, or wrapper modules showing "old -> new". If a migration is underway, follow the *target* pattern and note the boundary; if no migration exists, match the dominant working pattern.
4. **Keep convention changes separate from behavior changes.** Never mix style rewrites, renames, or library swaps into a bug-fix or feature diff (`atomic-commits`, `managing-scope-drift`).

## Decision table

| What you observe | What to do |
|---|---|
| One consistent, slightly dated idiom everywhere | Match it faithfully; predictability beats novelty |
| Two patterns: old frozen files + new active files | Follow the active pattern visible in recent commits and CI |
| Pattern actively causes bugs or security defects | Raise the defect explicitly and propose an incremental migration (`incremental-migration`), do not silently introduce a third style |
| Automated formatter/linter disagrees with old files | Format only the lines/files you touch unless a separate formatting commit is planned |

## Common mistakes

| Symptom | Real cause |
|---|---|
| Added a second state manager or HTTP wrapper for one feature | Chose personal preference over existing repo idiom |
| Copied a deprecated pattern into brand-new code | Used an ancient file as template instead of checking recent commits |
| PR review drowned in 400 lines of unrelated reformatting | Auto-formatted untouched legacy files inside a behavior change |

## Red flags

- "The rest of the repo does it the old way, so I'll use the clean pattern in my new folder."
- Introducing a new utility library for something the codebase already solves idiomatically.
- Changing folder layout, naming conventions, or error types inside an unrelated bug fix.
