---
name: portable-shell-scripting
description: Use when writing or reviewing shell scripts, fixing shell portability, quoting or word-splitting bugs, silent failures, drifting `cd` state, process killing by pattern, wait loops, or piping state-changing commands into `head`, `tail`, or pagers. Covers `set -e` pitfalls, pipeline exit status, subshell variable loss, loop stdin theft, working-directory leaks, cleanup traps, POSIX sh vs bash-isms, GNU vs BSD tools, and when to outgrow shell.
---

# Portable shell scripting

## Overview

Shell expands text and then splits and globs the result; quoting is not politeness, it is the mechanism that turns that off. `set -e` is a seatbelt with documented holes rather than error handling, and the shell you tested in is rarely the shell that will run the script.

## When to use

- Writing a script that runs somewhere you do not control: a CI runner, a container image, a BSD or Alpine host, a colleague's laptop
- A script fails only in CI, only on macOS, or only for one person
- Symptoms: `[: too many arguments`, `unbound variable`, `bad substitution`, a loop whose variables are unchanged afterwards, `rm` treating a filename as an option
- Auditing a script that outgrew its one-off origin

Not for: deciding whether the automation should exist at all (`automating-repetition`), or pinning the tools it invokes (`reproducible-environments`).

## Quoting, splitting, globbing

An unquoted expansion is split on `IFS` (space, tab, newline) and every resulting field is then glob-expanded against the filesystem. Quote every expansion and treat an unquoted one as a deliberate, commented request for splitting.

| Form | Behavior |
|---|---|
| `"$@"` | Each argument stays one word; an empty list expands to nothing. The only correct argument forwarding. |
| `$@`, `$*` | Split and globbed. `"$*"` joins into one word with the first `IFS` character. |
| `x=$y`, `case $y in` | The two contexts that never split. Quoting is optional there, and harmless. |
| `[ $x = y ]` | A syntax error when `$x` is empty or contains a space. Write `[ "$x" = y ]`. |
| `for f in *.log` | POSIX leaves the literal `*.log` when nothing matches; guard with `[ -e "$f" ] \|\| continue`. |

`set -u` turns a typo'd variable name into an error instead of an empty string; pair it with `${1:-}` for genuinely optional parameters.

## Know which shell is actually running

`#!/bin/sh` is dash on Debian-family systems, busybox ash on Alpine, and bash in POSIX mode elsewhere. Writing bash while declaring `sh` is the most common portability failure in existence, and it passes on the author's machine every single time.

Not POSIX: arrays, `[[ ]]`, `+=`, `$'...'`, `${x^^}`, `<(...)`, `set -o pipefail`, `echo -n` and `echo -e`. Use `printf '%s\n'` for anything but a literal flagless string. `local` is universal in practice and still not standardized.

Commit in the shebang and hold to it: `#!/usr/bin/env bash` with bash features, or `#!/bin/sh` with the POSIX subset only. Verify by running the script under `dash` or `busybox sh` in CI and by linting with the dialect set explicitly — never by reading. `$SHELL` is the user's login shell and says nothing about the interpreter you are inside; check `$BASH_VERSION` / `$ZSH_VERSION` if code must branch. Interactive shells such as fish, zsh, and nushell are not sh-compatible and belong in nobody's shebang.

zsh is also where a POSIX-looking snippet breaks on a variable name. It ties several lowercase arrays to environment variables — `path` to `PATH`, and likewise `fpath`, `cdpath`, `manpath`, `mailpath`, `module_path` — so `for path in a b; do …; done` replaces the command search path, and from the first iteration on every command fails with *command not found*, a symptom that points nowhere near the loop. Pick other names (`p`, `dir`, `route`) in anything that might be pasted, sourced, or run by a tool whose shell you have not checked; the tell is ordinary utilities going missing partway through a snippet.

## `set -e` and its documented holes

`set -e` exits on an unchecked non-zero status, with exemptions that are surprising and are the reason scripts silently continue after a failure:

- Any command in a condition context: `if cmd`, `while cmd`, `! cmd`, and every element but the last of an `&&` / `||` chain.
- A function invoked from a condition context runs with errexit disabled **for its entire body**, recursively. This is the hole that hides real failures.
- Only a pipeline's last command counts, so `false | true` succeeds. `set -o pipefail` fixes it in bash/ksh/zsh; POSIX sh has no equivalent.
- `x=$(false)` exits, but `local x=$(false)` and `export x=$(false)` do not — the status reported is `local`'s. Declare on one line, assign on the next.
- `((i++))` returns 1 when the result is zero, so `set -e` kills the script on an ordinary counter increment.

