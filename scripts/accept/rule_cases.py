#!/usr/bin/env python3
"""SPEC phase 1, P1-11: a dialect's own cases break its trait rules too (as `reject_verify` cases
of its `mod.rs`): a block whose terminator (an `IsTerminator` op of the dialect) is taken out,
and an op of `HasParent` moved out of its parent (to just before it). Each is a change of the
generic form of a case the dialect has (its `mod.rs`'s or an op file's), kept only if mlir-opt
23.1.5 reads it and does not verify it; the error is mlir-opt's.

    python3 scripts/accept/rule_cases.py [--dialect NS ..] [--jobs N] [--per N]
"""
import argparse
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from op_cases import FMT, run  # noqa: E402
import variant_cases as vc  # noqa: E402

BUSY = set(subprocess.run(["git", "diff", "--name-only"], capture_output=True, text=True, cwd=Path(__file__).parents[2]).stdout.split())
DIALECTS = FMT / "src/dialects"


def rules(d):
    """(terminators, {op: [parents]}) of dialect directory `d`, as its ops' `traits(..)` say"""
    terms, parents = set(), {}
    for f in (DIALECTS / d).glob("*.rs"):
        if f.name.startswith("_") or f.name == "mod.rs":
            continue
        t = f.read_text()
        for m in re.finditer(r'#\[mlir::op\("([^"]+)"([^\n]*)\)\]', t):
            tm = re.search(r"\btraits\(([^\n]*?)\)(?:, \w+\(|, \w+ = |\)\]|$)", m[2])
            tr = tm[1] if tm else ""
            if re.search(r"\bIsTerminator\b", tr):
                terms.add(m[1])
            hp = re.search(r"\bHasParent = (\[[^\]]*\]|[\w:]+)", tr)
            if hp:
                parents[m[1]] = [p.strip() for p in hp[1].strip("[]").split(",") if p.strip()]
    return terms, parents


def struct_names(d):
    """op struct name -> op name, of dialect directory `d` (and of every dialect, for a parent of
    another one)"""
    out = {}
    for f in DIALECTS.rglob("*.rs"):
        if f.name.startswith("_") or f.name == "mod.rs":
            continue
        for m in re.finditer(r'#\[mlir::op\("([^"]+)"[^\n]*\)\]\s*pub struct (\w+)', f.read_text()):
            out.setdefault(m[2], m[1])
    return out


def sources(d):
    texts = [(DIALECTS / d / "mod.rs").read_text()]
    texts += [f.read_text() for f in sorted((DIALECTS / d).glob("*.rs")) if not f.name.startswith("_") and f.name != "mod.rs"]
    for t in texts:
        yield from vc.existing_generics(t)


def single_line(line, name):
    """Whether `line` is the whole of op `name` (no regions)"""
    return f'"{name}"(' in line and "({" not in line and re.search(r"\) : \(.*\) -> ", line) is not None


def rejected(text):
    rc, _, error = run([], text)
    if rc == 0:
        return None
    rc2, _, _ = run([vc.UNCHECKED], text)
    return error if rc2 == 0 else None


def work(item):
    d, per = item
    terms, parents = rules(d)
    names = struct_names(d)
    out, done = [], set()
    for g in sources(d):
        lines = g.split("\n")
        for i, line in enumerate(lines):
            for t in terms:
                key = ("term", t)
                if key in done or not single_line(line, t) or sum(k[0] == "term" for k in done) >= per:
                    continue
                text = "\n".join(lines[:i] + lines[i + 1:])
                err = rejected(text)
                if err:
                    out.append(("reject_verify", text, err))
                    done.add(key)
            for o, ps in parents.items():
                key = ("parent", o)
                if key in done or not single_line(line, o) or sum(k[0] == "parent" for k in done) >= per:
                    continue
                ind = len(line) - len(line.lstrip())
                pnames = {names.get(p.split("::")[-1], p) for p in ps}
                for j in range(i - 1, -1, -1):
                    lj = lines[j]
                    if lj.strip() and len(lj) - len(lj.lstrip()) < ind and any(f'"{p}"(' in lj for p in pnames):
                        pind = lj[:len(lj) - len(lj.lstrip())]
                        moved = lines[:j] + [pind + line.strip()] + lines[j:i] + lines[i + 1:]
                        err = rejected("\n".join(moved))
                        if err:
                            out.append(("reject_verify", "\n".join(moved), err))
                            done.add(key)
                        break
            if len([k for k in done if k[0] == "term"]) >= per and len([k for k in done if k[0] == "parent"]) >= per:
                return d, out
    return d, out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dialect", action="append")
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    ap.add_argument("--per", type=int, default=4, help="cases of each rule a dialect gets at most")
    opts = ap.parse_args()
    ds = sorted(p.name for p in DIALECTS.iterdir() if (p / "mod.rs").is_file())
    ds = [d for d in ds if (not opts.dialect or d in opts.dialect) and str((DIALECTS / d / "mod.rs").relative_to(Path(__file__).parents[2])) not in BUSY]
    with ThreadPoolExecutor(opts.jobs) as pool:
        results = list(pool.map(work, [(d, opts.per) for d in ds]))
    total = 0
    for d, cases in results:
        if cases:
            path = DIALECTS / d / "mod.rs"
            path.write_text(vc.insert(path.read_text(), cases, f"{d}_rule"))
            total += len(cases)
            print(f"{d}: {len(cases)} cases")
    print(f"{total} cases added")


if __name__ == "__main__":
    main()
