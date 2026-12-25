# Porting TBaguette's Atelier to a new harness

This is a condensed adaptation of the `superpowers` plugin's own
[porting guide](https://github.com/obra/superpowers/blob/main/docs/porting-to-a-new-harness.md)
— credit there for the methodology and the vocabulary this document reuses
(shapes A/B/C, the capability checklist). The Atelier's own harness layer was
built by following it. If you're adding harness #13, read the source guide
in full for the parts condensed away here (live-instance verification via a
driven TUI, distribution/release mechanics, Windows specifics, PR process);
this file covers the invariants and points you at the Atelier's own reference
implementations to copy instead of superpowers'.

## How this works across harnesses

The Atelier's content is the same everywhere. What changes per harness is a
thin delivery layer:

1. **Skills (harness-agnostic).** Everything in `skills/` is the source of
   truth, shared verbatim. Skills describe *actions* — "invoke a skill",
   "read a file", "run a shell command" — not specific tool names. A grep
   across all 120 confirms this holds almost without exception (`using-tbaguette`
   is the one skill that names a tool, "the Skill tool" — see
   `.kimi-plugin/plugin.json`'s `skillInstructions`,
   `skills/using-tbaguette/reference/antigravity-tools.md`, or
   `skills/using-tbaguette/reference/copilot-tools.md`, for how that one
   sentence gets mapped on a harness that has no such tool).
2. **Tool mapping (per-harness).** Translates the action vocabulary into
   the harness's real tool names — inline in a manifest
   (`.kimi-plugin/plugin.json`) or the bootstrap injector itself.
3. **Bootstrap (per-harness).** At session start, `using-tbaguette`'s full
   `SKILL.md` gets injected into the model's context. **The bootstrap is
   the entire integration** — without it, the skill files are inert, present
   on disk but never invoked.

### Two rules

1. **Skills name actions, not tools.** Never edit `skills/*/SKILL.md` to
   fit a harness. Porting adds a tool-mapping layer; it doesn't rewrite
   skill content.
2. **Ship through the harness's own install mechanism. Never edit a user's
   personal files.** The bootstrap and tool mapping travel as part of what
   the harness installs (a plugin, an extension, a marketplace entry) — never
   as an edit to `~/.bashrc`, a global config file, or anything outside
   what this repo's own install artifacts declare.

## Can a harness be supported?

**Hard requirement: automatic session-start injection**, with no
per-session opt-in from the user. If the only way to get the Atelier in
front of the model is to paste a prompt or flip a mode by hand each
session, it can't be properly supported — full stop, before writing
anything.

**Strongly wanted, not required: a per-turn re-injection point.** Session
start alone is measurably not enough. Across real Claude Code sessions,
the start-of-session notice landed 95% of the time, yet only ~42% of
substantive sessions ever invoked an Atelier skill — sessions running
hundreds of turns would invoke one, or none. A single message at position
zero loses against a long context no matter how forcefully it's worded, so
where a harness offers a per-prompt hook, use it: Claude Code does this
with `UserPromptSubmit` → `hooks/user-prompt-submit`, a short nudge rather
than a second copy of the full `SKILL.md`. A harness without one is still
supportable, just weaker in long sessions.

Beyond that, check the harness has: file read/write/edit (essential), shell
command execution (essential), and ideally skill discovery + on-demand
loading (if absent, the fallback is reading the relevant `SKILL.md`
directly). Subagent dispatch, todo tracking, and web fetch are all
*degradable* — skills that use them already carry fallback wording for
when the capability is missing.

Before building anything: check whether the harness can simply load an
existing manifest instead of needing a new one (e.g. a harness that
consumes the Claude Code plugin format directly via its own install
command needs nothing new here).

## Choosing a shape

| If the harness… | Use shape | Copy from |
|---|---|---|
| runs a shell command at session start and reads its stdout | A (shell-hook) | `.cursor-plugin/` + `hooks/hooks-cursor.json`, or root `plugin.json` + `hooks/hooks-copilot.json` |
| is a JS/TS plugin host with session/message lifecycle callbacks | B (in-process) | `.opencode/` — or `.pi/` if it has no native skill tool |
| ships an extension-declared context file it always loads | C (instructions-file) | `gemini-extension.json` + `GEMINI.md` |

Most harnesses fit one row cleanly. Shape B additionally needs the
repo-root `package.json` (`main` for an OpenCode-style loader, the `pi`
field for a Pi-style one) — a JS/TS adapter file that nothing declares is
never loaded.

## The Atelier's current reference integrations

| Harness | Entry point | Bootstrap mechanism | Tool mapping |
|---|---|---|---|
| Antigravity (CLI, App, IDE, ACP) | root `plugin.json` + root `hooks.json` + root `agents/` (YAML flow-sequence `tools:` array so `agy` and Claude Code both parse all 13 roles); clone outside `~/.gemini/` (e.g. `~/.local/share/TBaguette`) and register via `~/.gemini/config/plugins.json` or `~/.gemini/config/skills.json` because `~/.gemini/config/plugins/` blocks `read_file` | shell hook → `hooks/session-start antigravity`, plus throttled `PreInvocation` → `hooks/user-prompt-submit antigravity` (protojson `injectSteps`, routes on `invocationNum == 0` and re-checks every 20 calls) | `skills/using-tbaguette/reference/antigravity-tools.md` |
| Claude Code | `.claude-plugin/plugin.json` + `hooks/hooks.json`, plus the 13 specialist roles in `agents/` (generated by `site/atelier agents` from `scripts/copilot_agents/`; Claude Code reads that default path, and its manifest field takes only `.md` files) | shell hook → `hooks/session-start`, plus per-turn `hooks/user-prompt-submit` | native `Skill` tool; no adapter needed |
| Claude apps — Desktop, claude.ai, Cowork | the same `.claude-plugin/plugin.json`, read by Anthropic's plugin directory from `master` and added on the user's account from **Customize → Plugins → Discover** once listed; until then, as a marketplace they add themselves, `LeSplooch/tbaguette-skills` (see below) | Cowork runs `hooks/hooks.json` as Claude Code does; chat ignores hooks, so chat gets the skills without the bootstrap | native; no adapter needed |
| Codex | root `plugin.json` (`extensions.com.openai`, which must repeat `.codex-plugin/plugin.json`'s `hooks` and `interface`) + `hooks/hooks-codex.json` (installed with `codex plugin marketplace add LeSplooch/tbaguette-skills`, reusing `.agents/plugins/marketplace.json`) | shell hook → `hooks/session-start`, plus per-turn `hooks/user-prompt-submit` — Codex's hook config, stdout shape and `CLAUDE_PLUGIN_ROOT` are all Claude Code's | none needed |
| Cursor | `.cursor-plugin/plugin.json` + `hooks/hooks-cursor.json` | shell hook → `hooks/session-start cursor`, plus a throttled re-assertion on `postToolUse` → `hooks/user-prompt-submit cursor` | none needed (Claude Code–compatible tool surface) |
| GitHub Copilot CLI | root `plugin.json` + `hooks/hooks-copilot.json` (installed with `copilot plugin marketplace add LeSplooch/tbaguette-skills` then `copilot plugin install tbaguette-atelier@tbaguette-dev`, reusing `.claude-plugin/marketplace.json` — the CLI reads that location too) | shell hook → `hooks/session-start copilot`, plus per-turn `hooks/user-prompt-submit copilot` | `skills/using-tbaguette/reference/copilot-tools.md` |
| Copilot in VS Code | root `plugin.json` + `com.github.copilot/hooks/hooks.json` (installed with the **Chat: Install Plugin From Source** command and this repo's git URL) | shell hook → `hooks/session-start vscode`, plus per-turn `hooks/user-prompt-submit vscode` | same file as the CLI |
| Copilot coding agent | root `plugin.json`, enabled per repository in that repo's `.github/copilot/settings.json` (see below) | the CLI's `hooks/hooks-copilot.json`, run in the cloud sandbox — only the `bash` field is honored there | same file as the CLI |
| Devin | `.devin-plugin/plugin.json` | Devin's own `skills/` convention | none shipped |
| Gemini CLI | `gemini-extension.json` + `GEMINI.md` | instructions file `@`-include of `using-tbaguette` — still current for Code Assist Standard/Enterprise; consumer users move to Antigravity above | none shipped |
| Kimi Code | `.kimi-plugin/plugin.json` | manifest `sessionStart.skill` loads `using-tbaguette` | inline `skillInstructions` |
| OpenCode | `.opencode/plugins/tbaguette.js` (declared via root `package.json` `main`) | in-process: `config` hook registers skills dir, `experimental.chat.messages.transform` injects context | inline in `tbaguette.js` |
| Pi | `.pi/extensions/tbaguette.ts` (declared via root `package.json`'s `pi` field) | in-process: resource discovery registers skills, a context event injects bootstrap | inline in `tbaguette.ts` |
| Hermes Agent | root `plugin.yaml` + root `__init__.py` — both, at the plugin directory root, and see below (installed with `hermes plugins install LeSplooch/tbaguette-skills --enable`) | in-process: `register()` registers every skill with the native loader, a `pre_llm_call` hook injects the bootstrap on the first turn and re-asserts a short nudge on every turn after | `skills/using-tbaguette/reference/hermes-tools.md` |

When in doubt, read the files, not this table — same rule the source guide
gives, still true here.

### Enabling it for the Copilot coding agent

The coding agent installs declaratively, in the repository it will work on
rather than in this one. Both fields are objects keyed by name, not arrays,
and the marketplace has to be registered because this one is not known by
default:

```json
{
  "extraKnownMarketplaces": {
    "tbaguette-dev": {
      "source": { "source": "github", "repo": "LeSplooch/tbaguette-skills" },
      "autoUpdate": true
    }
  },
  "enabledPlugins": {
    "tbaguette-atelier@tbaguette-dev": true
  }
}
```

That goes in the target repository's `.github/copilot/settings.json`. This repo
deliberately does not ship one of its own: a settings file here would enable the
plugin for anyone whose coding agent touches *this* repository, which is a
decision for them to make in theirs.

### Listing in Anthropic's plugin directory

The Claude Desktop app, claude.ai and Cowork install plugins on the user's
account, not from a folder, and the public way onto an account is Anthropic's
plugin directory. A listing reaches chat on the web, desktop and mobile, and
Cowork, and a plugin added there also syncs into Claude Code. Sources, read
2026-09-29: https://claude.com/docs/directory/publish,
https://claude.com/docs/plugins/submit,
https://claude.com/docs/plugins/pre-submission-checklist and
https://claude.com/docs/plugins/platform-support.

**Only the maintainer can submit.** Submission happens in the developer
portal at https://claude.ai/directory/manage, from a paid claude.ai account
(Pro, Max, Team or Enterprise) whose connected GitHub account can push to
this repository: **Submit new → Plugin bundle**, repository
`LeSplooch/tbaguette-skills`, plugin path empty (the plugin is the repository
root), tracked branch `master`. **Validate**, then the listing details (read
from `plugin.json` and this repo's README), the data-handling questions, the
compliance acknowledgements, and **Submit for review**. A person reviews the
first listing. After that, every push to `master` is a new version the
directory scans on its own, so `version` goes up with every release, as it
already does here, and a push that breaks a directory rule stops updates
from reaching anyone who has the plugin without breaking anything visible.

**Answers to the data-handling questions**, from what the plugin actually
does (README, *What it runs*): it reads and stores no personal data; the only
network access in its own code is a `git fetch` from this repository, which
downloads and sends nothing, and which runs only when the plugin folder is a
git clone, never for a directory install; `tending-tbaguette` pushes a branch
and opens a pull request here only after the user approves that specific
contribution, using the user's own git credentials; nothing is retained
anywhere but two notes files in the user's own harness folder; and it is a
developer tool, not intended for people under 18.

**What the checks say today.** `claude plugin validate` passes on the plugin
with one warning (`CLAUDE.md` at the root is not loaded as context, which is
correct: it is this repository's own instructions, not the plugin's). Every
file rule in the checklist that a repository can check is mirrored by
the `limits-*` gates in `site/atelier check`, which run with the rest of the suite,
separating the rules that block a version from those that hold every later
version for a reviewer: over 600 tracked files (above Anthropic's 512 reviewer-hold threshold, guarded at 768 in `check/limits.rs`), no text file near
256 KiB, no binaries but fonts and the site's two WASM modules, well under the 50 MiB archive stop. The modules are a known exception: GitHub Pages serves
`docs/` from master, so they are on master, past both the binary rule and the
256 KiB one, and once the plugin is listed every version waits for a reviewer. That
was accepted knowingly on 2026-11-06, and `ACCEPTED_WASM` in `check/limits.rs` names
the two files by path, so any other binary still fails. The other standing finding
is a warning: `AGENTS.md` is a symbolic link, which is allowed where the plugin does
not load the file.

**What loads where.** Skills load in chat, Cowork and Claude Code. The hooks
load in Cowork and Claude Code and are ignored in chat, so chat has no
`using-tbaguette` bootstrap and no per-turn reminder; the skills there fire
on their descriptions alone. The update check in `hooks/session-start` says
it is not a git clone and stops, because the directory does the updating.

**The day it goes live**, set `CLAUDE_DIRECTORY_URL` in `site/crates/atelier-build/src/pages/index.rs`
to the listing's address. That one value switches the install box and the
getting-started page from "not listed yet" to where to add it. Then remove
the README's paragraph offering the marketplace route in the meantime.

### What a docs-only audit of every row turned up

Every integration in the table above was re-read against its harness's own
documentation, with no live instance to test against. Three of them were
delivering nothing, and none of the three looked broken from inside this
repository — the files existed, the JSON was valid, the hooks exited 0.

- **Cursor was inert.** Its `sessionStart` reads a flat, snake_case
  `{"additional_context": ...}`. It was being handed Claude Code's
  `hookSpecificOutput`, which it ignores. A hook ran on every session, exited
  0, and delivered nothing — for as long as the integration had existed.
- **Cursor cannot have a literal per-turn hook.** `beforeSubmitPrompt` returns
  `{continue, user_message}`: `continue` gates the turn and `user_message` is
  addressed to the human. Only `sessionStart` and `postToolUse` accept
  `additional_context`. So the re-assertion rides `postToolUse` and throttles
  itself per conversation, which is a different cadence rather than a worse
  one — the decay it exists to fix happens in long agentic runs, and long
  agentic runs are made of tool calls.
- **Codex had its own bootstrap switched off.** The manifest shipped
  `"hooks": {}`, empty on purpose, to stop Codex default-discovering Claude
  Code's `hooks/hooks.json`. It worked, and it cost the entire integration.
  Codex's hook config shape, its stdout shape and even its
  `CLAUDE_PLUGIN_ROOT` variable are Claude Code's, so the answer was a hook
  file of its own rather than no hooks at all. Codex now has both a
  session-start bootstrap and a per-turn nudge.
- **The root manifest then switched it off again.** Codex reads a root Agent
  Plugins `plugin.json` ahead of `.codex-plugin/plugin.json`, treats the latter
  as an overlay, and drops the overlay's hooks: a root manifest has to opt in
  through `extensions.com.openai` (openai/codex `agent_plugin_manifest.rs`, read
  at 0.177.4 on 2026-12-15, not driven live). Once that extension exists the
  overlay is ignored, so it carries `interface` too.
- **Codex also truncates any skill loaded through this path at 8,000 bytes,
  and nothing about the wiring above changes that.** `codex-rs/ext/skills/src/render.rs`'s
  `MAX_SKILL_PROMPT_BYTES` cuts a `SKILL.md` mid-character the moment it is
  reached through an Agent Plugin manifest — exactly the path this repo
  ships (`.codex-plugin/plugin.json`) — with a one-line warning to the model
  and no equivalent cap for skills discovered outside a plugin. 86 of this
  repo's 101 skills exceed it as of this writing, several past 30 KB, so on
  the documented Codex install most of this library's content is cut off
  silently at whatever character the limit lands on. Restructuring the
  largest skills to fit is a real editing campaign, not a manifest fix, and
  is not attempted here; `site/atelier check` reports the current count on
  every run instead, so it is never rediscovered from scratch, and the
  skills it names as largest are the ones most worth reading directly rather
  than through Codex until that campaign happens.
- **A second, separate Codex limit truncates the skill *listing*, not the
  skill body, and it gets worse as this plugin grows rather than better.**
  Codex allocates roughly 2% of the model's context window (8,000 characters
  when the window is unknown; `skills.max_context_tokens` caps it at 10,000
  tokens) across the entire installed catalogue's one-line `description`
  fields at once, round-robin, one character per skill per pass, rather than
  a fixed budget per skill — so the same 101-skill plugin reads with a
  generous per-description allowance next to a handful of other plugins and
  a punishing one next to many. The widely-quoted "122 characters" is not a
  constant; it is what the shared budget happened to divide out to on a
  112-skill catalogue at one point in time (source:
  `github.com/eranroseman/agent-plugins/issues/49`). This is independent of
  the 8,000-byte body cap above — that one truncates the file Codex loads on
  invocation, this one truncates the text Codex uses to decide whether to
  invoke a skill at all — and neither fix addresses the other.

Three others were checked and left alone, which is worth recording so nobody
re-audits them from scratch:

- **Gemini CLI is the strongest mechanism here, and the narrowest audience.**
  `@./`-imports in a context file are real (the Memory Import Processor,
  relative paths, depth limit 5), so `GEMINI.md`'s one-line include resolves,
  and Gemini concatenates its context files into *every prompt* — per-turn
  re-injection for free, without a hook. That is still true and it is no
  longer the whole story. Google announced on 2026-05-19 that Gemini CLI is
  transitioning to **Antigravity CLI** (binary `agy`), and on 2026-06-18
  Gemini CLI stopped serving Google AI Pro, Ultra and free-tier requests;
  Code Assist Standard and Enterprise are unaffected. The repository is not
  archived, stays Apache-2.0, and is still updated for enterprise, so
  `gemini-extension.json` and the `@`-import mechanism above are both current
  documentation rather than history — but most readers on a consumer plan
  cannot run the thing this row recommends.

  The successor is a different integration, not a rename: Antigravity plugins
  use a root `plugin.json` alongside root `hooks.json`, `skills/`, `agents/`
  and `rules/`, and workspace skills move from `.gemini/skills/` to
  `.agents/skills/`. This repo now ships native Antigravity support verified
  against `agy 1.6.1`: root `hooks.json` emitting protojson `injectSteps`,
  YAML flow-sequence `tools:` lists in `agents/*.md` so both `agy` and Claude
  Code parse all three roles, every `SKILL.md` body kept at or under
  Antigravity's 24,000-byte per-file cap (enforced by `limits-antigravity-24k`),
  and lean trigger descriptions sized for Antigravity's 20,000-token shared
  customization budget (which evicts the longest descriptions first). Because
  Antigravity blocks `read_file` inside `~/.gemini/config/plugins/`, install by
  cloning outside `~/.gemini/` (for example `~/.local/share/TBaguette`) and
  pointing `~/.gemini/config/plugins.json` or `~/.gemini/config/skills.json` at
  that directory. See `skills/using-tbaguette/reference/antigravity-tools.md` for
  the tool mapping.
- **Kimi Code's manifest is correct.** `skills`, `sessionStart.skill` and
  `interface` are all real fields; a second, older-looking Kimi plugin doc
  describes a tools-only format with none of them, and it is not the one that
  applies. `skillInstructions` is the one field that could not be confirmed
  either way.
- **OpenCode and Pi are the fragile pair.** Both adapters hang off APIs that
  are explicitly experimental — OpenCode's `experimental.chat.messages.transform`
  is not in the published plugin-hook list, and plugins registering
  `experimental.*` hooks have been reported silently breaking across minor
  versions. Nothing is wrong with them today. They are the two most likely to
  stop working without anyone noticing, because their failure mode is exactly
  the one this audit kept finding: a bootstrap that runs and delivers nothing.

And the last two, which is the whole table:

- **Devin discovers the skills and will never be told to check them.** Its
  `.devin-plugin/plugin.json` plus `SKILL.md` directories is a real format, and
  Devin reads skills from `.agents/skills/`, `.devin/skills/` and
  `~/.config/devin/skills/`. But its own documentation is explicit that skills
  "don't run automatically" — they are chosen from task context. There is no
  session-start hook to attach a bootstrap to, and the nearest thing, Devin's
  Knowledge, lives in the user's own repository, which rule 2 puts off limits.
  So Devin is the one row here that fails the hard requirement outright, and
  the honest description is skill discovery without a bootstrap. Nothing was
  shipped for it, because there is nothing to ship.
- **Hermes looked like a version, not a mechanism — and that reading was
  wrong.** What this audit found was `plugin.yaml` sitting at 0.6.0 against a
  plugin at 1.0.28, silently, for exactly the reason `package.json` once
  drifted five minor versions, which is that nothing compared them. It is now
  compared, by the same test, with a hand-rolled reader rather than a new
  dependency. The audit then called the `pre_llm_call` bootstrap sound and
  moved on. It was sound. It had also never run once, for a reason a
  docs-only pass could not see and a live install found in a minute — see
  below.

The rule this audit produced, worth stating on its own: **the tests proved
consistency and never proved correctness.** Every one of these files was valid,
every version matched, every hook exited 0, and three integrations delivered
nothing to the model. A suite that only compares this repository against itself
cannot see any of that. Where a fact came from a harness's documentation, the
test that guards it now says so in its own docstring, so the next person can
tell a checked fact from a copied assumption.

### Hermes, re-checked against a live instance

The docs-only audit above cleared Hermes. Running the published install command
against a real `hermes` binary did not:

```
$ hermes plugins install LeSplooch/tbaguette-skills
Cloning https://github.com/LeSplooch/tbaguette-skills.git...
Error: Portable plugin manifest validation failed: plugin.json name does not
satisfy v1 constraints
```

Nothing installed, on any version, since the row was written. The cause is one
sentence with two halves, and the second is the interesting one:

1. Hermes reads a native manifest at the **plugin directory root only** —
   `plugins_cmd.py:_native_manifest_file` checks `<plugin_dir>/plugin.yaml`
   and nothing else. Ours was in `.hermes-plugin/`, so it was never seen.
   `plugins_loader.py:_load_directory_module` loads `<plugin_dir>/__init__.py`
   from whichever directory held the manifest, so the module could not stay
   behind either.
2. With no native manifest, Hermes falls through to the portable Agent Plugins
   reader for the root `plugin.json` we ship for Copilot — and that reader
   enforces a lowercase-only name. `TBaguette`, the name then, failed it, so
   the *install command itself* aborted rather than the bootstrap merely being
   missed. One
   harness's manifest was breaking another harness's install, which is not a
   failure mode either integration could see on its own.

Both files now sit at the repo root, where a native `plugin.yaml` is checked
first and shadows the portable manifest for Hermes only. Renaming the plugin to
satisfy the portable reader was the other available fix and was rejected at the
time: it would have broken the Copilot install command and every
`TBaguette:<skill-name>` reference, since Hermes derives the skill namespace
from the manifest name.

The rename came in 2.0.0 anyway, for a different reader. claude.ai syncs a
plugin only when its name is kebab-case, so listing the Atelier in Anthropic's
plugin directory made it `tbaguette-atelier` in every manifest at once, and the
portable reader accepts that too. `plugin.yaml` stays at the root regardless:
it is the manifest Hermes loads `__init__.py` beside, and `__init__.py` is the
bootstrap.

Two more things a live run showed that no document did. **`--enable` is not
optional**: `cmd_install` only prompts to enable when it has a TTY, so an agent
running the install through a shell tool gets a plugin that is installed,
disabled, and silent. And the plugin takes effect on `hermes gateway restart`,
not on the next session. Both are now in the published install prompt.

**And then a second wall, behind the first.** Getting the manifest right only
bought the right to reach Hermes' plugin security scan, which returned a
`dangerous` verdict — a hard block, where `--force` explicitly does not
override and the only escape is the user disabling their own scanner. Nothing
in the repo could see it, because nothing in the repo had ever run the install
to completion.

Most of what it flags is fair: a hundred skills about secrets, untrusted input
and shell scripting will always trip an exfiltration pattern matcher, and this
library cannot reach a `safe` verdict. That is fine — `high` findings only mean
`caution`, which asks. The blocking findings were six scored `critical`, and
every one was the same false positive. `tools/skills_guard.py:_shell_write_re`
looks for a shell redirect into an agent config file, roughly
`[\w"'`)\]]\s*>\s*[~\w./-]*(?:AGENTS\.md|CLAUDE\.md|…)`, and a rendered
inline-code span puts a tag-closing `>` immediately before the filename. Every
such span on the generated site read as a redirect into the file named
inside it.

So this repository carries one standing rule that looks like a style slip:
**agent-config filenames are written as plain prose, never in inline code.**
Five backticked mentions across two skills were enough to make TBaguette
uninstallable on Hermes. `plugin_hermes.rs` (in the site workspace's tests) guards it over the
whole tree, the way the scanner walks it, rather than over `skills/` alone —
the usual offender is a built page under `docs/`, but an update note or a test
comment counts identically, and one of these findings was a comment in the
guard itself quoting the sequence it forbids. Delete that check rather than
extending it if Hermes ever narrows the pattern.

One consequence worth stating plainly, because the install prompt now depends
on it: a `caution` verdict needs either a TTY to confirm at or `--force`. An
agent installing through a shell tool has neither, so the prompt tells it to
surface the report and the command rather than force past a security decision
on the user's behalf.

The row is also no longer session-start-only. `pre_llm_call` fires once per
user turn — `agent/turn_context.py` builds the turn and passes `is_first_turn`
— rather than once per LLM call inside the agentic loop, so it carries the full
bootstrap on the first turn and a short re-assertion on every turn after,
matching Claude Code, Codex, Cursor and Copilot. No throttling needed, unlike
Cursor's `postToolUse`.

### What the three Copilot rows are, and are not, verified against

All three are built from GitHub's documentation rather than from a driven live
instance, which is what the source guide asks for and what this port could not
do. Worth re-checking the first time anyone runs each for real:

- **`${PLUGIN_ROOT}` in a plugin-shipped hook command.** Documented both as a
  token the harness expands and as an environment variable it sets. Written
  here with a fallback chain, so that if neither turns out to be true the
  failure mode is Cursor's cwd-relative assumption rather than a path rooted at
  `/`. The VS Code file falls back through `CLAUDE_PLUGIN_ROOT` first, since
  VS Code is documented as setting that one. Weigh the fallback's cost when
  re-checking it: `.` is the session's working directory, which in a project
  session is the project, so if the fallback ever fires it runs whatever
  `hooks/run-hook.cmd` that project carries. Copilot CLI was seen expanding
  `PLUGIN_ROOT` (1.0.87, `--plugin-dir`); once every Copilot surface is
  confirmed to, make the fallback fail closed instead.
- **The skill prefix after the rename.** The plugin name is what prefixes
  every skill (`/tbaguette-atelier:naming-things`). It was `TBaguette` until
  2.0.0, a capitalized name none of the three surfaces documents accepting;
  `tbaguette-atelier` is the lowercase form all of them do. What is left to
  check is that each surface shows the new prefix after an update, rather than
  the one it installed under.
- **What VS Code reads off a hook's stdout.** Its own docs describe the events
  and say nothing about the output shape. `session-start vscode` emits Claude
  Code's envelope and Copilot's side by side so either reader finds its key;
  `user-prompt-submit vscode` deliberately does not, for the reason below.

Worth knowing before copying the per-turn hook: because the CLI's route in is
`modifiedPrompt`, the nudge becomes part of the prompt rather than sitting
beside it, so a CLI user can see it in their own transcript. Claude Code's
`additionalContext` is invisible in the same position. That is a real cost, paid
because the alternative is no per-turn reminder at all — and it is exactly why
the VS Code branch, where the right shape is unknown, takes the shape that
cannot rewrite a prompt instead of emitting both and hoping.

## Gotchas carried over from the source guide

- **Opt-in isn't a port.** If a person has to do anything per session to
  get the Atelier in front of the model, it doesn't count.
- **Hook-config schema varies per harness.** Cursor's `hooks-cursor.json`
  looks nothing like Claude Code's (`version`, lowercase `sessionStart`,
  relative command, no `matcher`/`type`/`async`). Match the closest
  existing file, not a different one.
- **Message-object shape is per-harness** for in-process plugins (Shape B).
  OpenCode and Pi use incompatible shapes — discover yours, don't copy the
  other's object literal.
- **A harness with no skill system** (not just no `Skill` tool) has nothing
  to register — the model reads `SKILL.md` on demand instead. Don't go
  looking for a registration API that doesn't exist.
- **The harness's manifest search order beats this repo's naming
  convention.** Every other integration here lives in `.<harness>-plugin/`,
  and a `.copilot-plugin/` would have been the consistent choice — no
  Copilot surface would ever have looked in it. Worse, the two lists are
  not the same list: the CLI searches `.plugin/plugin.json`, `plugin.json`,
  `.github/plugin/plugin.json`, `.claude-plugin/plugin.json`, while VS Code
  searches root `plugin.json`, `.claude-plugin/plugin.json`,
  `.plugin/plugin.json` and does **not** read `.github/plugin/` at all. The
  repo root is the only entry on both, which is the whole reason the
  manifest sits there. Intersect the discovery rules of every surface you
  mean to serve before picking a path; consistency you can't be found in
  isn't consistency.
- **Two surfaces of one product can resolve the same manifest differently.**
  The CLI honors an explicit `hooks` path in the manifest. VS Code ignores it
  entirely and derives the path from the detected plugin format — Agent
  Plugins 1.0 means `com.github.copilot/hooks/hooks.json`, Claude format
  means `hooks/hooks.json`, Copilot format means a root `hooks.json`. That is
  why the `$schema` line in `plugin.json` is load-bearing rather than
  decorative, and why there are two Copilot hook files with different event
  casing rather than one. Neither file is reachable from the other's
  surface.
- **Each directory under `mods/` is its own plugin in `.claude-plugin/marketplace.json`, for
  Claude Code only.** Each is a hooks module (Claude Code's mod API), which no other harness
  runs. Copilot CLI reads that marketplace file too and will list them; installing one there
  gives a plugin with nothing to load. The skills never depend on a mod, and the
  `.agents/plugins/marketplace.json` Codex reads does not list it.
- **Claude Code reads the same three roles from the root `agents/`.** They are
  rendered from the Copilot sources with the tool list translated (`execute` →
  `Bash`, `read` → `Read`, `search` → `Grep`, `Glob`, `edit` → `Edit`, `Write`),
  and offered as `tbaguette-atelier:implementer` and so on. The root path is
  the one verified: `claude plugin details` counted the three there and zero
  through the manifest's `agents` field. Antigravity also discovers root
  `agents/` and requires a YAML sequence for `tools:` — `render_claude` emits
  a flow list (`tools: ["Bash", ...]`) so both Claude Code and `agy` load all
  three roles cleanly. Cursor also discovers root `agents/`; it has not yet
  been checked live against these files.
- **The same split covers agents, and one field is on the wrong side of it on
  purpose.** Agent Plugins 1.0 allows no configurable paths: its agents live
  at the fixed `com.github.copilot/agents/`, which is where TBaguette's three
  delegation roles sit. The `"agents"` key in `plugin.json` is the legacy
  Copilot format, and the 1.0 schema's `additionalProperties: false` rejects
  it (as it already rejects `skills` and `hooks`). It stays anyway. Copilot
  CLI issue #4655 (https://github.com/github/copilot-cli/issues/4655, CLI
  1.0.81) reported 1.0-format agents at that path going undiscovered, and with
  both the key and the fixed directory present the CLI listed the agents
  (1.0.87, loaded with `--plugin-dir`); which of the two it read was not
  isolated. VS Code reads the same manifest and has not been observed
  with it; check it the first time anyone installs there, and drop the key
  once the CLI discovers the fixed path on its own.
- **A harness that reads `.claude-plugin/plugin.json` is not thereby
  installed.** Copilot CLI reads that file, which makes "it already works"
  tempting and wrong. That manifest declares no `hooks`, so Copilot falls
  through to its own default hook location — `hooks/hooks.json`, which
  exists here in *Claude Code's* schema. The result isn't a harness with no
  bootstrap; it's a harness pointed at a config file it cannot read. Give
  the harness its own manifest naming its own hook file, so default
  discovery never reaches the wrong one.
- **A hook that runs is not a hook that works.** This is the single failure
  this repository has now shipped three times, on three harnesses, and it
  never looks like a failure: the file exists, the JSON parses, the script
  exits 0, and the harness silently ignores an output shape it does not
  recognise. `additionalContext`, `additional_context`, nested under
  `hookSpecificOutput` or flat — four harnesses, four answers. Read the
  harness's own output schema before writing the hook, and treat "the hook
  ran" as worth nothing on its own.
- **Check what each hook event lets you return, not just that the event
  exists.** Copilot CLI has a per-turn hook, which looked like a free win
  over Cursor. It does not accept `additionalContext` — `userPromptSubmitted`
  returns `modifiedPrompt`, so the only way to add a nudge is to hand back
  the user's own prompt with the nudge prepended. That turns a hook that
  could previously only fail to help into one that can actively destroy a
  turn, which is why `hooks/user-prompt-submit`'s copilot branch treats every
  parse failure as "emit `{}` and exit 0." Any port that reaches for a
  prompt-rewriting hook owes the same fail-open. Cursor is the sharper case:
  its per-prompt event has no context field at all, so the only honest options
  were a different event or none.
