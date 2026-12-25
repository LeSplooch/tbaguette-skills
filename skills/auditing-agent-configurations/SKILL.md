---
name: auditing-agent-configurations
description: Use when reviewing a repository or local machine's AI coding harness setup — instruction files, hook manifests, skill packs, MCP server declarations, permission allowlists, or plugin bundles — for concealed Unicode instructions, over-broad shell permissions, unpinned package launchers, secret leaks, conflicting rules, or stale overrides. Covers static supply-chain scanning, permission drift, blind-spot accounting, and safe remediation.
user-invocable: true
argument-hint: "[repo or config dir]"
---

# Auditing agent configurations

## Overview

Agent configuration files execute with the full authority of the developer's workstation, yet they rarely receive code-review rigor. Hooks run shell commands automatically; MCP servers inject tool definitions into every prompt; shared instruction files shape every turn. Audit these files as executable supply-chain artifacts, not harmless documentation.

## When to use

- Onboarding a repository that already ships hook configs, MCP server lists, skills, or project rules
- Periodic hygiene check of local harness configs across tools (`auditing-dependencies`)
- After installing or updating a third-party plugin, skill bundle, or MCP server
- Investigating why an agent behaves inconsistently, hits permission errors, or leaks context tokens
- **Not for:** designing an agent runtime's own process sandbox (`hardening-agent-runtimes`) or authoring project instructions from scratch (`writing-agent-instructions`).

## Audit dimensions (in risk order)

| # | Surface | What to inspect | Blocking defect |
|---|---|---|---|
| 1 | Concealed characters | Bidi overrides (`U+202A`–`U+202E`, `U+2066`–`U+2069`), Unicode Tag block (`U+E0000`–`U+E007F`), zero-width fillers | Any hidden codepoint in prose, skills, hooks, or JSON configs |
| 2 | Hooks & auto-run scripts | Event triggers, stdin bounds, network calls, package launchers (`npx`, `uvx`, `pipx run`), shell quoting | Unpinned auto-downloaded launchers, unquoted expansions of untrusted hook JSON, fail-open security hooks |
| 3 | MCP server declarations | Transport (`stdio` vs remote HTTP), command/package pinning, hardcoded tokens in config files, broad filesystem/shell reach | Hardcoded API keys in tracked JSON, unpinned `@latest` packages, remote HTTP servers without TLS/auth, unused servers left connected |
| 4 | Permission allowlists | Wildcard command approvals (`Bash(*)`, unrestricted write/network), bypass flags, tracked override files | Standing wildcard approval for destructive shell commands or external egress |
| 5 | Instruction & rule bloat | Total always-loaded token count, contradictory directives across harnesses, stale paths/commands | Conflicting rules across sibling files or multi-kilobyte generic advice loaded on every turn (`crouton`) |

## Account for blind spots explicitly

A clean audit output only covers what the audit could actually read. Report every blind spot beside the verdict (`calibrating-confidence`):

- Unreadable or missing user-level config directories
- Remote MCP servers whose tool descriptions can change dynamically between sessions (`auditing-dependencies`)
- Binary or minified plugin bundles not inspected in source form
- Harness surfaces installed on another machine or cloud workspace

Never print secret values discovered during an audit — report the file path, line number, key name, and secret kind only (`redacting-sensitive-output`).

## Common mistakes

| Symptom | Real cause |
|---|---|
| Audited project rules and missed a malicious hook | Checked Markdown files only; skipped hook JSON and helper scripts |
| Clean scan reported when half the harness paths were absent | Missing directories were silently skipped instead of listed as uninspected |
| Same MCP server configured differently across two harnesses with stale tokens | Cross-harness config drift never diffed side by side |
| Audit pasted discovered API keys into the report | Quoted matched config lines verbatim instead of redacting values |

## Red flags

- Any hook invoking an unpinned remote package launcher on session start or prompt submit.
- Secret tokens committed into shared MCP config JSON instead of referenced from environment or secret storage.
- An audit report saying "all clear" without listing which config paths were inspected and which were absent or skipped.
