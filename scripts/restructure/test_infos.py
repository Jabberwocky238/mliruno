#!/usr/bin/env python3
"""SPEC phase 1, `DialectRules` removed: moves the test dialect's tables by op name
(`tests/test_dialect/infos.rs`, `OPS` and `KINDS`) onto each op's own `#[mlir::op(..)]` as
`ods(..)` and `kinds(..)`, then deletes `infos.rs`.

    python3 scripts/restructure/test_infos.py
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rustsrc  # noqa: E402

DIR = Path(__file__).resolve().parents[2] / "crates" / "mlirformat" / "tests" / "test_dialect"
FILES = [DIR / "test.rs", DIR / "test_ops.rs"]
USE = "use mlirformat::{OdsAttr as C, OdsElem as Elem, OdsKind as K, OdsOrder as Order, OdsPick as Pick, OdsSign as Sign, OdsTypeOf as TypeOf};"


def top_items(s: str):
    """The comma-separated items of `s` at depth 0"""
    out, i, start = [], 0, 0
    while i < len(s):
        j = rustsrc.skip(s, i)
        if j != i:
            i = j
            continue
        if s[i] in "([{":
            i = rustsrc.close(s, i)
            continue
        if s[i] == ",":
            out.append(s[start:i].strip())
            start = i + 1
        i += 1
    if s[start:].strip():
        out.append(s[start:].strip())
    return out


def table(src: str, name: str):
    m = re.search(rf"pub const {name}: [^=]+= &\[", src)
    end = rustsrc.close(src, m.end() - 1)
    return [rustsrc_tuple(t) for t in top_items(src[m.end():end - 1])]


def rustsrc_tuple(t: str):
    assert t.startswith("(") and t.endswith(")"), t
    return top_items(t[1:-1])


def main():
    src = (DIR / "infos.rs").read_text()
    adds: dict[str, list[str]] = {}
    for name, attrs in table(src, "OPS"):
        assert attrs.startswith("&[") and attrs.endswith("]"), attrs
        pairs = [rustsrc_tuple(p) for p in top_items(attrs[2:-1])]
        adds.setdefault(name.strip('"'), []).append("ods(" + ", ".join(f"{n} = {c}" for n, c in pairs) + ")")
    for name, ins, outs in table(src, "KINDS"):
        parts = []
        for key, k in (("operands", ins), ("results", outs)):
            if k != "None":
                m = re.fullmatch(r"Some\(&(\[.*\])\)", k, re.S)
                parts.append(f"{key} = {m.group(1)}")
        adds.setdefault(name.strip('"'), []).append("kinds(" + ", ".join(parts) + ")")
    texts = {f: f.read_text() for f in FILES}
    changed = set()
    missing = []
    for op, extra in adds.items():
        for f, s in texts.items():
            m = re.search(rf'#\[mlir::op\("{re.escape(op)}"', s)
            if m:
                end = rustsrc.close(s, m.end() - len(op) - 3)
                inner = s[m.end() - len(op) - 2:end - 1]
                assert not re.search(r"\b(ods|kinds)\(", inner), op
                changed.add(f)
                texts[f] = s[:end - 1] + ", " + ", ".join(extra) + s[end - 1:]
                break
        else:
            missing.append(op)
    if missing:
        sys.exit("no #[mlir::op] for: " + ", ".join(missing))
    for f, s in texts.items():
        if f in changed and USE not in s:
            # after the last top `use` line
            uses = list(re.finditer(r"^use [^\n]*;\n", s, re.M))
            at = uses[-1].end() if uses else 0
            s = s[:at] + USE + "\n" + s[at:]
        f.write_text(s)
    (DIR / "infos.rs").unlink()
    print(f"test_infos: {len(adds)} ops")


if __name__ == "__main__":
    main()
