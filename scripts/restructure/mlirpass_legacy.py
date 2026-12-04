#!/usr/bin/env python3
"""SPEC phase 4 step 3 (with phase 2): mlirpass's old sources step aside for the port onto SSA<O>.

Everything under crates/mlirpass/src/ was written for `Body`, `Box<dyn Op>` and the interface
tables; none of it is built once mlirpass sits on mlircontext. This moves it, byte for byte, under
crates/mlirpass/src/legacy/ (same relative paths), out of the module tree, so the new core can take
the names the SPEC gives (`ir.rs`, `pass.rs`, `rewrite.rs`, `analysis.rs`). Each piece then leaves
legacy/ as it is ported; the directory is gone when the port is done.

    python3 scripts/restructure/mlirpass_legacy.py            # move
    python3 scripts/restructure/mlirpass_legacy.py --check C  # compare legacy/ with C's src/

--check C reads crates/mlirpass/src/ of commit C (`git show`, no copy of the repository) and checks
that each of its files is in legacy/ with the same bytes, and that legacy/ holds nothing else.
"""

import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SRC = ROOT / "crates/mlirpass/src"
DST = SRC / "legacy"
REL = "crates/mlirpass/src"


def move() -> int:
    if DST.exists():
        print(f"already there: {DST.relative_to(ROOT)}", file=sys.stderr)
        return 1
    entries = sorted(SRC.iterdir())
    DST.mkdir()
    for e in entries:
        print(f"{e.relative_to(ROOT)} -> {(DST / e.name).relative_to(ROOT)}")
        shutil.move(str(e), str(DST / e.name))
    return 0


def check(commit: str) -> int:
    listed = subprocess.run(["git", "ls-tree", "-r", "--name-only", commit, "--", REL], cwd=ROOT, check=True, capture_output=True, text=True).stdout.split()
    want = {p[len(REL) + 1:] for p in listed}
    have = {str(p.relative_to(DST)) for p in DST.rglob("*") if p.is_file()}
    bad = 0
    for rel in sorted(want):
        old = subprocess.run(["git", "show", f"{commit}:{REL}/{rel}"], cwd=ROOT, check=True, capture_output=True).stdout
        new = DST / rel
        if not new.is_file():
            print(f"missing: legacy/{rel}")
            bad += 1
        elif new.read_bytes() != old:
            print(f"differs: legacy/{rel}")
            bad += 1
    for rel in sorted(have - want):
        print(f"extra: legacy/{rel}")
        bad += 1
    print(f"{len(want)} files, {bad} problems")
    return 1 if bad else 0


def main() -> int:
    args = sys.argv[1:]
    if args[:1] == ["--check"]:
        if len(args) != 2:
            print("usage: --check <commit>", file=sys.stderr)
            return 2
        return check(args[1])
    return move()


if __name__ == "__main__":
    sys.exit(main())
