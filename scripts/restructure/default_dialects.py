#!/usr/bin/env python3
"""Puts on each op whose MLIR op has a `getDefaultDialect` (OpAsmOpInterface) that dialect:
`#[mlir::op("pdl.pattern", default_dialect = "pdl", ..)]`. Its regions then name that dialect's ops
without it, read and written (`operation` for `pdl.operation` in a `pdl.pattern`).

    python3 scripts/restructure/default_dialects.py           edit the op files
    python3 scripts/restructure/default_dialects.py --check   exit 1 unless every op has it

The table was read from MLIR 23.1.5's sources: `getDefaultDialect` in include/mlir/Dialect/**/*.td
and lib/Dialect/**/*.cpp (PDL.cpp for pdl.pattern / pdl.rewrite), BuiltinOps.td for builtin.module.
"""

import re
import sys
from pathlib import Path

DIALECTS = Path(__file__).resolve().parents[2] / "crates" / "mlirformat" / "src" / "dialects"

TABLE = [
    ("builtin.module", "builtin"),
    ("func.func", "func"),
    ("shape.function_library", "shape"),
    ("shape.func", "shape"),
    ("async.func", "async"),
    ("emitc.file", "emitc"),
    ("emitc.expression", "emitc"),
    ("emitc.for", "emitc"),
    ("emitc.func", "emitc"),
    ("emitc.if", "emitc"),
    ("emitc.switch", "emitc"),
    ("emitc.do", "emitc"),
    ("transform.foreach", "transform"),
    ("transform.sequence", "transform"),
    ("transform.with_pdl_patterns", "transform"),
    ("pdl.pattern", "pdl"),
    ("pdl.rewrite", "pdl"),
]


def main():
    check = "--check" in sys.argv
    bad = edits = 0
    for op, ns in TABLE:
        files = [f for f in (DIALECTS / op.split(".")[0]).glob("*.rs") if f'#[mlir::op("{op}"' in f.read_text()]
        if len(files) != 1:
            print(f"{op}: {len(files)} files define it")
            bad += 1
            continue
        f = files[0]
        src = f.read_text()
        if re.search(rf'#\[mlir::op\("{re.escape(op)}"[^\n]*\bdefault_dialect = "{ns}"', src):
            continue
        if check:
            print(f"{f.relative_to(DIALECTS)}: no default_dialect = \"{ns}\"")
            bad += 1
            continue
        src, n = re.subn(rf'#\[mlir::op\("{re.escape(op)}"', f'#[mlir::op("{op}", default_dialect = "{ns}"', src, count=1)
        assert n == 1
        f.write_text(src)
        edits += 1
    print(f"default_dialects: {len(TABLE)} ops, {edits} edited, {bad} problems")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    import sys as _sys
    _at = _sys.argv.index("--check") if "--check" in _sys.argv else -1
    if 0 <= _at < len(_sys.argv) - 1:  # P1-3: `--check <before>` reruns on <before> in memory (replay.py); a bare `--check` is this script's own
        _sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
        from replay import check as _check
        _sys.exit(_check(__file__, _sys.argv))
    main()
