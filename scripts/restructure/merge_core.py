#!/usr/bin/env python3
"""SPEC phase 1: the files directly under `crates/mlirformat/src` become `ir.rs` (the IR's data
and its verification) and `op.rs` (an op's declaration: Op, OpSpec, traits, interfaces, the
context and plugins, the shared syntax), beside `parse.rs`, `print.rs` and `lib.rs`.

    python3 scripts/restructure/merge_core.py
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "crates/mlirformat/src"
sys.path.insert(0, str(Path(__file__).parent))
from split_ops import items, strip_attrs  # noqa: E402
from fix_merged_dialects import leaves  # noqa: E402

# common.rs: what goes to ir.rs (the rest is the op's declaration)
COMMON_IR = {"keywords", "Module", "ast", "Type", "Attribute", "Extended", "Operation", "ParseError", "Error", "SymKind", "IntoStatic"}

IR = ["ids.rs", "text.rs", "names.rs", "ir.rs", "numbering.rs", "verifier.rs", "verifier/builtin.rs"]
OP = ["traits.rs", "interfaces/mod.rs", "interfaces/types.rs"] + [f"interfaces/{p.name}" for p in sorted((SRC / "interfaces").glob("*.rs")) if p.name not in ("mod.rs", "types.rs")] + ["verifier/ods.rs", "mliropt.rs", "plugin.rs", "syntax.rs", "directives.rs", "dialects/hand.rs"]
# old module paths -> new
MODS = {"ids": "ir", "text": "ir", "names": "ir", "numbering": "ir", "verifier": "ir", "common": None, "traits": "op", "interfaces": "op", "mliropt": "op", "plugin": "op", "syntax": "op", "directives": "op"}


def item_name(item):
    s = strip_attrs(item)
    m = re.match(r"(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(?:struct|enum|trait|fn|type|const|static|union)\s+(\w+)", s)
    if m:
        return m[1]
    m = re.match(r"(\w+)!", s)
    if m:
        return m[1]
    m = re.match(r"impl\b[^{]*?\bfor\s+(?:[\w:]+::)?(\w+)", s) or re.match(r"impl(?:<[^{]*?>)?\s+(?:[\w:]+::)?(\w+)", s)
    return m[1] if m else None


def split_common():
    """(ir part, op part, names the ir part defines, names the op part defines)"""
    t = (SRC / "common.rs").read_text()
    ir, op = [], []
    for s, e in items(t):
        piece = t[s:e]
        st = strip_attrs(piece)
        if re.match(r"(pub(\([^)]*\))?\s+)?use\b", st):
            ir.append(piece)
            op.append(piece)
            continue
        (ir if item_name(piece) in COMMON_IR else op).append(piece)
    names = lambda ps: set(re.findall(r"\b(?:struct|enum|trait|fn|type|const)\s+(\w+)", "\n".join(ps)))
    return "\n\n".join(ir), "\n\n".join(op), names(ir), names(op)


def body_of(rel):
    t = (SRC / rel).read_text()
    t = re.sub(r"(?m)^//!", "//", t)
    # a submodule's `super::` is the module it now is part of
    if rel.startswith("interfaces/") and rel != "interfaces/mod.rs":
        t = re.sub(r"\bsuper::(?:\w+::)?", "", t)
    if rel.startswith("verifier/"):
        t = re.sub(r"\bsuper::", "", t)
    if rel == "dialects/hand.rs":
        t = re.sub(r"\bsuper::(\w+)::", r"crate::dialects::\1::", t)
    # the submodules' declarations go: their items are here
    t = re.sub(r"(?m)^(?:#\[[^\]]*\]\n)*(?:pub(?:\([^)]*\))?\s+)?mod \w+;\n(?:pub use \w+::\*;\n)?", "", t)
    return t


def assemble(parts, macros_first=""):
    uses, bodies = [], []
    for name, text in parts:
        kept = []
        for s, e in items(text):
            piece = text[s:e]
            st = strip_attrs(piece)
            if re.match(r"(pub(\([^)]*\))?\s+)?use\b", st) and not st.startswith("pub use") or re.match(r"use\b", st):
                uses.append(st)
            else:
                kept.append(piece)
        bodies.append(f"// ---- {name} ----\n\n" + "\n\n".join(kept))
    body = "\n\n".join(bodies)
    own = set(re.findall(r"(?m)^(?:pub(?:\([^)]*\))? )?(?:unsafe )?(?:struct|enum|fn|trait|type|const|static|mod|union) (\w+)", body))
    own |= set(re.findall(r"(?m)^\s*(?:pub(?:\([^)]*\))? )?(?:struct|enum) (\w+)", body))
    own |= set(re.findall(r"(?m)^\s+(?:pub )?(\w+)\s*(?:<[^>]*>)?\s*\{", body)) & set()  # (names inside ast!/keywords! are found below)
    for m in re.finditer(r"(?m)^(?:ast|keywords)! \{", body):
        pass
    seen, keep = {}, []
    for u in uses:
        m = re.match(r"use\s+(.*);$", u, re.S)
        if not m:
            continue
        for full, name in leaves("", m[1].replace("\n", " ")):
            full = re.sub(r"\s+", "", full)
            if name in own or name in seen or full.startswith("self::"):
                continue
            seen[name] = full
            keep.append(f"use {full}{'' if full.split('::')[-1] == name else ' as ' + name};")
    return macros_first + "\n".join(keep) + "\n\n" + body + "\n"


def rewrite_paths(t, common_ir):
    def common(m):
        g = m[1]
        if g.startswith("{"):
            parts = [x.strip() for x in g[1:-1].split(",") if x.strip()]
            ir = [x for x in parts if re.split(r"\W", x)[0] in common_ir]
            op = [x for x in parts if x not in ir]
            tree = ([f"ir::{{{', '.join(ir)}}}"] if ir else []) + ([f"op::{{{', '.join(op)}}}"] if op else [])
            return "crate::{" + ", ".join(tree) + "}"
        return ("crate::ir::" if g in common_ir else "crate::op::") + g
    t = re.sub(r"\bcrate::common::(\{[^{}]*\}|\w+)", common, t)
    for old, new in MODS.items():
        if new is None:
            continue
        t = re.sub(rf"\bcrate::{old}::", f"crate::{new}::", t)
        t = re.sub(rf"\bcrate::{old}\b(?!::)", f"crate::{new}", t)
    t = re.sub(r"\b(?:crate::dialects|super)::hand::\{self,", "crate::op::{self as hand,", t)
    t = re.sub(r"\bcrate::dialects::hand::", "crate::op::", t)
    t = re.sub(r"\bsuper::hand::", "crate::op::", t)
    return t


def main():
    ir_common, op_common, ir_names, _ = split_common()
    lib = (SRC / "lib.rs").read_text()
    macros = "".join(re.findall(r"(?ms)^macro_rules! \w+ \{.*?^\}\n", lib))
    ir_parts = [("common.rs (the IR's data)", ir_common)] + [(r, body_of(r)) for r in IR]
    op_parts = [("common.rs (an op's declaration)", op_common)] + [(r, body_of(r)) for r in OP]
    ir = assemble(ir_parts, macros_first="//! The IR's data: ids, names and strings, modules and operations, types and attributes, and\n//! the verification of an IR\n\n" + macros + "\n")
    op = assemble(op_parts, macros_first="//! An op's declaration: `Op`, its spec, traits and interfaces; the context (`MlirOpt`), plugins and\n//! the syntax several dialects share\n\n")
    for f in IR + OP + ["common.rs"]:
        if f == "ir.rs":
            continue
        (SRC / f).unlink()
    for d in ("interfaces", "verifier/spirv", "verifier"):
        p = SRC / d
        if p.exists() and not any(p.iterdir()):
            p.rmdir()
    (SRC / "ir.rs").write_text(ir)
    (SRC / "op.rs").write_text(op)
    # lib.rs: the modules and the re-exports
    lib = re.sub(r"(?ms)^macro_rules! \w+ \{.*?^\}\n\n?", "", lib)
    for m in list(MODS) + ["ir"]:
        lib = re.sub(rf"(?m)^(?:#\[[^\]]*\]\n)?(?:pub\s+)?mod {m};\n", "", lib)
    lib = re.sub(r"(?m)^mod dialects;", "#[macro_use]\nmod ir;\nmod op;\nmod dialects;", lib, count=1)
    for old, new in MODS.items():
        if new:
            lib = re.sub(rf"(?m)^pub use {old}::", f"pub use {new}::", lib)
    (SRC / "lib.rs").write_text(lib)
    # paths crate-wide
    for f in SRC.rglob("*.rs"):
        t = f.read_text()
        u = rewrite_paths(t, ir_names)
        if u != t:
            f.write_text(u)
    finish()


def finish():
    """What the concatenation leaves: the glob of `common`, the ODS types beside the format's
    `Elem`, `hand` no longer a module, one set of uses in each of ir.rs and op.rs"""
    import fix_merged_dialects as fix
    for f in ("parse.rs", "print.rs"):
        p = SRC / f
        p.write_text(p.read_text().replace("use crate::common::*;", "use crate::ir::*;\nuse crate::op::*;"))
    # the crate root re-exports ir's items itself (an op.rs glob of them would be a cycle)
    op = (SRC / "op.rs").read_text().replace("pub use crate::common::*;\n", "")
    # the directives' private `named` (the hand-written ops' `named` keeps the name)
    a = op.index("// ---- directives.rs ----")
    b = op.index("// ----", a + 10)
    op = op[:a] + re.sub(r"\bnamed\b(?=\s*[(<])", "elem_named", op[a:b]) + op[b:]
    a = op.index("// ---- verifier/ods.rs ----")
    b = op.index("// ----", a + 10)
    op = op[:a] + re.sub(r"\bElem\b", "OdsElem", op[a:b]) + op[b:]
    (SRC / "op.rs").write_text(op)
    ir = (SRC / "ir.rs").read_text()
    ir = re.sub(r"pub use ods::\{[^}]*\};\n", "", ir)
    ir = re.sub(r"\bods::", "crate::op::", ir)
    # the ids `ids!` writes are this file's
    ir = re.sub(r"(?m)^use crate::(?:\{[^}]*\}|OpId|ValueId|BlockId|RegionId);\n", lambda m: "" if re.fullmatch(r"use crate::(\{[\s\w,]*\}|\w+);\n", m[0]) and set(re.findall(r"\w+", m[0][len("use crate::"):])) <= {"OpId", "ValueId", "BlockId", "RegionId"} else m[0], ir)
    (SRC / "ir.rs").write_text(ir)
    ir = (SRC / "ir.rs").read_text()
    ir = re.sub(r"\bbuiltin::Builtin\b", "Builtin", ir)
    # builtin's rules called the verifier's `rules` as `super::rules`; a parameter of the name shadows it
    ir = ir.replace("return rules(rules, &e.name)", "return crate::ir::rules(rules, &e.name)")
    (SRC / "ir.rs").write_text(ir)
    fix.fix(SRC / "ir.rs")
    fix.fix(SRC / "op.rs")
    # what common.rs's uses brought ir.rs that its data part does not use
    ir = (SRC / "ir.rs").read_text()
    for u in ("smallvec::SmallVec", "serde::de::DeserializeOwned", "serde::Serialize", "crate::print::Printer", "crate::parse::R", "crate::parse::Fields", "core::any::TypeId"):
        ir = ir.replace(f"use {u};\n", "", 1)
    (SRC / "ir.rs").write_text(ir)
    # ir and op name each other's items
    for f, other in (("ir.rs", "op"), ("op.rs", "ir")):
        p = SRC / f
        t = p.read_text()
        i = t.index("\nuse ")
        p.write_text(t[:i] + f"\n#[allow(unused_imports)]\nuse crate::{other}::*;" + t[i:])
    for f in (SRC / "dialects").rglob("*.rs"):
        t = f.read_text()
        u = t.replace("use crate::dialects::hand;", "use crate::op as hand;")
        if u != t:
            f.write_text(u)
    d = SRC / "dialects/mod.rs"
    d.write_text(re.sub(r"(?m)^(?://[^\n]*\n)?(?:#\[allow\(dead_code\)\]\n)?pub mod hand;\n", "", d.read_text()))
    lib = (SRC / "lib.rs").read_text()
    out = []
    for line in lib.split("\n"):
        if line.startswith("pub use") and line in out:
            continue
        out.append(line)
    lib = "\n".join(out)
    lib = lib.replace("pub use op::*;", "pub use ir::*;\npub use op::*;", 1)
    lib = re.sub(r"pub use ir::\{DialectRules, Invalid, OdsAttr, OdsElem, OdsKind, OdsOrder, OdsPick, OdsSign, OdsTypeOf, Verifier, Verify\};",
                 "pub use ir::{DialectRules, Invalid, Verifier, Verify};\npub use op::{OdsElem, Order as OdsOrder, Pick as OdsPick, Sign as OdsSign, TypeOf as OdsTypeOf, C as OdsAttr, K as OdsKind};", lib)
    (SRC / "lib.rs").write_text(lib)


if __name__ == "__main__":
    import sys as _sys
    if "--check" in _sys.argv:  # P1-3: rerun on <before> in memory, compare with the move commit (replay.py)
        _sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
        from replay import check as _check
        _sys.exit(_check(__file__, _sys.argv))
    main()
