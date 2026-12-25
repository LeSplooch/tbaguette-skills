# TBaguette's Atelier

120 skills for your coding harness — judgment calls, code
comprehension, change discipline, testing, debugging, systems design, defensive
security, communication, and tooling. Every one is project-agnostic, stack-agnostic,
and language-agnostic, so the same skill works whether you're in a Rust firmware repo
or a Ruby monolith.

**[Browse them all → lesplooch.github.io/tbaguette-skills](https://lesplooch.github.io/tbaguette-skills/)**

That's the fastest way to see what's actually in here — searchable, organized by
category, every skill readable in full.

## Install

### Antigravity

Clone outside `~/.gemini/` (Antigravity blocks `read_file` inside `~/.gemini/config/plugins/`), then register that directory in `~/.gemini/config/plugins.json` or `~/.gemini/config/skills.json`:

```bash
[ -d ~/.local/share/TBaguette/.git ] && git -C ~/.local/share/TBaguette pull || git clone https://github.com/LeSplooch/tbaguette-skills.git ~/.local/share/TBaguette
```

Native `hooks.json` wires `SessionStart` and throttled `PreInvocation` reminders automatically, all 13 specialist agents in `agents/` parse cleanly, every `SKILL.md` fits under the 24,000-byte per-file cap, and trigger descriptions are sized to stay inside the 20,000-token customization budget. See `skills/using-tbaguette/reference/antigravity-tools.md` for details.

### Folder-based skills directory

For harnesses that read a local skills directory (macOS, Linux, or Windows in WSL / Git Bash — bash, zsh, and fish all verified):

```bash
[ -d ~/.claude/skills/TBaguette/.git ] && git -C ~/.claude/skills/TBaguette pull || git clone https://github.com/LeSplooch/tbaguette-skills.git ~/.claude/skills/TBaguette
```

Windows, native PowerShell (5.1 or 7+ — the default terminal since Windows 10):

```powershell
if (Test-Path "$HOME\.claude\skills\TBaguette\.git" -PathType Container) { git -C "$HOME\.claude\skills\TBaguette" pull } else { git clone https://github.com/LeSplooch/tbaguette-skills.git "$HOME\.claude\skills\TBaguette" }
```

Restart or reload your harness (using its plugin-reload command if it has one). It loads as the `tbaguette-atelier@skills-dir` plugin — invoke any skill directly (`tbaguette-atelier:formidable`, `tbaguette-atelier:knowing-when-to-stop`, ...) or let them trigger automatically when your situation matches. Run the same command again later to pull updates in place.

New to it? **[Getting started](https://lesplooch.github.io/tbaguette-skills/getting-started/)** is the first session in the order you actually hit it: the reload, why the conversation you installed from is the one that won't pick it up, how to prove it landed, six skills worth trying on purpose, and what to check when nothing seems to be happening.

Both commands only ever touch that single clone folder — neither can alter, merge into, or overwrite any other skill or plugin you already have. `git clone` refuses outright if that exact path already exists and isn't empty or a clone of this repo, so a name collision fails loudly instead of silently overwriting something. `verify/test_install_command.py` (stdlib-only Python, no bash required to *run* the test) proves this against four scenarios (fresh install, re-run, an empty pre-existing directory, and a real collision), then cross-checks the literal bash command above against every POSIX-ish shell it finds on the build machine — bash, zsh, fish, and sh. The same scenarios run in `cargo test` too, not just asserted here. The PowerShell command isn't machine-tested the same way (no PowerShell runtime in this project's build) — it's verified by careful construction against documented `Test-Path`/`git` behavior instead, which the verify-install page is upfront about rather than overclaiming. Read the full walkthrough, the exact test source, and a Command Prompt equivalent too at [lesplooch.github.io/tbaguette-skills/verify-install](https://lesplooch.github.io/tbaguette-skills/verify-install/).

### Account-synced chat apps

Account-synced desktop and web chat apps don't install from a local folder — they install plugins on your account from their plugin directory, so cloning locally won't make these skills show up there. Where supported, you can add this repository directly as a GitHub marketplace: `LeSplooch/tbaguette-skills`.

Where hooks are supported, the hooks under [What it runs](#what-it-runs) load automatically; chat-only surfaces ignore them and fire skills when a task matches rather than checking before every reply.

### Other harnesses

This same repo also ships integrations for Codex, Cursor, Devin, GitHub Copilot in all three of its forms — the CLI, VS Code, and the coding agent — plus Gemini CLI, Hermes, Kimi Code, OpenCode, and Pi — see [`PORTING.md`](PORTING.md) for what each one loads and how, plus [`README.opencode.md`](README.opencode.md) and [`README.kimi.md`](README.kimi.md) for the two with enough surface to need their own page.

Those installs differ in kind, not just in path — a plugin command here, an extension install there, a line in a config file somewhere else — so rather than a dozen recipes, the [site's install box](https://lesplooch.github.io/tbaguette-skills/) carries one prompt you paste into whichever harness you use. It works out which harness it's in and takes the matching route: clone-or-pull into its skills folder, hand off to the harness's own install command, show you the config line and ask before touching it, or — when it can't identify a directory its harness actually reads — stop and ask, rather than inventing a path. Only the folder-based POSIX command is one this repo can machine-verify, which is exactly why the prompt is written to discover the rest instead of asserting them.

## What's in it

- **`formidable`** — design craft for every UI stack: web, native mobile, desktop,
  terminal, CLI output, game HUD, embedded/e-ink, XR, email, print, voice, dense data.
  Takes the surface past what was asked, measured against the best shipped work in
  the same domain rather than against the project's current state.
- **Judgment and meta** — calibrating confidence, red-teaming your own work, knowing
  when to stop, and `karen-and-the-manager`, a persona-forced pass that refuses to be
  satisfied until it's found everything.
- **Planning and delegation, reading code, landing changes, testing, debugging,
  designing systems, defensive security, finishing and proving, communicating,
  environment and tooling** — 10 more categories, 105 more skills. Full
  breakdown in [`CATALOG.md`](CATALOG.md) or, better, on the site above.

## Mods

A skill changes what your agent knows to do. A mod changes your harness itself (for
harnesses implementing the plugin mods API). Each installs on its own from the same
marketplace, and no skill depends on one.

| Mod | What it does |
|---|---|
| `climb` | Runs your check after every turn and queues the next iteration until it passes or a stop condition fires |
| `watch` | Waits on a usage ceiling or a check command with no model running, and tells the session once |
| `orders` | Keeps a session's standing orders and puts them back in front of the model after every compaction |
| `claim` | Refuses sweeping git commands while files another writer changed are still dirty |
| `rest` | Pauses every session on the machine at its next tool call, and resumes each where it stopped |
| `meter` | One status line for context, rate limits and cost, each figure marked measured or estimate |
| `moves` | Keeps the moves a run set aside, hands them back as the closing question, and leaves what you did not pick one press away |
| `guard` | Blocks git hook bypasses (`--no-verify`, `core.hooksPath`), protects existing linter/typecheck configs, and optionally stops destructive shell commands |
| `check` | Runs your project's typechecker or linter once at Stop after edits settle, with a single-retry loop guard |
| `canvas` | Opens an offline authenticated Plan Canvas or Shadow-DOM UI Canvas and delivers verdicts and edits back into the session |

    /plugin install <mod> --marketplace LeSplooch/tbaguette-skills

Each has its own page under [Mods](https://lesplooch.github.io/tbaguette-skills/mods/) on the site.

## CLI tools & security

`site/atelier` ships a single-binary Rust CLI for local workflows: `doctor` (cross-harness diagnostics and secret-redacting MCP drift audit), `consult` (offline skill/agent/mod recommender), `pack` (portable packs including `codex-lean` under 8 KB per skill), `agents --target ...` (8-target least-privilege agent compiler), `vault` (local knowledge/handoff vault with stdio MCP server), `worktree` (non-destructive merge-tree conflict inspection and safe cleanup), `rules init`, and `canvas` (hardened offline Plan Canvas & UI Canvas). See [`SECURITY.md`](SECURITY.md) for the trust model and [`manifests/harnesses.json`](manifests/harnesses.json) for the cross-harness compliance matrix.

## What it runs

Nearly all of this is text: skill files the model reads when a task matches. The
parts that go further are listed here, so nothing about them is a surprise.

- **At session start**, `hooks/session-start` adds the text of `using-tbaguette` to
  the conversation. If the plugin folder is a git clone, which is what the install
  commands above create, it also runs `git fetch origin master` against this
  repository and tells the model whether an update is waiting. That fetch is the
  only network call in the plugin's own code, and it downloads without sending
  anything. When the plugin folder isn't a git clone, which is the case for a
  plugin added from Anthropic's directory, the check says so and stops.
- **On each prompt**, `hooks/user-prompt-submit` adds a short reminder to check the
  skills before replying. On harnesses with per-prompt hooks it reads your prompt, locally, and names the
  skills it seems to match; nothing leaves your machine. If the prompt may set a standing
  instruction, it points the model at where to record one. On Copilot CLI, which only
  lets a hook rewrite the prompt, the reminder is prepended to what you typed.
- **When a subagent starts**, on harnesses with a subagent-start hook, `hooks/subagent-start` gives it the same
  rule once.
- **On every tool call**, on harnesses with a post-tool-use hook, `hooks/post-tool-use` counts calls since the
  last skill check and re-asks every 40. It keeps one small counter file per session
  under `$TMPDIR/tbaguette-nudge/`, and the system's temp cleanup removes them.
- **`keeping-tbaguette-current`** acts on that update check. It fast-forwards a
  git-clone install only when the clone has no local changes, tells you what
  changed, and appends a line to `tbaguette-update-log.md` in your harness's own
  user directory (outside the plugin directory).
- **`tending-tbaguette`** saves lessons worth contributing to a candidate queue in
  your harness's user directory (for example `~/.local/state/tbaguette/candidates.md`). It forks, pushes, or opens a pull request
  against this repository only after you say yes to that specific contribution.

Where a harness doesn't run plugin hooks, the first two items don't happen and the
skills are just text. Chat-only web and desktop apps are one of those.
A plugin added from a marketplace directory is updated by that directory, not by
`keeping-tbaguette-current`.

## This repo is also the site's source

`docs/` is the generated static site (GitHub Pages serves it straight from there).
`skills/` is the actual plugin content. Edit a skill, then:

```bash
site/build.sh
```

regenerates the whole site: it builds the WASM front end into `docs/assets/` and then the
pages. Contributing needs a Rust toolchain ([rustup](https://rustup.rs) reads
`rust-toolchain.toml` and fetches the version it pins), and rebuilding the front end needs two
more things, once per machine:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.128 --locked
```

When the front end did not change, `site/atelier build --base-path /tbaguette-skills` rebuilds
just the pages with `cargo` alone. `site/atelier check` runs every repository gate (manifests,
frontmatter, the catalog, cross-references, the plugin directory's file rules, and whether the
WASM modules still match their sources), and
`cargo test --manifest-path site/Cargo.toml --workspace` runs the full test suite. Design
rationale — the palette, the content schema, why it looks like a bakery — is in
[`superpowers/specs/2026-08-13-tbaguette-showcase-design.md`](superpowers/specs/2026-08-13-tbaguette-showcase-design.md).

No setup step after cloning beyond one build: `site/build.sh` wires the git hooks
itself, first thing, every time it runs, unless `core.hooksPath` already points
somewhere you chose.

The hooks live in [`.githooks/`](.githooks/pre-commit). `pre-commit` regenerates the
site before every commit, unconditionally — including a CSS- or skills-only change,
which is still "the site was updated." It exists because that got missed manually once:
a styles-only commit shipped without regenerating, leaving the header's own "Updated"
timestamp pointing at the previous commit instead of itself. It refuses the commit when the
WASM modules are older than their sources, and names `site/build.sh`. `pre-push` refuses a push
to `master` whose skill graph (the Crumb) no longer matches the skills in the same commit, or
whose modules no longer match their sources, which
catches the routes around the first hook: a commit made with hooks off, a merge, a
regeneration from edits nobody staged. `site/atelier crumb-check REV [--live]` and
`site/atelier wasm-stamp check REV` run the same checks by hand, `--live` against the deployed site.

It needs wiring because git will not read it otherwise: hooks come from `.git/hooks` by
default, and `core.hooksPath` — the setting that redirects it — is local to each clone
and cannot be committed. That is deliberate on git's part, since a repository able to
install its own hooks is a repository that runs code on `git clone`. Nothing can change
that; what `site/build.sh` does is make the wiring happen
the first time you build here, rather than the first time somebody remembers. To do it
by hand instead:

```bash
git config core.hooksPath .githooks
```

## Licence

TBaguette's Atelier is free software under the
[GNU General Public License, version 2](LICENSE). Copyright © 2026 LeSplooch.

That choice is load-bearing rather than decorative. The library is only as good as
what it absorbs from real work, so the terms are the ones that keep improvements
flowing back instead of accumulating privately in a hundred separate installs. If you
change a skill and pass that changed copy on to anyone, GPLv2 requires you to pass on
the source under these same terms.

Upstream contribution is a step further than the licence compels, and it is how this
repo expects to be used anyway: the `tending-tbaguette` skill turns a lesson learned
while using the Atelier into a pull request here, so it reaches everyone else the next
time `keeping-tbaguette-current` runs.

This program is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A
PARTICULAR PURPOSE. See the GNU General Public License for more details.
