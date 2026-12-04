#!/usr/bin/env python3
"""Generates src/traits.gen.rs: every upstream op's traits, interfaces and memory effects, from ODS.

The records come from `mlirformat tblgen --dump-json` (byte for byte what `llvm-tblgen --dump-json`
prints), so no LLVM build is needed — only llvm-project's `mlir/include` at llvmorg-23.1.5.

    python3 scripts/traits.py --llvm $LLVM --mlirformat path/to/mlirformat -I $LLVM_BUILD/tools/mlir/include
"""

import argparse
import json
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

# One entry `.td` per dialect (or several when the dialect has no umbrella file), below `mlir/`.
TDS = [
    "include/mlir/IR/BuiltinOps.td",
    "include/mlir/Dialect/AMDGPU/IR/AMDGPU.td",
    "include/mlir/Dialect/Affine/IR/AffineOps.td",
    "include/mlir/Dialect/Arith/IR/ArithOps.td",
    "include/mlir/Dialect/ArmNeon/ArmNeon.td",
    "include/mlir/Dialect/ArmSME/IR/ArmSMEIntrinsicOps.td",
    "include/mlir/Dialect/ArmSME/IR/ArmSMEOps.td",
    "include/mlir/Dialect/ArmSVE/IR/ArmSVE.td",
    "include/mlir/Dialect/Async/IR/AsyncOps.td",
    "include/mlir/Dialect/Bufferization/IR/BufferizationOps.td",
    "include/mlir/Dialect/Complex/IR/ComplexOps.td",
    "include/mlir/Dialect/ControlFlow/IR/ControlFlowOps.td",
    "include/mlir/Dialect/EmitC/IR/EmitC.td",
    "include/mlir/Dialect/Func/IR/FuncOps.td",
    "include/mlir/Dialect/GPU/IR/GPUOps.td",
    "include/mlir/Dialect/IRDL/IR/IRDLOps.td",
    "include/mlir/Dialect/Index/IR/IndexOps.td",
    "include/mlir/Dialect/LLVMIR/LLVMIntrinsicOps.td",
    "include/mlir/Dialect/LLVMIR/LLVMOps.td",
    "include/mlir/Dialect/LLVMIR/NVVMOps.td",
    "include/mlir/Dialect/LLVMIR/ROCDLOps.td",
    "include/mlir/Dialect/LLVMIR/VCIXOps.td",
    "include/mlir/Dialect/LLVMIR/XeVMOps.td",
    "include/mlir/Dialect/Linalg/IR/LinalgOps.td",
    "include/mlir/Dialect/Linalg/IR/LinalgRelayoutOps.td",
    "include/mlir/Dialect/Linalg/IR/LinalgStructuredOps.td",
    "include/mlir/Dialect/MLProgram/IR/MLProgramOps.td",
    "include/mlir/Dialect/MPI/IR/MPIOps.td",
    "include/mlir/Dialect/Math/IR/MathOps.td",
    "include/mlir/Dialect/MemRef/IR/MemRefOps.td",
    "include/mlir/Dialect/NVGPU/IR/NVGPUOps.td",
    "include/mlir/Dialect/OpenACC/OpenACCOps.td",
    "include/mlir/Dialect/OpenMP/OpenMPOps.td",
    "include/mlir/Dialect/PDL/IR/PDLOps.td",
    "include/mlir/Dialect/PDLInterp/IR/PDLInterpOps.td",
    "include/mlir/Dialect/Ptr/IR/PtrOps.td",
    "include/mlir/Dialect/Quant/IR/QuantOps.td",
    "include/mlir/Dialect/SCF/IR/SCFOps.td",
    "include/mlir/Dialect/SMT/IR/SMTOps.td",
    "include/mlir/Dialect/SPIRV/IR/SPIRVOps.td",
    "include/mlir/Dialect/Shape/IR/ShapeOps.td",
    "include/mlir/Dialect/Shard/IR/ShardOps.td",
    "include/mlir/Dialect/SparseTensor/IR/SparseTensorOps.td",
    "include/mlir/Dialect/Tensor/IR/TensorOps.td",
    "include/mlir/Dialect/Tosa/IR/TosaOps.td",
    "include/mlir/Dialect/Tosa/IR/TosaShapeOps.td",
    "include/mlir/Dialect/Tosa/IR/TosaUtilOps.td",
    "include/mlir/Dialect/Transform/IR/TransformOps.td",
    "include/mlir/Dialect/UB/IR/UBOps.td",
    "include/mlir/Dialect/Vector/IR/VectorOps.td",
    "include/mlir/Dialect/WasmSSA/IR/WasmSSAOps.td",
    "include/mlir/Dialect/X86/X86.td",
    "include/mlir/Dialect/XeGPU/IR/XeGPUOps.td",
]

