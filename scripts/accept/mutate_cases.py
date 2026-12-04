#!/usr/bin/env python3
"""SPEC phase 1, P1-10 (declaration coverage): the items `variant_cases.py` found no upstream piece
for, made by changing a case the op has, in mlir-opt's generic form of it: a variadic operand
group "empty" (its operands, their types and its segment size taken out), a property "unset" (its
key taken out) or "set" (a value its `ods(..)` constraint admits, or the unit form). Each change
is kept only if mlir-opt 23.1.5 reads and verifies it (a variadic result group likewise: emptied,
or given one result); its expectations are mlir-opt's. With
`--reject`, an item no such change shows (the verifier forbids it: an empty `ins` of a linalg op)
is shown by a `reject_verify` case: a change mlir-opt reads and does not verify, its error
mlir-opt's.

    python3 scripts/accept/mutate_cases.py [--dialect NS ..] [--jobs N]
"""
import argparse
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from op_cases import FMT, run, sound  # noqa: E402
import upstream_cases as up  # noqa: E402
import variant_cases as vc  # noqa: E402
from synth_cases import value_of  # noqa: E402
sys.path.insert(0, str(Path(__file__).parents[1] / "restructure"))
from annotate_ods import top  # noqa: E402

BUSY = set(subprocess.run(["git", "diff", "--name-only"], capture_output=True, text=True, cwd=Path(__file__).parents[2]).stdout.split())


def ods_of(text, name):
    head = re.search(r'#\[mlir::op\(\s*"' + re.escape(name) + r'"([^\n]*)\)\]', text)
    out = {}
    if not head:
        return out
    head = head[1]
    om = re.search(r"\bods\(", head)
    if om:
        body = vc.balanced(head, om.end() - 1)
        for part in top(body):
            k, _, v = part.partition(" = ")
            out[k.strip().strip('"')] = v
    return out


class Site:
    """The first op `name` of a generic text: where its operands, properties and type are"""

    def __init__(self, g, name):
        m = re.search(r'"' + re.escape(name) + r'"\(', g)
        if not m:
            raise ValueError
        self.g = g
        self.ops = (m.end(), m.end() + len(vc.balanced(g, m.end() - 1)))
        i = self.ops[1] + 1
        self.props = None
        if g.startswith(" <{", i):
            inner = vc.balanced(g, i + 2)
            self.props = (i + 3, i + 3 + len(inner))
            i = self.props[1] + 2
        if g.startswith(" (", i):  # regions
            i = i + 2 + len(vc.balanced(g, i + 1)) + 1
        if g.startswith(" {", i):  # discardable attributes
            i = i + 2 + len(vc.balanced(g, i + 1)) + 1
        if not g.startswith(" : (", i):
            raise ValueError
        self.ins = (i + 4, i + 4 + len(vc.balanced(g, i + 3)))

    def with_(self, operands=None, props=None, ins=None):
        g, parts = self.g, []
        spans = [(self.ops, operands), (self.props, props), (self.ins, ins)]
        out, at = "", 0
        for span, new in sorted([s for s in spans if s[0]], key=lambda s: s[0][0]):
            out += g[at:span[0]] + (g[span[0]:span[1]] if new is None else new)
            at = span[1]
        return out + g[at:]


# values tried for a property no `ods(..)` value is known for
GUESSES = ["0 : i64", "0 : i32", "1 : i64", "0 : index", "true", '"x"', "@f", "[]", "array<i64>", "array<i32>", "array<i64: 0>", "{}", "i32", "f32", "0.0 : f32", "dense<0> : tensor<1xi32>"]


UPSTREAM_TEXT = []


def upstream_values(key):
    """The values upstream's tests give a property or attribute `key` (`key = value`), the most
    used first, at most 8"""
    if not UPSTREAM_TEXT:
        for f in sorted(up.UPSTREAM.rglob("*.mlir")):
            try:
                UPSTREAM_TEXT.append(f.read_text())
            except (UnicodeDecodeError, OSError):
                pass
    seen = {}
    pat = re.compile(r"(?<![\w.$-])" + re.escape(key) + r" = ")
    for t in UPSTREAM_TEXT:
        if key not in t:
            continue
        for m in pat.finditer(t):
            rest = t[m.end():m.end() + 400].split("\n", 1)[0]
            v = vc.top_split(rest.replace("}>", ",").replace("}", ","))[0] if rest else ""
            v = v.strip()
            if v and "%" not in v and "[[" not in v and "{{" not in v:
                seen[v] = seen.get(v, 0) + 1
    return [v for v, _ in sorted(seen.items(), key=lambda kv: -kv[1])][:8]


def entry_args(g, site):
    """(value, type) of the entry block of the region that holds the op, one of each type, the
    nearest block first"""
    head = g[:site.ops[0]]
    out, seen = [], set()
    for m in reversed(list(re.finditer(r"\^bb\d+\(([^)]*)\):", head))):
        for part in vc.top_split(m[1]):
            v, _, t = part.partition(": ")
            if t and t not in seen:
                seen.add(t)
                out.append((v.strip(), t.strip()))
    return out[:8]