Run with `set -eu`, plus `pipefail` where the shebang permits it, and still check explicitly anywhere you want a diagnostic: `cmd || { printf '%s\n' "what failed, what to do" >&2; exit 1; }`. A script whose entire error handling is line 2 has none.

## A pipeline's reader can kill its writer

`cmd | head -20` reads as a way to shorten *output*. It is also a way to shorten `cmd`. When `head` has taken its twenty lines it exits, the pipe's read end closes, and the next write from `cmd` raises `SIGPIPE` — which by default terminates it. The same happens with `sed 3q`, a pager the reader quits, a `grep -q` that has found its match, and any consumer that stops early by design.

For a command that only prints, that is the intended behaviour and costs nothing. The damage is that **the shell draws no distinction between a command that prints and a command that acts**, so the identical idiom applied to something that mutates state truncates the *work*, wherever it had got to. A tool that mutates in stages and writes its bookkeeping at the end can be killed in between, leaving a result its own cleanup and resume paths do not recognise — the recovery command reports nothing to recover while the wreckage sits in plain sight, reading as ordinary mess. The class is wide: a package manager mid-transaction, an archiver mid-extract, a formatter rewriting in place, a version-control operation that stages many paths and then writes one reference.

How visible this is depends entirely on settings made elsewhere in the script, which is why it is worth knowing rather than guessing. A bare pipeline reports only its **last** stage, so the status is the reader's `0` and nothing anywhere says the writer died. With `pipefail` the pipeline reports `141` — `128 + SIGPIPE` — and in shells that have `PIPESTATUS` / `pipestatus` the per-stage array names which stage it was. So the failure is detectable exactly where the `set -eu` section above has already been followed, and silent everywhere else: in a one-off command typed at a prompt, inside `$(…)`, in a `sh` script with no `pipefail` available, or under any caller that reads only the final status.

Two rules, and neither depends on remembering the arithmetic. **Never pipe a state-changing command into a reader that stops early** — `confirming-before-claiming-done` and `crouton` both already say to redirect a long run to a file and search the file, and that advice keeps the writer alive as a side effect, which is the more important half here. And when a mutating command's output looks truncated, check the pipeline's per-stage status rather than `$?`, then ask the tool what state it thinks it is in — and be ready for the answer that it thinks nothing happened.

## Hostile filenames and safe iteration

Only `/` and NUL cannot appear in a filename. Newlines, leading dashes, quotes, glob characters, and non-UTF-8 bytes are all legal and all occur in the wild.

- `for f in *` and `for f in dir/*` are safe — globs do not word-split. Prefer them to everything below.
- Never parse `ls`. Its output is ambiguous by construction and it silently substitutes non-printing bytes when stdout is not a terminal.
- For recursion, `find … -exec cmd {} +` is POSIX. `-print0 | xargs -0` is a GNU/BSD extension: fine when you require those, not portable.
- Reading a list: `while IFS= read -r line`. `IFS=` stops whitespace trimming, `-r` stops backslash mangling, and neither is the default.
- A leading dash is an option: use `rm -- "$f"` or `rm "./$f"`.
- Sorting and case folding follow the locale. Set `LC_ALL=C` when you need byte order or ASCII rules.

## Subshells, pipelines, and lost assignments

Pipeline stages run in subshells, so assignments inside `cmd | while read …; do n=$((n+1)); done` are discarded at `done`. Redirect instead — `while …; done < file` — or use a here-document, or bash's `lastpipe`. ksh and zsh run the last stage in the current shell, so this code works for its author and loses data in CI.

The loop's own input is a second thing the body can lose. In `while read -r line; do …; done < file` (or fed by a pipe), every command in the body inherits that same stdin, so any child that reads it — `ssh`, `cat`, an installer's prompt, an interpreter falling back to a REPL, a nested `read` — consumes the lines the loop has not reached yet. The loop then ends cleanly having handled the first line or two, with no error anywhere, and a test fed a single line never notices. Give each such command `</dev/null`, or feed the loop from another descriptor (`while read -r line <&3; do …; done 3< file`) so nothing in the body shares it. Test with at least two input lines and assert that every one was handled.