# The test dialect's: not mlirformat's, but the test plugin's (`tests/test_dialect`, `--plugin`),
# which registers them through the public API. Its traits are upstream ones: in the `Trait` enum.
PLUGIN_TDS = [
    "test/lib/Dialect/Test/TestOps.td",
    "test/lib/Dialect/Test/TestOpsSyntax.td",
]

EFFECTS = {"Read": "Read", "Write": "Write", "Allocate": "Allocate", "Free": "Free"}


def dump(mlirformat: str, mlir: Path, extra: list, td: str):
    path = mlir / td
    dirs = [a for i in [mlir / "include", path.parent, *extra] for a in ("-I", str(i))]
    out = subprocess.run([mlirformat, "tblgen", "--dump-json", str(path), *dirs], capture_output=True, text=True)
    if out.returncode != 0:
        raise SystemExit(f"{td}: {out.stderr.strip()}")
    return json.loads(out.stdout)


class Records:
    def __init__(self, d):
        self.d = d

    def native(self, trait: str) -> str:
        """`::mlir::OpTrait::SingleBlockImplicitTerminator<"YieldOp">::Impl` ⇒ `SingleBlockImplicitTerminator`."""
        base = trait.split("<", 1)[0]
        for suffix in ("::Impl", "::Trait"):
            base = base.removesuffix(suffix)
        return base.rsplit("::", 1)[-1]

    def interface(self, rec, out: set):
        out.add(rec["cppInterfaceName"])
        for base in rec.get("baseInterfaces", []) or []:
            self.interface(self.d[base["def"]], out)

    def effect(self, rec, on: str, out: list):
        kind = EFFECTS[rec["effect"].rsplit("::", 1)[-1]]
        resource = rec["resource"].rsplit("::", 1)[-1]
        out.append((kind, on, resource))

    def traits(self, refs, traits: set, effects: list, flags: dict):
        for ref in refs:
            rec = self.d[ref["def"]]
            sup = rec["!superclasses"]
            if "TraitList" in sup:
                self.traits(rec["traits"], traits, effects, flags)
                continue
            if "SideEffectsTraitBase" in sup or "MemoryEffects" in sup:
                flags["effects"] = True
                for e in rec.get("effects", []):
                    self.effect(self.d[e["def"]], "Op", effects)
                continue
            if "cppInterfaceName" in rec:
                self.interface(rec, traits)
                continue
            if "NativeTrait" in sup and rec.get("trait"):
                traits.add(self.native(rec["trait"]))

    def decorated(self, dag, kind: str, effects: list, flags: dict):
        for i, (arg, _name) in enumerate((dag or {}).get("args", [])):
            rec = self.d.get(arg["def"]) if isinstance(arg, dict) else None
            for dec in (rec or {}).get("decorators", []) or []:
                drec = self.d[dec["def"]]
                if "MemoryEffect" in drec["!superclasses"]:
                    flags["effects"] = True
                    self.effect(drec, f"{kind}({i})", effects)

    def inherent(self, dag):
        """The op's attribute and property arguments: what lives in `<{...}>`."""
        out = []
        for arg, name in (dag or {}).get("args", []):
            rec = self.d.get(arg["def"]) if isinstance(arg, dict) else None
            sup = (rec or {}).get("!superclasses", [])
            # `Arg<Constraint, "doc">`: the constraint it wraps.
            if "Arg" in sup and isinstance(rec.get("constraint"), dict):
                rec = self.d.get(rec["constraint"]["def"])
                sup = (rec or {}).get("!superclasses", [])
            if "TypeConstraint" not in sup and ("Attr" in sup or "AttrConstraint" in sup or "Property" in sup):
                out.append(name)
        return out

    # ---- ODS attribute constraints, for src/verifier/ods.gen.rs -------------------------
    #
    # A constraint's template arguments are resolved away in the records; its `summary`, which
    # ODS writes from them in a fixed shape, says what they were. Read here into a Rust
    # expression of `verifier::ods::C`; one it does not know is left out (not checked).

    def attr_rec(self, arg):
        rec = self.d.get(arg["def"]) if isinstance(arg, dict) else None
        if rec and "Arg" in rec["!superclasses"] and isinstance(rec.get("constraint"), dict):
            rec = self.d.get(rec["constraint"]["def"])
        return rec

    def constraint(self, rec):
        """`C::...` for an attribute constraint record, or None."""
        import re
        sup = rec["!superclasses"]
        # A property (`I64Prop`, `StringProp`, `IntArrayProp<I32Prop>`): what its storage type's
        # `convertFromAttribute` takes.
        if "Property" in sup and "Attr" not in sup:
            if "_cls_UnitProp" in sup or rec.get("summary") == "unit property":
                return "C::Unit"
            return {
                "bool": "C::Bool",
                "int64_t": "C::AnyInt", "int32_t": "C::AnyInt", "int16_t": "C::AnyInt", "int8_t": "C::AnyInt",
                "uint64_t": "C::AnyInt", "uint32_t": "C::AnyInt",
                "std::string": "C::Str",
                "::llvm::SmallVector<int64_t>": "C::DenseArray { elem: Elem::Int(64), order: None, min: None }",
                "::llvm::SmallVector<int32_t>": "C::DenseArray { elem: Elem::Int(32), order: None, min: None }",
            }.get(rec.get("storageType"))
        # `AnyAttrOf<[A, B]>`: one of them.
        if "AnyAttrOf" in sup:
            parts = [self.constraint(self.d[a["def"]]) for a in rec.get("allowedAttributes") or []]
            return None if not parts or None in parts else "C::AnyOf(&[" + ", ".join(parts) + "])"
        # A dialect's `EnumAttr` (`#spirv.memory_access<..>`): that attribute, not an integer.
        if "EnumAttr" in sup and rec.get("attrName"):
            # of a plain enum (not of bits), one of its cases
            enum = self.d.get((rec.get("enum") or {}).get("def", ""), {})
            cases = [self.d[c["def"]].get("str") for c in enum.get("enumerants") or []]
            if "BitEnumAttr" not in enum.get("!superclasses", []) and "IntEnumAttr" in enum.get("!superclasses", []) and cases and all(cases):
                return f'C::DialectCases("{rec["attrName"]}", Pick::OneOf(&[' + ", ".join(f'"{c}"' for c in cases) + "]))"
            return f'C::Dialect("{rec["attrName"]}")'
        # An `I32EnumAttr` / `I64EnumAttr`: an integer of one of its case values.
        if "IntEnumAttr" in sup and "BitEnumAttr" not in sup:
            width = rec.get("width") or (32 if "I32EnumAttr" in sup else 64 if "I64EnumAttr" in sup else None)
            vals = [self.d[c["def"]].get("value") for c in rec.get("enumerants") or []]
            if width and all(isinstance(v, int) for v in vals):
                return f"C::Int {{ width: {width}, sign: Sign::Signless, min: None, cases: Some(&[{', '.join(str(v) for v in vals)}]) }}"
            return None
        summary = (rec.get("summary") or "").strip()
        # `ConfinedAttr<E, [EnumAttrIsOneOf<E, [..]>]>` / `EnumAttrIsNoneOf`: some of a dialect enum's cases.
        m = re.fullmatch(r".* whose value is (one|none) of \{([^}]*)\}", summary)
        if m and "ConfinedAttr" in sup and isinstance(rec.get("baseAttr"), dict):
            base = self.d[rec["baseAttr"]["def"]]
            if "EnumAttr" in base["!superclasses"] and base.get("attrName"):
                cases = ", ".join(f'"{c.strip()}"' for c in m[2].split(","))
                pick = "OneOf" if m[1] == "one" else "NoneOf"
                return f'C::DialectCases("{base["attrName"]}", Pick::{pick}(&[{cases}]))'
        c = self.summary(summary)
        if c is None and isinstance(rec.get("baseAttr"), dict) and not ("ConfinedAttr" in sup):
            return self.constraint(self.d[rec["baseAttr"]["def"]])
        return c

    def summary(self, s):
        import re
        sign = {"signless ": "Signless", "signed ": "Signed", "unsigned ": "Unsigned", "": "Any"}
        # `... whose value is non-negative` / `positive` (ConfinedAttr on an integer).
        min_ = "None"
        for tail, v in ((" whose value is non-negative", "Some(0)"), (" whose value is positive", "Some(1)")):
            if s.endswith(tail):
                s, min_ = s[: -len(tail)], v
        m = re.fullmatch(r"(\d+)-bit (signless |signed |unsigned |)integer attribute", s)
        if m:
            return f"C::Int {{ width: {m[1]}, sign: Sign::{sign[m[2]]}, min: {min_}, cases: None }}"
        if min_ != "None" and (m := re.fullmatch(r"i(\d+) dense array attribute", s)):
            return f"C::DenseArray {{ elem: Elem::Int({m[1]}), order: None, min: {min_} }}"
        if min_ != "None":
            return None
        m = re.fullmatch(r"i(\d+) dense array attribute should be in (increasing|non-decreasing) order", s)
        if m:
            order = "Order::Increasing" if m[2] == "increasing" else "Order::NonDecreasing"
            return f"C::DenseArray {{ elem: Elem::Int({m[1]}), order: Some({order}), min: None }}"
        m = re.fullmatch(r"(i|f)(\d+) dense array attribute", s)
        if m:
            return f"C::DenseArray {{ elem: Elem::{'Int' if m[1] == 'i' else 'Float'}({m[2]}), order: None, min: None }}"
        if s == "index attribute":
            return "C::Index"
        m = re.fullmatch(r"(\d+)-bit float attribute", s)
        if m:
            return f"C::Float({m[1]})"
        simple = {"bool attribute": "C::Bool", "string attribute": "C::Str", "unit attribute": "C::Unit",
                  "any type attribute": "C::Type(None)", "type array attribute": "C::TypeArray",
                  "flat symbol reference attribute": "C::FlatSymbolRef", "symbol reference attribute": "C::SymbolRef",
                  "type attribute of LLVM function type": "C::Type(Some(TypeOf::LlvmFunction))",
                  "type attribute of function type": "C::Type(Some(TypeOf::Function))"}
        if s in simple:
            return simple[s]
        # Elements attributes, maybe of a shape.
        shape = "None"
        m = re.fullmatch(r"(.*) of shape \[([\d, ]*)\]", s)
        if m:
            s, shape = m[1], "Some(&[" + m[2] + "])"
        m = re.fullmatch(r"(\d+)-bit (signless |)(?:integer|int) elements attribute", s)
        if m:
            return f"C::Elements {{ elem: Elem::{'Int' if m[2] else 'AnyInt'}({m[1]}), shape: {shape} }}"
        m = re.fullmatch(r"(\d+)-bit integer elements attribute", s)
        if m:
            return f"C::Elements {{ elem: Elem::AnyInt({m[1]}), shape: {shape} }}"
        m = re.fullmatch(r"(\d+)-bit float elements attribute", s)
        if m:
            return f"C::Elements {{ elem: Elem::Float({m[1]}), shape: {shape} }}"
        if s == "index elements attribute":
            return f"C::Elements {{ elem: Elem::Index, shape: {shape} }}"
        return None

    def constraints(self, dag):
        """(name, constraint) of each inherent attribute whose constraint is known."""
        out = []
        for arg, name in (dag or {}).get("args", []):
            rec = self.attr_rec(arg)
            if rec and "TypeConstraint" not in rec["!superclasses"] and ("Attr" in rec["!superclasses"] or "AttrConstraint" in rec["!superclasses"] or "Property" in rec["!superclasses"]):
                c = self.constraint(rec)
                if c:
                    out.append((name, c))
        return out

    # ---- ODS type constraints: the C++ class of each operand / result type ------------------
    #
    # `IntegerType`, `VectorType`, ...: a value of another kind fails the op's verifier. Only for
    # an op whose operands (results) are each one value, so a position is a field.

    KINDS = {"::mlir::IntegerType": "K::Integer", "::mlir::IndexType": "K::Index", "::mlir::FloatType": "K::Float",
             "::mlir::VectorType": "K::Vector", "::mlir::TensorType": "K::Tensor", "::mlir::RankedTensorType": "K::Tensor",
             "::mlir::MemRefType": "K::MemRef", "::mlir::BaseMemRefType": "K::MemRef"}

    def kinds(self, dag):
        """`K::..` per value of `dag`, or None when a value is variadic or none is constrained."""
        out = []
        for arg, _name in (dag or {}).get("args", []):
            rec = self.attr_rec(arg)
            sup = (rec or {}).get("!superclasses", [])
            if "TypeConstraint" not in sup:
                continue
            if "Variadic" in sup or "Optional" in sup or "VariadicOfVariadic" in sup:
                return None
            summary = (rec.get("summary") or "").strip()
            if summary == "bool":
                out.append("K::Bool")
            elif summary.startswith("bool or fixed-length vector of bool values"):
                out.append("K::BoolLike")
            else:
                out.append(self.KINDS.get(rec.get("cppType"), "K::Any"))
        return out if any(k != "K::Any" for k in out) else None

    # ---- `Operator::populateTypeInferenceInfo`: ODS gives an op `InferTypeOpInterface` itself
    # when its result types follow from its operands, attributes and buildable result types.

    def flat_traits(self, refs, out):
        for ref in refs:
            rec = self.d[ref["def"]]
            if "TraitList" in rec["!superclasses"]:
                self.flat_traits(rec["traits"], out)
            else:
                out.append(rec)
        return out

    def unwrap(self, arg):
        """The constraint of an argument or result, through `Arg<..>`/`Res<..>`."""
        rec = self.d.get(arg["def"]) if isinstance(arg, dict) else None
        sup = (rec or {}).get("!superclasses", [])
        if ("Arg" in sup or "Res" in sup) and isinstance(rec.get("constraint"), dict):
            rec = self.d.get(rec["constraint"]["def"])
        return rec

    @staticmethod
    def variable(rec):
        sup = rec["!superclasses"]
        return "Variadic" in sup or "Optional" in sup

    def infers_types(self, rec, traits: set) -> bool:
        if "InferTypeOpInterface" not in self.d or "InferTypeOpInterface" in traits:
            return False
        results = (rec.get("results") or {}).get("args", []) or []
        if not results:
            return False
        rrecs = [self.unwrap(a) for a, _ in results]
        if any(r is None or self.variable(r) for r in rrecs):
            return False
        args = (rec.get("arguments") or {}).get("args", []) or []
        if "SameOperandsAndResultType" in traits:
            for a, _ in args:
                r = self.unwrap(a)
                if r and "TypeConstraint" in r["!superclasses"] and not self.variable(r):
                    return True
            return False
        index = {}
        for i, (_, n) in enumerate(args):
            if n:
                index[n] = i
        for i, (_, n) in enumerate(results):
            if n:
                index[n] = -1 - i
        inferred = [bool(r.get("builderCall")) for r in rrecs]
        sources = [[] for _ in rrecs]
        for t in self.flat_traits(rec["traits"], []):
            sup = t["!superclasses"]
            if "InferTypeOpInterface::Trait" in sup or t.get("cppInterfaceName") == "InferTypeOpInterface":
                return False
            if "TypesMatchWith" in sup:
                target = index.get(t["rhs"], 0)
                if target >= 0:
                    continue
                ri = -1 - target
                if inferred[ri]:
                    continue
                src = index.get(t["lhs"], 0)
                sources[ri].append(src)
                inferred[ri] = src >= 0 or inferred[-1 - src]
                continue
            if "ShapedTypeMatchesElementCountAndTypes" in sup:
                shaped, elements = index.get(t["shaped"], 0), index.get(t["elements"], 0)
                if elements < 0 and shaped >= 0 and not inferred[-1 - elements]:
                    sources[-1 - elements].append(shaped)
                    inferred[-1 - elements] = True
                continue
            if "AllTypesMatch" not in sup:
                continue
            fully, rids = None, []
            for name in t["values"]:
                idx = index.get(name, 0)
                if idx < 0:
                    rids.append(-1 - idx)
                if idx >= 0 or inferred[-1 - idx]:
                    fully = idx
            if fully is not None:
                for ri in rids:
                    if not inferred[ri]:
                        sources[ri] = [fully]
                        inferred[ri] = True
            else:
                for ri in rids:
                    sources[ri].extend(-1 - oi for oi in rids if oi != ri)
        changed = True
        while changed:
            changed = False
            for ri, done in enumerate(inferred):
                if not done and any(s < 0 and inferred[-1 - s] for s in sources[ri]):
                    inferred[ri] = changed = True
        return all(inferred)

    def ops(self):
        for name in self.d["!instanceof"].get("Op", []):
            rec = self.d[name]
            dialect = self.d[rec["opDialect"]["def"]]["name"]
            traits, effects, flags = set(), [], {"effects": False}
            self.traits(rec["traits"], traits, effects, flags)
            self.decorated(rec.get("arguments"), "Operand", effects, flags)
            self.decorated(rec.get("results"), "Result", effects, flags)
            if flags["effects"]:
                # ODS adds the interface itself for declared effects.
                traits.add("MemoryEffectOpInterface")
                eff = effects
            elif "MemoryEffectOpInterface" in traits:
                eff = "custom"
            else:
                eff = None
            if self.infers_types(rec, traits):
                traits.add("InferTypeOpInterface")
            kinds = (self.kinds(rec.get("arguments")), self.kinds(rec.get("results")))
            yield f"{dialect}.{rec['opName']}", traits, eff, self.inherent(rec.get("arguments")), self.constraints(rec.get("arguments")), kinds


