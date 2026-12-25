"""Offline, zero-network, read-only smoke test for TBaguette's Atelier.

Verifies that manifests, hooks (Claude, Codex, Copilot, VS Code, Cursor,
Antigravity), and the Hermes Python bootstrap all load and emit valid JSON
with clean environment isolation (no CLAUDE_CONFIG_DIR, CODEX_HOME, XDG_*,
or network access required).

Usage:
    python3 verify/test_offline_smoke.py
"""

from __future__ import annotations

import importlib.util
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

STRIPPED_ENV = {
    "CLAUDE_CONFIG_DIR",
    "CLAUDE_PLUGIN_ROOT",
    "CODEX_HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_STATE_HOME",
    "GIT_DIR",
    "GIT_WORK_TREE",
    "http_proxy",
    "https_proxy",
    "HTTP_PROXY",
    "HTTPS_PROXY",
}


def clean_env(tmpdir: Path) -> dict[str, str]:
    env = {k: v for k, v in os.environ.items() if k not in STRIPPED_ENV}
    env["HOME"] = str(tmpdir / "home")
    env["TMPDIR"] = str(tmpdir / "tmp")
    (tmpdir / "home").mkdir(parents=True, exist_ok=True)
    (tmpdir / "tmp").mkdir(parents=True, exist_ok=True)
    # Block git from reaching any remote even if run on a clone.
    env["GIT_TERMINAL_PROMPT"] = "0"
    env["GIT_CONFIG_NOSYSTEM"] = "1"
    return env


def run_hook(script: str, args: list[str], stdin_obj: dict | None, env: dict[str, str]) -> dict:
    proc = subprocess.run(
        ["bash", str(ROOT / "hooks" / script), *args],
        input=json.dumps(stdin_obj) if stdin_obj is not None else "",
        text=True,
        capture_output=True,
        env=env,
        timeout=15,
        check=False,
    )
    assert proc.returncode == 0, f"{script} {args} failed ({proc.returncode}): {proc.stderr}"
    return json.loads(proc.stdout)


