#!/usr/bin/env python3
"""Puts on each op's #[mlir::op(..)] the ODS type constraint of its operand and result groups, as
MLIR 23.1.5's td files declare them: `types("lhs" = Tp::Or(&[..]), ..)`.

    python3 scripts/restructure/op_types.py           edit the op files
    python3 scripts/restructure/op_types.py --check   exit 1 unless every op file is up to date

Every td file of MLIR's dialects is read with `llvm-tblgen --dump-json` (MLIR_SRC, default
~/llvm-project/mlir; TBLGEN, default ~/llvm-project/build-mlir/bin/llvm-tblgen, whose build has the
generated td files linalg includes). A constraint is its predicate tree:
`And` / `Or` / `Not` of `CPred`s, a shaped type's element type through `SubstLeaves` / `Concat`.
Each `CPred` this crate models becomes a `Tp` leaf, every other one `Tp::Unknown`; the verifier
reads them in three values and rejects a type only where the constraint surely fails, so an
unknown part is simplified away by its polarity (under `Or` it makes the whole unknown, under `And`
it is dropped; the other way round under `Not`). A constraint left unknown is not written.

The traits relating the types of an op's values go in `matches("<summary>" = ..)`:
`AllTypesMatch` / `AllElementTypesMatch` / `AllShapesMatch` / `AllRanksMatch` as `Same(What, &[..])`,
a `TypesMatchWith` whose transformer is one of `XFORMS` (or a shaped type's element type) as
`With(lhs, rhs, Xf)`; the others are not written.
"""

import concurrent.futures
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DIALECTS = ROOT / "crates" / "mlirformat" / "src" / "dialects"
MLIR = Path(os.environ.get("MLIR_SRC", Path.home() / "llvm-project" / "mlir"))
TBLGEN = os.environ.get("TBLGEN", str(Path.home() / "llvm-project" / "build-mlir" / "bin" / "llvm-tblgen"))

FLOATS = {
    "BFloat16": "BF16", "Float16": "F16", "Float32": "F32", "Float64": "F64", "Float80": "F80", "Float128": "F128",
    "FloatTF32": "TF32", "Float4E2M1FN": "F4E2M1FN", "Float6E2M3FN": "F6E2M3FN", "Float6E3M2FN": "F6E3M2FN",
    "Float8E5M2": "F8E5M2", "Float8E4M3": "F8E4M3", "Float8E4M3FN": "F8E4M3FN", "Float8E5M2FNUZ": "F8E5M2FNUZ",
    "Float8E4M3FNUZ": "F8E4M3FNUZ", "Float8E4M3B11FNUZ": "F8E4M3B11FNUZ", "Float8E3M4": "F8E3M4", "Float8E8M0FNU": "F8E8M0FNU",
}
BUILTIN = {
    "IndexType": "Tp::Index", "NoneType": "Tp::NoneType", "TokenType": "Tp::Token", "FloatType": "Tp::AnyFloat",
    "ComplexType": "Tp::Complex", "FunctionType": "Tp::Function", "IntegerType": "Tp::Int(None, None)",
    "VectorType": "Tp::Vector", "FixedVectorType": "Tp::FixedVector", "ScalableVectorType": "Tp::ScalableVector",
    "TensorType": "Tp::Tensor", "RankedTensorType": "Tp::RankedTensor", "UnrankedTensorType": "Tp::UnrankedTensor",
    "MemRefType": "Tp::MemRef", "UnrankedMemRefType": "Tp::UnrankedMemRef", "BaseMemRefType": "Tp::BaseMemRef",
    "ShapedType": "Tp::Shaped",
}
# C++ classes of types not defined with TypeDef: the name this crate reads them with
HAND_TYPES = {
    "::mlir::spirv::PointerType": "spirv.ptr", "::mlir::spirv::ArrayType": "spirv.array",
    "::mlir::spirv::RuntimeArrayType": "spirv.rtarray", "::mlir::spirv::StructType": "spirv.struct",
    "::mlir::spirv::MatrixType": "spirv.matrix", "::mlir::spirv::ImageType": "spirv.image",
    "::mlir::spirv::SampledImageType": "spirv.sampled_image", "::mlir::spirv::SamplerType": "spirv.sampler",
    "::mlir::spirv::CooperativeMatrixType": "spirv.coopmatrix", "::mlir::spirv::TensorArmType": "spirv.arm.tensor",
    "::mlir::spirv::NamedBarrierType": "spirv.named_barrier",
    "::mlir::LLVM::LLVMStructType": "llvm.struct", "::mlir::LLVM::LLVMArrayType": "llvm.array",
}
CMP = {"==": "Cmp::Eq", ">=": "Cmp::Ge", "<=": "Cmp::Le"}
UNKNOWN = "Tp::Unknown"


