#!/usr/bin/env python3
"""SPEC phase 1, P1-10: a case for each op the upstream corpus never uses (`op_cases.py` found
none), written from the op's declaration and kept only where mlir-opt 23.1.5 takes it: the op in
the generic form inside a function whose arguments are its operands, each type tried from a list
until mlir-opt reads and verifies it. Ops with a property no default fills are left out.

    python3 scripts/accept/synth_cases.py [--dialect NS ..] [--jobs N]
"""
import argparse
import os
import re
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from op_cases import FMT, run, tests_block  # noqa: E402

TYPES = ["i32", "i64", "i1", "f32", "f16", "index", "vector<4xf32>", "vector<4xi32>", "!llvm.ptr", "memref<4xf32>", "tensor<4xf32>", "i8", "f64", "vector<2xf16>", "!llvm.ptr<1>", "!llvm.ptr<3>"]


def struct_of(text, name):
    m = re.search(r'#\[mlir::op\("' + re.escape(name) + r'"[^\n]*\)\]\s*pub struct \w+(?:<[^>]*>)?\s*\{(.*?)\n\}', text, re.S)
    return m[1] if m else None


def decl(text, name):
    """(operand groups, result count or None if variadic, regions, successors, required props)"""
    body = struct_of(text, name)
    if body is None:
        return None
    head = re.search(r'#\[mlir::op\("' + re.escape(name) + r'"([^\n]*)\)\]', text)[1]
    results = re.search(r"results\(([^)]*)\)", head)
    results = [r.strip() for r in results[1].split(",") if r.strip()] if results else []
    fields = re.findall(r"((?:#\[[^\n]*\]\s*)*)pub (\w+): ([^,\n]+),", body)
    operands, regions, succs, required, rtypes = [], 0, 0, [], {}
    for attrs, ident, ty in fields:
        if "#[slot" in attrs:
            operands.append(ty.startswith("Vec<"))
        elif "#[region" in attrs:
            regions += 1 if not ty.startswith("Vec<") else 0
        elif "#[successor" in attrs:
            succs += 1
        elif "#[attr" in attrs:
            if not ty.startswith("Option<") and ty.strip() != "bool":
                required.append(ident)
        elif ident in results:
            rtypes[ident] = ty.startswith("Vec<")
    return operands, [rtypes.get(r, False) for r in results], regions, succs, required


def attempt(name, operands, results, regions, ty):
    n_in = len(operands)
    args = ", ".join(f"%a{i}: {ty}" for i in range(n_in))
    vals = ", ".join(f"%a{i}" for i in range(n_in))
    res = len(results)
    lhs = "" if res == 0 else (f"%r = " if res == 1 else f"%r:{res} = ")
    regs = " (" + ", ".join("{\n  }" for _ in range(regions)) + ")" if regions else ""
    fn = f"({', '.join([ty] * n_in)}) -> ({', '.join([ty] * res)})" if res != 1 else f"({', '.join([ty] * n_in)}) -> {ty}"
    return f'func.func @f({args}) {{\n  {lhs}"{name}"({vals}){regs} : {fn}\n  return\n}}\n'


def case_for(item):
    name, path = item
    d = decl(path.read_text(), name)
    if d is None:
        return name, None, "no struct"
    operands, results, regions, succs, required = d
    if required or succs or any(operands) or any(results):
        return name, None, "a required property, a successor or a variadic group"
    for ty in TYPES if (operands or results) else ["i32"]:
        text = attempt(name, operands, results, regions, ty)
        rc, custom, _ = run([], text)
        if rc:
            continue
        rc2, generic, _ = run(["--mlir-print-op-generic"], text)
        if rc2 == 0:
            return name, ("accept", text, custom, generic), None
    return name, None, "no type of the list"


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
        if "mlir_cases!" in t:
            continue
        for m in re.finditer(r'#\[mlir::op\("([^"]+)"', t):
            if not opts.dialect or m[1].split(".")[0] in opts.dialect:
                todo.append((m[1], f))
    with ThreadPoolExecutor(opts.jobs) as pool:
        results = list(pool.map(case_for, todo))
    why, by_file = {}, {}
    for (name, case, reason), (_, f) in zip(results, todo):
        if case:
            by_file.setdefault(f, []).append((name, case))
        else:
            why[reason] = why.get(reason, 0) + 1
    for f, cases in by_file.items():
        block = []
        for name, (kind, text, a, b) in cases:
            base = re.sub(r"\W", "_", name.split(".", 1)[1]).lower()
            base = "op_" + base if base[0].isdigit() else base
            block.append((kind, f"{base}_written", text, a, b))
        f.write_text(f.read_text().rstrip("\n") + "\n\n" + tests_block(block))
    print(f"{sum(len(v) for v in by_file.values())} of {len(todo)} ops got a case; left out: {why}")


if __name__ == "__main__":
    main()
