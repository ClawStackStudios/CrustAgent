#!/usr/bin/env python3
"""Code-captured evidence receipts (`evidence.py`).
Captures verbatim `path:start-end` slices with SHA-256 hashes (slice + file)
and secret redaction, and verifies receipts for staleness against live files.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path
from typing import Any

from hook_common import find_secrets

MAX_SLICE_LINES = 80


def _sha256_text(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8", errors="replace")).hexdigest()[:16]


def parse_ref(ref: str) -> tuple[str, int, int]:
    """Parse `path:start-end` or `path:line` or `path` into (rel_path, start, end)."""
    if ":" not in ref:
        return ref, 1, MAX_SLICE_LINES
    path_part, span = ref.rsplit(":", 1)
    if "-" in span:
        a, b = span.split("-", 1)
        start, end = max(1, int(a)), max(1, int(b))
    else:
        start = max(1, int(span))
        end = start
    if end < start:
        start, end = end, start
    if end - start + 1 > MAX_SLICE_LINES:
        end = start + MAX_SLICE_LINES - 1
    return path_part, start, end


def capture_receipt(workspace: Path, ref: str) -> dict[str, Any]:
    """Capture a hashed, secret-checked code slice from `workspace`."""
    rel_path, start, end = parse_ref(ref)
    target = (workspace / rel_path).resolve()
    ws_resolved = workspace.resolve()
    if ws_resolved not in target.parents and target != ws_resolved:
        return {"ref": ref, "status": "ERROR", "error": "Path escapes workspace"}
    if not target.is_file():
        return {"ref": ref, "status": "MISSING", "error": f"File not found: {rel_path}"}

    raw = target.read_text(encoding="utf-8", errors="replace")
    all_lines = raw.splitlines()
    end_clamped = min(end, len(all_lines))
    if start > len(all_lines):
        return {"ref": ref, "status": "OUT_OF_RANGE", "error": f"Line {start} > {len(all_lines)}"}

    excerpt_lines = all_lines[start - 1 : end_clamped]
    excerpt = "\n".join(excerpt_lines)
    leaked = find_secrets(excerpt)
    if leaked:
        excerpt = f"[REDACTED: matched {', '.join(leaked)}]"

    return {
        "ref": f"{rel_path}:{start}-{end_clamped}",
        "path": rel_path,
        "start": start,
        "end": end_clamped,
        "slice_sha256": _sha256_text(excerpt),
        "file_sha256": _sha256_text(raw),
        "status": "CAPTURED",
        "excerpt": excerpt,
    }


def verify_receipt(workspace: Path, receipt: dict[str, Any]) -> dict[str, Any]:
    """Re-capture the same span and check whether the file/slice hash still matches."""
    ref = str(receipt.get("ref") or receipt.get("path") or "")
    current = capture_receipt(workspace, ref)
    if current["status"] != "CAPTURED":
        return {"ref": ref, "status": "STALE", "reason": current.get("error", current["status"])}
    if current["slice_sha256"] != receipt.get("slice_sha256"):
        return {"ref": ref, "status": "STALE", "reason": "Slice content changed since capture"}
    if current["file_sha256"] != receipt.get("file_sha256"):
        return {"ref": ref, "status": "DRIFTED_FILE", "reason": "Slice intact, elsewhere in file changed"}
    return {"ref": ref, "status": "FRESH", "reason": "Slice and file hashes match"}


def _render_capture_md(receipts: list[dict[str, Any]]) -> str:
    out: list[str] = []
    for r in receipts:
        if r["status"] != "CAPTURED":
            out.append(f"- `{r['ref']}` — **{r['status']}**: {r.get('error', '')}")
            continue
        out.append(f"### `{r['ref']}` (`slice:{r['slice_sha256']}` | `file:{r['file_sha256']}`)")
        out.append(f"```text\n{r['excerpt']}\n```")
    return "\n".join(out)


def main() -> None:
    parser = argparse.ArgumentParser(description="Capture or verify code evidence receipts.")
    sub = parser.add_subparsers(dest="cmd", required=True)

    cap = sub.add_parser("capture", help="Capture hashed code slices")
    cap.add_argument("--workspace", default=".", help="Workspace root")
    cap.add_argument("--json", action="store_true", help="Emit JSON")
    cap.add_argument("refs", nargs="+", help="File refs: path:start-end or path:line")

    ver = sub.add_parser("verify", help="Verify saved JSON receipts for staleness")
    ver.add_argument("--workspace", default=".", help="Workspace root")
    ver.add_argument("--json", action="store_true", help="Emit JSON")
    ver.add_argument("receipt_file", help="Path to JSON file containing receipt or list of receipts")

    args = parser.parse_args()
    ws = Path(args.workspace).resolve()

    if args.cmd == "capture":
        receipts = [capture_receipt(ws, ref) for ref in args.refs]
        print(json.dumps(receipts, indent=2) if args.json else _render_capture_md(receipts))
        return

    loaded = json.loads(Path(args.receipt_file).read_text(encoding="utf-8"))
    items = loaded if isinstance(loaded, list) else [loaded]
    results = [verify_receipt(ws, item) for item in items]
    print(json.dumps(results, indent=2) if args.json else "\n".join(
        f"- `{r['ref']}` — **{r['status']}**: {r['reason']}" for r in results
    ))
    if any(r["status"] == "STALE" for r in results):
        sys.exit(1)


if __name__ == "__main__":
    main()