def dump() -> list[dict]:
    tds = sorted(
        str(p.relative_to(MLIR))
        for base in ("include/mlir/Dialect", "include/mlir/IR")
        for p in (MLIR / base).rglob("*.td")
    )
    generated = str(Path(TBLGEN).resolve().parents[1] / "tools" / "mlir" / "include")

    def one(td: str):
        r = subprocess.run([TBLGEN, "--dump-json", "-I", "include", "-I", "../llvm/include", "-I", generated, "-I", os.path.dirname(td), td], cwd=MLIR, capture_output=True, text=True)
        return json.loads(r.stdout) if r.returncode == 0 else None

    with concurrent.futures.ThreadPoolExecutor(8) as ex:
        return [j for j in ex.map(one, tds) if j]


def type_names(j: dict) -> dict[str, str]:
    """C++ class of each TypeDef → `ns.mnemonic`"""
    out = {}
    for r in j.values():
        if not isinstance(r, dict) or "TypeDef" not in r.get("!superclasses", []) or not r.get("mnemonic"):
            continue
        d = j.get(r.get("dialect", {}).get("def", ""))
        if not d or not r.get("cppClassName"):
            continue
        ns = d.get("cppNamespace", "").strip()
        ns = ns if ns.startswith("::") else "::" + ns
        out[f"{ns}::{r['cppClassName']}"] = f"{d['name']}.{r['mnemonic']}"
    return out


def leaf(code: str, types: dict[str, str]) -> str:
    c = re.sub(r"\s+", " ", code).strip()
    while c.startswith("(") and c.endswith(")") and balanced(c[1:-1]):
        c = c[1:-1].strip()
    if m := re.fullmatch(r"\$_self\.isF(16|32|64|80|128)\(\)", c):
        return f"Tp::Float(FloatKind::F{m[1]})"
    if c == "$_self.isBF16()":
        return "Tp::Float(FloatKind::BF16)"
    if m := re.fullmatch(r"\$_self\.is(Signless|Signed|Unsigned)?Integer\((\d*)\)", c):
        width = f"Some({m[2]})" if m[2] else "None"
        sign = f"Some(Sign::{m[1]})" if m[1] else "None"
        return f"Tp::Int({width}, {sign})"
    if m := re.fullmatch(r"!\$_self\.isInteger\((\d+)\)", c):
        return f"Tp::Not(&Tp::Int(Some({m[1]}), None))"
    if c == "$_self.isSignlessIntOrIndex()":
        return "Tp::Or(&[Tp::Int(None, Some(Sign::Signless)), Tp::Index])"
    if m := re.fullmatch(r"::llvm::isa<([^>]*)>\(\$_self\)", c):
        parts = [leaf_class(x.strip(), types) for x in m[1].split(",")]
        return parts[0] if len(parts) == 1 else f"Tp::Or(&[{', '.join(parts)}])"
    if m := re.fullmatch(r"::llvm::cast<::mlir::(?:Shaped|Vector|RankedTensor)Type>\(\$_self\)\.getRank\(\) (==|>=|>|<=) (\d+)", c):
        op, n = m[1], int(m[2])
        return f"Tp::Rank(Cmp::Ge, {n + 1})" if op == ">" else f"Tp::Rank({CMP[op]}, {n})"
    if m := re.fullmatch(r"::llvm::cast<::mlir::VectorType>\(\$_self\)\.getNumElements\(\) (==|>=|<=) (\d+)", c):
        return f"Tp::NumElements({CMP[m[1]]}, {m[2]})"
    if m := re.fullmatch(r"::llvm::cast<::mlir::VectorType>\(\$_self\)\.getShape\(\) == ::llvm::ArrayRef<int64_t>\(\{([\d, ]*)\}\)", c):
        return f"Tp::Shape(&[{m[1]}])"
    if c == "::llvm::cast<::mlir::VectorType>($_self).allDimsScalable()":
        return "Tp::AllScalable"
    if c == "::llvm::cast<::mlir::ShapedType>($_self).hasRank()":
        return "Tp::HasRank"
    if c == "::llvm::cast<::mlir::ShapedType>($_self).hasStaticShape()":
        return "Tp::StaticShape"
    if m := re.fullmatch(r"::llvm::all_of\(::llvm::cast<::mlir::RankedTensorType>\(\$_self\)\.getShape\(\), \[\]\(auto v\) \{ return v (!=|==) (\d); \}\)", c):
        return {("!=", "0"): "Tp::DimsNonZero", ("==", "1"): "Tp::DimsOne"}.get((m[1], m[2]), UNKNOWN)
    if m := re.fullmatch(r"::llvm::cast<::mlir::LLVM::LLVMPointerType>\(\$_self\)\.getAddressSpace\(\) == (\d+)", c):
        return f"Tp::AddressSpace({m[1]})"
    return UNKNOWN


