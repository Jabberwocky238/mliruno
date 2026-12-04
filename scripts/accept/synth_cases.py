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
sys.path.insert(0, str(Path(__file__).parents[1] / "restructure"))
from annotate_ods import top  # noqa: E402
import subprocess  # noqa: E402

# files someone has changed and not committed: not written into
BUSY = set(subprocess.run(["git", "diff", "--name-only"], capture_output=True, text=True, cwd=Path(__file__).parents[2]).stdout.split())


def value_of(c):
    """A value an ODS constraint (as `ods(..)` writes it) admits, or None"""
    c = c.strip()
    m = re.match(r"C::Int \{ width: (\d+),.*?cases: (None|Some\(&\[(-?\d+))", c)
    if m:
        return f"{m[3] or 0} : i{m[1]}"
    simple = {"C::AnyInt": "0 : i64", "C::Index": "0 : index", "C::Bool": "false", "C::Str": '"x"', "C::Unit": "unit", "C::TypeArray": "[i32]", "C::FlatSymbolRef": "@f", "C::SymbolRef": "@f"}
    if c in simple:
        return simple[c]
    if c.startswith("C::Type("):
        return "i32"
    m = re.match(r"C::Float\((\d+)\)", c)
    if m:
        return f"0.0 : f{m[1]}"
    m = re.match(r"C::DenseArray \{ elem: (?:OdsElem|Elem)::(Int|AnyInt|Float)\((\d+)\),.*?min: (None|Some\((\d+)\))", c)
    if m:
        v = m[4] or "0"
        return f"array<{'f' if m[1] == 'Float' else 'i'}{m[2]}: {v}{'.0' if m[1] == 'Float' else ''}>"
    m = re.match(r"C::Elements \{ elem: (?:OdsElem|Elem)::(Int|AnyInt|Float)\((\d+)\), shape: (None|Some\(&\[([\d, ]*)\]\))", c)
    if m:
        shape = "x".join(x.strip() for x in (m[4] or "1").split(","))
        return f"dense<0{'.0' if m[1] == 'Float' else ''}> : tensor<{shape}x{'f' if m[1] == 'Float' else 'i'}{m[2]}>"
    m = re.match(r'C::DialectCases\("([^"]+)", Pick::OneOf\(&\["([^"]+)"', c)
    if m:
        return f"#{m[1]}<{m[2]}>"
    m = re.match(r'C::Dialect\("([^"]+)"\)', c)
    if m:
        return f"#{m[1]}<none>"
    m = re.match(r"C::AnyOf\(&\[(.*)\]\)$", c, re.S)
    if m:
        for alt in top(m[1]):
            v = value_of(alt)
            if v:
                return v
    return None

TYPES = ["i32", "i64", "i1", "f32", "f16", "index", "vector<4xf32>", "vector<4xi32>", "!llvm.ptr", "memref<4xf32>", "tensor<4xf32>", "i8", "f64", "vector<2xf16>", "!llvm.ptr<1>", "!llvm.ptr<3>"]


def struct_of(text, name):
    m = re.search(r'#\[mlir::op\(\s*"' + re.escape(name) + r'"[^\n]*\)\]\s*pub struct \w+(?:<[^>]*>)?\s*\{(.*?)\n\}', text, re.S)
    return m[1] if m else None


def decl(text, name):
    """(operand groups, result count or None if variadic, regions, successors, required props)"""
    body = struct_of(text, name)
    if body is None:
        return None
    head = re.search(r'#\[mlir::op\(\s*"' + re.escape(name) + r'"([^\n]*)\)\]', text)[1]
    results = re.search(r"results\(([^)]*)\)", head)
    results = [r.strip() for r in results[1].split(",") if r.strip()] if results else []
    fields = re.findall(r"((?:#\[[^\n]*\]\s*)*)pub (\w+): ([^,\n]+),", body)
    ods = {}
    m = re.search(r"\bods\((.*)\)(?:, kinds\(|\)\]$|, \w+\()", head)
    om = re.search(r"\bods\(", head)
    if om:
        depth, i = 0, om.end() - 1
        while i < len(head):
            if head[i] == "(":
                depth += 1
            elif head[i] == ")":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        for part in top(head[om.end():i]):
            k, _, v = part.partition(" = ")
            ods[k.strip().strip('"')] = v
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
                n = re.search(r'name = "([^"]+)"', attrs)
                required.append(n[1] if n else ident)
        elif ident in results:
            rtypes[ident] = ty.startswith("Vec<")
    segs = ("AttrSizedOperandSegments" in head, "AttrSizedResultSegments" in head)
    km = {"Integer": "i32", "Index": "index", "Float": "f32", "Vector": "vector<4xf32>", "Tensor": "tensor<4xf32>", "MemRef": "memref<4xf32>", "Bool": "i1", "BoolLike": "i1"}
    def kinds(which):
        m = re.search(which + r" = \[([^\]]*)\]", head)
        return [km.get(k.strip().removeprefix("K::")) for k in m[1].split(",")] if m else None
    segs = (segs, kinds("operands"), kinds("results"))
    values = {}
    for r in required:
        v = value_of(ods.get(r, ""))
        if v is None:
            return None
        values[r] = v
    return operands, [rtypes.get(r, False) for r in results], regions, succs, values, segs


def attempt(name, operands, results, regions, ty, props=None, segs=((False, False), None, None)):
    segs, kin, kout = segs
    n_in = len(operands)
    tin = [(kin[i] if kin and i < len(kin) and kin[i] else ty) for i in range(n_in)]
    tout = [(kout[i] if kout and i < len(kout) and kout[i] else ty) for i in range(len(results))]
    props = dict(props or {})
    if segs[0]:
        props["operandSegmentSizes"] = "array<i32: " + ", ".join("1" for _ in operands) + ">"
    if segs[1]:
        props["resultSegmentSizes"] = "array<i32: " + ", ".join("1" for _ in results) + ">"
    args = ", ".join(f"%a{i}: {tin[i]}" for i in range(n_in))
    vals = ", ".join(f"%a{i}" for i in range(n_in))
    res = len(results)
    lhs = "" if res == 0 else (f"%r = " if res == 1 else f"%r:{res} = ")
    regs = " (" + ", ".join("{\n  }" for _ in range(regions)) + ")" if regions else ""
    fn = f"({', '.join(tin)}) -> ({', '.join(tout)})" if res != 1 else f"({', '.join(tin)}) -> {tout[0]}"
    pr = " <{" + ", ".join(f"{k} = {v}" for k, v in props.items()) + "}>" if props else ""
    return f'func.func @f({args}) {{\n  {lhs}"{name}"({vals}){pr}{regs} : {fn}\n  return\n}}\n'


def case_for(item):
    name, path = item
    d = decl(path.read_text(), name)
    if d is None:
        return name, None, "no struct, or a property no value of its constraint fills"
    operands, results, regions, succs, props, segs = d
    if succs:
        return name, None, "a successor"
    for ty in TYPES if (operands or results) else ["i32"]:
        text = attempt(name, operands, results, regions, ty, props, segs)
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
        if "mlir_cases!" in t or str(f.relative_to(Path(__file__).parents[2])) in BUSY:
            continue
        for m in re.finditer(r'#\[mlir::op\(\s*"([^"]+)"', t):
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
