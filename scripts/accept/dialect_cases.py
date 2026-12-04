#!/usr/bin/env python3
"""SPEC phase 1, P1-11: a dialect's own cases (the `mlir_cases!` of its `mod.rs`) put its ops
together: every op of the dialect is in one of them, and one of them has nested regions, several
blocks and an alias.

The cases are upstream's test chunks (`~/llvm-project/mlir/test`, each `// -----` split, without
the test's directives, and each top-level op of one with the aliases and symbols it uses), taken
greedily (small ones then put together, as long as mlir-opt takes the whole; an op no chunk has
comes with its own first case; a dialect no chunk gives nested regions, blocks and an alias to
gets one of its op cases put in two nested regions in the second of three blocks, or, of `RICH`,
one written by hand): the chunk mlir-opt 23.1.5 reads and verifies that has the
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
from op_cases import FMT, run, sound, tests_block  # noqa: E402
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
        out |= set(re.findall(r'#\[mlir::op\(\s*"([^"]+)"', f.read_text()))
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
            pieces = [c] if len(c) <= limit else []
            # a chunk too big, or one of a file that is one chunk: its top-level ops too
            aliases, items = up.tops(c)
            if len(items) > 1:
                for it in items:
                    if prefix in it:
                        q = up.with_symbols(it, items)
                        pieces.append(aliases + "\n" + q if aliases else q)
            for q in pieces:
                if len(q) > limit:
                    continue
                named = {o for o in ops if o in q}
                if named:
                    out.append((len(named), q))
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
        if rc or not sound(c, custom):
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
    # what no upstream chunk has: the op's own first accept case, put together with others
    for o in sorted(missing):
        if o not in missing:  # an earlier op's case has it
            continue
        f = op_file(d, o)
        m = re.search(r'accept \w+ \{\s*input: r(#+)"(.*?)"\1', f.read_text(), re.S) if f else None
        if not m:
            continue
        c = m[2]
        rc, custom, _ = run([], c)
        rc2, generic, _ = run(["--mlir-print-op-generic"], c) if rc == 0 else (1, "", "")
        if rc == 0 and rc2 == 0 and f'"{o}"' in generic and sound(c, custom):
            added.append((c, custom, generic))
            missing = missing - shown(generic, missing)
    out = merged(added, limit)
    if not is_rich:
        r = rich_case(d) or hand_rich(d)
        if r:
            out.append(r)
            is_rich = True
    return d, out, missing, is_rich


def made_rich(c):
    """`c` (one `func.func`) made a case of nested regions, several blocks and an alias: its ops
    in an `scf.execute_region` in another, in the second of three blocks, a type of its arguments
    named by an alias"""
    m = re.fullmatch(r"\s*func\.func @[\w$.-]+\((.*?)\)(?: -> [^{]*)? \{\n(.*)\n\}\s*", c, re.S)
    if not m or "^bb" in m[2] or "func.func" in m[2]:
        return None
    args, body = m[1], m[2]
    lines = [l for l in body.split("\n") if l.strip() and not re.match(r"\s*(return|func\.return|llvm\.return)\b", l)]
    if not lines:
        return None
    tys = re.findall(r":\s*([^,%]+?)\s*(?:,|$)", args)
    alias = f"!rich_t = {tys[0]}\n" if tys and not tys[0].startswith(("!rich", "#")) else ""
    sig = args.replace(tys[0], "!rich_t", 1) if alias else args
    inner = "\n".join("      " + l.strip() for l in lines)
    sig = "%rich_c: i1" + (", " + sig if sig.strip() else "")
    return (f"{alias}func.func @rich({sig}) {{\n  cf.cond_br %rich_c, ^bb1, ^bb2\n^bb1:\n"
            f"  scf.execute_region {{\n    scf.execute_region {{\n{inner}\n      scf.yield\n    }}\n    scf.yield\n  }}\n"
            f"  cf.br ^bb2\n^bb2:\n  return\n}}\n")


def rich_case(d):
    """A case of nested regions, several blocks and an alias, from the first op case of `d` that
    makes one mlir-opt takes"""
    for f in sorted((DIALECTS / d).glob("*.rs")):
        if f.name.startswith("_") or f.name == "mod.rs":
            continue
        for m in re.finditer(r'accept \w+ \{\s*input: r(#+)"(.*?)"\1', f.read_text(), re.S):
            c = made_rich(m[2])
            if not c:
                continue
            rc, custom, _ = run([], c)
            rc2, generic, _ = run(["--mlir-print-op-generic"], c) if rc == 0 else (1, "", "")
            if rc == 0 and rc2 == 0 and rich(generic) and sound(c, custom):
                return c, custom, generic
    return None


# a dialect whose ops are all top-level (or none of whose op cases is one `func.func`): its
# case of nested regions, several blocks and an alias, written by hand
RICH_BLOCKS = "func.func @rich(%rich_c: i1, %x: !rich_t) {{\n  cf.cond_br %rich_c, ^bb1, ^bb2\n^bb1:\n  scf.execute_region {{\n    scf.execute_region {{\n{}\n      scf.yield\n    }}\n    scf.yield\n  }}\n  cf.br ^bb2\n^bb2:\n  return\n}}\n"
RICH = {
    "builtin": "!rich_t = i32\n" + RICH_BLOCKS.format("      %0 = builtin.unrealized_conversion_cast %x : !rich_t to i64"),
    "ml_program": "!rich_t = tensor<i64>\nml_program.global private mutable @g(dense<0> : tensor<i64>) : tensor<i64>\n" + RICH_BLOCKS.format("      %0 = ml_program.global_load @g : tensor<i64>\n      ml_program.global_store @g = %x : !rich_t"),
    "irdl": "!rich_t = i32\nirdl.dialect @rich_d {\n  irdl.operation @op {\n    %0 = irdl.is i32\n    %1 = irdl.any_of(%0)\n    irdl.operands(x: %1)\n  }\n}\n" + RICH_BLOCKS.format("      %0 = arith.addi %x, %x : !rich_t"),
}


def hand_rich(d):
    c = RICH.get(d)
    if not c:
        return None
    rc, custom, _ = run([], c)
    rc2, generic, _ = run(["--mlir-print-op-generic"], c) if rc == 0 else (1, "", "")
    return (c, custom, generic) if rc == 0 and rc2 == 0 and rich(generic) and sound(c, custom) else None


def op_file(d, o):
    for f in (DIALECTS / d).glob("*.rs"):
        if not f.name.startswith("_") and f.name != "mod.rs" and f'#[mlir::op("{o}"' in f.read_text():
            return f
    return None


def merged(added, limit):
    """Small cases of `added` put together, up to `limit` bytes each, their aliases once, where
    mlir-opt takes the whole; a bigger case, or one the whole is not taken with, alone"""
    out, cur = [], []

    def flush():
        if not cur:
            return
        if len(cur) == 1:
            out.append(cur[0])
        else:
            aliases, bodies = [], []
            for c, _, _ in cur:
                for line in c.split("\n"):
                    if re.match(r"^[#!][\w$.-]+\s*=", line):
                        if line not in aliases:
                            aliases.append(line)
                bodies.append("\n".join(l for l in c.split("\n") if not re.match(r"^[#!][\w$.-]+\s*=", l)).strip("\n"))
            text = ("\n".join(aliases) + "\n\n" if aliases else "") + "\n\n".join(bodies) + "\n"
            rc, custom, _ = run([], text)
            rc2, generic, _ = run(["--mlir-print-op-generic"], text) if rc == 0 else (1, "", "")
            if rc == 0 and rc2 == 0:
                out.append((text, custom, generic))
            else:
                out.extend(cur)
        cur.clear()

    size = 0
    for case in added:
        if len(case[0]) > limit // 4:
            out.append(case)
            continue
        if size + len(case[0]) > limit:
            flush()
            size = 0
        cur.append(case)
        size += len(case[0])
    flush()
    return out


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