# The type interfaces whose types are all known: the types the dialect attaches it to (MLIR's
# `attachInterface` in the dialect's `initialize`)
INTERFACES = {
    "::mlir::omp::PointerLikeType": 'Tp::Or(&[Tp::MemRef, Tp::Dialect("llvm.ptr")])',
}


def leaf_class(cls: str, types: dict[str, str]) -> str:
    full = cls if cls.startswith("::") else "::" + cls
    if full in INTERFACES:
        return INTERFACES[full]
    if m := re.fullmatch(r"::mlir::(\w+)", full):
        name = m[1]
        if name in BUILTIN:
            return BUILTIN[name]
        if name.endswith("Type") and name[:-4] in FLOATS:
            return f"Tp::Float(FloatKind::{FLOATS[name[:-4]]})"
    name = types.get(full) or HAND_TYPES.get(full)
    return f'Tp::Dialect("{name}")' if name else UNKNOWN


def balanced(s: str) -> bool:
    depth = 0
    for ch in s:
        depth += {"(": 1, ")": -1}.get(ch, 0)
        if depth < 0:
            return False
    return depth == 0


ELEM_PREFIX = "[](::mlir::Type elementType) { return "
ELEM_SUFFIX = "; }(::llvm::cast<::mlir::ShapedType>($_self).getElementType())"
VECTOR_ELEM = "::llvm::cast<::mlir::VectorType>($_self).getElementType()"


def pred(j: dict, d: str, types: dict[str, str], positive: bool = True) -> str:
    r = j[d]
    sc = r.get("!superclasses", [])
    if "CPred" in sc:
        return leaf(r.get("predExpr", ""), types)
    if "CombinedPred" not in sc:
        return UNKNOWN
    kind = r["kind"]["def"]
    kids = [c["def"] for c in r["children"]]
    if kind == "PredCombinerNot":
        x = pred(j, kids[0], types, not positive)
        return UNKNOWN if x == UNKNOWN else f"Tp::Not(&{x})"
    if kind == "PredCombinerSubstLeaves":
        rep = r.get("replacement")
        if r.get("pattern") == "$_self" and rep == "elementType":
            return pred(j, kids[0], types, positive)
        if r.get("pattern") == "$_self" and rep == VECTOR_ELEM:
            x = pred(j, kids[0], types, positive)
            return UNKNOWN if x == UNKNOWN else f"Tp::Elem(&{x})"
        return UNKNOWN
    if kind == "PredCombinerConcat":
        if r.get("prefix") == ELEM_PREFIX and r.get("suffix") == ELEM_SUFFIX:
            x = pred(j, kids[0], types, positive)
            return UNKNOWN if x == UNKNOWN else f"Tp::Elem(&{x})"
        return UNKNOWN
    head = f"Tp::{'Or' if kind == 'PredCombinerOr' else 'And'}(&["
    xs = []
    for k in kids:
        x = pred(j, k, types, positive)
        # `Or(a, Or(b, c))` is `Or(a, b, c)`
        for y in (split_list(x[len(head):-2]) if x.startswith(head) else [x]):
            if y not in xs:
                xs.append(y)
    # an unknown part: under `Or` (positive) or `And` (negative) the whole is unknown, else dropped
    absorbing = (kind == "PredCombinerOr") == positive
    if UNKNOWN in xs:
        if absorbing:
            return UNKNOWN
        xs = [x for x in xs if x != UNKNOWN]
    if not xs:
        return UNKNOWN
    if len(xs) == 1:
        return xs[0]
    return f"{head}{', '.join(xs)}])"


def split_list(text: str) -> list[str]:
    """The top-level, comma separated items of `text`"""
    out, depth, start = [], 0, 0
    for i, ch in enumerate(text):
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        elif ch == "," and depth == 0:
            out.append(text[start:i].strip())
            start = i + 1
    out.append(text[start:].strip())
    return out


