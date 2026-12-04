#!/usr/bin/env python3
"""SPEC phase 4, step 2: mlirformat-macros goes into crates/macros (mliruno-macros), every proc macro of
mliruno in one crate (user 2026-12-04; mlirformat's are this session's to move).

    crates/mlirformat/macros/src/{op,cases,syntax,mlir_cases}.rs -> crates/macros/src/ (as they are)
    crates/mlirformat/macros/                                     removed
        (its `dialect.rs`, `#[mlir::dialect]`, does not come: mliruno-macros' `#[dialect]` takes its place)

The entries of the four macros go into crates/macros/src/lib.rs by hand, in the commit after.

The source is read at a commit (`git show <commit>:<path>`), never from a copy of the repository.

    mlirformat_macros_merge.py <commit>           moves
    mlirformat_macros_merge.py --check <commit>   compares the files with what the move makes
"""

import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
OLD = "crates/mlirformat/macros"
NEW = "crates/macros/src"
MOVED = ["op", "cases", "syntax", "mlir_cases"]


def show(commit: str, path: str) -> str:
    return subprocess.run(["git", "show", f"{commit}:{path}"], cwd=ROOT, check=True, capture_output=True, text=True).stdout


def files(commit: str) -> list[str]:
    out = subprocess.run(["git", "ls-tree", "-r", "--name-only", commit, OLD], cwd=ROOT, check=True, capture_output=True, text=True).stdout
    return out.split()


def main() -> None:
    args = sys.argv[1:]
    check = args[:1] == ["--check"]
    commit = args[-1]
    plan: dict[str, str | None] = {f: None for f in files(commit)}
    for m in MOVED:
        plan[f"{NEW}/{m}.rs"] = show(commit, f"{OLD}/src/{m}.rs")
    bad = 0
    for rel, text in plan.items():
        path = os.path.join(ROOT, rel)
        if check:
            same = (not os.path.exists(path)) if text is None else (os.path.exists(path) and open(path, encoding="utf-8").read() == text)
            print(f"{'ok' if same else 'FAIL'} {rel}")
            bad += not same
        elif text is None:
            if os.path.exists(path):
                os.remove(path)
        else:
            with open(path, "w", encoding="utf-8") as f:
                f.write(text)
    if not check:
        for d in [f"{OLD}/src", OLD]:
            p = os.path.join(ROOT, d)
            if os.path.isdir(p) and not os.listdir(p):
                os.rmdir(p)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
