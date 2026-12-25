# check

A Claude Code mod that runs one polyglot compile, typecheck, or lint pass when a turn finishes
after code edits — never on every individual file edit, and never in an infinite loop. It detects
Rust (`cargo check`), TypeScript (`tsc --noEmit`), Biome (`biome check`), Python (`ruff check`),
and Go (`go vet`), skips build and vendor folders, and guards against Stop loops with a strict
single-retry cap. It pairs with TBaguette's `confirming-before-claiming-done` skill.

## Install

At the prompt of a terminal session:

    /plugin install check --marketplace LeSplooch/tbaguette-skills

From a shell:

    claude plugin install check --marketplace LeSplooch/tbaguette-skills

In the desktop app: click + next to the prompt box, then Plugins, Add marketplace with
`LeSplooch/tbaguette-skills`, then Add plugin.

## Use

    /check              show active check command, edited file count, and last result
    /check now          run the detected or custom check command immediately
    /check set <cmd>    override auto-detection with an explicit shell command
    /check clear        return to automatic toolchain detection
    /check off          pause automatic Stop checks for this session
    /check on           resume automatic Stop checks for this session

Only a person typing `/check` directly can set a custom command, trigger a manual run, or switch
the gate off or on. Setting a custom command lets you pin any project-specific fast check when
a workspace mixes multiple languages or uses a custom runner.

## How it behaves

- **Batch at Stop, never per edit.** Tracks edited source files during a turn (ignoring
  `node_modules/`, `target/`, `vendor/`, `dist/`, `build/`, `.venv/`, and `.git/`) and runs the
  check once when the turn tries to stop, avoiding redundant mid-edit compilation overhead.
- **Direct local tool binaries.** Prefers local `./node_modules/.bin/*` or installed toolchain
  binaries (`cargo`, `tsc`, `biome`, `ruff`, `go`) without invoking remote package downloaders.
- **Single-retry `stop_hook_active` guard.** On the first failure in a user turn, blocks stop
  once and hands the concise error tail back so the model can repair the break immediately. If
  the check still fails on the retry turn (or `stop_hook_active` is already set), the mod lets
  the turn stop cleanly and toasts the failure instead of trapping the session.
- **Clean pass resets the cycle.** A passing check clears the pending edited-file set and resets
  the retry guard automatically.

The mod API is early access, and nothing in the skills depends on this mod.
