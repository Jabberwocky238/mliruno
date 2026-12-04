#!/usr/bin/env python3
"""Drops the generated cases (`*_cover_<n>`) whose expectation cannot be met (op_cases.sound), and
those of the same input as an earlier case of their file:

- an input holding an op the upstream dialects do not define (`shape.unknown_shape`): mliruno never
  reads one;
- an accept case whose `custom` mlir-opt does not read back to itself: garbage or undefined
  behaviour (a segment read past its end, bounds of different counts, types dropped);
- a reject_verify case whose `error` is mlir-opt crashing (a stack dump), no verifier's error.

The cases reviewed_cases.txt lists are kept, as are hand-written cases (`*_hand`): one of them may expect a form mlir-opt cannot read back on
purpose (`pdl_interp.apply_constraint "C"( : )`).

    python3 scripts/accept/drop_unsound.py [--dialect D]... [--dry-run]
"""

import argparse
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from op_cases import FMT, lit, sound  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
BUSY = set(subprocess.run(["git", "diff", "--name-only"], capture_output=True, text=True, cwd=ROOT).stdout.split())
HEAD = re.compile(r"^        (accept|reject_verify) (\w+_cover_\d+) \{\n", re.M)
FIELD = re.compile(r"            (\w+): ")
# cases looked at and kept though their custom form is not read back (reviewed_cases.txt)
REVIEWED = {tuple(line.split("\t")) for line in (Path(__file__).parent / "reviewed_cases.txt").read_text().splitlines() if line and not line.startswith("#")}


def literal(text, i):
    """(value, end) of the Rust string literal at `text[i]`"""
    m = re.match(r'r(#*)"', text[i:])
    if m:
        close = '"' + m[1]
        j = text.index(close, i + len(m[0]))
        return text[i + len(m[0]):j], j + len(close)
    assert text[i] == '"', text[i:i + 40]
    out, j = [], i + 1
    while text[j] != '"':
        if text[j] == "\\":
            out.append({"n": "\n", "t": "\t", "\\": "\\", '"': '"', "0": "\0"}[text[j + 1]])
            j += 2
        else:
            out.append(text[j])
            j += 1
    return "".join(out), j + 1


def cases(text):
    """(start, end, kind, name, fields) of each generated case of `text`"""
    for m in HEAD.finditer(text):
        i, fields = m.end(), {}
        while True:
            f = FIELD.match(text, i)
            if not f:
                break
            value, i = literal(text, f.end())
            assert text[i] == ",", text[i:i + 40]
            i = text.index("\n", i) + 1
            fields[f[1]] = value
        close = re.match(r"        \}\n", text[i:])
        assert close, text[i:i + 40]
        yield m.start(), i + close.end(), m[1], m[2], fields


def unsound(case):
    _, _, kind, _, fields = case
    return not sound(fields["input"], fields.get("custom") if kind == "accept" else None, fields.get("error"))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dialect", action="append")
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    opts = ap.parse_args()
    files = [f for f in sorted((FMT / "src/dialects").rglob("*.rs"))
             if str(f.relative_to(ROOT)) not in BUSY and (not opts.dialect or f.parent.name in opts.dialect)]
    found, again = [], []
    for f in files:
        text = f.read_text()
        for c in cases(text):
            if (str(f.relative_to(FMT)), c[3]) in REVIEWED:
                continue
            # an earlier case (generated or not) of the same input
            if 0 <= text.find(f"input: {lit(c[4]['input'])},") < c[0]:
                again.append((f, c))
            else:
                found.append((f, c))
    with ThreadPoolExecutor(opts.jobs) as pool:
        bad = again + [fc for fc, u in zip(found, pool.map(lambda fc: unsound(fc[1]), found)) if u]
    found += again
    by_file = {}
    for f, c in bad:
        by_file.setdefault(f, []).append(c)
        print(f"{f.relative_to(ROOT)}: {c[3]}")
    if not opts.dry_run:
        for f, cs in by_file.items():
            text = f.read_text()
            for start, end, *_ in sorted(cs, reverse=True):
                text = text[:start] + text[end:]
            f.write_text(text)
    print(f"{len(bad)} of {len(found)} generated cases unsound or repeated")


if __name__ == "__main__":
    main()
