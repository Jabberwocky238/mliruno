#!/usr/bin/env python3
"""SPEC phase 2 / phase 4 step 3: arith's canonicalization patterns leave mlirpass's legacy file for
the dialect's directory.

What is left of legacy/patterns/arith/canonicalize.rs (its folds went before, by
arith_folds_to_dialect.py) splits three ways, byte for byte:

* each `#[rewrite(arith::X, ..)] fn ..` of `impl ArithCanon` goes to the end of the op file of X,
  src/dialects/arith/<x>.rs (the file named as mlirformat names the op's);
* what the patterns share (before `#[crate::patterns]`) and the `impl ArithCanon` after the
  patterns (materialize, the list of patterns) go to src/dialects/arith/_canonicalize.rs;
* the legacy file goes.

The port onto SSA<O> (each pattern a type) is a separate, hand-written change.

    python3 scripts/restructure/arith_patterns_to_dialect.py            # move
    python3 scripts/restructure/arith_patterns_to_dialect.py --check C  # compare with commit C
"""

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SRC = "crates/mlirpass/src/legacy/patterns/arith/canonicalize.rs"
DIR = "crates/mlirpass/src/dialects/arith"
FILES = {
    "AddI": "addi", "AddUIExtended": "addui_extended", "AndI": "andi", "Bitcast": "bitcast", "CmpF": "cmpf", "CmpI": "cmpi",
    "DivF": "divf", "ExtSI": "extsi", "IndexCast": "index_cast", "IndexCastUI": "index_castui", "MulF": "mulf", "MulI": "muli",
    "MulSIExtended": "mulsi_extended", "MulUIExtended": "mului_extended", "OrI": "ori", "SIToFP": "sitofp", "Select": "select",
    "SubF": "subf", "SubI": "subi", "SubUIExtended": "subui_extended", "TruncF": "truncf", "TruncI": "trunci", "UIToFP": "uitofp",
    "XOrI": "xori",
}
HEADER = "\n// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----\n\n"


def split(text: str):
    start = text.index("#[crate::patterns]\nimpl ArithCanon {\n")
    shared = text[:start]
    body_start = start + len("#[crate::patterns]\nimpl ArithCanon {\n")
    end = text.index("\n}\n", body_start)
    body = text[body_start:end + 1]
    tail = text[end + 3:].lstrip("\n")
    by_op = {}
    lines = body.split("\n")
    i = 0
    while i < len(lines):
        m = re.match(r"\s*#\[rewrite\(arith::(\w+)", lines[i])
        if not m:
            i += 1
            continue
        j, depth, opened = i, 0, False
        while True:
            depth += lines[j].count("{") - lines[j].count("}")
            if "{" in lines[j] and j > i:
                opened = True
            if opened and depth == 0:
                break
            j += 1
        by_op.setdefault(m.group(1), []).append("\n".join(lines[i:j + 1]) + "\n")
        i = j + 1
    return shared, by_op, tail


def outputs(text: str, read):
    shared, by_op, tail = split(text)
    out = {f"{DIR}/_canonicalize.rs": shared.rstrip("\n") + "\n\n" + tail}
    for op, blocks in by_op.items():
        path = f"{DIR}/{FILES[op]}.rs"
        out[path] = read(path) + HEADER + "\n".join(blocks)
    return out


def main() -> int:
    args = sys.argv[1:]
    if args[:1] == ["--check"]:
        c = args[1]
        show = lambda p: subprocess.run(["git", "show", f"{c}:{p}"], cwd=ROOT, check=True, capture_output=True, text=True).stdout
        bad = 0
        for path, want in outputs(show(SRC), show).items():
            if (ROOT / path).read_text() != want:
                print(f"differs: {path}")
                bad += 1
        if (ROOT / SRC).exists():
            print(f"still there: {SRC}")
            bad += 1
        print("ok" if not bad else f"{bad} problems")
        return 1 if bad else 0
    src = ROOT / SRC
    for path, text in outputs(src.read_text(), lambda p: (ROOT / p).read_text()).items():
        (ROOT / path).write_text(text)
        print(path)
    src.unlink()
    return 0


if __name__ == "__main__":
    sys.exit(main())