def props_of(site):
    if not site.props:
        return {}
    out = {}
    for part in vc.top_split(site.g[site.props[0]:site.props[1]]):
        k, eq, v = part.partition(" = ")
        out[k.strip()] = v.strip() if eq else None
    return out


def show_props(p):
    return ", ".join(k if v is None else f"{k} = {v}" for k, v in p.items())


def mutations(g, name, d, missing, ods):
    operands, _, props = d
    try:
        site = Site(g, name)
    except ValueError:
        return
    vals = vc.top_split(g[site.ops[0]:site.ops[1]])
    tys = vc.top_split(g[site.ins[0]:site.ins[1]])
    p = props_of(site)
    if len(vals) != len(tys):
        return
    # the operand groups' sizes
    if "operandSegmentSizes" in p:
        sizes = [int(x) for x in re.findall(r"-?\d+", p["operandSegmentSizes"].split(":", 1)[1])]
    else:
        var = [k for k, v in operands if v]
        if len(var) != 1:
            sizes = None
        else:
            sizes = [len(vals) - (len(operands) - 1) if v else 1 for _, v in operands]
    for k, item in sorted(missing):
        if item == "empty" and sizes and len(sizes) == len(operands):
            gi = [i for i, (n, _) in enumerate(operands) if n == k]
            if not gi or sizes[gi[0]] == 0:
                continue
            i = gi[0]
            lo = sum(sizes[:i])
            hi = lo + sizes[i]
            nv, nt = vals[:lo] + vals[hi:], tys[:lo] + tys[hi:]
            np = dict(p)
            if "operandSegmentSizes" in np:
                ns = sizes[:i] + [0] + sizes[i + 1:]
                np["operandSegmentSizes"] = "array<i32: " + ", ".join(map(str, ns)) + ">"
            yield (k, item), site.with_(", ".join(nv), show_props(np) if site.props else None, ", ".join(nt))
        elif item == "not empty" and sizes and len(sizes) == len(operands):
            gi = [i for i, (n, _) in enumerate(operands) if n == k]
            if not gi or sizes[gi[0]] != 0:
                continue
            i = gi[0]
            at = sum(sizes[:i])
            for v, t in entry_args(g, site):
                nv, nt = vals[:at] + [v] + vals[at:], tys[:at] + [t] + tys[at:]
                np = dict(p)
                if "operandSegmentSizes" in np:
                    ns = sizes[:i] + [1] + sizes[i + 1:]
                    np["operandSegmentSizes"] = "array<i32: " + ", ".join(map(str, ns)) + ">"
                yield (k, item), site.with_(", ".join(nv), show_props(np) if site.props else None, ", ".join(nt))
        elif item == "unset" and k in p and site.props:
            np = {a: b for a, b in p.items() if a != k}
            if np:
                yield (k, item), site.with_(props=show_props(np))
            else:
                g2 = site.g[:site.props[0] - 3] + site.g[site.props[1] + 2:]
                yield (k, item), g2
        elif item == "set" and k not in p:
            first = value_of(ods.get(k, "")) if k in ods else None
            for v in ([first] if first else []) + upstream_values(k) + [None] + GUESSES:
                np = dict(p)
                np[k] = v  # None: a unit
                if site.props:
                    yield (k, item), site.with_(props=show_props(np))
                else:
                    at = site.ops[1] + 1
                    yield (k, item), site.g[:at] + " <{" + show_props(np) + "}>" + site.g[at:]


RESULT_TYPES = ["i32", "index", "f32", "i1", "i64", "!llvm.ptr", "tensor<4xf32>", "memref<4xf32>", "vector<4xf32>", "!transform.any_op", "!transform.any_value", "!pdl.operation", "!gpu.async.token", "!async.token"]


