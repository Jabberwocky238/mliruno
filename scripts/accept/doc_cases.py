#!/usr/bin/env python3
"""SPEC phase 1, P1-10: a case for each op that has none yet, from the ```mlir example of its
doc comment (the op's description in ODS), kept only where mlir-opt 23.1.5 reads and verifies it
and the op is in it.

An example as it stands, else inside `func.func @f(..) { .. return }` whose arguments are the
values it uses and does not define: each such value is found where mlir-opt says it is undeclared,
and its type where mlir-opt says a use expects another type than the argument's.

    python3 scripts/accept/doc_cases.py [--dialect NS ..] [--jobs N]
"""
import argparse
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from op_cases import FMT, MLIR_OPT, run, tests_block  # noqa: E402

# files someone has changed and not committed: not written into
BUSY = set(subprocess.run(["git", "diff", "--name-only"], capture_output=True, text=True, cwd=Path(__file__).parents[2]).stdout.split())

UNDECLARED = re.compile(r"<stdin>:(\d+):(\d+): error: use of undeclared SSA value name")
EXPECTS = re.compile(r"<stdin>:(\d+):(\d+): error: use of value '(%[\w$.-]+)' expects different type than prior uses: '(.*)' vs '(.*)'")


def examples(text, name):
    """The ```mlir blocks of the doc comment just before `#[mlir::op("name", ..)]`"""
    at = text.find(f'#[mlir::op("{name}"')
    if at < 0:
        return []
    lines = text[:at].rstrip("\n").split("\n")
    doc = []
    for line in reversed(lines):
        s = line.strip()
        if s.startswith("///"):
            doc.append(s[3:][1:] if s[3:].startswith(" ") else s[3:])
        elif s.startswith("#[") or not s:
            if doc:
                break
        else:
            break
    doc.reverse()
    out, cur = [], None
    for line in doc:
        if cur is None and line.strip().startswith("```mlir"):
            cur = []
        elif cur is not None and line.strip().startswith("```"):
            out.append("\n".join(cur) + "\n")
            cur = None
        elif cur is not None:
            cur.append(line)
    return out


def opt_err(text):
    p = subprocess.run([MLIR_OPT, "-"], input=text, capture_output=True, text=True, timeout=60)
    return p.returncode, p.stderr


def token_at(text, line, col):
    m = re.match(r"%[\w$.-]+", text.split("\n")[line - 1][col - 1:])
    return m[0] if m else None


def wrapped(body, args, graph=None):
    """`body` in a function of arguments `args`; with `graph` (the value it outputs and its
    type), in a `spirv.ARM.Graph` (where the TOSA ops of SPIR-V have to be)"""
    sig = ", ".join(f"{v}: {t}" for v, t in args.items())
    inner = "".join("  " + l + "\n" if l else "\n" for l in body.rstrip("\n").split("\n"))
    if graph:
        out, ty = graph
        return f"spirv.ARM.Graph @g({sig}) -> {ty} {{\n{inner}  spirv.ARM.GraphOutputs {out} : {ty}\n}}\n"
    return f"func.func @f({sig}) {{\n{inner}  return\n}}\n"


def last_defined(body):
    """The first value the last line of `body` that defines one defines"""
    for line in reversed(body.rstrip("\n").split("\n")):
        m = re.match(r"\s*(%[\w$.-]+)(?::\d+)?\s*(?:,\s*%[\w$.-]+\s*)*=", line)
        if m:
            return m[1]
    return None


def accepted(text, name):
    """(custom, generic) of `text` if mlir-opt takes it and `name` is in it"""
    rc, custom, _ = run([], text)
    if rc:
        return None
    rc, generic, _ = run(["--mlir-print-op-generic"], text)
    if rc or f'"{name}"' not in generic:
        return None
    return custom, generic


GRAPH = "op must appear in a spirv.ARM.Graph"