`$(…)` runs in a subshell and strips *all* trailing newlines, so a `cd` inside it does not escape and a captured file loses its final blank lines. Capture status immediately with `rc=$?`, because `$?` is overwritten by the very next command, including `[` and `echo`.

Exit codes are 0–255 and `exit 256` becomes 0. 126 means not executable, 127 not found, 128+N a fatal signal N. Per-stage pipeline status exists only as bash `PIPESTATUS` and zsh `pipestatus`; under POSIX sh, restructure so you do not need it.

## A `cd` outlives the command that ran it

The trap above has a mirror image, and knowing one gives no protection against the other. `$(cd x && pwd)` runs in a subshell and leaves you where you were. `cd x && pwd`, typed at a session that persists between commands, moves you and keeps you there.

Persistent sessions are now the common case rather than the exotic one: an agent driving a shell across many calls, a CI job whose steps share a working directory, a terminal someone is scripting against by hand. In all three, the working directory is state that outlives the command that set it, so one compound command beginning `cd build && …` silently re-roots every relative path used afterwards — by a different command, possibly written by someone who never saw the `cd`.

What makes this expensive is not the breakage but the plausibility of the result. `no such file or directory` is exactly what a genuine absence looks like, and a grep that matches nothing looks exactly like a codebase that does not contain the pattern. The output is a confident false negative that reads as a finding about the system rather than an artifact of where the command ran, and it will be reported as one.

In order of preference:

| Approach | What it buys |
|---|---|
| Use the tool's own path option | `git -C dir`, `make -C dir`, `tar -C dir`, `rsync`'s full paths — no directory change happens at all |
| Use absolute paths | Immune to whatever the session's directory happens to be |
| Scope the change to a subshell | `(cd dir && …)` cannot outlive its own command, which is the whole point of the parenthesis |
| Change directory and stay there | Only when every later command genuinely wants the new root, and only if you say so out loud |

And when a path check comes back with a surprising negative, print `pwd` before believing it. That is one command against a wrong conclusion about somebody's codebase.

A `cd` that *fails* re-roots nothing and stops nothing: the shell stays where it already was, and the next command runs there. So `cd "$dir" 2>/dev/null || cd "$fallback"` has one intended outcome and two unintended ones that are indistinguishable from each other afterwards — the fallback ran and put you somewhere unrelated, or neither ran and you never moved. The chain guarantees you end up *somewhere*; nothing in it guarantees that somewhere is the one you meant. Errexit is no help, because both `cd`s sit in an `||` chain, one of the documented exemptions above — and the persistent sessions this section is about mostly have no `set -e` at all, so there was never anything to catch it. Where the table's last row genuinely applies, the floor is `cd "$dir" || exit 1`; every row above it avoids the question instead of answering it.

The consequence is worse for a **write** than for the read above, and worse in a different way. A wrong-root read produces a wrong answer, which is expensive and stays inside your own conclusions. A wrong-root write *succeeds* — file created, status 0, output identical to the run that did what you meant — and it changes something in a tree nobody is currently looking at. Then the verification agrees with it, because the obvious check is to read the file back **by the same relative path**, and that resolves the identical path against the identical wrong root. It confirms the write happened. It cannot say where. The check has inherited the mistake's own assumption, so it will go on agreeing however many times it is run. **A claim about location has to be settled by something that does not share the assumption** — `pwd`, the absolute path printed and read back, a listing of the parent directory you actually named, or the destination's own status, checked in the tree you meant *and* in the neighbouring one you may have hit. Nothing else will surface it: a file written into somebody else's checkout is discovered out of band, by whoever next looks there.

## Cleanup that survives signals

```sh
tmp=$(mktemp -d) || exit 1
cleanup() { rm -rf "$tmp"; }
trap cleanup EXIT
trap 'cleanup; trap - INT; kill -INT $$' INT
trap 'cleanup; exit 143' TERM HUP
```

`mktemp` rather than a `$$`-derived name: a predictable path in a world-writable directory is a symlink attack and a collision. An EXIT trap does not reliably fire on a signal in every shell, so name the signals and re-raise `INT` so callers see a real interrupt. SIGKILL and power loss cannot be trapped, so keep scratch data under the system temp root where the OS reclaims it, and make cleanup idempotent.

## Killing and waiting on processes by pattern

