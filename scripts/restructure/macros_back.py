#!/usr/bin/env python3
"""Each crate's macros in a sub-crate of its own again (user 2026-12-04: one crate for all macros was
the wrong decision); crates/macros (mliruno-macros) goes.

    crates/macros/src/{dialect,dialect_set,common}.rs     -> crates/mlircontext/macros/src/ (mlircontext-macros)
    crates/macros/src/{op,cases,syntax,mlir_cases}.rs     -> crates/mlirformat/macros/src/  (mlirformat-macros)
    crates/macros/                                         removed

as they are. The sub-crates' Cargo.toml and lib.rs (each macro's entry) are written by hand in the
commit after.

The source is read at a commit (`git show <commit>:<path>`), never from a copy of the repository.

    macros_back.py <commit>           moves
    macros_back.py --check <commit>   compares the files with what the move makes
"""

import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
OLD = "crates/macros"
TO = {
    "dialect": "crates/mlircontext/macros/src",
    "dialect_set": "crates/mlircontext/macros/src",
    "common": "crates/mlircontext/macros/src",
    "op": "crates/mlirformat/macros/src",
    "cases": "crates/mlirformat/macros/src",
    "syntax": "crates/mlirformat/macros/src",
    "mlir_cases": "crates/mlirformat/macros/src",
}


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout


def main() -> None:
    args = sys.argv[1:]
    check = args[:1] == ["--check"]
    commit = args[-1]
    plan: dict[str, str | None] = {f: None for f in git("ls-tree", "-r", "--name-only", commit, OLD).split()}
    for m, d in TO.items():
        plan[f"{d}/{m}.rs"] = git("show", f"{commit}:{OLD}/src/{m}.rs")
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
            os.makedirs(os.path.dirname(path), exist_ok=True)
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
