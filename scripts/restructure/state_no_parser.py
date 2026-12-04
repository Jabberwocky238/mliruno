#!/usr/bin/env python3
"""Building an op takes no parser (user 2026-12-04): `Op::state(parts, attrs, loc)`; what reading
needs, an operand read before its definition taking the type of its type variable, is the parts'
`typed(p)`.

In `crates/mlirformat/src/**.rs`:

    X::state(p, XParts { .. }, attrs, loc)
becomes
    X::state(XParts { .. }.typed(p), attrs, loc)
    X::state(p, parts, attrs, loc)              (and `X::state(parts.typed(p), attrs, loc)`)

The source is read at a commit (`git show <commit>:<path>`), never from a copy of the repository.

    state_no_parser.py <commit>           rewrites
    state_no_parser.py --check <commit>   compares
"""

import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
SRC = "crates/mlirformat/src"
CALL = re.compile(r"(\b\w+::state\()(\w+), (\w+Parts\s*\{|\w+,)")


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout


def brace_end(s: str, i: int) -> int:
    """the index after the `}` closing the `{` at `i`"""
    depth = 0
    while i < len(s):
        c = s[i]
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return i + 1
        elif c == '"':
            i += 1
            while s[i] != '"':
                i += 2 if s[i] == "\\" else 1
        i += 1
    raise ValueError("unbalanced")


def rewrite(src: str) -> str:
    out, at = [], 0
    for m in CALL.finditer(src):
        if m.start() < at:
            continue
        end = brace_end(src, m.end() - 1) if m.group(3).endswith("{") else m.end() - 1
        out.append(src[at : m.start()])
        out.append(f"{m.group(1)}{src[m.start(3):end]}.typed({m.group(2)})")
        at = end
    out.append(src[at:])
    return "".join(out)


def main() -> None:
    args = sys.argv[1:]
    check = args[:1] == ["--check"]
    commit = args[-1]
    bad = changed = 0
    for rel in git("ls-tree", "-r", "--name-only", commit, SRC).split():
        if not rel.endswith(".rs"):
            continue
        old = git("show", f"{commit}:{rel}")
        if not CALL.search(old):
            continue
        new = rewrite(old)
        changed += 1
        path = os.path.join(ROOT, rel)
        if check:
            same = open(path, encoding="utf-8").read() == new
            bad += not same
            if not same:
                print(f"FAIL {rel}")
        else:
            with open(path, "w", encoding="utf-8") as f:
                f.write(new)
    print(f"{changed} files" + ("" if not check else (", ok" if not bad else f", {bad} FAIL")))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
