#!/usr/bin/env python3
"""SPEC phase 4, step 2b: each mlirformat dialect is declared once, by mlircontext's `#[dialect]`.

In each `crates/mlirformat/src/dialects/<d>/mod.rs`:

    #[mlir::dialect("cf", ops = [Br, CondBr], dependents = ["arith"], verifier)]
    pub struct CfDialect;

becomes

    #[mlircontext::dialect("cf", ops = [Br<'a>, CondBr<'a>])]
    #[derive(mlir::Ops)]
    #[ops(verifier)]
    pub enum CfDialect<'a> {}

- each op takes the lifetime every `#[mlir::op]` struct has;
- `dependents` goes: the dialects a dialect needs are its Cargo feature's (SPEC phase 4, "方言依赖");
- the flags (`verifier`, `materializer`, `canonicalizer`) go to mlirformat's `#[derive(mlir::Ops)]`,
  which dispatches the dialect's reading, printing and checks by `match`.

The source is read at a commit (`git show <commit>:<path>`), never from a copy of the repository.

    dialect_enums.py <commit>           rewrites
    dialect_enums.py --check <commit>   compares
"""

import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
DIALECTS = "crates/mlirformat/src/dialects"
DECL = re.compile(r"#\[mlir::dialect\((?P<args>.*?)\)\]\s*pub struct (?P<name>\w+);", re.S)


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout


def rewrite(src: str) -> str:
    m = DECL.search(src)
    assert m, "no #[mlir::dialect]"
    args, name = m.group("args"), m.group("name")
    ns = re.match(r'\s*("[^"]*")', args).group(1)
    ops_text = re.search(r"ops\s*=\s*\[(.*?)\]", args, re.S).group(1)
    ops = [o.strip() for o in ops_text.split(",") if o.strip()]
    rest = re.sub(r"(ops|dependents)\s*=\s*\[.*?\]", "", args[len(re.match(r'\s*"[^"]*"', args).group(0)) :], flags=re.S)
    flags = [f.strip() for f in rest.split(",") if f.strip()]
    for f in flags:
        assert re.fullmatch(r"\w+", f), f
    listed = ",\n        ".join(f"{o}<'a>" for o in ops)
    out = f"#[mlircontext::dialect(\n    {ns},\n    ops = [\n        {listed},\n    ]\n)]\n#[derive(mlir::Ops)]\n"
    if flags:
        out += f"#[ops({', '.join(flags)})]\n"
    out += f"pub enum {name}<'a> {{}}"
    return src[: m.start()] + out + src[m.end() :]


def main() -> None:
    args = sys.argv[1:]
    check = args[:1] == ["--check"]
    commit = args[-1]
    bad = 0
    for rel in git("ls-tree", "-r", "--name-only", commit, DIALECTS).split():
        if not rel.endswith("/mod.rs") or rel.count("/") != 5:
            continue
        text = rewrite(git("show", f"{commit}:{rel}"))
        path = os.path.join(ROOT, rel)
        if check:
            same = open(path, encoding="utf-8").read() == text
            bad += not same
            if not same:
                print(f"FAIL {rel}")
        else:
            with open(path, "w", encoding="utf-8") as f:
                f.write(text)
    if check:
        print("ok" if not bad else f"{bad} FAIL")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
