#!/usr/bin/env python3
"""Focused tests for code metrics (<300 LOC, <=3 nesting), cognitive memory hooks, and ksd_audit.py."""
from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
import uuid
from pathlib import Path

from code_metrics import measure_max_nesting
from test_plugin import SCRIPTS_DIR, run_hook


class TestCodeMetricsAndAlerts(unittest.TestCase):
    def test_python_elif_chain_stays_depth_one_and_nested_four_is_caught(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            flat = Path(tmp) / "flat.py"
            flat.write_text(
                "def f(x):\n"
                "    if x == 1:\n        return 1\n"
                "    elif x == 2:\n        return 2\n"
                "    elif x == 3:\n        return 3\n"
                "    elif x == 4:\n        return 4\n"
                "    return 0\n",
                encoding="utf-8",
            )
            self.assertEqual(measure_max_nesting(flat)[0], 1)

            deep = Path(tmp) / "deep.py"
            deep.write_text(
                "def g(xs):\n"
                "    if xs:\n"
                "        for x in xs:\n"
                "            if x > 0:\n"
                "                while x > 1:\n"
                "                    x -= 1\n",
                encoding="utf-8",
            )
            depth, lineno = measure_max_nesting(deep)
            self.assertEqual(depth, 4)
            self.assertEqual(lineno, 5)

    def test_brace_language_nesting_ignores_comments_and_catches_depth_four(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            ts = Path(tmp) / "sample.ts"
            ts.write_text(
                "export function run(xs: number[]) {\n"
                "  // if (a) { if (b) { if (c) { if (d) {} } } }\n"
                "  if (xs.length > 0) {\n"
                "    for (const x of xs) {\n"
                "      if (x > 0) {\n"
                "        try { console.log(x); } catch (e) {}\n"
                "      }\n"
                "    }\n"
                "  }\n"
                "}\n",
                encoding="utf-8",
            )
            depth, _ = measure_max_nesting(ts)
            self.assertEqual(depth, 4)

    def test_post_tool_use_and_pre_invocation_emit_300_loc_and_nesting_alerts(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            bad = Path(tmp) / "bloated_nested.py"
            body = ["def f(xs):", "    if xs:", "        for x in xs:", "            if x:", "                if x > 1:", "                    pass"]
            body.extend(f"v_{i} = {i}" for i in range(305))
            bad.write_text("\n".join(body) + "\n", encoding="utf-8")

            conv = f"metrics-{uuid.uuid4().hex[:10]}"
            run_hook("hook_pre_tool_use.py", {
                "conversationId": conv,
                "stepIdx": 1,
                "toolCall": {"name": "write_to_file", "args": {"TargetFile": str(bad), "CodeContent": ""}},
            })
            run_hook("hook_post_tool_use.py", {"conversationId": conv, "stepIdx": 1})

            inv = run_hook("hook_pre_invocation.py", {
                "conversationId": conv,
                "invocationNum": 2,
                "workspacePaths": [tmp],
            })
            msg = inv["injectSteps"][0]["ephemeralMessage"]
            self.assertIn("300-line ceiling", msg)
            self.assertIn("max nesting depth 3", msg)

    def test_markdown_docs_excluded_from_loc_and_nesting_rules(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            doc = Path(tmp) / "ARCHITECTURE.md"
            doc.write_text("\n".join(f"Line {i}" for i in range(450)) + "\n", encoding="utf-8")

            conv = f"docs-{uuid.uuid4().hex[:10]}"
            run_hook("hook_pre_tool_use.py", {
                "conversationId": conv,
                "stepIdx": 1,
                "toolCall": {"name": "write_to_file", "args": {"TargetFile": str(doc), "CodeContent": ""}},
            })
            run_hook("hook_post_tool_use.py", {"conversationId": conv, "stepIdx": 1})

            r1 = run_hook("hook_pre_invocation.py", {
                "conversationId": conv,
                "invocationNum": 1,
                "workspacePaths": [tmp],
            })
            msg = r1["injectSteps"][0]["ephemeralMessage"]
            self.assertNotIn("300-line ceiling", msg)
            self.assertNotIn("max nesting depth 3", msg)

            r2 = run_hook("hook_pre_invocation.py", {
                "conversationId": conv,
                "invocationNum": 2,
                "workspacePaths": [tmp],
            })
            self.assertEqual(r2, {})

            proc = subprocess.run(
                [sys.executable, str(SCRIPTS_DIR / "ksd_audit.py"), "--workspace", tmp, "--json", "--strict"],
                capture_output=True,
                text=True,
                timeout=10,
            )
            self.assertEqual(proc.returncode, 0)
            data = json.loads(proc.stdout)
            self.assertEqual(data["scanned_code_files"], 0)
            self.assertEqual(data["loc_over_300"], [])
            self.assertEqual(data["nesting_over_3"], [])


class TestCognitiveMemoryAndAuditCli(unittest.TestCase):
    def test_cognitive_memory_cold_boot_and_append_only_guard(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            brain = root / ".agents" / "brain"
            brain.mkdir(parents=True)
            story = brain / "myStory.md"
            story.write_text(
                "# My Story\n\n## [2026-12-16] — DRAFT\nTrace.\n\n## 2026-12-31 — DRAFT\nUnbracketed.\n",
                encoding="utf-8",
            )
            (brain / "dreamLearnings.md").write_text(
                "# Dream Learnings\n\n## Unwoven\nRaw.\n\n## Parked\nwoven: parked\n\n## Done\nwoven: true\n",
                encoding="utf-8",
            )
            (brain / "dissolved.md").write_text(
                "# Dissolved\n- **Old** | a.md | 2026-10-01\n  SECRET_SILENT_BODY\n  git: a1b2c3d\n",
                encoding="utf-8",
            )

            conv = f"cog-{uuid.uuid4().hex[:10]}"
            r = run_hook("hook_pre_invocation.py", {
                "conversationId": conv,
                "invocationNum": 1,
                "workspacePaths": [str(root)],
            })
            msg = r["injectSteps"][0]["ephemeralMessage"]
            self.assertIn("2 unconsolidated DRAFT(s) -> `/dream` ready", msg)
            self.assertIn("1 unwoven dream learning(s) -> `/wake` ready", msg)
            self.assertIn("1 parked learning(s) awaiting corroboration", msg)
            self.assertIn("1 silent seed(s) in `dissolved.md` (cue-only)", msg)
            self.assertNotIn("SECRET_SILENT_BODY", msg)

            d_clobber = run_hook("hook_pre_tool_use.py", {
                "conversationId": conv,
                "stepIdx": 50,
                "toolCall": {
                    "name": "write_to_file",
                    "args": {"TargetFile": str(story), "Overwrite": True, "CodeContent": "wiped!"},
                },
            })
            self.assertEqual(d_clobber["decision"], "deny")

            d_new = run_hook("hook_pre_tool_use.py", {
                "conversationId": conv,
                "stepIdx": 51,
                "toolCall": {
                    "name": "write_to_file",
                    "args": {"TargetFile": str(brain / "decisionsMade.md"), "Overwrite": True, "CodeContent": "# Decisions\n"},
                },
            })
            self.assertEqual(d_new["decision"], "allow")

    def test_audit_cli_catches_300_loc_nesting_markers_and_secrets(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "big.py").write_text("\n".join(f"x = {i}" for i in range(310)) + "\n", encoding="utf-8")
            (root / "deep.py").write_text(
                "def f(a):\n    if a:\n        for x in a:\n            if x:\n                if x > 1:\n                    pass\n",
                encoding="utf-8",
            )
            (root / "ok.ts").write_text("// TODO(uncertainty): verify timeout\nexport const a = 1;\n", encoding="utf-8")
            brain = root / ".agents" / "brain"
            brain.mkdir(parents=True)
            (brain / "myStory.md").write_text("## [2026-12-16] — DRAFT\nLeaked sk-1234567890abcdefghijklmnop\n", encoding="utf-8")

            proc = subprocess.run(
                [sys.executable, str(SCRIPTS_DIR / "ksd_audit.py"), "--workspace", str(root), "--json", "--strict"],
                capture_output=True,
                text=True,
                timeout=10,
            )
            self.assertEqual(proc.returncode, 1)
            data = json.loads(proc.stdout)
            self.assertEqual(len(data["loc_over_300"]), 1)
            self.assertEqual(len(data["nesting_over_3"]), 1)
            self.assertEqual(len(data["uncertainty_and_shortcut_markers"]), 1)
            self.assertTrue(any("SECRET:" in f for f in data["brain_findings"]))

    def test_evidence_capture_redaction_and_staleness(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            target = root / "sample.py"
            target.write_text("line1 = 'ok'\nline2 = 'still ok'\nsecret = 'sk-1234567890abcdefghijklmnop'\n", encoding="utf-8")

            cap = subprocess.run(
                [sys.executable, str(SCRIPTS_DIR / "evidence.py"), "capture", "--workspace", str(root), "--json", "sample.py:1-2", "sample.py:3"],
                capture_output=True, text=True, timeout=10,
            )
            self.assertEqual(cap.returncode, 0)
            receipts = json.loads(cap.stdout)
            self.assertEqual(receipts[0]["status"], "CAPTURED")
            self.assertIn("line1 = 'ok'", receipts[0]["excerpt"])
            self.assertIn("[REDACTED:", receipts[1]["excerpt"])

            receipt_file = root / "receipts.json"
            receipt_file.write_text(json.dumps([receipts[0]]), encoding="utf-8")

            ver_fresh = subprocess.run(
                [sys.executable, str(SCRIPTS_DIR / "evidence.py"), "verify", "--workspace", str(root), "--json", str(receipt_file)],
                capture_output=True, text=True, timeout=10,
            )
            self.assertEqual(ver_fresh.returncode, 0)
            self.assertEqual(json.loads(ver_fresh.stdout)[0]["status"], "FRESH")

            target.write_text("line1 = 'MUTATED'\nline2 = 'still ok'\nsecret = 'clean'\n", encoding="utf-8")
            ver_stale = subprocess.run(
                [sys.executable, str(SCRIPTS_DIR / "evidence.py"), "verify", "--workspace", str(root), "--json", str(receipt_file)],
                capture_output=True, text=True, timeout=10,
            )
            self.assertEqual(ver_stale.returncode, 1)
            self.assertEqual(json.loads(ver_stale.stdout)[0]["status"], "STALE")


if __name__ == "__main__":
    unittest.main(verbosity=2)
