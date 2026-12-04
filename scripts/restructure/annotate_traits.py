#!/usr/bin/env python3
"""SPEC phase 1: write each op's traits and memory effects onto its own `#[mlir::op(..)]`.

Reads the table `crates/mlirformat/src/traits.gen.rs` (each op's traits and effects, as ODS
gives them) and, for the traits with a parameter (`SingleBlockImplicitTerminator<T>`,
`HasParent<..>`, `HasAncestor<T>`, `AtMostOneChildOf<..>`, `NVVMRequiresSM<..>`), llvm-project
23.1.5's td files through `llvm-tblgen --dump-json`. Writes `traits(..)` / `effects(..)` into
the `#[mlir::op(..)]` of each op struct under `crates/mlirformat/src/dialects/`; an op a
`macro_rules!` family declares gets them as `[traits(..), effects(..)]` after its name in the
family's invocation, and the family takes them.

    python3 scripts/restructure/annotate_traits.py --llvm ~/llvm-project [--tblgen PATH]
"""

import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FMT = ROOT / "crates/mlirformat"
DIALECTS = FMT / "src/dialects"
PARAMETRIC = ("SingleBlockImplicitTerminator", "HasParent", "HasAncestor", "AtMostOneChildOf", "NVVMRequiresSM")

# The td files traits.gen.rs was written from (scripts/traits.py, before it was deleted)
TDS = """include/mlir/IR/BuiltinOps.td include/mlir/Dialect/AMDGPU/IR/AMDGPU.td include/mlir/Dialect/Affine/IR/AffineOps.td
include/mlir/Dialect/Arith/IR/ArithOps.td include/mlir/Dialect/ArmNeon/ArmNeon.td include/mlir/Dialect/ArmSME/IR/ArmSMEIntrinsicOps.td
include/mlir/Dialect/ArmSME/IR/ArmSMEOps.td include/mlir/Dialect/ArmSVE/IR/ArmSVE.td include/mlir/Dialect/Async/IR/AsyncOps.td
include/mlir/Dialect/Bufferization/IR/BufferizationOps.td include/mlir/Dialect/Complex/IR/ComplexOps.td
include/mlir/Dialect/ControlFlow/IR/ControlFlowOps.td include/mlir/Dialect/EmitC/IR/EmitC.td include/mlir/Dialect/Func/IR/FuncOps.td
include/mlir/Dialect/GPU/IR/GPUOps.td include/mlir/Dialect/IRDL/IR/IRDLOps.td include/mlir/Dialect/Index/IR/IndexOps.td
include/mlir/Dialect/LLVMIR/LLVMIntrinsicOps.td include/mlir/Dialect/LLVMIR/LLVMOps.td include/mlir/Dialect/LLVMIR/NVVMOps.td
include/mlir/Dialect/LLVMIR/ROCDLOps.td include/mlir/Dialect/LLVMIR/VCIXOps.td include/mlir/Dialect/LLVMIR/XeVMOps.td"""


def tds_from_history():
    """The full list scripts/traits.py read, from git (it is deleted in the tree)"""
    for rev in ("0c00577^", "HEAD"):
        p = subprocess.run(["git", "show", f"{rev}:crates/mlirformat/scripts/traits.py"], cwd=ROOT, capture_output=True, text=True)
        if p.returncode == 0:
            block = p.stdout.split("TDS = [", 1)[1].split("]", 1)[0]
            return re.findall(r'"([^"]+)"', block)
    return TDS.split()


def snake(name):
    out = []
    for i, c in enumerate(name):
        if c.isupper():
            prev = name[i - 1] if i else ""
            nxt = name[i + 1] if i + 1 < len(name) else ""
            if i and (prev.islower() or prev.isdigit() or (prev.isupper() and nxt.islower())):
                out.append("_")
            out.append(c.lower())
        else:
            out.append(c)
    return "".join(out)


def trait_fields():
    text = (FMT / "src/traits.rs").read_text()
    block = text.split("trait_set! {", 1)[1].split("}", 1)[0]
    return set(re.findall(r"(\w+),", block))


def table():
    """op name -> (traits, effects) from traits.gen.rs"""
    out = {}
    for line in (FMT / "src/traits.gen.rs").read_text().splitlines():
        m = re.search(r'OpInfo \{ name: "([^"]+)", traits: &\[(.*?)\], effects: (.*), inherent: &\[', line)
        if m:
            out[m[1]] = (re.findall(r"Trait::(\w+)", m[2]), m[3])
    return out


