#!/usr/bin/env python3
"""SPEC phase 1, P1-10/P1-11: unit cases for every op file and dialect, taken from the upstream
corpus (`tests/corpus/upstream`, chunks split at `// -----`) and with expectations from
mlir-opt 23.1.5:

- accept: the shortest chunks mlir-opt reads (not in `rejected/`, no op of `excluded.txt`) that
  use the op, up to 3 for each op;
- reject_parse / reject_verify: chunks `rejected/` lists, by the op mlir-opt's error names, up to
  2 of each kind for each op.

Cases go into `#[cfg(test)] mod tests { mlir_cases! { .. } }` at the end of the op's file (made
if missing). Run once; a file that already has `mlir_cases!` is left alone.

    python3 scripts/accept/op_cases.py [--dialect NS ..] [--jobs N]
"""
import argparse
import os
import re
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from excluded import UNDEFINED_OPS, UPSTREAM

ROOT = Path(__file__).resolve().parents[2]
FMT = ROOT / "crates/mlirformat"
CORPUS = ROOT / "tests/corpus/upstream"
REJECTED = FMT / "tests/fixtures/rejected"
MLIR_OPT = os.environ.get("MLIR_OPT", str(Path.home() / "llvm-project/build-mlir/bin/mlir-opt"))
MAX_ACCEPT, MAX_REJECT, MAX_LEN = 3, 2, 1500


def run(args, text):
    p = subprocess.run([MLIR_OPT, *args, "-"], input=text, capture_output=True, text=True, timeout=60)
    first = re.search(r"error: (.*)", p.stderr)
    return p.returncode, p.stdout, first[1] if first else p.stderr.strip()


UNDEFINED = re.compile(r"(?<![\w.])(?:" + "|".join(map(re.escape, sorted(UNDEFINED_OPS))) + r")(?![\w.])")


def defined_ops():
    """The op names mlirformat's dialects declare (`#[mlir::op("..")]`): of an upstream namespace,
    the ops MLIR 23.1.5 defines (a dialect that calls allowUnknownOperations, as shape, has mlir-opt
    read others too)"""
    out = set()
    for f in (FMT / "src/dialects").rglob("*.rs"):
        out.update(re.findall(r'#\[mlir::op\(\s*"([^"]+)"', f.read_text()))
    return out


DEFINED = defined_ops()
# where an op starts (a line's start or after its results' `=`): `"ns.x"(` or `ns.x`, not an
# attribute entry (`ns.x = ..`, `ns.x,`) or a quoted callee (`llvm.call_intrinsic "llvm.x"(..)`)
OP_AT = re.compile(r'(?:^[ \t]*|=[ \t]*)"?([A-Za-z_]\w*\.[\w$.]*\w)(?:"\(|(?![\w$."])(?![ \t]*[=,}:]))', re.M)


def undefined(text):
    """The ops of an upstream dialect's namespace in `text` that the dialect does not define"""
    names = set(OP_AT.findall(text))
    return {n for n in names if n.split(".")[0] in UPSTREAM and n not in DEFINED} | set(UNDEFINED.findall(text))


CRASH = re.compile(r"PLEASE submit a bug report|Stack dump|LLVM ERROR|Assertion .* failed")


def sound(text, custom=None, error=None):
    """`text` can be a generated case: it holds no op the upstream dialects do not define (mliruno
    never reads one), and mlir-opt reads `custom`, its default form of `text`, back to itself (a
    form it does not is garbage or undefined behaviour, as `at(%a, _, _, ..)` read past a segment);
    `error`, what mlir-opt says rejecting `text`, is no crash of mlir-opt's (a stack dump is no
    verifier's error)"""
    if undefined(text) or (error is not None and CRASH.search(error)):
        return False
    if custom is None:
        return True
    rc, again, _ = run([], custom)
    return rc == 0 and again == custom


def lit(s):
    for n in range(1, 6):
        h = "#" * n
        if '"' + h not in s:
            return f'r{h}"{s}"{h}'
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n") + '"'


def tests_block(cases):
    """`#[cfg(test)] mod tests { mlir_cases! { .. } }`: the structure indented, each string
    literal's text as it is (an indent inside a raw string would be part of it)"""
    out = ["#[cfg(test)]", "mod cases {", "    use crate::mlir::mlir_cases;", "", "    mlir_cases! {"]
    for kind, name, text, a, b in cases:
        out.append(f"        {kind} {name} {{")
        if kind == "accept":
            out += [f"            input: {lit(text)},", f"            custom: {lit(a)},", f"            generic: {lit(b)},"]
        else:
            out += [f"            input: {lit(text)},", f"            error: {lit(a)},"]
        out.append("        }")
    out += ["    }", "}", ""]
    return "\n".join(out)


def op_files():
    """op name -> its file"""
    out = {}
    for f in (FMT / "src/dialects").rglob("*.rs"):
        for m in re.finditer(r'#\[mlir::op\(\s*"([^"]+)"', f.read_text()):
            out.setdefault(m[1], f)
    return out