def constraint(j: dict, d: str, types: dict[str, str]) -> str | None:
    c = j[d]
    # `Arg<T, ..>` / `Res<T, ..>`: T's
    while "Arg" in c.get("!superclasses", []) and isinstance(c.get("constraint"), dict):
        c = j[c["constraint"]["def"]]
    sc = c.get("!superclasses", [])
    if "TypeConstraint" not in sc:
        return None
    # (its own predicate where it has one: a `baseType` may be wider, as `MemRefRankOf`'s)
    while not isinstance(c.get("predicate"), dict) and isinstance(c.get("baseType"), dict):
        c = j[c["baseType"]["def"]]
    p = c.get("predicate")
    if not p:
        return None
    x = pred(j, p["def"], types)
    return None if x == UNKNOWN else x


TYPE_ATTR_VALUE = "::llvm::cast<::mlir::TypeAttr>($_self).getValue()"


def type_attr(j: dict, d: str, types: dict[str, str]) -> str | None:
    """A `TypeAttrOf<T>` (optional or with a default too): the constraint of its type"""
    c = j[d]
    while "baseAttr" in c and isinstance(c["baseAttr"], dict):
        c = j[c["baseAttr"]["def"]]
    if "TypeAttrOf" not in c.get("!superclasses", []) or not isinstance(c.get("predicate"), dict):
        return None
    p = j[c["predicate"]["def"]]
    for k in p.get("children", []):
        r = j[k["def"]]
        if "SubstLeaves" in r.get("!superclasses", []) and r.get("pattern") == "$_self" and r.get("replacement") == TYPE_ATTR_VALUE:
            x = pred(j, r["children"][0]["def"], types)
            return None if x == UNKNOWN else x
    return None


def op_constraints(docs: list[dict]) -> dict[str, list[tuple[str, str]]]:
    out: dict[str, list[tuple[str, str]]] = {}
    types: dict[str, str] = {}
    for j in docs:
        types.update(type_names(j))
    for j in docs:
        for r in j.values():
            if not isinstance(r, dict) or "opName" not in r or not r.get("opDialect"):
                continue
            name = f"{j[r['opDialect']['def']]['name']}.{r['opName']}"
            if name in out:
                continue
            groups = []
            for a in r["arguments"]["args"] + r["results"]["args"]:
                if isinstance(a[0], dict) and "def" in a[0] and a[1]:
                    if (x := constraint(j, a[0]["def"], types) or type_attr(j, a[0]["def"], types)) is not None:
                        groups.append((a[1], x))
            out[name] = groups
    return out


# What `AllTypesMatch`-like traits compare, by the trait's class
SAME = {"AllTypesMatch": "What::Type", "AllElementTypesMatch": "What::Elem", "AllShapesMatch": "What::Shape", "AllRanksMatch": "What::Rank"}
# The `TypesMatchWith` transformers this crate makes, by their C++ (spaces left out)
XFORMS = {
    "$_self": "Xf::Same", "::llvm::cast<Type>($_self)": "Xf::Same",
    "::mlir::getElementTypeOrSelf($_self)": "Xf::ElemOrSelf",
    "getMatchingBoolType($_self)": "Xf::I1Shape", "getI1SameShape($_self)": "Xf::I1Shape", "::getI1SameShape($_self)": "Xf::I1Shape",
    "::llvm::cast<ShapedType>($_self).clone(IntegerType::get($_self.getContext(),1))": "Xf::I1Shape",
    "::llvm::cast<mlir::VectorType>($_self).cloneWith({},IntegerType::get($_ctxt,1))": "Xf::I1Shape",
    # (arm_sme's tile slices and outer-product tiles)
    "VectorType(VectorType::Builder(::llvm::cast<mlir::VectorType>($_self)).dropDim(0))": "Xf::DropFront",
    "VectorType(VectorType::Builder(::llvm::cast<mlir::VectorType>($_self)).dropDim(0).setElementType(IntegerType::get($_self.getContext(),1)))": "Xf::DropFrontI1",
    "VectorType::get(::llvm::cast<mlir::VectorType>($_self).getShape().drop_front(),::llvm::cast<mlir::VectorType>($_self).getElementType(),/*scalableDims=*/{true})": "Xf::SliceScalable",
    "[&]{autovectorType=::llvm::cast<mlir::VectorType>($_self);int64_tsize=vectorType.getDimSize(0);returnVectorType::get({size,size},vectorType.getElementType(),{true,true});}()": "Xf::Square",
}
ELEM_OF = re.compile(r"(?:::)?(?:llvm::)?cast<(?:::)?(?:mlir::)?(MemRefType|TensorType|ShapedType|VectorType|ComplexType)>\(\$_self\)\.getElementType\(\)")