def info(name, traits, effects, inherent):
    """`OpInfo { .. }` of an op"""
    ts = ", ".join(f"Trait::{t}" for t in sorted(traits))
    if effects is None:
        eff = "Effects::Unknown"
    elif effects == "custom":
        eff = "Effects::Custom"
    else:
        def on(o):
            return "EffectOn::Op" if o == "Op" else "EffectOn::" + o
        es = ", ".join(f"Effect {{ kind: EffectKind::{k}, on: {on(o)}, resource: \"{r}\" }}" for k, o, r in effects)
        eff = f"Effects::Known(&[{es}])"
    attrs = ", ".join(f'"{a}"' for a in inherent)
    return f"OpInfo {{ name: \"{name}\", traits: &[{ts}], effects: {eff}, inherent: &[{attrs}] }}"


def tables(constraints, kinds, vis):
    """The `OPS` and `KINDS` tables of `verifier::ods`"""
    out = [f"{vis} const OPS: &[(&str, &[(&str, C)])] = &["]
    for name in sorted(constraints):
        items = ", ".join(f'("{a}", {c})' for a, c in constraints[name])
        out.append(f'    ("{name}", &[{items}]),')
    out.append("];")
    out += ["", "/// Each op's operand and result kinds (`None`: not checked), sorted by op name.",
            f"{vis} const KINDS: &[(&str, Option<&[K]>, Option<&[K]>)] = &["]
    for name in sorted(kinds):
        ins, outs = (("None" if k is None else "Some(&[" + ", ".join(k) + "])") for k in kinds[name])
        out.append(f'    ("{name}", {ins}, {outs}),')
    out.append("];")
    return out


