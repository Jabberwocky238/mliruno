#!/usr/bin/env python3
"""SPEC phase 2 (with 3A): the lowerings into the llvm dialect leave mlirllvm for mlirpass.

mlirllvm no longer builds src/passes, src/patterns, src/targets, transform.rs and registry.gen.rs
(its entry is LLVM IR now); they are mlirpass code that lived there. This moves them, unchanged,
under crates/mlirpass/src/llvm/, where the phase-2 restructuring later spreads them over
conversion/. Moves only: the glue that builds them in mlirpass is a separate, hand-written change.

    python3 scripts/restructure/llvm_lowerings_to_mlirpass.py [--check]

--check prints the moves and changes nothing.
"""

import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SRC = ROOT / "crates/mlirllvm/src"
DST = ROOT / "crates/mlirpass/src/llvm"
MOVED = ["passes", "patterns", "targets", "transform.rs", "registry.gen.rs"]


def main() -> int:
    check = "--check" in sys.argv[1:]
    moves = [(SRC / name, DST / name) for name in MOVED]
    for src, dst in moves:
        if not src.exists():
            print(f"missing: {src.relative_to(ROOT)}", file=sys.stderr)
            return 1
        if dst.exists():
            print(f"already there: {dst.relative_to(ROOT)}", file=sys.stderr)
            return 1
    for src, dst in moves:
        print(f"{src.relative_to(ROOT)} -> {dst.relative_to(ROOT)}")
        if not check:
            DST.mkdir(parents=True, exist_ok=True)
            subprocess.run(["git", "mv", str(src), str(dst)], cwd=ROOT, check=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