def try_example(body, name):
    if "..." in body:
        return None
    got = accepted(body, name)
    if got:
        return body, got
    args, graph = {}, None
    for _ in range(32):
        text = wrapped(body, args, graph)
        rc, err = opt_err(text)
        if rc == 0:
            got = accepted(text, name)
            return (text, got) if got else None
        m = UNDECLARED.search(err)
        if m:
            v = token_at(text, int(m[1]), int(m[2]))
            if not v or v in args:
                return None
            args[v] = "none"
            continue
        m = EXPECTS.search(err)
        if m and m[3] in args and args[m[3]] == m[5]:
            args[m[3]] = m[4]
            continue
        if m and graph and m[3] == graph[0] and graph[1] == "none" and m[4] == "none":
            graph = (graph[0], m[5])
            continue
        if GRAPH in err and graph is None and last_defined(body):
            graph = (last_defined(body), "none")
            continue
        return None
    return None


def pieces(body, ops):
    """`body`, then its paragraphs, then its lines that name one of `ops`"""
    yield body
    paras = [p.strip("\n") + "\n" for p in re.split(r"\n\s*\n", body) if p.strip()]
    if len(paras) > 1:
        yield from paras
    lines = [l for l in body.split("\n") if any(o in l for o in ops) and not l.strip().startswith("//")]
    if len(lines) > 1 or (lines and len(paras) > 1):
        yield from (l.strip() + "\n" for l in lines)


def cases_of(body, ops):
    """{op: (text, custom, generic)} for the ops of `ops` an accepted piece of `body` has"""
    out = {}
    for piece in pieces(body, ops):
        if not any(o in piece for o in ops if o not in out):
            continue
        for name in [o for o in ops if o not in out and o in piece]:
            got = try_example(piece, name)
            if got:
                text, (custom, generic) = got
                for o in ops:
                    if o not in out and f'"{o}"' in generic:
                        out[o] = (text, custom, generic)
                break
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dialect", action="append")
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    opts = ap.parse_args()
    todo = []
    for f in sorted((FMT / "src/dialects").rglob("*.rs")):
        if f.name.startswith("_") or f.name == "mod.rs":
            continue
        t = f.read_text()
        if "mlir_cases!" in t or str(f.relative_to(Path(__file__).parents[2])) in BUSY:
            continue
        for m in re.finditer(r'#\[mlir::op\(\s*"([^"]+)"', t):
            if not opts.dialect or m[1].split(".")[0] in opts.dialect:
                todo.append((m[1], f))
    want = {name: f for name, f in todo}
    bodies = []
    for f in sorted((FMT / "src/dialects").rglob("*.rs")):
        if f.name.startswith("_") or f.name == "mod.rs":
            continue
        t = f.read_text()
        for m in re.finditer(r'#\[mlir::op\(\s*"([^"]+)"', t):
            for body in examples(t, m[1]):
                ops = [o for o in want if o in body]
                if ops:
                    bodies.append((body, ops))
    with ThreadPoolExecutor(opts.jobs) as pool:
        found = list(pool.map(lambda b: cases_of(*b), bodies))
    got = {}
    for one in found:
        for name, case in one.items():
            got.setdefault(name, case)
    by_file = {}
    for name, (text, custom, generic) in sorted(got.items()):
        by_file.setdefault(want[name], []).append((name, ("accept", text, custom, generic)))
    for f, cases in by_file.items():
        block = []
        for name, (kind, text, a, b) in cases:
            base = re.sub(r"\W", "_", name.split(".", 1)[1]).lower()
            base = "op_" + base if base[0].isdigit() else base
            block.append((kind, f"{base}_doc", text, a, b))
        f.write_text(f.read_text().rstrip("\n") + "\n\n" + tests_block(block))
    print(f"{sum(len(v) for v in by_file.values())} of {len(todo)} ops got a case from a doc example")


if __name__ == "__main__":
    main()