Never kill or wait on processes by a loose pattern without excluding the checker itself and scoping strictly to processes you started. Read [reference/process-cleanup.md](reference/process-cleanup.md) for self-matching `pgrep`/`pkill`, avoiding unrelated user services, and waiting safely on PIDs.

## Same name, different tool

The usual GNU-versus-BSD casualties: `sed -i` (BSD requires an argument, GNU forbids one), `readlink -f`, `date -d` versus `date -v`, `stat -c` versus `stat -f`, `grep -P`, `find -printf`, `xargs -r`, `sort -h`, `head -n -1`, `seq`, `tac`. `awk` splits three ways (gawk, mawk, busybox); the POSIX awk subset avoids nearly all of it.

Choose the POSIX subset first. Where an extension is genuinely needed, probe the capability at runtime rather than branching on `uname`, or check for the required tool once at startup and fail with a message naming what to install.

## Common mistakes

| Symptom | Real cause |
|---|---|
| Works locally, `bad substitution` in CI | bash syntax under a `#!/bin/sh` shebang; CI's `sh` is dash |
| Script continues past an obvious failure | an errexit exemption — the failure sat in a function called from `if`, or upstream of a pipe |
| Counter is 0 after a `while read` loop | the loop body ran in a subshell on the right-hand side of a pipe |
| A `while read` loop handled its first line, then ended with exit status 0 | a command in the body read the loop's stdin and ate the remaining lines; give it `</dev/null` |
| Loop runs once with a literal `*.txt` | the glob matched nothing and POSIX left the pattern unexpanded |
| `[: too many arguments` | an unquoted variable that was empty or contained spaces inside `[ ]` |
| Cleanup deleted the wrong tree | unquoted path, or an unset variable expanding to nothing with no `set -u` |
| Trailing newlines missing from captured output | `$(…)` strips every trailing newline; append a sentinel and remove it |
| Fails on exactly one machine | GNU versus BSD flags for `sed`, `date`, `readlink`, or `stat` |
| `pkill -f` killed the calling shell, not the target | the pattern also matched the shell's own wrapped or eval'd command line, not just the target's argv |
| Every call after an inline `pkill -f`/`kill` returns a nonstandard exit code with zero output | that one call killed the shell it ran in; nothing wrote anything because the interpreter died first |
| A restarted background job reports starting, then does nothing | cleanup and relaunch ran in one command; the pattern matched the replacement, which was already in the process table |
| A `pgrep -f` wait loop never finishes, and there are now several of them | the pattern matched the waiting shell itself, so each loop waits for its own exit |
| A restart was skipped because the job was "still running"; it was dead | a one-shot `pgrep -f` liveness check matched the asking shell's own command line and answered yes |
| A `pkill` aimed at the script's job took down one of the user's | the pattern named a program, not an instance; every copy on the machine matched |
| A file "does not exist" and then plainly does | A `cd` in an earlier command re-rooted every relative path after it |
| A file was written successfully, into the wrong tree | A `cd` failed or fell through to a fallback, and the relative write resolved against a root nobody chose |
| A tool reports nothing to recover from damage that is plainly there | It was killed by `SIGPIPE` before writing its own bookkeeping, because its output was piped into a reader that stopped early |

## Red flags

- A command that changes state, piped into `head`, `tail`, a pager, or `grep -q`.
- "It works on my machine" about anything carrying a `#!/bin/sh` shebang
- Reaching for `ls | while read`, `for f in $(find …)`, or `eval` on a constructed string
- A second level of quoting inside `ssh`, `sudo sh -c`, or a generated command line
- Adding `|| true` to silence a failure rather than to declare it non-fatal
- The script now holds arrays of records, parses JSON or CSV with `sed`, retries with backoff, or passes 200 lines — it has outgrown shell and should become a program in a language with data structures and a test runner
- `pkill -f` or `pgrep -f` run with a pattern nobody checked against every process it could match — the caller's own, and the user's
- A loop that waits for a process matching a string to disappear — the shell running the loop matches the string too
- A yes-or-no "is it still running" answered by `pgrep -f`, from a shell whose own command line carries the pattern — including a one-liner in a tool call
- A negative result from a relative path — nothing found, no such file — trusted without checking `pwd` first
- A `cd` whose failure is silenced or absorbed by a `||` fallback, with anything that writes after it
- A relative-path write checked by reading back the same relative path — that confirms the write and never the place
