#!/usr/bin/env python3
"""SPEC phase 1 (P1-2): the ODS constraints of `crates/mlirformat/src/verifier/ods.gen.rs` (each
op's inherent attributes, and its operands' and results' kinds) onto each op's own
`#[mlir::op(.., ods(..), kinds(..))]`; the table by op name goes.

    python3 scripts/restructure/annotate_ods.py
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FMT = ROOT / "crates/mlirformat"
sys.path.insert(0, str(Path(__file__).parent))
from split_ops import skip_lit  # noqa: E402


def top(s):
    """`a, b(c, d), e` at depth 0"""
    out, d, cur, i = [], 0, "", 0
    while i < len(s):
        k = skip_lit(s, i)
        if k != i:
            cur += s[i:k]
            i = k
            continue
        c = s[i]
        if c in "([{":
            d += 1
        elif c in ")]}":
            d -= 1
        if c == "," and d == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += c
        i += 1
    if cur.strip():
        out.append(cur.strip())
    return out


def table():
    text = (FMT / "src/verifier/ods.gen.rs").read_text()
    ops_part, kinds_part = text.split("pub(super) const KINDS", 1)
    attrs, kinds = {}, {}
    for line in ops_part.splitlines():
        m = re.match(r'\s*\("([^"]+)", &\[(.*)\]\),\s*$', line)
        if m:
            attrs[m[1]] = [re.match(r'\("([^"]+)",\s*(.*)\)$', x, re.S).groups() for x in top(m[2])]
    for line in kinds_part.splitlines():
        m = re.match(r'\s*\("([^"]+)", (.*)\),\s*$', line)
        if m:
            ins, outs = top(m[2])
            unwrap = lambda x: None if x == "None" else re.match(r"Some\(&\[(.*)\]\)$", x)[1]
            kinds[m[1]] = (unwrap(ins), unwrap(outs))
    return attrs, kinds


def attr_end(text, start):
    depth, i = 0, text.index("(", start)
    while i < len(text):
        k = skip_lit(text, i)
        if k != i:
            i = k
            continue
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    raise ValueError


def main():
    attrs, kinds = table()
    where = {}
    for f in (FMT / "src/dialects").rglob("*.rs"):
        for m in re.finditer(r'#\[mlir::op\("([^"]+)"', f.read_text()):
            where.setdefault(m[1], f)
    files, missing = {}, []
    for op in sorted(set(attrs) | set(kinds)):
        if op not in where:
            missing.append(op)
            continue
        parts = []
        if attrs.get(op):
            parts.append("ods(" + ", ".join(f'"{n}" = {c}' for n, c in attrs[op]) + ")")
        if op in kinds:
            ins, outs = kinds[op]
            ks = ([f"operands = [{ins}]"] if ins is not None else []) + ([f"results = [{outs}]"] if outs is not None else [])
            if ks:
                parts.append("kinds(" + ", ".join(ks) + ")")
        if parts:
            files.setdefault(where[op], []).append((op, ", ".join(parts)))
    for f, items in files.items():
        text = f.read_text()
        for op, add in items:
            m = re.search(r'#\[mlir::op\("' + re.escape(op) + '"', text)
            end = attr_end(text, m.start())
            text = text[:end] + ", " + add + text[end:]
        f.write_text(text)
    print(f"{sum(len(v) for v in files.values())} ops annotated; {len(missing)} ops of the table have no struct")


if __name__ == "__main__":
    import sys as _sys
    if "--check" in _sys.argv:  # P1-3: rerun on <before> in memory, compare with the move commit (replay.py)
        _sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
        from replay import check as _check
        _sys.exit(_check(__file__, _sys.argv))
    main()
