---
name: sanitizing-for-open-source
description: Use before making a private repository public, publishing a package, open-sourcing internal tooling, or exporting artifacts to external users — auditing working trees AND full git history for leaked secrets, personal home paths, internal hostnames, proprietary names, customer data, license compatibility, and build provenance. Covers history scrubbing vs clean orphan export, dependency license checks, and stranger-machine verification.
user-invocable: true
argument-hint: "[repo or release branch]"
---

# Sanitizing for open source

## Overview

Making a repository public is a one-way door (`deciding-reversibility`): automated scrapers clone new public repos and index every reachable commit within minutes. Deleting a secret or internal hostname in the latest commit leaves it intact in git history forever. Audit both the tip tree and the full commit history, verify licenses, and test a clean build as a stranger before flipping visibility.

## When to use

- Converting a private repository to public or publishing a public mirror
- Extracting an internal library, CLI, plugin, or dataset for public release
- Preparing a public release archive, container image, or package publication
- **Not for:** rotating a credential that already leaked (`secrets-hygiene`) or redacting runtime logs (`redacting-sensitive-output`).

## Pre-publication audit checklist

1. **Full-history secret & credential scan.** Scan every commit, tag, stash, and pack — not just `HEAD` — for API keys, private keys, `.env` files, bearer tokens, service-account JSON, and auth headers. Any real credential ever committed to history must be **revoked and rotated** before publishing, even if you rewrite history (`secrets-hygiene`).
2. **Personal & internal artifact scrub.** Search across tracked files, commit messages, author emails, screenshots, test fixtures, and binary metadata (EXIF, PDF properties, compiled panic paths) for:
   - Personal home paths (`/Users/<name>`, `/home/<name>`, `C:\Users\<name>`)
   - Internal hostnames, private IP addresses, VPN/intranet URLs, ticket IDs, and internal registry mirrors
   - Customer names, emails, production IDs, or real user payloads copied into fixtures
3. **Choose history strategy deliberately.**
   - *Keep history* only after scanning every commit message, diff, author email, and binary blob, or rewriting with `git filter-repo` and re-scanning the rewritten mirror from scratch.
   - *Clean initial snapshot* (orphan branch / fresh repo) when internal history is noisy, mixes proprietary context, or holds old debug dumps that have no public value.
4. **License & attribution compliance.** Include a clear `LICENSE` file, verify copyright headers and third-party notices, confirm every vendored file or copied snippet is license-compatible with the chosen license, and check that no proprietary assets, fonts, or schemas remain.
5. **Stranger-machine verification.** Clone into a clean directory with a minimal environment (no internal VPN, no private registries, no local dotfiles) and follow the published README install and test instructions from scratch (`reproducible-environments`, `red-teaming-your-own-work`).

## Common mistakes

| Symptom | Real cause |
|---|---|
| Removed `.env` in the last commit and pushed public | Secret remained readable in earlier commits in git history |
| Public binary leaked developer workstation paths in stack traces | Build did not remap source/toolchain paths |
| Test fixtures contained real customer emails or tokens | Production payloads were copied into tests during private development |
| Clean checkout failed for first external contributor | Build silently depended on an internal mirror, private env var, or uncommitted local config |

## Red flags

- Checking only `HEAD` when publishing multi-commit git history.
- Relying on rewriting git history instead of revoking a secret that ever touched a commit.
- Publishing without testing a fresh clone outside your personal environment and dotfiles.
