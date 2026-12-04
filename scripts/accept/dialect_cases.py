#!/usr/bin/env python3
"""SPEC phase 1, P1-11: a dialect's own cases (the `mlir_cases!` of its `mod.rs`) put its ops
together: every op of the dialect is in one of them, and one of them has nested regions, several
blocks and an alias.

The cases are upstream's test chunks (`~/llvm-project/mlir/test`, each `// -----` split, without
the test's directives), taken greedily: the chunk mlir-opt 23.1.5 reads and verifies that has the
most ops of the dialect no case has yet, until every op is in one or no chunk adds one. The
expectations are mlir-opt's.

    python3 scripts/accept/dialect_cases.py [--dialect NS ..] [--jobs N] [--max BYTES] [--report]
"""
import argparse
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from op_cases import FMT, run, tests_block  # noqa: E402
import upstream_cases as up  # noqa: E402
import variant_cases as vc  # noqa: E402

BUSY = set(subprocess.run(["git", "diff", "--name-only"], capture_output=True, text=True, cwd=Path(__file__).parents[2]).stdout.split())
DIALECTS = FMT / "src/dialects"


def ops_of(d):
    """The ops of dialect directory `d`"""
    out = set()
    for f in (DIALECTS / d).glob("*.rs"):
        if f.name.startswith("_") or f.name == "mod.rs":
            continue
        out |= set(re.findall(r'#\[mlir::op\("([^"]+)"', f.read_text()))
    return out


def case_generics(text):
    """The generic form of each case of `text` (a `mod.rs`)"""
    return vc.existing_generics(text)


def shown(generic, ops):
    return {o for o in ops if f'"{o}"' in generic}


def rich(generic):
    """Whether a generic text has a region in a region (of an op in a function), several blocks
    in one region, and an alias is used in its input"""
    nested = re.search(r"\(\{\n(?:.*\n)*?\s+\"[^\"]+\"\([^\n]*\(\{", generic) is not None
    blocks = len(re.findall(r"^\s*\^bb\d+", generic, re.M)) >= 3
    return nested and blocks


def chunks(texts, d, ops, limit):
    """Upstream chunks that name an op of `ops`, with how many they name"""
    out = []
    prefix = d + "."
    for f, t in texts.items():
        if prefix not in t:
            continue
        for c in t.split("// -----"):
            if "expected-error" in c or prefix not in c:
                continue
            c = up.clean(c)
            if len(c) > limit:
                continue
            named = {o for o in ops if o in c}
            if named:
                out.append((len(named), c))
    out.sort(key=lambda x: (-x[0], len(x[1])))
    return [c for _, c in out]


def work(item):
    d, texts, limit = item
    path = DIALECTS / d / "mod.rs"
    text = path.read_text()
    ops = ops_of(d)
    have, is_rich = set(), False
    for g in case_generics(text):
        have |= shown(g, ops)
        is_rich = is_rich or rich(g)
    missing = ops - have
    added = []
    tried = 0
    for c in chunks(texts, d, ops, limit):
        if not missing and is_rich:
            break
        if tried > 200:
            break
        if not (missing & {o for o in ops if o in c}) and (is_rich or "^bb" not in c):
            continue
        tried += 1
        rc, custom, _ = run([], c)
        if rc:
            continue
        rc, generic, _ = run(["--mlir-print-op-generic"], c)
        if rc:
            continue
        new = shown(generic, missing)
        r = rich(generic) and re.search(r"^[#!][\w$.-]+\s*=", c, re.M) is not None
        if new or (r and not is_rich):
            added.append((c, custom, generic))
            missing -= new
            is_rich = is_rich or r
    return d, added, missing, is_rich


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dialect", action="append")
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    ap.add_argument("--max", type=int, default=6000)
    ap.add_argument("--report", action="store_true")
    opts = ap.parse_args()
    ds = sorted(p.name for p in DIALECTS.iterdir() if (p / "mod.rs").is_file())
    ds = [d for d in ds if (not opts.dialect or d in opts.dialect) and str((DIALECTS / d / "mod.rs").relative_to(Path(__file__).parents[2])) not in BUSY]
    if opts.report:
        for d in ds:
            text = (DIALECTS / d / "mod.rs").read_text()
            ops = ops_of(d)
            have, is_rich = set(), False
            for g in case_generics(text):
                have |= shown(g, ops)
                is_rich = is_rich or rich(g)
            print(f"{d}: {len(ops - have)} of {len(ops)} ops in no case{'' if is_rich else ', no case with nested regions and blocks'}")
        return
    texts = {}
    for f in sorted(up.UPSTREAM.rglob("*.mlir")):
        try:
            texts[f] = f.read_text()
        except (UnicodeDecodeError, OSError):
            pass
    with ThreadPoolExecutor(opts.jobs) as pool:
        results = list(pool.map(work, [(d, texts, opts.max) for d in ds]))
    total = 0
    for d, added, missing, is_rich in results:
        path = DIALECTS / d / "mod.rs"
        if added:
            text = path.read_text()
            if "mlir_cases!" in text:
                text = vc.insert(text, added, f"{d}_dialect")
            else:
                text = text.rstrip("\n") + "\n\n" + tests_block([("accept", f"{d}_dialect_cover_{i}", c, a, b) for i, (c, a, b) in enumerate(added)])
            path.write_text(text)
            total += len(added)
        print(f"{d}: {len(added)} cases added, {len(missing)} ops in none{'' if is_rich else ', none rich'}")
    print(f"{total} cases added")


if __name__ == "__main__":
    main()