def chunks():
    rejected = {}
    for f in REJECTED.glob("*.txt"):
        for line in f.read_text().splitlines():
            k, kind, msg = (line.split("\t", 2) + ["", ""])[:3]
            rejected[(f.stem, int(k))] = (kind, msg)
    for f in sorted(CORPUS.glob("*.mlir")):
        for k, c in enumerate(f.read_text(errors="replace").split("// -----")):
            c = c.lstrip("-").strip("\n")
            # the checks of a FileCheck test are not the IR
            c = "\n".join(l for l in c.split("\n") if not l.lstrip().startswith("//")).strip("\n")
            if c and len(c) <= MAX_LEN:
                yield f.stem, k, c + "\n", rejected.get((f.stem, k))


def names_in(text, ops):
    found = set(re.findall(r'"?([a-z_][a-z0-9_]*\.[A-Za-z0-9_.]+)"?\s*[\(\{<%@:\s]', text))
    return {n.rstrip(".") for n in found if n.rstrip(".") in ops}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dialect", action="append")
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    opts = ap.parse_args()
    ops = op_files()
    if opts.dialect:
        ops = {k: v for k, v in ops.items() if k.split(".")[0] in opts.dialect}
    accept, reject = {}, {}
    for stem, k, text, rej in chunks():
        if rej:
            kind, msg = rej
            m = re.match(r"'([^']+)' op", msg)
            if m and m[1] in ops:
                reject.setdefault((m[1], "reject_" + kind), []).append(text)
            continue
        for n in names_in(text, ops):
            accept.setdefault(n, []).append(text)

    def cases_of(op):
        out, seen = [], set()
        for text in sorted(accept.get(op, []), key=len):
            if len([c for c in out if c[0] == "accept"]) >= MAX_ACCEPT or text in seen:
                continue
            rc, custom, _ = run([], text)
            rc2, generic, _ = run(["--mlir-print-op-generic"], text)
            if rc == 0 and rc2 == 0:
                out.append(("accept", text, custom, generic))
                seen.add(text)
        for kind in ("reject_parse", "reject_verify"):
            for text in sorted(reject.get((op, kind), []), key=len)[:MAX_REJECT * 3]:
                if len([c for c in out if c[0] == kind]) >= MAX_REJECT:
                    break
                rc, _, err = run(["--mlir-very-unsafe-disable-verifier-on-parsing"], text)
                rc2, _, err2 = run([], text)
                if kind == "reject_parse" and rc != 0:
                    out.append((kind, text, err, None))
                elif kind == "reject_verify" and rc == 0 and rc2 != 0:
                    out.append((kind, text, err2, None))
        return op, out

    with ThreadPoolExecutor(opts.jobs) as pool:
        results = list(pool.map(cases_of, sorted(ops)))
    by_file, total = {}, 0
    for op, cases in results:
        if cases:
            by_file.setdefault(ops[op], []).append((op, cases))
    for f, entries in by_file.items():
        s = f.read_text()
        if "mlir_cases!" in s:
            continue
        cases = []
        for op, cs in entries:
            base = re.sub(r"\W", "_", op.split(".", 1)[1]).lower()
            base = "op_" + base if base[0].isdigit() else base
            for i, (kind, text, a, b) in enumerate(cs):
                cases.append((kind, f"{base}_{kind}_{i}", text, a, b))
                total += 1
        f.write_text(s.rstrip("\n") + "\n\n" + tests_block(cases))
    # the dialects: the chunks that use the most of each dialect's ops together
    dialect_cases = {}
    pool_chunks = [text for (stem, k, text, rej) in chunks() if not rej]
    for ns in sorted({o.split(".")[0] for o in ops}):
        mine = {o for o in ops if o.split(".")[0] == ns}
        ranked = sorted(pool_chunks, key=lambda t: (-len(names_in(t, mine)), len(t)))
        picked = []
        for text in ranked[:20]:
            if len(picked) >= MAX_ACCEPT or len(names_in(text, mine)) < 2:
                break
            rc, custom, _ = run([], text)
            rc2, generic, _ = run(["--mlir-print-op-generic"], text)
            if rc == 0 and rc2 == 0:
                picked.append(("accept", f"{ns}_combined_{len(picked)}", text, custom, generic))
        if picked:
            m = FMT / "src/dialects" / ns / "mod.rs"
            if m.exists() and "mlir_cases!" not in m.read_text():
                m.write_text(m.read_text().rstrip("\n") + "\n\n" + tests_block(picked))
                dialect_cases[ns] = len(picked)
    print(f"dialect-level: {sum(dialect_cases.values())} cases in {len(dialect_cases)} dialects")
    covered = sum(1 for _, c in results if c)
    print(f"{total} cases in {len(by_file)} files; {covered}/{len(ops)} ops have a case")


if __name__ == "__main__":
    main()