def main():
    root = Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--llvm", required=True)
    ap.add_argument("--mlirformat", required=True)
    ap.add_argument("-I", dest="extra", action="append", default=[], help="more include dirs: a build's tools/mlir/include holds Linalg's yamlgen.td, tools/mlir/test/lib/Dialect/Test the test dialect's")
    ap.add_argument("-o", default=str(root / "src" / "traits.gen.rs"))
    ap.add_argument("--ods", default=str(root / "src" / "verifier" / "ods.gen.rs"), help="where the inherent attributes' constraints go")
    ap.add_argument("--plugin", default=str(root.parent.parent / "tests" / "test_dialect" / "infos.gen.rs"), help="where the test dialect's infos and constraints go")
    opts = ap.parse_args()
    mlir = Path(opts.llvm) / "mlir"

    with ThreadPoolExecutor() as pool:
        dumps = list(pool.map(lambda td: dump(opts.mlirformat, mlir, opts.extra, td), TDS + PLUGIN_TDS))
    # [upstream, plugin]: each its ops, constraints and kinds
    parts = [({}, {}, {}), ({}, {}, {})]
    for i, d in enumerate(dumps):
        ops, constraints, kinds = parts[i >= len(TDS)]
        for name, traits, effects, inherent, cons, ks in Records(d).ops():
            ops[name] = (traits, effects, inherent)
            if cons:
                constraints[name] = cons
            if ks != (None, None):
                kinds[name] = ks

    names = sorted({t for ops, _, _ in parts for traits, _, _ in ops.values() for t in traits})
    (ops, constraints, kinds), (pops, pconstraints, pkinds) = parts
    lines = [
        "//! Generated by `scripts/traits.py` from llvm-project `llvmorg-23.1.5` ODS; do not edit.",
        "",
        "use super::{Effect, EffectKind, EffectOn, Effects, OpInfo, OpInfos};",
        "",
        "traits! {",
        *(f"    {n}," for n in names),
        "}",
        "",
        "impl OpInfos {",
        "    /// Registers every upstream op.",
        "    pub fn register_upstream_ops(&mut self) {",
    ]
    for name in sorted(ops):
        lines.append(f"        self.insert({info(name, *ops[name])});")
    lines += ["    }", "}"]
    Path(opts.o).write_text("\n".join(lines) + "\n")
    ods = [
        "//! Generated by `scripts/traits.py` from llvm-project `llvmorg-23.1.5` ODS; do not edit.",
        "//! Each op's inherent attributes with their ODS constraints, sorted by op name.",
        "",
        "use super::{Elem, Order, Pick, Sign, TypeOf, C, K};",
        "",
        *tables(constraints, kinds, "pub(super)"),
    ]
    Path(opts.ods).write_text("\n".join(ods) + "\n")
    plugin = [
        "//! Generated by `crates/mlirformat/scripts/traits.py` from llvm-project `llvmorg-23.1.5` ODS; do not edit.",
        "//! The test dialect's ops: their traits, interfaces and memory effects, and their inherent",
        "//! attributes with their ODS constraints, sorted by op name.",
        "",
        "#![allow(unused_imports)]",
        "",
        "use mlirformat::ods::{Elem, Order, Pick, Sign, TypeOf, C, K};",
        "use mlirformat::{Effect, EffectKind, EffectOn, Effects, OpInfo, Trait};",
        "",
        "pub const OP_INFOS: &[OpInfo] = &[",
        *(f"    {info(name, *pops[name])}," for name in sorted(pops)),
        "];",
        "",
        *tables(pconstraints, pkinds, "pub"),
    ]
    Path(opts.plugin).write_text("\n".join(plugin) + "\n")
    print(f"{len(ops)} upstream ops and {len(pops)} of the test dialect, {len(names)} traits and interfaces, {len(constraints) + len(pconstraints)} ops with checked attributes")


if __name__ == "__main__":
    main()
