#!/usr/bin/env python3
"""Writes `mlir_cases!` cases whose expectations are what mlir-opt 23.1.5 prints (never this
crate's output): give each case's kind, name and input; it fills `custom` / `generic` or `error`.

    python3 scripts/accept/make_cases.py cases.txt > block.rs

`cases.txt`: one case per block, `kind name` on the first line, the input after it, blocks apart
by a line `---`. A case mlir-opt does not take as its kind says is reported and left out.
"""
import os
import re
import subprocess
import sys
from pathlib import Path

MLIR_OPT = os.environ.get("MLIR_OPT", str(Path.home() / "llvm-project/build-mlir/bin/mlir-opt"))


def run(args, text):
    p = subprocess.run([MLIR_OPT, *args, "-"], input=text, capture_output=True, text=True)
    first = re.search(r"error: (.*)", p.stderr)
    return p.returncode, p.stdout, first[1] if first else p.stderr.strip()


def lit(s):
    return 'r#"' + s + '"#' if '"#' not in s else '"' + s.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n") + '"'


def main():
    blocks = [b.strip("\n") for b in Path(sys.argv[1]).read_text().split("\n---\n") if b.strip()]
    out = ["mlir_cases! {"]
    for b in blocks:
        head, _, text = b.partition("\n")
        kind, name = head.split()
        text = text.rstrip("\n") + "\n"
        if kind == "accept":
            rc, custom, err = run([], text)
            rc2, generic, _ = run(["--mlir-print-op-generic"], text)
            if rc or rc2:
                print(f"skipped {name}: mlir-opt refuses it: {err}", file=sys.stderr)
                continue
            out.append(f"    accept {name} {{\n        input: {lit(text)},\n        custom: {lit(custom)},\n        generic: {lit(generic)},\n    }}")
        else:
            rc, _, err = run(["--mlir-very-unsafe-disable-verifier-on-parsing"], text)
            parse_fails = rc != 0
            rc2, _, err2 = run([], text)
            if kind == "reject_parse" and not parse_fails:
                print(f"skipped {name}: mlir-opt reads it", file=sys.stderr)
                continue
            if kind == "reject_verify" and (parse_fails or rc2 == 0):
                print(f"skipped {name}: not a verify rejection for mlir-opt", file=sys.stderr)
                continue
            out.append(f"    {kind} {name} {{\n        input: {lit(text)},\n        error: {lit(err if kind == 'reject_parse' else err2)},\n    }}")
    out.append("}")
    print("\n".join(out))


if __name__ == "__main__":
    main()
