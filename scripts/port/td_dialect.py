#!/usr/bin/env python3
"""按上游 td（llvm-tblgen --dump-json 的输出）生成一个方言的 `#[mlir::op]` 文件。

用法：scripts/port/td_dialect.py <ops.json> <方言名> <输出目录> [--only a,b] [--skip a,b]

  llvm-tblgen --dump-json -I mlir/include mlir/include/mlir/Dialect/AMDGPU/IR/AMDGPUOps.td -o amdgpu.json

每个 op 一个文件（文件名 = op 名的 snake_case），字段按 arguments / results / regions / successors 次序：
- operand：`ValueId` / `Option<ValueId>` / `Vec<ValueId>`；格式里不写类型、且约束是可构造类型（I32 之类）时带 `#[dtype(is = ..)]`；
- result：`Type<'static>` / `Option<..>` / `Vec<..>`，同上；
- 属性：UnitAttr → `bool`；整数属性 → `#[attr(int = "iN")]`；枚举属性 → `#[attr(dialect = "ns<mnemonic")]`（`$value` 格式）
  或 `#[attr(dialect = "ns.mnemonic")]`（`<$value>` 格式）；Dense 数组 → `#[attr(dense = "iN")]`；TypeAttr → `Type`；
  StrAttr → `String`；其余 `Attribute`。Optional / DefaultValued 包成 `Option<..>`（缺省值进 `default = ".."`）。
- traits：展开 TraitList，只留 mlircontext 认得的名字，加上 `AllTypesMatch(..)`。
带 `custom<..>` 或手写 parse/print 的 op 不写 format，打印到 stderr，由人手补 IRParse/IRPrint。
不生成 mod.rs，只在 stdout 输出 mod / pub use / register_op 三段供拷贝。
"""
import json
import re
import sys
from pathlib import Path

KNOWN = set(re.findall(r'"([A-Za-z]+)"', (Path(__file__).resolve().parents[2] / "crates/mlircontext/src/trait_names.rs").read_text()))
BUILD = {
    "$_builder.getI1Type()": "i1", "$_builder.getI8Type()": "i8", "$_builder.getI16Type()": "i16",
    "$_builder.getI32Type()": "i32", "$_builder.getI64Type()": "i64", "$_builder.getIndexType()": "index",
    "$_builder.getF16Type()": "f16", "$_builder.getF32Type()": "f32", "$_builder.getF64Type()": "f64",
    "$_builder.getBF16Type()": "bf16", "$_builder.getIntegerType(1)": "i1", "$_builder.getIntegerType(32)": "i32",
    "$_builder.getIntegerType(64)": "i64", "$_builder.getIntegerType(16)": "i16", "$_builder.getIntegerType(8)": "i8",
}
INT_ATTR = {"I8Attr": "i8", "I16Attr": "i16", "I32Attr": "i32", "I64Attr": "i64", "IndexAttr": "index",
            "SI8Attr": "si8", "SI16Attr": "si16", "SI32Attr": "si32", "SI64Attr": "si64",
            "UI8Attr": "ui8", "UI16Attr": "ui16", "UI32Attr": "ui32", "UI64Attr": "ui64"}
DENSE = {"DenseI64ArrayAttr": "i64", "DenseI32ArrayAttr": "i32", "DenseI16ArrayAttr": "i16", "DenseI8ArrayAttr": "i8", "DenseBoolArrayAttr": "i1"}
RUST_KW = {"type", "async", "fn", "mod", "use", "ref", "move", "loop", "match", "in", "where", "self", "struct", "impl", "let", "as", "box", "dyn", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "return", "const", "static", "trait", "enum", "crate", "super", "extern", "mut", "pub", "for", "if", "else", "while", "break", "continue", "true", "false"}


def scalar(b):
    b = b.strip()
    if b in BUILD:
        return BUILD[b]
    m = re.fullmatch(r"\$_builder\.getIntegerType\((\d+)\)", b)
    if m:
        return f"i{m[1]}"
    return {"$_builder.getType<BFloat16Type>()": "bf16", "$_builder.getType<Float16Type>()": "f16", "$_builder.getType<Float32Type>()": "f32"}.get(b)


