#!/usr/bin/env python3
"""SPEC phase 2 / phase 4 step 3: a dialect's legacy canonicalize file splits into the dialect's
directory of mlirpass, byte for byte.

    python3 scripts/restructure/patterns_to_dialect.py DIALECT SRC            # move
    python3 scripts/restructure/patterns_to_dialect.py --check C DIALECT SRC  # compare with commit C

In SRC (a legacy file, `#[crate::patterns] impl <X>Canon { .. }` holding `#[rewrite(..)] fn`s):

* each `#[rewrite(DIALECT::Op, ..)] fn` goes to the end of crates/mlirpass/src/dialects/DIALECT/
  <file>.rs, <file> the name of Op's file in mlirformat (crates/mlirformat/src/dialects/DIALECT);
* everything else (what the patterns share, the folds, patterns rooted at another dialect's ops,
  the impl's other fns) goes, in order, to crates/mlirpass/src/dialects/DIALECT/_canonicalize.rs
  (after what is there, when an earlier SRC of the dialect moved there);
* `DIALECT_hand::X` / `DIALECT_ops::X` (the old hand-written ops) count as `DIALECT::X`, its file that of `X` or
  of `XOp`;
* SRC goes.

Moves only: the port onto SSA<O> is a separate, hand-written change.
"""

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
MORE = "\n// ---- moved here as it was from another legacy file of the dialect, to port onto SSA<O> ----\n\n"
HEADER = "\n// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----\n\n"


def op_files(dialect: str) -> dict:
    files = {}
    for f in (ROOT / "crates/mlirformat/src/dialects" / dialect).glob("*.rs"):
        for m in re.finditer(r"pub struct (\w+)<'a>", f.read_text()):
            files.setdefault(m.group(1), f.stem)
    return files


def split(text: str, dialect: str):
    start = re.search(r"#\[crate::patterns\]\nimpl \w+ \{\n", text)
    end = text.index("\n}\n", start.end())
    body = text[start.end():end + 1]
    lines = body.split("\n")
    by_op, other, rest, i = {}, [], [], 0
    while i < len(lines):
        m = re.match(r"\s*#\[rewrite\((\w+)::(\w+)", lines[i])
        if not m:
            rest.append(lines[i])
            i += 1
            continue
        if "".join(rest).strip():
            other.append("\n".join(rest).strip("\n") + "\n")
        rest = []
        j, depth, opened = i, 0, False
        while True:
            depth += lines[j].count("{") - lines[j].count("}")
            if "{" in lines[j] and j > i:
                opened = True
            if opened and depth == 0:
                break
            j += 1
        block = "\n".join(lines[i:j + 1]) + "\n"
        if m.group(1) in (dialect, dialect + "_hand", dialect + "_ops"):
            by_op.setdefault(m.group(2), []).append(block)
        else:
            other.append(block)
        i = j + 1
    if "".join(rest).strip():
        other.append("\n".join(rest).strip("\n") + "\n")
    shared = text[:start.start()] + text[end + 3:]
    if other:
        shared = shared.rstrip("\n") + "\n" + HEADER + "\n".join(other)
    return shared, by_op


def outputs(text: str, dialect: str, read):
    shared, by_op = split(text, dialect)
    files = op_files(dialect)
    d = f"crates/mlirpass/src/dialects/{dialect}"
    shared_path = f"{d}/_canonicalize.rs"
    before = read(shared_path)
    out = {shared_path: before.rstrip("\n") + "\n" + MORE + shared if before else shared}
    for op, blocks in by_op.items():
        path = f"{d}/{files.get(op) or files[op + 'Op']}.rs"
        out[path] = read(path) + HEADER + "\n".join(blocks)
    return out


def main() -> int:
    args = sys.argv[1:]
    if args[:1] == ["--check"]:
        c, dialect, src = args[1:4]
        show = lambda p: subprocess.run(["git", "show", f"{c}:{p}"], cwd=ROOT, capture_output=True, text=True).stdout
        bad = sum((ROOT / p).read_text() != want for p, want in outputs(show(src), dialect, show).items())
        bad += (ROOT / src).exists()
        print("ok" if not bad else f"{bad} problems")
        return 1 if bad else 0
    dialect, src = args[:2]
    read = lambda p: (ROOT / p).read_text() if (ROOT / p).exists() else ""
    for path, text in outputs((ROOT / src).read_text(), dialect, read).items():
        (ROOT / path).write_text(text)
        print(path)
    (ROOT / src).unlink()
    return 0


if __name__ == "__main__":
    sys.exit(main())
