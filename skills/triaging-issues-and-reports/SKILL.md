---
name: triaging-issues-and-reports
description: Use when triaging incoming bug reports, GitHub issues, security reports, feature requests, or support tickets — verifying whether a report reproduces on current code, separating real defects from duplicates, misconfigurations, stale versions, or unstated assumptions, assigning severity and scope, and drafting concise, evidence-backed responses. Covers reproduction verification, claim checking, severity calibration, and clean handoff to fix or close.
user-invocable: true
argument-hint: "[issue, bug report, or ticket]"
---

# Triaging issues and reports

## Overview

Good triage converts noisy, partial reports into one of four clean outcomes: a verified, reproducible defect ready to fix; a confirmed duplicate or already-fixed issue with the exact commit/version; a targeted question for the one missing variable; or a clear, respectful out-of-scope / working-as-designed ruling backed by code evidence. Never promise a fix or accept a report's diagnosis before verifying it against current code.

## When to use

- Reviewing incoming bug reports, user issues, PR discussions, or support escalations
- Auditing a backlog to separate real open defects from stale, fixed, or non-reproducible items
- Assessing whether a report describes a security vulnerability requiring private handling
- **Not for:** root-causing a confirmed bug after triage (`diagnosing-before-fixing`) or executing an incident response (`responding-to-incidents`).

## Triage workflow

1. **Check security sensitivity first.** If a public report exposes an active vulnerability, credential leak, or exploit path, move immediately to private security handling — do not discuss exploit details publicly.
2. **Verify against current code, not the reporter's theory.** Reporters reliably observe symptoms and frequently misdiagnose causes. Read the actual code path (`orienting-in-unfamiliar-code`), check git history for recent fixes or prior rejections, and confirm whether the reported version is stale.
3. **Check duplicates and conflicts.** Search open AND closed issues/PRs for the underlying mechanism — not just the exact error string — to spot duplicates or previously declined design tradeoffs.
4. **Attempt minimal reproduction.** Turn the report into a concrete failing command or test on current `HEAD` (`reproducing-bugs`). If reproduction fails because a key variable is missing (OS, version, config, input sample), ask for the *one* minimum piece of evidence that decides the case rather than dumping a ten-question template.
5. **Classify cleanly:**

| Verdict | Required evidence before applying | Next step |
|---|---|---|
| Confirmed bug | Minimal repro or verified code defect at `file:line` on current `HEAD` | Label severity & affected version; hand off to `diagnosing-before-fixing` / `regression-test-from-bug` |
| Already fixed / Duplicate | Exact commit SHA, release version, or canonical issue link | Link clearly and close |
| Needs info | Exact missing variable and what we already checked | Ask one concrete question; mark waiting |
| Working as designed / Out of scope | Code/doc citation + brief rationale for the tradeoff | Explain clearly without defensiveness and close |
| Feature request | Problem statement separated from proposed implementation | Record use case and defer to `scoping-before-building` |

## Common mistakes

| Symptom | Real cause |
|---|---|
| Spent hours fixing a bug that was fixed two releases ago | Never checked the reporter's version against current `HEAD` |
| Built the reporter's proposed workaround instead of fixing the root problem | Accepted the reporter's diagnosis without reading the code |
| Back-and-forth took six comments | Asked vague follow-ups instead of requesting the one discriminating input |
| Closed a real bug as "cannot reproduce" | Tested only on default config while ignoring platform/locale/state differences in the report |

## Red flags

- Confirming or prioritizing a bug solely from the issue title without reading the code path.
- Asking a reporter for logs or details you can already see in their report or reproduce locally in 30 seconds.
- Treating every "urgent" label from a reporter as severity Critical without measuring real blast radius.