def scalar_or_vector(b):
    """builderCall → `#[dtype(is = ..)]` 的值：标量写名字，向量写带引号的类型文字"""
    m = re.fullmatch(r"::mlir::VectorType::get\(\{([\d, ]+)\}\s*,\s*(.*)\)", b.strip())
    if m:
        el = scalar(m[2])
        return el and '"vector<' + "x".join(x.strip() for x in m[1].split(",")) + f'x{el}>"'
    return scalar(b)


def snake(s):
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", s)
    s = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", s)
    return s.lower()


def ident(s):
    s = snake(s)
    return f"{s}_" if s in RUST_KW else s


class Gen:
    def __init__(self, d, ns):
        self.d, self.ns = d, ns
        # 具体方言类型的 C++ 类名 → `!方言.助记符`（`type($x)` 省掉的前缀）
        self.prefix = {"mlir::LLVM::LLVMPointerType": "!llvm.ptr", "mlir::LLVM::LLVMStructType": "!llvm.struct", "mlir::LLVM::LLVMArrayType": "!llvm.array"}
        for n in d["!instanceof"].get("TypeDef", []):
            t = d[n]
            if t.get("mnemonic") and t.get("dialect"):
                nsp = t.get("cppNamespace") or d[t["dialect"]["def"]].get("cppNamespace") or ""
                cls = f"{nsp.strip(':')}::{t['cppClassName']}"
                self.prefix[cls] = f"!{d[t['dialect']['def']]['name']}.{t['mnemonic']}"

    def stripped(self, c):
        cpp = (self.d[c].get("cppType") or "").strip().lstrip(":")
        return self.prefix.get(cpp)

    def sup(self, name):
        return self.d[name]["!superclasses"]

    def traits(self, r):
        out, seen = [], set()

        def walk(t):
            rec = self.d[t]
            sc = rec["!superclasses"]
            if "TraitList" in sc:
                for x in rec["traits"]:
                    walk(x["def"])
                return
            if "AllTypesMatch" in sc:
                key = "AllTypesMatch(" + ", ".join(ident(v) for v in rec["values"]) + ")"
            else:
                key = t if t in KNOWN else rec.get("cppInterfaceName") or (rec.get("trait") or t).split("::")[-1]
                if key not in KNOWN:
                    return
            if key not in seen:
                seen.add(key)
                out.append(key)

        for t in r["traits"]:
            walk(t["def"])
        plain = sorted(x for x in out if "(" not in x)
        return plain + [x for x in out if "(" in x]

    def build_type(self, c):
        rec = self.d[c]
        b = rec.get("builderCall")
        if b:
            return scalar_or_vector(b)
        if "Optional" in rec["!superclasses"] or "Variadic" in rec["!superclasses"]:
            base = rec.get("baseType")
            if base:
                return self.build_type(base["def"])
        return None

    def attr(self, c):
        """属性约束 → (Rust 类型, #[attr(..)] 参数列表, 是否可选包装)"""
        rec = self.d[c]
        sc = rec["!superclasses"]
        default, optional = None, False
        while "OptionalAttr" in sc or "DefaultValuedAttr" in sc or "DefaultValuedOptionalAttr" in sc or "ConfinedAttr" in sc:
            if "DefaultValuedAttr" in sc or "DefaultValuedOptionalAttr" in sc:
                default = rec.get("defaultValue")
            if "OptionalAttr" in sc or "DefaultValuedOptionalAttr" in sc or "DefaultValuedAttr" in sc:
                optional = True
            c = rec["baseAttr"]["def"]
            rec = self.d[c]
            sc = rec["!superclasses"]
        args = []
        if c == "UnitAttr":
            return "bool", [], False
        if c in INT_ATTR:
            ty, args = "Attribute<'static>", [f'int = "{INT_ATTR[c]}"']
        elif c in DENSE:
            ty, args = "Attribute<'static>", [f'dense = "{DENSE[c]}"']
        elif c == "I1Attr" and default is None:
            # 读整数（`0` / `-1`）按 i1 规范成 false / true
            ty, args = "Attribute<'static>", ['int = "i1"']
        elif c in ("BoolAttr", "I1Attr"):
            # I1Attr 在 MLIR 里同样写成 true / false
            ty = "Attribute<'static>"
            if default is not None:
                default = {"0": "false", "1": "true"}.get(default.strip(), default)
        elif c == "SymbolNameAttr" and default is None:
            # 符号名：通用格式里是字符串，自定义格式写 `@name`
            ty, args = "Attribute<'static>", ["symbol"]
        elif c == "FlatSymbolRefAttr" and default is None:
            # 符号引用 `@name`（SymbolRef），不是字符串
            ty = "Attribute<'static>"
        elif c == "StrAttr" and default is None:
            return ("Option<String>" if optional else "String"), [], False
        elif c == "TypeAttr" or "TypeAttrBase" in sc:
            return ("Option<Type<'static>>" if optional else "Type<'static>"), ["#"], False
        elif "EnumAttr" in sc and "dialect" in rec:
            dial = self.d[rec["dialect"]["def"]]["name"]
            fmt = re.sub(r"\s+", "", rec.get("assemblyFormat") or "")
            if fmt == "$value":
                dn = f"{dial}<{rec['mnemonic']}"
            else:
                dn = f"{dial}.{rec['mnemonic']}"
            ty, args = "Attribute<'static>", [f'dialect = "{dn}"']
            if default is not None:
                default = default.split("::")[-1]
                if fmt != "$value":
                    default = f"<{default}>"
        elif "AttrDef" in sc and rec.get("mnemonic") and "dialect" in rec and re.sub(r"\s+", "", rec.get("assemblyFormat") or "").startswith("`<`"):
            # 方言属性 `#ns.mnemonic<..>`：custom 形式只写 `<..>`
            ty, args = "Attribute<'static>", [f'dialect = "{self.d[rec["dialect"]["def"]]["name"]}.{rec["mnemonic"]}"']
        else:
            ty = "Attribute<'static>"
        if default is not None:
            default = default.strip()
            if default.startswith("\"") and default.endswith("\""):
                default = default[1:-1]
            args.append(f'default = "{default}"')
        if optional or default is not None:
            ty = f"Option<{ty}>"
        return ty, args, False

    def op(self, name):
        r = self.d[name]
        opname = f"{self.ns}.{r['opName']}"
        fmt = r.get("assemblyFormat") or ""
        fmt = re.sub(r"\s+", " ", fmt).strip()
        # 有内建写法的 custom 指令：DynamicIndexList → index_list，MNKDimensionList（`16x16x4`）→ 紧贴的 `x`
        fmt = re.sub(r"custom<DynamicIndexList>\(\s*(\$\w+)\s*,\s*(\$\w+)\s*\)", r"index_list(\1, \2)", fmt)
        fmt = re.sub(r"custom<MNKDimensionList>\(\s*(\$\w+)\s*,\s*(\$\w+)\s*,\s*(\$\w+)\s*\)", r"\1 `` `x` `` \2 `` `x` `` \3", fmt)
        # 自带读写的属性类型（方言里实现 PropValue）：custom<Name>($x) → $x，字段类型为 Name
        own = {m[1]: m[0] for m in re.findall(r"custom<(CachePolicy)>\(\s*\$(\w+)\s*\)", fmt)}
        fmt = re.sub(r"custom<(CachePolicy)>\(\s*(\$\w+)\s*\)", r"\2", fmt)
        manual = (not fmt) or "custom<" in fmt
        typed = set(re.findall(r"type\(\$(\w+)\)", fmt))
        bare = set(re.findall(r"(?<!qualified\()type\(\$(\w+)\)", fmt))
        if re.search(r"type\((operands|results)\)|functional-type\(\s*operands", fmt):
            typed |= {"*"}
        fields, notes = [], []

        def push(lines, mlir_name, unnamed="results"):
            # td 里没起名字的（如 async.call 的结果）给缺省名
            mlir_name = mlir_name or unnamed
            fid = ident(mlir_name)
            if fid != mlir_name:
                lines.insert(0, f'#[name = "{mlir_name}"]')
            fields.append((lines, fid))

        for a, n in r["arguments"]["args"]:
            c = a["def"]
            sc = self.sup(c)
            if "Arg" in sc or "OpVariable" in sc:
                c = self.d[c]["constraint"]["def"]
                sc = self.sup(c)
            if "TypeConstraint" in sc:
                t = "Vec<ValueId>" if "Variadic" in sc else "Option<ValueId>" if "Optional" in sc else "ValueId"
                lines = []
                b = self.build_type(c)
                if b and n not in typed and "*" not in typed:
                    lines.append(f"#[dtype(is = {b})]")
                elif n in bare and self.stripped(c):
                    lines.append(f'#[dtype(stripped = "{self.stripped(c)}")]')
                lines.append(f"pub {{}}: {t},")
                push(lines, n)
            elif n in own:
                push([f"pub {{}}: {own[n]},"], n)
            else:
                ty, args, _ = self.attr(c)
                lines = []
                if args == ["#"]:
                    lines.append("#[attr]")
                elif args:
                    lines.append(f"#[attr({', '.join(args)})]")
                lines.append(f"pub {{}}: {ty},")
                push(lines, n)
        for a, n in r["results"]["args"]:
            c = a["def"]
            sc = self.sup(c)
            if "Arg" in sc or "OpVariable" in sc:
                c = self.d[c]["constraint"]["def"]
                sc = self.sup(c)
            t = "Vec<Type<'static>>" if "Variadic" in sc else "Option<Type<'static>>" if "Optional" in sc else "Type<'static>"
            lines = []
            b = self.build_type(c)
            if b and n not in typed and "*" not in typed:
                lines.append(f"#[dtype(is = {b})]")
            elif n in bare and self.stripped(c):
                lines.append(f'#[dtype(stripped = "{self.stripped(c)}")]')
            lines.append(f"pub {{}}: {t},")
            push(lines, n)
        for a, n in r["regions"]["args"]:
            t = "Vec<RegionId>" if "VariadicRegion" in self.sup(a["def"]) else "RegionId"
            push([f"pub {{}}: {t},"], n)
        for a, n in r["successors"]["args"]:
            t = "Vec<BlockId>" if "VariadicSuccessor" in self.sup(a["def"]) else "BlockId"
            push([f"pub {{}}: {t},"], n)
        struct = name.split("_", 1)[1] if "_" in name else name
        struct = "".join(x[:1].upper() + x[1:] for x in struct.split("_"))
        if not struct.endswith("Op"):
            struct += "Op"
        traits = self.traits(r)
        head = [f'    "{opname}",']
        if manual:
            head.append("    generic_only,")
        else:
            head.append(f'    format = "{fmt.replace(chr(92), chr(92) * 2).replace(chr(34), chr(92) + chr(34))}",')
        if traits:
            head.append(f"    traits({', '.join(traits)})")
        else:
            head[-1] = head[-1].rstrip(",")
        out = ["use super::*;", ""]
        summary = " ".join((r.get("summary") or "").split())
        if summary:
            out.append(f"/// {summary}")
        if manual:
            out.append("///")
            out.append("/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）")
            notes.append(opname)
        if len(head) == 1:
            out.append(f"#[mlir::op({head[0].strip().rstrip(',')})]")
        else:
            out.append("#[mlir::op(")
            out += head
            out.append(")]")
        out.append(f"pub struct {struct} {{")
        for lines, fid in fields:
            for l in lines:
                out.append("    " + (l.replace("{}", fid) if l.startswith("pub ") else l))
        out.append("}")
        return opname, struct, "\n".join(out) + "\n", notes


