#!/usr/bin/env python3
"""SPEC phase 1, the verifier's layers: moves each dialect's type and attribute checks (`ty`,
`attr`, `dense_element` of its `impl DialectRules` in `dialects/<d>/_verify.rs`) to an
`impl VerifyDialect` of its dialect struct, and marks the struct's `#[mlir::dialect(..)]` with
`verifier`. A `DialectRules` left with no op checks is removed, and with it its registration.

    python3 scripts/restructure/verify_dialect.py
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rustsrc  # noqa: E402

SRC = Path(__file__).resolve().parents[2] / "crates" / "mlirformat" / "src"
RENAME = {"ty": "verify_type", "attr": "verify_attr", "dense_element": "dense_element"}


def dialect_struct(d: Path) -> str:
    s = (d / "mod.rs").read_text()
    m = re.search(r"#\[mlir::dialect\(", s)
    end = rustsrc.close(s, m.end() - 1)
    m = re.compile(r"\]\s*pub struct (\w+);").match(s, end)
    assert m, d
    return m.group(1)


def mark(d: Path):
    p = d / "mod.rs"
    s = p.read_text()
    m = re.search(r"#\[mlir::dialect\(", s)
    end = rustsrc.close(s, m.end() - 1)
    inner = s[m.end():end - 1]
    if re.search(r"\bverifier\b", inner):
        return
    stripped = inner.rstrip()
    sep = "" if stripped.endswith(",") else ","
    tail = inner[len(stripped):]
    p.write_text(s[:m.end()] + stripped + sep + (" verifier" if "\n" not in tail else "\n    verifier,") + tail + s[end - 1:])


def unregister(d: Path, rules: str):
    p = SRC / "op.rs"
    s = p.read_text()
    s, n = re.subn(rf"\n[ \t]*#\[cfg\(feature = \"dialect\.{re.escape(d.name)}\"\)\]\n[ \t]*opt\.rules\(crate::dialects::(?:r#)?{re.escape(d.name)}::Rules\);", "", s)
    p.write_text(s)
    m = d / "mod.rs"
    t = m.read_text()
    t = re.sub(r"\npub\(crate\) use _verify::\w+ as Rules;", "", t)
    m.write_text(t)


def main():
    for p in sorted(SRC.glob("dialects/*/_verify.rs")):
        s = p.read_text()
        m = re.search(r"\nimpl DialectRules for (\w+) \{", s)
        if not m:
            continue
        rules = m.group(1)
        body_start = m.end() - 1
        body_end = rustsrc.close(s, body_start)
        items = rustsrc.fns(s, body_start, body_end)
        moved = [(a, b, n) for a, b, n in items if n in RENAME]
        if not moved:
            continue
        texts = []
        for a, b, n in moved:
            t = s[a:b]
            t = re.sub(rf"\bfn {n}\(", f"fn {RENAME[n]}(", t, count=1)
            t = re.sub(r"\bSelf::", f"{rules}::", t)
            texts.append(t.rstrip())
        keep = s[body_start:body_end]
        for a, b, n in reversed(moved):
            keep = keep[:a - body_start] + keep[b - body_start:]
        keep = re.sub(r"\n\s*\n(\s*\})$", r"\n\1", keep)
        d = p.parent
        ds = dialect_struct(d)
        vd = f"\n\nimpl crate::VerifyDialect for super::{ds} {{\n" + "\n\n".join(texts) + "\n}"
        if not any(n == "op" for _, _, n in items):
            # no op checks left: the `DialectRules` goes
            head = m.start()
            s = s[:head] + vd + s[body_end:]
            unregister(d, rules)
        else:
            s = s[:body_start] + keep + vd + s[body_end:]
        p.write_text(s)
        mark(d)
        print(f"{d.name}: {', '.join(n for _, _, n in moved)}")


if __name__ == "__main__":
    main()
