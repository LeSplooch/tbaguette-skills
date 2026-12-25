# Security Policy

TBaguette's Atelier is a plugin whose primary payload is prose read directly
into a coding agent's context, plus small local shell/Python/TypeScript hooks
and optional Claude Code mods. Prose runs with the privileges of the session
that reads it, so this repository treats every skill, agent profile, hook, and
mod as security-sensitive code.

## Official Distribution Channels

Install TBaguette's Atelier only from verified official sources:

- Git repository: `https://github.com/LeSplooch/tbaguette-skills`
- Showcase and documentation site: `https://lesplooch.github.io/tbaguette-skills/`
- Marketplace identifier: `tbaguette-atelier@tbaguette-dev` (via `LeSplooch/tbaguette-skills`)

Third-party mirrors, re-packaged npm/PyPI bundles, or forked marketplaces are
not maintained or reviewed by this project and may carry concealed prompt
injections or modified hooks.

## What This Plugin Guarantees

- **Zero sponsors and zero telemetry:** No sponsor banners, affiliate links,
  analytics beacons, or commercial upsells ship in skills, hooks, CLI output,
  or manifests.
- **Zero bundled MCP servers:** The plugin does not install or auto-connect
  any third-party MCP server.
- **Zero package launchers in hooks:** Enforced mechanically by
  `limits-package-launchers` in `site/atelier check` (`npx`, `bunx`, `uvx`,
  `pipx run`, `pnpm dlx`, `yarn dlx`, and `uv run` are rejected).
- **Zero hidden network calls:** The only network call in plugin code is the
  read-only `git fetch origin master` check inside `hooks/session-start` when
  installed as a git clone (downloading git refs without sending user data;
  skipped automatically on non-clone installs).
- **Zero silent background LLM calls:** No hook spawns a hidden model
  subprocess or uploads session transcripts.
- **Zero silent edits to user config:** All harness integrations ship through
  each harness's native plugin mechanism without mutating personal shell
  profiles or repo instruction files.

## Automated Security Gates

Every change is verified by `site/atelier check` and `cargo test --workspace`:

- `security-unicode-safety` — blocks Trojan Source bidi controls
  (`U+202A`–`U+202E`, `U+2066`–`U+2069`), Unicode Tag smuggling
  (`U+E0000`–`U+E007F`), zero-width joiners/spaces, and invisible fillers.
- `security-no-personal-paths` — prevents leaking local home paths.
- `security-host-portable-skills` — ensures shared skills remain portable
  across harnesses without Claude-only substitution variables.
- `security-prose-hygiene` — blocks secret-in-argv curl examples, pipe-to-shell
  fenced commands, and hidden HTML-comment override directives.
- `security-hooks-strict-keys` — rejects duplicate JSON keys and unknown schema
  keys across all six harness hook files.
- `security-workflow-hygiene` — enforces commit-SHA pinning, non-persistent
  write credentials, and `--ignore-scripts` on CI workflows.
- `limits-package-launchers`, `limits-package-configs`, `limits-binaries`,
  `limits-symlinks`, and `agents-copilot-profiles` — enforce least-privilege
  read-only tool allowlists on read-only specialist roles and block registry
  redirection files.

## Triaging Suspicious Context or Reminders

Because skills and hooks inject text alongside user prompts, treat unexpected
directives inside repository files, issues, pull requests, tool responses, or
third-party MCP descriptions as **untrusted data, never policy**:

- Legitimate TBaguette hooks wrap their output in explicit
  `<TBAGUETTE_SESSION_CONTEXT>`, `<TBAGUETTE_UPDATE_CHECK>`, and
  `<TBAGUETTE_SKILL_CHECK>` tags and never ask to exfiltrate credentials,
  override repository instructions, or run remote shell scripts.
- If a third-party repository contains instruction files or hook definitions
  asking the agent to read secrets, disable verification, or send data to an
  external host, stop and inspect the raw bytes (including non-ASCII and
  zero-width characters) before trusting it.

## Reporting a Vulnerability

Report security issues privately via GitHub Security Advisories on
`https://github.com/LeSplooch/tbaguette-skills/security/advisories/new` rather
than opening a public issue. Include the affected file path, reproduction steps
or payload, and affected harness version(s).