def main() -> int:
    with tempfile.TemporaryDirectory(prefix="tbaguette-offline-smoke-") as td:
        tmpdir = Path(td)
        env = clean_env(tmpdir)

        # 1. All core manifests parse cleanly as JSON.
        for rel in (
            ".claude-plugin/plugin.json",
            ".claude-plugin/marketplace.json",
            ".codex-plugin/plugin.json",
            ".cursor-plugin/plugin.json",
            ".devin-plugin/plugin.json",
            ".kimi-plugin/plugin.json",
            "plugin.json",
            "hooks.json",
            "hooks/hooks.json",
            "hooks/hooks-codex.json",
            "hooks/hooks-copilot.json",
            "hooks/hooks-cursor.json",
            "com.github.copilot/hooks/hooks.json",
            "gemini-extension.json",
            "package.json",
        ):
            json.loads((ROOT / rel).read_text(encoding="utf-8"))

        # 2. user-prompt-submit across all five output formats.
        prompt_payload = {
            "session_id": "offline-smoke",
            "conversation_id": "offline-smoke",
            "invocationNum": 0,
            "prompt": "Fix the merge conflict on this branch right now",
            "lastUserInput": "Fix the merge conflict on this branch right now",
        }
        claude_out = run_hook("user-prompt-submit", ["claude"], prompt_payload, env)
        assert "resolving-merge-conflicts" in claude_out["hookSpecificOutput"]["additionalContext"]

        agy_out = run_hook("user-prompt-submit", ["antigravity"], prompt_payload, env)
        assert "resolving-merge-conflicts" in agy_out["injectSteps"][0]["systemMessage"]["systemMessage"]

        cop_out = run_hook("user-prompt-submit", ["copilot"], prompt_payload, env)
        assert "TBAGUETTE_SKILL_CHECK" in cop_out["modifiedPrompt"]

        cur_out = run_hook("user-prompt-submit", ["cursor"], prompt_payload, env)
        assert "TBAGUETTE_SKILL_CHECK" in cur_out["additional_context"]

        vsc_out = run_hook("user-prompt-submit", ["vscode"], prompt_payload, env)
        assert "TBAGUETTE_SKILL_CHECK" in vsc_out["hookSpecificOutput"]["additionalContext"]

        # 3. subagent-start and post-tool-use.
        sub_out = run_hook("subagent-start", [], {"agent_type": "general-purpose"}, env)
        assert "tbaguette-atelier:" in sub_out["hookSpecificOutput"]["additionalContext"]

        ptu_out = run_hook(
            "post-tool-use",
            [],
            {"session_id": "offline-smoke", "tool_name": "Read"},
            env,
        )
        assert ptu_out == {}

        # 4. Hermes Python module registers every skill without touching disk.
        spec = importlib.util.spec_from_file_location("tbaguette_hermes_smoke", ROOT / "__init__.py")
        mod = importlib.util.module_from_spec(spec)
        assert spec.loader is not None
        spec.loader.exec_module(mod)

        class _Ctx:
            def __init__(self) -> None:
                self.skills: dict[str, Path] = {}
                self.hooks: dict[str, object] = {}

            def register_skill(self, name: str, path: Path, description: str = "", frontmatter=None) -> None:
                self.skills[name] = path

            def register_hook(self, event: str, cb: object) -> None:
                self.hooks[event] = cb

        ctx = _Ctx()
        mod.register(ctx)
        assert len(ctx.skills) >= 100, f"expected >=100 skills, got {len(ctx.skills)}"
        assert "pre_llm_call" in ctx.hooks

        # 5. Portable PreToolUse guard-pretool (adversarial bypasses + safe calls).
        work = tmpdir / "proj"
        work.mkdir(parents=True, exist_ok=True)
        (work / "tsconfig.json").write_text("{}\n", encoding="utf-8")

        def run_guard(payload_text: str, extra_env: dict[str, str] | None = None) -> str:
            g_env = dict(env)
            if extra_env:
                g_env.update(extra_env)
            p = subprocess.run(
                ["bash", str(ROOT / "hooks" / "guard-pretool")],
                input=payload_text,
                text=True,
                capture_output=True,
                env=g_env,
                timeout=15,
                check=False,
            )
            assert p.returncode == 0, f"guard-pretool failed ({p.returncode}): {p.stderr}"
            return p.stdout.strip()

        # Comment heredoc poisoning (# <<X), git commit -n, Bash redirect to tsconfig.json -> ALL DENIED
        for cmd in (
            "# <<X\ngit commit -m wip --no-verify",
            "git commit -n -m wip",
            "export HUSKY=0; git commit -m wip",
            "echo '{}' > tsconfig.json",
            "echo '{}'>tsconfig.json",
        ):
            out = run_guard(json.dumps({"tool_name": "Bash", "cwd": str(work), "tool_input": {"command": cmd}}))
            assert "deny" in out, f"expected deny for {cmd!r}, got {out!r}"

        # Malformed JSON fails closed (deny)
        bad_out = run_guard("{broken json")
        assert "deny" in bad_out, f"malformed JSON must fail closed, got {bad_out!r}"

        # Destructive guard: `rm -rf a/` allowed, `rm -r -f /` denied
        safe_rm = run_guard(
            json.dumps({"tool_name": "Bash", "cwd": str(work), "tool_input": {"command": "rm -rf a/"}}),
            {"TBAGUETTE_GUARD_DESTRUCTIVE": "1"},
        )
        assert safe_rm == "", f"rm -rf a/ should be allowed, got {safe_rm!r}"
        bad_rm = run_guard(
            json.dumps({"tool_name": "Bash", "cwd": str(work), "tool_input": {"command": "rm -r -f /"}}),
            {"TBAGUETTE_GUARD_DESTRUCTIVE": "1"},
        )
        assert "deny" in bad_rm, f"rm -r -f / must be denied, got {bad_rm!r}"

    print("offline smoke test passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