def tblgen(llvm, binary, tds):
    out = {}
    for rel in tds:
        f = os.path.join(llvm, "mlir", rel)
        args = [binary, "-I", os.path.join(llvm, "mlir/include"), "-I", os.path.dirname(f)]
        gen = os.path.join(os.path.dirname(os.path.dirname(binary)), "tools/mlir/include")
        if os.path.isdir(gen):
            args += ["-I", gen]
        p = subprocess.run(args + ["--dump-json", f], capture_output=True, text=True)
        if p.returncode:
            sys.exit(f"llvm-tblgen failed on {rel}: {p.stderr[:300]}")
        recs = json.loads(p.stdout)
        for name, r in recs.items():
            if not isinstance(r, dict) or "Op" not in r.get("!superclasses", []):
                continue
            d = recs.get((r.get("opDialect") or {}).get("def"), {})
            if not d.get("name") or not r.get("opName"):
                continue
            ns_cpp = (d.get("cppNamespace") or "").strip(":")
            cls = r.get("cppClassName") or name.split("_", 1)[-1]
            params = []

            def walk(t):
                rd = recs.get(t.get("def") if isinstance(t, dict) else None, {})
                if "TraitList" in rd.get("!superclasses", []):
                    for x in rd.get("traits", []):
                        walk(x)
                    return
                m = re.match(r"(?:::mlir::)?(?:OpTrait::)?(?:NVVM::)?(\w+)<(.*)>::Impl$", (rd.get("trait") or "").replace(" ", ""))
                if m and m[1] in PARAMETRIC:
                    params.append((m[1], [a for a in m[2].split(",") if a]))

            for t in r.get("traits") or []:
                walk(t)
            out[d["name"] + "." + r["opName"]] = {"ns_cpp": ns_cpp, "cls": cls, "params": params}
    return out


def modules():
    """dialect file -> its module under `crate::dialects`"""
    text = (DIALECTS / "mod.rs").read_text()
    out = {}
    path = None
    for line in text.splitlines():
        m = re.match(r'\s*#\[path = "([^"]+)"\]', line)
        if m:
            path = m[1]
            continue
        m = re.match(r"\s*pub mod (r#)?(\w+);", line)
        if m:
            out[path or f"{m[2]}.rs"] = (m[1] or "") + m[2]
            path = None
    return out


def structs(mods):
    """op name -> (file, struct, family?) of every op struct of the dialects"""
    out = {}
    for f in sorted(DIALECTS.glob("*.rs")):
        text = f.read_text()
        for m in re.finditer(r'#\[mlir::op\("([^"]+)"', text):
            s = re.search(r"pub struct (\w+)", text[m.end():])
            if s:
                out.setdefault(m[1], (f.name, s[1], False))
        if "macro_rules!" in text:
            for m in re.finditer(r'\b([A-Z]\w*)\s*=\s*"([a-z_0-9]+\.[A-Za-z_0-9.]+)"', text):
                out.setdefault(m[2], (f.name, m[1], True))
    return {k: v for k, v in out.items() if v[0] in mods}


def resolve(cpp_name, op_ns, ops_by_cpp, ops_by_cls):
    cpp_name = cpp_name.strip(":").removeprefix("mlir::")
    for cand in (op_ns + "::" + cpp_name, "mlir::" + cpp_name, cpp_name):
        if cand in ops_by_cpp:
            return ops_by_cpp[cand]
    last = cpp_name.split("::")[-1]
    hits = ops_by_cls.get(last, [])
    return hits[0] if len(hits) == 1 else None


def effects_text(e):
    e = e.strip()
    if e == "Effects::Unknown":
        return None
    if e == "Effects::Custom":
        return "effects(custom)"
    items = []
    for kind, on, res in re.findall(r"Effect \{ kind: EffectKind::(\w+), on: EffectOn::(\w+(?:\(\d+\))?), resource: \"([^\"]+)\" \}", e):
        k = {"Read": "read", "Write": "write", "Allocate": "alloc", "Free": "free"}[kind]
        m = re.match(r"(Operand|Result)\((\d+)\)", on)
        args = [f"{m[1].lower()} = {m[2]}"] if m else ["op"]
        if res != "DefaultResource":
            args.append(f'resource = "{res}"')
        items.append(f"{k}({', '.join(args)})")
    return f"effects({', '.join(items)})"


def attr_end(text, start):
    """Index of the `)` closing `#[mlir::op(` that starts at `start`"""
    depth, i, quote = 0, text.index("(", start), False
    while i < len(text):
        c = text[i]
        if quote:
            if c == "\\":
                i += 2
                continue
            if c == '"':
                quote = False
        elif c == '"':
            quote = True
        elif c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    raise ValueError("unclosed #[mlir::op(")


