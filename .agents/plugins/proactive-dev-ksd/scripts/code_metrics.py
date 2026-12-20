#!/usr/bin/env python3
"""Code craftsmanship metrics: LOC ceiling (<300) and control-flow nesting (<=3).
Uses Python's stdlib `ast` for `.py` files and a comment/string-stripped control-flow
brace scanner for brace-delimited languages (TS/JS/Rust/Go/Kotlin/Java/C/C++/C#/Swift/PHP).
"""
from __future__ import annotations

import ast
import re
from pathlib import Path

LOC_HARD_CEILING = 300
LOC_SOFT_WARN = 250
MAX_NESTING_DEPTH = 3

BRACE_EXTENSIONS = {
    ".rs", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs",
    ".go", ".kt", ".kts", ".java", ".swift", ".c",
    ".cc", ".cpp", ".h", ".hpp", ".cs", ".php",
}

PY_NESTING_NODES = (
    ast.If, ast.For, ast.AsyncFor, ast.While, ast.With, ast.AsyncWith, ast.Try,
)
if hasattr(ast, "Match"):
    PY_NESTING_NODES = PY_NESTING_NODES + (ast.Match,)
if hasattr(ast, "TryStar"):
    PY_NESTING_NODES = PY_NESTING_NODES + (ast.TryStar,)

CTRL_HEAD_RE = re.compile(
    r"\b(?:if|else\s+if|for|while|loop|switch|match|try|catch|finally)\b"
)


def count_file_lines(file_path: str | Path) -> int | None:
    try:
        p = Path(file_path)
        if not p.is_file():
            return None
        with p.open("r", encoding="utf-8", errors="replace") as f:
            return sum(1 for _ in f)
    except Exception:
        return None


def _walk_py_stmts(stmts: list[ast.stmt], depth: int, best: list[int]) -> None:
    for node in stmts:
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            _walk_py_stmts(node.body, 0, best)
            continue
        if isinstance(node, PY_NESTING_NODES):
            next_depth = depth + 1
            if next_depth > best[0]:
                best[0], best[1] = next_depth, getattr(node, "lineno", 1)
            _walk_py_branches(node, depth, next_depth, best)


def _walk_py_branches(node: ast.AST, depth: int, next_depth: int, best: list[int]) -> None:
    if isinstance(node, ast.If):
        _walk_py_stmts(node.body, next_depth, best)
        if len(node.orelse) == 1 and isinstance(node.orelse[0], ast.If):
            # Treat `elif` at the same nesting level as its parent `if`
            _walk_py_branches(node.orelse[0], depth, next_depth, best)
        else:
            _walk_py_stmts(node.orelse, next_depth, best)
        return
    for attr in ("body", "orelse", "finalbody"):
        sub = getattr(node, attr, None)
        if isinstance(sub, list):
            _walk_py_stmts(sub, next_depth, best)
    for handler in getattr(node, "handlers", []):
        _walk_py_stmts(handler.body, next_depth, best)
    for case in getattr(node, "cases", []):
        _walk_py_stmts(case.body, next_depth, best)


def _measure_python_nesting(text: str) -> tuple[int, int]:
    try:
        tree = ast.parse(text)
    except SyntaxError:
        return (0, 0)
    best = [0, 0]  # [max_depth, line_no]
    _walk_py_stmts(tree.body, 0, best)
    return (best[0], best[1])


def _strip_brace_noise(text: str) -> str:
    """Remove block comments, line comments, and quoted strings while preserving newlines."""
    pattern = re.compile(
        r"/\*[\s\S]*?\*/|//[^\n]*|\"(?:\\.|[^\"\\\n])*\"|'(?:\\.|[^'\\\n])*'|`(?:\\.|[^`\\])*`"
    )
    return pattern.sub(lambda m: "\n" * m.group(0).count("\n"), text)


def _measure_brace_nesting(text: str) -> tuple[int, int]:
    cleaned = _strip_brace_noise(text)
    stack: list[bool] = []  # True if brace opened a control-flow block
    ctrl_depth = 0
    max_depth, max_line = 0, 0
    recent_header = ""

    for lineno, line in enumerate(cleaned.splitlines(), 1):
        for ch in line:
            if ch == "{":
                is_ctrl = bool(CTRL_HEAD_RE.search(recent_header))
                stack.append(is_ctrl)
                ctrl_depth += 1 if is_ctrl else 0
                max_depth, max_line = (ctrl_depth, lineno) if ctrl_depth > max_depth else (max_depth, max_line)
                recent_header = ""
            elif ch == "}":
                ctrl_depth -= 1 if (stack and stack.pop()) else 0
                ctrl_depth = max(0, ctrl_depth)
                recent_header = ""
            elif ch == ";":
                recent_header = ""
            else:
                recent_header = (recent_header + ch)[-80:]
        recent_header = (recent_header + " ")[-80:]
    return (max_depth, max_line)


def measure_max_nesting(file_path: str | Path) -> tuple[int, int]:
    """Return (max_nesting_depth, line_number) for supported code files, else (0, 0)."""
    p = Path(file_path)
    if not p.is_file():
        return (0, 0)
    ext = p.suffix.lower()
    if ext not in BRACE_EXTENSIONS and ext != ".py":
        return (0, 0)
    try:
        text = p.read_text(encoding="utf-8", errors="replace")
    except Exception:
        return (0, 0)
    if ext == ".py":
        return _measure_python_nesting(text)
    return _measure_brace_nesting(text)
