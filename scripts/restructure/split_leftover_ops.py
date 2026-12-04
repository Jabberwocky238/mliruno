#!/usr/bin/env python3
"""SPEC phase 1, P1-1: no `#[mlir::op]` in a dialect's `_` file. The ops `split_ops.py` left in
`_types.rs` (their `#[mlir::op(` attribute over several lines) go to a file of their own,
`dialects/<d>/<op>.rs` (named as `split_ops.py` names them), with the doc comments over them; the
dialect's `mod.rs` declares and re-exports it after `_types`; a `_types.rs` left with nothing but
its `use` is removed with its declaration.

    python3 scripts/restructure/split_leftover_ops.py
    python3 scripts/restructure/split_leftover_ops.py --check <before>   (P1-3, replay.py)
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from split_ops import file_name, modname  # noqa: E402

DIALECTS = Path(__file__).resolve().parents[2] / "crates/mlirformat/src/dialects"
ITEM = re.compile(r"((?:///[^\n]*\n)*#\[mlir::op\(\n.*?\n\)\]\npub struct (\w+)(?:<[^>]*>)? \{\n.*?\n\}\n)", re.S)


def main():
    for f in sorted(DIALECTS.glob("*/_*.rs")):
        text = f.read_text()
        found = ITEM.findall(text)
        if not found:
            continue
        d = f.parent
        mod = d / "mod.rs"
        mt = mod.read_text()
        decls = ""
        for item, _struct in found:
            op = re.search(r'#\[mlir::op\(\n\s*"([^"]+)"', item)[1]
            name = file_name(op, op.split(".")[0])
            if name[0].isdigit() or (d / f"{name}.rs").exists():
                name = "op_" + name
            (d / f"{name}.rs").write_text("use super::*;\n\n" + item)
            text = text.replace(item, "", 1)
            decls += f"mod {modname(name)};\npub use {modname(name)}::*;\n"
        text = re.sub(r"\n{3,}", "\n\n", text).rstrip("\n") + "\n"
        own = f"mod {f.stem};\npub use {f.stem}::*;\n"
        if own not in mt:
            raise SystemExit(f"split_leftover_ops: {mod} does not declare {f.stem}")
        if text.strip() == "use super::*;":
            f.unlink()
            mt = mt.replace(own, decls, 1)
        else:
            f.write_text(text)
            mt = mt.replace(own, own + decls, 1)
        mod.write_text(mt)
        print(f"split_leftover_ops: {f.relative_to(DIALECTS)}: {len(found)} ops")


if __name__ == "__main__":
    import sys as _sys
    if "--check" in _sys.argv:  # P1-3: rerun on <before> in memory, compare with the move commit (replay.py)
        _sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
        from replay import check as _check
        _sys.exit(_check(__file__, _sys.argv))
    main()
