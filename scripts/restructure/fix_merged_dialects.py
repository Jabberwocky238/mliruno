#!/usr/bin/env python3
"""After merge_dialects.py: each merged `<d>.rs` takes one set of `use`s (deduplicated by the
name they bind, none of its own items), its inner attributes at the top, and `r#async` where a
path names the async dialect; mliropt.rs's re-exports once each.

    python3 scripts/restructure/fix_merged_dialects.py
"""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "crates/mlirformat/src"
D = SRC / "dialects"


def split_top(s):
    """`a, b::{c, d}, e` -> its parts at depth 0"""
    out, depth, cur = [], 0, ""
    for c in s:
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
        if c == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += c
    if cur.strip():
        out.append(cur.strip())
    return out


def leaves(prefix, tree):
    """The paths of a use tree: `a::{b, c::d as e}` -> [(a::b, b), (a::c::d, e)]"""
    tree = tree.strip()
    m = re.match(r"^(.*?)\{(.*)\}$", tree, re.S)
    if m and "{" not in m[1]:
        head = prefix + m[1]
        out = []
        for part in split_top(m[2]):
            out += leaves(head, part)
        return out
    full = prefix + tree
    alias = re.match(r"^(.*)\s+as\s+(\w+)$", full, re.S)
    if alias:
        return [(alias[1].strip(), alias[2])]
    if full.endswith("::self"):
        full = full[: -len("::self")]
    name = full.split("::")[-1]
    return [(full, name)]


def items(text):
    return set(re.findall(r"(?m)^(?:pub(?:\([^)]*\))? )?(?:struct|enum|fn|trait|type|const|static|mod|union) (\w+)", text))


def fix(path):
    d = path.stem
    text = path.read_text()
    # every `use` at the start of a line, outside any block (column 0), with its attributes
    uses, kept_attrs = [], []
    def take(m):
        if m[1]:
            # a use under attributes (`#[cfg(..)]`) stays as it is
            text = m[0].rstrip("\n")
            if text not in kept_attrs:
                kept_attrs.append(text)
            return ""
        uses.append((m[2] or "", m[3]))
        return ""
    body = re.sub(r"(?m)^((?:#\[[^\]]*\]\n)*)(pub(?:\([^)]*\))? )?use ([^;]*);[ \t]*\n", take, text)
    own = items(body)
    selfpaths = (f"super::{d}::", f"crate::dialects::{d}::", f"crate::{d}::", "self::", f"super::r#{d}::", f"crate::r#{d}::")
    seen, keep = {}, []
    for vis, tree in uses:
        for full, name in leaves("", tree.replace("\n", " ")):
            full = re.sub(r"\s+", "", full)
            if any(full.startswith(p) for p in selfpaths):
                continue
            if name in own and name != "_" and not full.startswith("crate::dialects::"):
                continue
            alias = "" if full.split("::")[-1] == name else f" as {name}"
            if name in seen:
                # the more visible of the two
                at = seen[name]
                if vis and not keep[at].startswith("pub"):
                    keep[at] = f"{vis}use {full}{alias};"
                continue
            seen[name] = len(keep)
            keep.append(f"{vis}use {full}{alias};")
    # inner attributes and the module doc first
    inner = []
    def take_inner(m):
        if m[0].strip() not in inner:
            inner.append(m[0].strip())
        return ""
    body = re.sub(r"(?m)^#!\[[^\n]*\]\s*\n", take_inner, body)
    lines = body.split("\n")
    i = 0
    while i < len(lines) and (lines[i].startswith("//!") or lines[i].strip() == ""):
        i += 1
    head, rest = "\n".join(lines[:i]).strip("\n"), "\n".join(lines[i:]).strip("\n")
    out = "\n\n".join(x for x in [head, "\n".join(inner), "\n".join(keep), "\n".join(kept_attrs), rest] if x) + "\n"
    out = re.sub(r"\b(super|crate::dialects|crate)::async::", r"\1::r#async::", out)
    path.write_text(out)


def main():
    for f in sorted(D.glob("*.rs")):
        if f.name in ("mod.rs",):
            continue
        fix(f)
    # mliropt.rs: the re-export of the dialects, each name once
    p = SRC / "mliropt.rs"
    t = p.read_text()
    def dedupe(m):
        names = []
        for n in split_top(m[1]):
            if n not in names:
                names.append(n)
        return "pub use crate::dialects::{" + ", ".join(names) + "};"
    t = re.sub(r"pub use crate::dialects::\{([^}]*)\};", dedupe, t)
    t = re.sub(r"\b(super|crate::dialects|crate)::async::", r"\1::r#async::", t)
    p.write_text(t)
    for f in SRC.rglob("*.rs"):
        s = f.read_text()
        u = re.sub(r"\b(super|crate::dialects|crate)::async::", r"\1::r#async::", s)
        if u != s:
            f.write_text(u)


if __name__ == "__main__":
    import sys as _sys
    if "--check" in _sys.argv:  # P1-3: rerun on <before> in memory, compare with the move commit (replay.py)
        _sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
        from replay import check as _check
        _sys.exit(_check(__file__, _sys.argv))
    main()
