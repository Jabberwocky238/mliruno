#!/usr/bin/env python3
"""SPEC phase 2 / phase 4 step 3: arith's folds leave mlirpass's legacy canonicalize file for the
dialect's directory.

legacy/patterns/arith/canonicalize.rs holds, in its first part (up to the end of `impl Rounded`),
the folds of arith's ops: the comparison predicates, the float helpers, `ArithFold`, `Folder` and
the rounding modes. That part moves, byte for byte, to src/dialects/arith/_fold.rs (shared by the
op files of the dialect); the patterns stay in the legacy file until they are ported. Moves only:
the port onto SSA<O> is a separate, hand-written change.

    python3 scripts/restructure/arith_folds_to_dialect.py            # move
    python3 scripts/restructure/arith_folds_to_dialect.py --check C  # compare with commit C
"""

import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SRC = "crates/mlirpass/src/legacy/patterns/arith/canonicalize.rs"
DST = "crates/mlirpass/src/dialects/arith/_fold.rs"
END = "impl Rounded {"


def split(text: str) -> tuple[str, str]:
    start = text.index(END)
    # the end of `impl Rounded { .. }`: the first line that is `}` alone after it
    close = text.index("\n}\n", start) + 3
    return text[:close], text[close:].lstrip("\n")


def main() -> int:
    args = sys.argv[1:]
    if args[:1] == ["--check"]:
        old = subprocess.run(["git", "show", f"{args[1]}:{SRC}"], cwd=ROOT, check=True, capture_output=True, text=True).stdout
        moved, rest = split(old)
        ok = (ROOT / DST).read_text() == moved and (ROOT / SRC).read_text() == rest
        print("ok" if ok else "differs")
        return 0 if ok else 1
    src = ROOT / SRC
    moved, rest = split(src.read_text())
    dst = ROOT / DST
    if dst.exists():
        print(f"already there: {DST}", file=sys.stderr)
        return 1
    dst.write_text(moved)
    src.write_text(rest)
    print(f"{SRC} -> {DST}: {moved.count(chr(10))} lines")
    return 0


if __name__ == "__main__":
    sys.exit(main())
