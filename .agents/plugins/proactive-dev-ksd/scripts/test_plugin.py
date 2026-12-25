#!/usr/bin/env python3
"""Automated verification suite for proactive-dev-ksd manifests, skills, agents, and lifecycle hooks."""
from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
import uuid
from pathlib import Path

from code_metrics import LOC_HARD_CEILING, MAX_NESTING_DEPTH, measure_max_nesting

PLUGIN_DIR = Path(__file__).resolve().parent.parent
SCRIPTS_DIR = PLUGIN_DIR / "scripts"
WORKSPACE_ROOT = PLUGIN_DIR.parent.parent.parent


def run_hook(script_name: str, payload: dict) -> dict:
    proc = subprocess.run(
        [sys.executable, str(SCRIPTS_DIR / script_name)],
        input=json.dumps(payload),
        cwd=str(PLUGIN_DIR),
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert proc.returncode == 0, f"{script_name} exited {proc.returncode}: {proc.stderr}"
    return json.loads(proc.stdout.strip())


class TestPluginManifestAndStructure(unittest.TestCase):
    def test_manifests_and_budgets(self) -> None:
        manifest = json.loads((PLUGIN_DIR / "plugin.json").read_text(encoding="utf-8"))
        self.assertEqual(manifest["name"], "proactive-dev-ksd")

        hooks = json.loads((PLUGIN_DIR / "hooks.json").read_text(encoding="utf-8"))
        for key in (
            "ksd-situational-boot",
            "ksd-mechanical-guard",
            "ksd-friction-and-delta-tracker",
            "ksd-post-edit-verification-gate",
        ):
            self.assertIn(key, hooks)

        for rule_name in ("AGENTS.md", "brain-git-isolation.md"):
            rule_file = PLUGIN_DIR / "rules" / rule_name
            self.assertTrue(rule_file.is_file(), f"Missing plugin rule {rule_name}")
            self.assertLess(rule_file.stat().st_size, 24_000)

        skill_files = sorted((PLUGIN_DIR / "skills").glob("*/SKILL.md"))
        self.assertGreaterEqual(len(skill_files), 18)
        for sf in skill_files:
            txt = sf.read_text(encoding="utf-8")
            self.assertTrue(txt.startswith("---\n"), f"{sf} missing YAML frontmatter")
            end = txt.find("\n---", 4)
            self.assertNotEqual(end, -1, f"{sf} unterminated YAML frontmatter")
            fm = txt[4:end]
            self.assertIn(f"name: {sf.parent.name}", fm)
            self.assertRegex(fm, r"(?m)^description:\s*\S+")
            self.assertNotIn("file:///", txt)

        for agent_name in ("dreamer", "forgetter", "blind-auditor"):
            af = PLUGIN_DIR / "agents" / agent_name / "agent.md"
            self.assertTrue(af.is_file())
            atxt = af.read_text(encoding="utf-8")
            self.assertIn(f"name: {agent_name}", atxt)
            self.assertNotIn(".agents/skills/", atxt)
            self.assertNotIn("file:///", atxt)

    def test_plugin_scripts_obey_300_loc_and_max_3_nesting(self) -> None:
        for py in sorted(SCRIPTS_DIR.glob("*.py")):
            lines = len(py.read_text(encoding="utf-8").splitlines())
            self.assertLessEqual(lines, LOC_HARD_CEILING, f"{py.name} exceeded 300 LOC ({lines})")
            depth, lineno = measure_max_nesting(py)
            self.assertLessEqual(
                depth, MAX_NESTING_DEPTH, f"{py.name}:{lineno} exceeded max nesting 3 (depth {depth})"
            )


class TestExecutableHooks(unittest.TestCase):
    def setUp(self) -> None:
        self.conv_id = f"test-{uuid.uuid4().hex[:12]}"

    def test_cold_boot_and_zero_spam(self) -> None:
        r1 = run_hook("hook_pre_invocation.py", {
            "conversationId": self.conv_id,
            "invocationNum": 1,
            "workspacePaths": [str(WORKSPACE_ROOT)],
        })
        msg = r1["injectSteps"][0]["ephemeralMessage"]
        self.assertIn("KSD Cold-Boot Brief", msg)
        self.assertIn("Git:", msg)

        r2 = run_hook("hook_pre_invocation.py", {
            "conversationId": self.conv_id,
            "invocationNum": 2,
            "workspacePaths": [str(WORKSPACE_ROOT)],
        })
        self.assertEqual(r2, {})

    def test_pre_tool_use_guards(self) -> None:
        d1 = run_hook("hook_pre_tool_use.py", {
            "conversationId": self.conv_id,
            "stepIdx": 1,
            "toolCall": {
                "name": "write_to_file",
                "args": {"TargetFile": "/repo/.git/HEAD", "CodeContent": "ref: refs/heads/main"},
            },
        })
        self.assertEqual(d1["decision"], "deny")

        d2 = run_hook("hook_pre_tool_use.py", {
            "conversationId": self.conv_id,
            "stepIdx": 2,
            "toolCall": {
                "name": "replace_file_content",
                "args": {
                    "TargetFile": "/repo/.agents/brain/myStory.md",
                    "ReplacementContent": "Used live key hu-secret_token_1234567890 in test",
                },
            },
        })
        self.assertEqual(d2["decision"], "deny")
        self.assertIn("Live hu- Token", d2["reason"])

        d3 = run_hook("hook_pre_tool_use.py", {
            "conversationId": self.conv_id,
            "stepIdx": 3,
            "toolCall": {"name": "run_command", "args": {"CommandLine": "git reset --hard HEAD~3"}},
        })
        self.assertEqual(d3["decision"], "force_ask")

        d4 = run_hook("hook_pre_tool_use.py", {
            "conversationId": self.conv_id,
            "stepIdx": 4,
            "toolCall": {
                "name": "write_to_file",
                "args": {"TargetFile": "/repo/src/app.ts", "CodeContent": "export const x = 1;"},
            },
        })
        self.assertEqual(d4["decision"], "allow")

    def test_stop_gate_light_gear_and_one_strike_loop_safety(self) -> None:
        s0 = run_hook("hook_stop_gate.py", {
            "conversationId": self.conv_id,
            "terminationReason": "model_stop",
            "fullyIdle": True,
        })
        self.assertEqual(s0, {})

        run_hook("hook_pre_tool_use.py", {
            "conversationId": self.conv_id,
            "stepIdx": 10,
            "toolCall": {
                "name": "write_to_file",
                "args": {"TargetFile": "/tmp/sample_mod.py", "CodeContent": "x = 1\n"},
            },
        })
        run_hook("hook_post_tool_use.py", {"conversationId": self.conv_id, "stepIdx": 10})

        s1 = run_hook("hook_stop_gate.py", {
            "conversationId": self.conv_id,
            "terminationReason": "model_stop",
            "fullyIdle": True,
        })
        self.assertEqual(s1["decision"], "continue")
        self.assertIn("sample_mod.py", s1["reason"])

        s2 = run_hook("hook_stop_gate.py", {
            "conversationId": self.conv_id,
            "terminationReason": "model_stop",
            "fullyIdle": True,
        })
        self.assertEqual(s2, {})

    def test_verification_clears_stop_gate_and_friction_reflection(self) -> None:
        run_hook("hook_pre_tool_use.py", {
            "conversationId": self.conv_id,
            "stepIdx": 20,
            "toolCall": {
                "name": "write_to_file",
                "args": {"TargetFile": "/tmp/clean_mod.rs", "CodeContent": "fn main() {}\n"},
            },
        })
        run_hook("hook_post_tool_use.py", {"conversationId": self.conv_id, "stepIdx": 20})

        for idx in (21, 22):
            run_hook("hook_pre_tool_use.py", {
                "conversationId": self.conv_id,
                "stepIdx": idx,
                "toolCall": {"name": "run_command", "args": {"CommandLine": "cargo test"}},
            })
            run_hook("hook_post_tool_use.py", {
                "conversationId": self.conv_id,
                "stepIdx": idx,
                "error": "exit status 101",
            })

        inv = run_hook("hook_pre_invocation.py", {
            "conversationId": self.conv_id,
            "invocationNum": 3,
            "workspacePaths": [str(WORKSPACE_ROOT)],
        })
        self.assertIn("Friction Reflection", inv["injectSteps"][0]["ephemeralMessage"])

        run_hook("hook_pre_tool_use.py", {
            "conversationId": self.conv_id,
            "stepIdx": 23,
            "toolCall": {"name": "run_command", "args": {"CommandLine": "cargo test"}},
        })
        run_hook("hook_post_tool_use.py", {"conversationId": self.conv_id, "stepIdx": 23})

        s = run_hook("hook_stop_gate.py", {
            "conversationId": self.conv_id,
            "terminationReason": "model_stop",
            "fullyIdle": True,
        })
        self.assertEqual(s, {})

    def test_malformed_stdin_resilience(self) -> None:
        for script in (
            "hook_pre_invocation.py",
            "hook_pre_tool_use.py",
            "hook_post_tool_use.py",
            "hook_stop_gate.py",
        ):
            proc = subprocess.run(
                [sys.executable, str(SCRIPTS_DIR / script)],
                input="{not-valid-json",
                cwd=str(PLUGIN_DIR),
                capture_output=True,
                text=True,
                timeout=10,
            )
            self.assertEqual(proc.returncode, 0, f"{script} crashed on malformed stdin")
            self.assertIsInstance(json.loads(proc.stdout.strip()), dict)


if __name__ == "__main__":
    unittest.main(verbosity=2)
