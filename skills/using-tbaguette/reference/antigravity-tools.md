# Antigravity Tool Mapping

Skills speak in actions ("read a file", "run a shell command", "ask the user", "dispatch a subagent"). On Antigravity (CLI, App, IDE, and ACP) these resolve to the tools below.

## Tools

| Action skills request | Antigravity tool |
|---|---|
| Read a file (text, image, audio, video, PDF, spreadsheet) | `read_file` |
| Create or overwrite a file | `write_file` |
| Edit an existing file (targeted replacement) | `edit_file` |
| Run a shell command | `run_command` |
| Ask a structured multiple-choice question | `ask_question` |
| Track multi-step progress | `update_steps` |
| Dispatch a subagent | `invoke_subagent` (or `define_subagent` for custom roles) |
| Message a running subagent | `send_message` |
| Search the web | `search_web` |
| Load a skill | `read_file` on its SKILL.md path |

## Loading a skill

Antigravity does not expose a separate Skill tool. Every discovered skill appears with its path in your available-skills list; activate one by calling `read_file` on that SKILL.md path. If a skill was omitted from the listing, read CATALOG.md at the plugin root to find its slug and read `skills/<slug>/SKILL.md` directly.

## Context limits and eviction

- **24,000-byte per-file body cap:** Antigravity loads only the first 24,000 bytes of each SKILL.md body (and each rules file). TBaguette keeps every SKILL.md body under that ceiling and places deep situational sections in sibling `reference/` files, which you read on demand with `read_file`.
- **20,000-token shared customization budget:** Skills, rules, workflows, subagents, and MCP tools share one customization budget. When it fills, Antigravity packs the shortest entries first and drops the longest descriptions into an "excluded due to context budget limits" footer. Check that footer and CATALOG.md before concluding that no skill covers a request.

## Installing outside the protected config directory

Antigravity blocks `read_file` on files routed through the global config plugins directory (such as `~/.gemini/config/plugins/`), returning a system protection boundary refusal. Clone TBaguette outside that directory — for example `~/.local/share/TBaguette` — and register it via `~/.gemini/config/plugins.json` (loads skills, agents, and root hooks.json) or `~/.gemini/config/skills.json` (loads skills only).

## Hooks

Antigravity native plugins load hooks only from hooks.json at the plugin root, using its protojson schema:

- `SessionStart` runs `hooks/session-start antigravity` once per session to inject using-tbaguette and the update-check status via `injectSteps`.
- `PreInvocation` runs `hooks/user-prompt-submit antigravity` to route opening prompts (at `invocationNum` 0) against the skill index and re-check long turns every 20 model calls.