def result_mutations(g, name, d, missing):
    """Changes of a variadic result group of the first op `name` of `g`: emptied, or given one
    result (of a type of the op's other values, or one of `RESULT_TYPES`)"""
    _, results, _ = d
    try:
        site = Site(g, name)
    except ValueError:
        return
    at = site.ins[1] + 1
    if not g.startswith(" -> ", at):
        return
    o = at + 4
    if g.startswith("(", o):
        outs = (o + 1, o + 1 + len(vc.balanced(g, o)))
        close = 1
    else:
        end = g.find("\n", o)
        outs = (o, end if end >= 0 else len(g))
        close = 0
    rtys = vc.top_split(g[outs[0]:outs[1]])
    name_at = g.rfind(f'"{name}"', 0, site.ops[0])
    line = g.rfind("\n", 0, name_at) + 1
    lhs = g[line:name_at]
    indent = lhs[:len(lhs) - len(lhs.lstrip())]
    first = re.match(r"\s*(%[\w$.-]+)", lhs)
    p = props_of(site)
    if "resultSegmentSizes" in p:
        sizes = [int(x) for x in re.findall(r"-?\d+", p["resultSegmentSizes"].split(":", 1)[1])]
    else:
        var = [k for k, v in results if v]
        sizes = [len(rtys) - (len(results) - 1) if v else 1 for _, v in results] if len(var) == 1 else None
    if not sizes or len(sizes) != len(results) or sum(sizes) != len(rtys):
        return

    def build(ntys, nsizes):
        n = len(ntys)
        res = first[1] if first else "%rx"
        newlhs = indent + ("" if n == 0 else (f"{res} = " if n == 1 else f"{res}:{n} = "))
        outs_text = "(" + ", ".join(ntys) + ")" if (n != 1 or close) else ntys[0]
        if n == 1 and not close:
            outs_text = ntys[0]
        body = g[name_at:at] + " -> " + outs_text + g[outs[1] + close:]
        if "resultSegmentSizes" in p:
            seg = "array<i32: " + ", ".join(map(str, nsizes)) + ">"
            body = body.replace(p["resultSegmentSizes"], seg, 1)
        return g[:line] + newlhs + body

    others = [t for t in vc.top_split(g[site.ins[0]:site.ins[1]]) + rtys if t]
    for k, item in sorted(missing):
        gi = [i for i, (n, v) in enumerate(results) if n == k and v]
        if not gi:
            continue
        i = gi[0]
        lo = sum(sizes[:i])
        if item == "empty" and sizes[i] > 0:
            yield (k, item), build(rtys[:lo] + rtys[lo + sizes[i]:], sizes[:i] + [0] + sizes[i + 1:])
        elif item == "not empty" and sizes[i] == 0:
            for t in list(dict.fromkeys(others + RESULT_TYPES))[:12]:
                yield (k, item), build(rtys[:lo] + [t] + rtys[lo:], sizes[:i] + [1] + sizes[i + 1:])


def work(item):
    path, name, d, reject = item
    text = path.read_text()
    have, gens = set(), vc.existing_generics(text)
    for g in gens:
        have |= vc.ticks(g, name, d)
    missing = vc.checklist(d, name) - have
    missing = {m for m in missing if m[1] in ("empty", "not empty", "unset", "set")}
    if not missing:
        return path, name, []
    ods = ods_of(text, name)
    added, tries, rejected = [], {}, {}
    for g in gens:
        for want, text2 in list(mutations(g, name, d, missing, ods)) + list(result_mutations(g, name, d, missing)):
            if want not in missing or tries.get(want, 0) >= 32:
                continue
            tries[want] = tries.get(want, 0) + 1
            got = up.takes(text2, name)
            if got:
                t = vc.ticks(got[1], name, d) & missing
                if want in t:
                    added.append((text2, got[0], got[1]))
                    missing -= t
                continue
            # a property set to a guess the verifier refuses shows nothing of "set"
            if reject and want[1] != "set":
                rejected.setdefault(want, text2)
    # what no accepted change shows: a change mlir-opt reads and does not verify
    for want, text2 in sorted(rejected.items()):
        if want not in missing:
            continue
        rc, _, error = run([], text2)
        rc2, g, _ = run([vc.UNCHECKED, "--mlir-print-op-generic"], text2)
        if rc and rc2 == 0 and sound(text2, error=error) and want in vc.ticks(g, name, d):
            added.append(("reject_verify", text2, error))
            missing -= vc.ticks(g, name, d) & missing
        if not missing:
            break
    return path, name, added


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dialect", action="append")
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    ap.add_argument("--reject", action="store_true", help="an item no accepted change shows becomes a reject_verify case of a change mlir-opt reads and does not verify")
    opts = ap.parse_args()
    todo = []
    for f in sorted((FMT / "src/dialects").rglob("*.rs")):
        if f.name.startswith("_") or f.name == "mod.rs":
            continue
        t = f.read_text()
        if "mlir_cases!" not in t or str(f.relative_to(Path(__file__).parents[2])) in BUSY:
            continue
        for m in re.finditer(r'#\[mlir::op\(\s*"([^"]+)"', t):
            if opts.dialect and m[1].split(".")[0] not in opts.dialect:
                continue
            d = vc.decl(t, m[1])
            if d and vc.checklist(d):
                todo.append((f, m[1], d, opts.reject))
    with ThreadPoolExecutor(opts.jobs) as pool:
        results = list(pool.map(work, todo))
    added = 0
    for path, name, cases in results:
        if cases:
            base = re.sub(r"\W", "_", name.split(".", 1)[1]).lower()
            base = "op_" + base if base[0].isdigit() else base
            path.write_text(vc.insert(path.read_text(), cases, base))
            added += len(cases)
    print(f"{added} cases added")


if __name__ == "__main__":
    main()