def widen_families(text):
    """Let each family macro of the file take `[traits(..), effects(..)]` after an op's name"""
    out, changed = text, False
    uses = [(m.start(), m[1]) for m in re.finditer(r"#\[mlir::op\(\$(\w+)", text)]
    # from the last use back, so the places before an edit stay where they are
    for pos, var in reversed(uses):
        decl = f"${var}:literal"
        end = attr_end(out, pos)
        out = out[:end] + " $(, $($traits_effects)*)?" + out[end:]
        at = out.rfind(decl, 0, pos)
        if at < 0:
            raise ValueError(f"no `{decl}` before a use of it")
        out = out[:at] + decl + " $([$($traits_effects:tt)*])?" + out[at + len(decl):]
        changed = True
    return out, changed


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--llvm", default=os.path.expanduser("~/llvm-project"))
    ap.add_argument("--tblgen", default=None)
    opts = ap.parse_args()
    binary = opts.tblgen or os.path.join(opts.llvm, "build-mlir/bin/llvm-tblgen")
    fields = trait_fields()
    rows = table()
    td = tblgen(opts.llvm, binary, tds_from_history())
    mods = modules()
    where = structs(mods)
    ops_by_cpp = {v["ns_cpp"] + "::" + v["cls"]: k for k, v in td.items()}
    ops_by_cls = {}
    for k, v in td.items():
        ops_by_cls.setdefault(v["cls"], []).append(k)

    def rust_path(op, from_file):
        f, s, _ = where[op]
        return s if f == from_file else f"crate::dialects::{mods[f]}::{s}"

    edits = {}
    missing_struct, unresolved, unknown_trait = [], [], set()
    for op, (traits, effects) in sorted(rows.items()):
        if op not in where:
            missing_struct.append(op)
            continue
        f, _, family = where[op]
        params = {p: a for p, a in td.get(op, {}).get("params", [])}
        out = []
        for t in traits:
            if t in PARAMETRIC:
                args = params.get(t)
                if args is None:
                    unresolved.append((op, t, "no parameter in td"))
                    continue
                if t == "NVVMRequiresSM":
                    nums = [a for a in args if a.isdigit()]
                    if len(nums) != len(args):
                        unresolved.append((op, t, ",".join(args)))
                        continue
                    out.append(f"{t} = [{', '.join(nums)}]")
                    continue
                paths = []
                for a in args:
                    target = resolve(a, td[op]["ns_cpp"], ops_by_cpp, ops_by_cls)
                    if target is None or target not in where:
                        unresolved.append((op, t, a))
                        paths = None
                        break
                    paths.append(rust_path(target, f))
                if paths is None:
                    continue
                single = t in ("SingleBlockImplicitTerminator", "HasAncestor")
                out.append(f"{t} = {paths[0]}" if single else f"{t} = [{', '.join(paths)}]")
            elif snake(t) in fields:
                out.append(t)
            else:
                unknown_trait.add(t)
        parts = []
        if out:
            parts.append(f"traits({', '.join(out)})")
        e = effects_text(effects)
        if e:
            parts.append(e)
        if parts:
            edits.setdefault(f, []).append((op, family, ", ".join(parts)))

    for f, items in edits.items():
        path = DIALECTS / f
        text = path.read_text()
        if any(fam for _, fam, _ in items):
            text, _ = widen_families(text)
        for op, family, add in items:
            if family:
                m = re.search(r'\b([A-Z]\w*\s*=\s*"' + re.escape(op) + r'")', text)
                if not m:
                    unresolved.append((op, "family", "invocation not found"))
                    continue
                text = text[: m.end()] + f" [{add}]" + text[m.end():]
            else:
                m = re.search(r'#\[mlir::op\("' + re.escape(op) + r'"', text)
                end = attr_end(text, m.start())
                if "traits(" in text[m.start():end] or "effects(" in text[m.start():end]:
                    continue
                text = text[:end] + ", " + add + text[end:]
        path.write_text(text)

    print(f"{sum(len(v) for v in edits.values())} ops annotated in {len(edits)} files")
    print(f"{len(missing_struct)} ops of the table have no struct (not annotated)")
    print(f"{len(unresolved)} trait parameters not resolved:")
    for u in unresolved:
        print("   ", *u)
    print("traits of the table that are not in TraitSet (interfaces, left to interface impls):", len(unknown_trait))


if __name__ == "__main__":
    import sys as _sys
    if "--check" in _sys.argv:  # P1-3: rerun on <before> in memory, compare with the move commit (replay.py)
        _sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
        from replay import check as _check
        _sys.exit(_check(__file__, _sys.argv))
    main()
