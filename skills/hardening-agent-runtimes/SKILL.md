---
name: hardening-agent-runtimes
description: Use when building, hosting, or deploying an autonomous AI agent, coding harness, tool runner, or local gateway that holds shell, filesystem, browser, or network capabilities — choosing isolation boundaries, credential scoping, SSRF and DNS-rebinding egress controls, loopback authentication, or hook and tool confinement. Covers process isolation, capability narrowing, approval boundaries, and defending against confused-deputy tool abuse.
---

# Hardening agent runtimes

## Overview

An agent runtime is an interpreter whose input stream mixes operator intent with untrusted external data — repository files, issue comments, web pages, tool outputs, and API responses. Treating prompt text as a security boundary fails on contact. Hardening belongs in the runtime beneath the model: process isolation, narrow credentials, explicit network egress controls, authenticated local endpoints, and fail-closed gates on consequential actions.

## When to use

- Designing or operating an agent loop, MCP tool host, local companion daemon, or sandboxed runner
- Deciding which tools, environment variables, directories, or hosts an autonomous run may reach
- Exposing a local HTTP or IPC interface to a browser, IDE, or companion UI
- **Not for:** auditing a repository's static agent config files (`auditing-agent-configurations`), application-level LLM prompt/output boundaries (`building-llm-features`), or general RBAC design (`least-privilege-design`).

## Six runtime hardening invariants

1. **Strip environment inheritance by default.** Spawn tool subprocesses and external critics with an explicit minimal allowlist (`PATH`, `HOME`, locale, required runtime vars) instead of inheriting the parent shell's full environment. A single `env` or traceback dump leaks every inherited cloud key and personal token (`secrets-hygiene`).
2. **Enforce workspace containment after canonicalization.** Resolve symlinks (`realpath` / `canonicalize`) before checking whether a target path stays inside the permitted root, and use `O_NOFOLLOW` on writes where symlink replacement could redirect a write outside the sandbox (`handling-untrusted-input`).
3. **Authenticate every loopback listener.** Binding to `127.0.0.1` is not authentication — any browser tab on the machine can issue cross-origin requests or DNS-rebinding probes to localhost (`threat-modeling`). Bind an ephemeral port (`127.0.0.1:0`), require a random per-process bearer token on mutating and sensitive routes, check `Origin`, and never accept approval or write actions from an untrusted iframe via `postMessage`.
4. **Block egress by destination IP, not hostname string.** If an agent can fetch URLs, resolve DNS first and reject private, loopback, link-local, and cloud-metadata IP ranges (`127.0.0.0/8`, `10.0.0.0/8`, `169.254.169.254`, `::1`, `fc00::/7`) on the actual connected socket, re-checking across redirects.
5. **Fail closed on guardrail errors.** When a policy evaluator, path validator, or hook crashes, times out, or encounters malformed JSON, refuse the guarded mutation rather than silently allowing it through (`modeling-errors`).
6. **Separate human-origin approvals from model-accessible channels.** Unlock switches, allow-once overrides, and standing rules must originate from a human-controlled input surface — never from files the model can edit, tool outputs, or prompt text.

## Capability tiers

| Tier | Capabilities granted | Mandatory controls |
|---|---|---|
| Read-only analysis | File read, search, non-mutating inspection | No write tools, no shell, no external MCP servers |
| Scoped workspace build | Read, edit, bounded build/test execution | Stripped env, canonical workspace root, command timeout, network off if unused |
| External / networked action | Network egress, deployment, messaging, credentialed APIs | Explicit human approval gate per irreversible action (`bounding-autonomous-work`), allowlisted hosts, redacted logs |

## Common mistakes

| Symptom | Real cause |
|---|---|
| A sandboxed subprocess printed cloud credentials on error | Child inherited the parent process's full environment |
| Path guard passed `workspace/../etc/passwd` or a symlink pointing outside | Checked string prefix before canonicalizing the target path |
| A malicious webpage triggered local agent actions | Loopback server trusted `127.0.0.1` without a bearer token or `Origin` check |
| A guard timed out and let a destructive command execute | Policy hook failed open instead of failing closed |

## Red flags

- "It only listens on localhost, so it doesn't need auth."
- "The system prompt forbids reading secrets or running destructive commands."
- Inheriting `process.env` / `std::env::vars()` wholesale into untrusted tool subprocesses.
- Reading policy allowlists or approval tokens from a directory the agent itself can write to.
