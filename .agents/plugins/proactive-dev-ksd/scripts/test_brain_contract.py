#!/usr/bin/env python3
"""Tests for the 12-file Invariable Brain Contract, brain_init.py, LTM guards, and skill path hygiene."""
from __future__ import annotations

import json
import re
import subprocess
import sys
import tempfile
import unittest
import uuid
from pathlib import Path

from brain_init import BRAIN_TEMPLATES, init_brain
from test_plugin import PLUGIN_DIR, SCRIPTS_DIR, run_hook


class TestBrainContract(unittest.TestCase):
    def test_brain_init_dry_run_and_idempotency(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            dry = init_brain(root, dry_run=True)
            self.assertEqual(len(dry["created"]), 12)
            self.assertFalse((root / ".agents" / "brain").exists())

            first = init_brain(root, dry_run=False)
            self.assertEqual(len(first["created"]), 12)
            self.assertEqual(len(first["skipped_existing"]), 0)
            self.assertTrue(first["git_initialized"])
            self.assertTrue(first["baseline_committed"])
            self.assertTrue(first["gitignore_updated"])
            self.assertTrue((root / ".agents" / "brain" / ".git").is_dir())
            self.assertIn(".agents/brain/", (root / ".gitignore").read_text(encoding="utf-8"))

            sentinel = "# Custom Story\nKeep me intact.\n"
            (root / ".agents" / "brain" / "myStory.md").write_text(sentinel, encoding="utf-8")

            second = init_brain(root, dry_run=False)
            self.assertEqual(len(second["created"]), 0)
            self.assertEqual(len(second["skipped_existing"]), 12)
            self.assertFalse(second["git_initialized"])
            self.assertFalse(second["gitignore_updated"])
            self.assertEqual((root / ".agents" / "brain" / "myStory.md").read_text(encoding="utf-8"), sentinel)

    def test_ltm_overwrite_guard_and_cold_boot_ltm_count(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            init_brain(root)
            patterns = root / ".agents" / "brain" / "long-term" / "patterns.md"

            conv = f"ltm-{uuid.uuid4().hex[:10]}"
            inv = run_hook("hook_pre_invocation.py", {
                "conversationId": conv,
                "invocationNum": 1,
                "workspacePaths": [str(root)],
            })
            msg = inv["injectSteps"][0]["ephemeralMessage"]
            self.assertIn("`long-term/` (4/4)", msg)
            self.assertIn("Brain Git:", msg)
            self.assertIn("(clean)", msg)

            deny = run_hook("hook_pre_tool_use.py", {
                "conversationId": conv,
                "stepIdx": 1,
                "toolCall": {
                    "name": "write_to_file",
                    "args": {"TargetFile": str(patterns), "Overwrite": True, "CodeContent": "wiped!"},
                },
            })
            self.assertEqual(deny["decision"], "deny")
            self.assertIn("append-only cognitive register", deny["reason"])

    def test_ksd_audit_detects_rogue_dreams_dir_and_wrong_casing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            brain = root / ".agents" / "brain"
            (brain / "dreams").mkdir(parents=True)
            (brain / "mystory.md").write_text("# wrong case\n", encoding="utf-8")
            (brain / "long-term").mkdir(parents=True)
            (brain / "long-term" / "Patterns.md").write_text("# wrong case\n", encoding="utf-8")

            proc = subprocess.run(
                [sys.executable, str(SCRIPTS_DIR / "ksd_audit.py"), "--workspace", str(root), "--json"],
                capture_output=True,
                text=True,
                timeout=10,
            )
            self.assertEqual(proc.returncode, 0)
            findings = json.loads(proc.stdout)["brain_findings"]
            self.assertTrue(any("rogue `.agents/brain/dreams/`" in f for f in findings))
            self.assertTrue(any("mystory.md" in f for f in findings))
            self.assertTrue(any("Patterns.md" in f for f in findings))

    def test_parent_repo_brain_leak_flagged_by_audit_and_boot(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(["git", "init"], cwd=tmp, capture_output=True, check=True)
            init_brain(root, with_git=False)
            subprocess.run(["git", "add", ".agents/brain/myStory.md"], cwd=tmp, capture_output=True, check=True)

            proc = subprocess.run(
                [sys.executable, str(SCRIPTS_DIR / "ksd_audit.py"), "--workspace", tmp, "--json"],
                capture_output=True,
                text=True,
                timeout=10,
            )
            self.assertEqual(proc.returncode, 0)
            data = json.loads(proc.stdout)
            self.assertTrue(data["cognitive_memory"]["brain_git"]["tracked_by_parent"])
            self.assertTrue(any("DUAL-GIT:" in f for f in data["brain_findings"]))

    def test_plugin_skills_and_agents_have_zero_legacy_or_project_brain_paths(self) -> None:
        forbidden = [
            re.compile(r"(?<!\.agents/)brain/(?:myStory|decisionsMade|decision-log|activeContext|dissolved|navigation-log)\.md"),
            re.compile(r"\.agents/brain/project/"),
            re.compile(r"brain/project/"),
        ]
        targets = list((PLUGIN_DIR / "skills").glob("*/SKILL.md")) + list((PLUGIN_DIR / "agents").glob("*/agent.md"))
        self.assertGreaterEqual(len(targets), 20)
        self.assertEqual(len(BRAIN_TEMPLATES), 12)
        for path in targets:
            txt = path.read_text(encoding="utf-8")
            for pat in forbidden:
                self.assertIsNone(pat.search(txt), f"Stale brain path {pat.pattern} found in {path.relative_to(PLUGIN_DIR)}")


if __name__ == "__main__":
    unittest.main(verbosity=2)