def main():
    argv = sys.argv[1:]
    only = skip = None
    if "--only" in argv:
        i = argv.index("--only")
        only = set(argv[i + 1].split(","))
        del argv[i:i + 2]
    if "--skip" in argv:
        i = argv.index("--skip")
        skip = set(argv[i + 1].split(","))
        del argv[i:i + 2]
    src, ns, out = argv
    d = json.load(open(src))
    g = Gen(d, ns)
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    mods, uses, regs, manual = [], [], [], []
    for name in sorted(d["!instanceof"]["Op"]):
        r = d[name]
        if self_dialect(d, r) != ns:
            continue
        opname, struct, text, notes = g.op(name)
        file = ident(r["opName"].replace(".", "_"))
        if (only and opname not in only) or (skip and opname in skip):
            continue
        (out / f"{file}.rs").write_text(text)
        mods.append(f"mod {file};")
        uses.append(f"pub use {file}::{struct};")
        regs.append(f"        d.register_op::<{struct}>();")
        manual += notes
    print("\n".join(mods))
    print()
    print("\n".join(uses))
    print()
    print("\n".join(regs))
    if manual:
        print("手写格式：", " ".join(manual), file=sys.stderr)


def self_dialect(d, r):
    dd = r.get("opDialect")
    return d[dd["def"]]["name"] if isinstance(dd, dict) else None


if __name__ == "__main__":
    main()
