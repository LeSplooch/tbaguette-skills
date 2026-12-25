# guard

A Claude Code mod that enforces runtime quality-gate integrity in-process without spawning external
processes on every tool call. It blocks git hook bypass flags (`--no-verify`, `core.hooksPath`,
`HUSKY=0`), protects existing linter, formatter, and typecheck configuration files from silent
weakening across both file-edit tools and shell mutations, and offers an opt-in hard block on
catastrophic destructive commands. It pairs with TBaguette's `hardening-agent-runtimes` skill.

## Install

At the prompt of a terminal session:

    /plugin install guard --marketplace LeSplooch/tbaguette-skills

From a shell:

    claude plugin install guard --marketplace LeSplooch/tbaguette-skills

In the desktop app: click + next to the prompt box, then Plugins, Add marketplace with
`LeSplooch/tbaguette-skills`, then Add plugin.

## Use

    /guard                       show guard mode, unlocked configs, and session block count
    /guard allow-once            permit the next single blocked call through once
    /guard unlock <path>         unlock a protected config file for this session
    /guard lock <path>           re-lock a previously unlocked config file
    /guard destructive on        enable hard blocking of catastrophic destructive shell commands
    /guard destructive off       disable destructive command blocking
    /guard off                   pause guard for this session
    /guard on                    resume guard for this session

Only a person typing `/guard` directly at the terminal, through Remote Control, or in a desktop
surface can grant a one-shot allowance, unlock a configuration file, or change guard mode. No tool
is registered for the model, and denial messages returned to the model never mention override
commands so they cannot leak bypass instructions into the transcript.

## How it behaves

- **Hook-bypass blocking.** Inspects shell commands with a heredoc-aware tokenizer so commit
  messages or inline documents mentioning flags do not trigger false positives, while blocking
  `git commit/push/merge/rebase/cherry-pick/am --no-verify`, `git commit -n`,
  `git -c core.hooksPath=...`, `git config core.hooksPath`, and `HUSKY=0` / `LEFTHOOK=0` /
  `OVERCOMMIT_DISABLE=1`.
- **Existing config protection.** Refuses modifications to already-existing linter, formatter,
  typecheck, and hook files (`eslint.config.*`, `.eslintrc*`, `.prettierrc*`, `biome.json`,
  `ruff.toml`, `rustfmt.toml`, `clippy.toml`, `.golangci.yml`, `tsconfig.json`, `.githooks/*`, and
  siblings) across `Edit`, `Write`, `MultiEdit`, `NotebookEdit`, and shell writes (`>`, `>>`,
  `sed -i`, `tee`, `rm`, `mv`, `cp`). Creating a brand-new config that does not exist yet is
  allowed.
- **Opt-in destructive command block.** Disabled by default to avoid breaking routine workflows;
  `/guard destructive on` blocks `rm -rf /|~|.`, `git reset --hard`, `git clean -f`, force-pushes
  without lease to `main`/`master`, and inline `DROP DATABASE`/`DROP TABLE`/`TRUNCATE` CLI calls.
- **Fail-closed error handling.** If the guardrail check throws before handing off to the engine,
  the call is refused rather than silently allowed through.

The mod API is early access, and nothing in the skills depends on this mod.