def transformer(code: str, dialect: str) -> str | None:
    c = re.sub(r"\s+", "", code or "")
    if c in XFORMS:
        return XFORMS[c]
    if ELEM_OF.fullmatch(c):
        return "Xf::Elem"
    # (spirv's own pointer type)
    if dialect == "spirv" and c == "llvm::cast<PointerType>($_self).getPointeeType()":
        return "Xf::SpirvPointee"
    return None


def rust_str(s: str) -> str:
    return json.dumps(s, ensure_ascii=False)


def op_matches(docs: list[dict]) -> dict[str, list[tuple[str, str]]]:
    """Each op's traits relating its values' types: `(summary, Match expression)`"""
    out: dict[str, list[tuple[str, str]]] = {}
    for j in docs:
        for r in j.values():
            if not isinstance(r, dict) or "opName" not in r or not r.get("opDialect"):
                continue
            dialect = j[r["opDialect"]["def"]]["name"]
            name = f"{dialect}.{r['opName']}"
            if name in out:
                continue
            items = []
            for t in r.get("traits", []):
                d = j.get(t["def"], {}) if isinstance(t, dict) else {}
                sup = d.get("!superclasses", [])
                kind = next((SAME[k] for k in reversed(sup) if k in SAME), None)
                if kind and d.get("values"):
                    names = ", ".join(rust_str(v) for v in d["values"])
                    items.append((d.get("summary", ""), f"Same({kind}, &[{names}])"))
                elif "TypesMatchWith" in sup and (x := transformer(d.get("transformer"), dialect)):
                    items.append((d.get("summary", ""), f"With({rust_str(d['lhs'])}, {rust_str(d['rhs'])}, {x})"))
            out[name] = items
    return out


def attr_span(src: str, at: int) -> tuple[int, int]:
    """`at` at `#[mlir::op(`: the span of its arguments (inside the parentheses)"""
    open_ = src.index("(", at)
    i, depth = open_, 0
    while True:
        ch = src[i]
        if ch == '"':
            i += 1
            while src[i] != '"':
                i += 2 if src[i] == "\\" else 1
        elif ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
            if depth == 0:
                return open_ + 1, i
        i += 1


def top_args(text: str) -> list[tuple[int, int]]:
    """The spans of the top-level, comma separated arguments of `text`"""
    spans, start, depth, i = [], 0, 0, 0
    while i < len(text):
        ch = text[i]
        if ch == '"':
            i += 1
            while text[i] != '"':
                i += 2 if text[i] == "\\" else 1
        elif ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        elif ch == "," and depth == 0:
            spans.append((start, i))
            start = i + 1
        i += 1
    spans.append((start, len(text)))
    return spans


def rewrite(src: str, op: str, groups: list[tuple[str, str]], key: str = "types", quote=lambda n: f'"{n}"') -> str:
    at = re.search(rf'#\[mlir::op\(\s*"{re.escape(op)}"', src).start()
    a, b = attr_span(src, at)
    body = src[a:b]
    kept = [body[s:e] for s, e in top_args(body) if not body[s:e].strip().startswith(f"{key}(")]
    # an attribute written one argument a line keeps that
    tail = "\n" if body.endswith("\n") else ""
    if tail:
        kept = [k.rstrip("\n") for k in kept]
    if groups:
        kept.append(("\n    " if tail else " ") + f"{key}(" + ", ".join(f"{quote(n)} = {x}" for n, x in groups) + ")")
    return src[:a] + ",".join(kept) + tail + src[b:]


def main():
    check = "--check" in sys.argv
    docs = dump()
    ops = op_constraints(docs)
    matches = op_matches(docs)
    changed = missing = written = 0
    for f in sorted(DIALECTS.glob("*/*.rs")):
        src = f.read_text()
        new = src
        for op in re.findall(r'#\[mlir::op\(\s*"([\w.]+)"', src):
            if op not in ops:
                missing += 1
                continue
            written += len(ops[op]) + len(matches.get(op, []))
            new = rewrite(new, op, ops[op])
            new = rewrite(new, op, matches.get(op, []), "matches", rust_str)
        if new != src:
            changed += 1
            if check:
                print(f"{f.relative_to(ROOT)}: types(..) not up to date")
            else:
                f.write_text(new)
    print(f"op_types: {written} constraints and traits, {changed} files {'stale' if check else 'written'}, {missing} ops not in the td files")
    sys.exit(1 if check and changed else 0)


if __name__ == "__main__":
    main()
