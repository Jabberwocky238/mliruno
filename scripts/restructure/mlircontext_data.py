#!/usr/bin/env python3
"""SPEC phase 4, step 1: copy the IR's data and an op's declared traits from mlirformat into mlircontext.

mlircontext (`crates/mlircontext`) does not depend on mlirformat, so what both need comes over by
copy; mlirformat drops its own copy in step 2, when it moves onto mlircontext.

    crates/mlirformat/src/ir.rs  ->  crates/mlircontext/src/data.rs
        the `ast!` / `keywords!` / `ids!` macros (they write derives only), `Signedness`, `ShapedKind`,
        `FloatKind`, `NamedAttr`, `FunctionType`, `Dim`, `Shaped`, `Extended`, `Type`, `Attribute`
        (not `Item`, `Operation`, `BlockArg`: text's own forms), the ids, `Id`, `Str`
    crates/mlirformat/src/op.rs  ->  crates/mlircontext/src/traits.rs
        `EffectKind`, `EffectOn`, `Effect`, `Effects`, `TraitSet`, `OpRef`, `Traits`, `OpTraits`

The source is read at a commit (`git show <commit>:<path>`), never from a copy of the repository.

    mlircontext_data.py <commit>           writes the two files
    mlircontext_data.py --check <commit>   regenerates them in memory and compares them byte for byte
"""

import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(__file__))
import rsitems  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
OUT = os.path.join(ROOT, "crates", "mlircontext", "src")


def show(commit: str, path: str) -> str:
    return subprocess.run(["git", "show", f"{commit}:{path}"], cwd=ROOT, check=True, capture_output=True, text=True).stdout


def pick(its, kind: str, name: str = "", starts: str = "") -> rsitems.Item:
    found = [i for i in its if i.kind == kind and i.name == name and i.body.startswith(starts)]
    assert len(found) == 1, (kind, name, starts, len(found))
    return found[0]


def cut(text: str, start: str, end: str) -> str:
    """`text` without the span from `start` up to (not including) `end`"""
    a = text.index(start)
    b = text.index(end, a)
    return text[:a] + text[b:]


def data_rs(ir: str) -> str:
    _, its = rsitems.items(ir)
    out = [
        "//! The IR's data: ids, strings, types and attributes (copied from mlirformat's `ir.rs` by\n",
        "//! `scripts/restructure/mlircontext_data.py`; mlirformat takes them from here in step 2)\n",
        "\n",
        "use alloc::borrow::Cow;\n",
        "use alloc::boxed::Box;\n",
        "use alloc::string::String;\n",
        "use alloc::vec::Vec;\n",
        "use core::fmt;\n",
        "use core::hash;\n",
        "use core::marker::PhantomData;\n",
        "use core::ops;\n",
        "use core::ptr::NonNull;\n",
    ]
    out.append(pick(its, "macro_rules", "ast").text)
    out.append(pick(its, "macro_rules", "keywords").text)
    out.append(pick(its, "macro", "keywords", "keywords! {\n    pub enum Signedness").text)
    ast = pick(its, "macro", "ast").text
    # text's own forms stay in mlirformat
    ast = cut(ast, "    pub enum Item<'a> {", "    pub struct NamedAttr<'a> {")
    out.append(ast)
    out.append(pick(its, "impl", starts="impl Default for Type<'_>").text)
    out.append(pick(its, "impl", starts="impl Default for Attribute<'_>").text)
    out.append(pick(its, "impl", starts="impl Type<'_> {").text)
    ids = pick(its, "macro_rules", "ids").text
    # mlirformat's `IntoStatic` / `Reborrow` are the printer's, not the IR's
    ids = cut(ids, "\n        impl crate::IntoStatic for $id {", "\n    )*};")
    out.append(ids)
    out.append(pick(its, "macro", "ids").text)
    first = next(k for k, i in enumerate(its) if i.kind == "const" and i.name == "OWNED")
    last = next(k for k, i in enumerate(its) if i.kind == "impl" and i.body.startswith("impl<'de> serde::Deserialize<'de> for Str<'_>"))
    out.extend(i.text for i in its[first : last + 1])
    out.append(pick(its, "trait", "Id").text)
    return "".join(out).rstrip("\n") + "\n"


OP_TRAITS_DOC = """
/// The traits of an op struct, as its declaration writes them (`#[mlir::op(.., traits(..))]`)
pub trait OpTraits {"""


def traits_rs(op: str) -> str:
    _, its = rsitems.items(op)
    out = [
        "//! The traits and memory effects an op declares (copied from mlirformat's `op.rs` by\n",
        "//! `scripts/restructure/mlircontext_data.py`)\n",
    ]
    for kind, name in [("enum", "EffectKind"), ("enum", "EffectOn"), ("struct", "Effect"), ("enum", "Effects"), ("macro_rules", "trait_set"), ("macro", "trait_set"), ("type", "OpRef"), ("struct", "Traits")]:
        out.append(pick(its, kind, name).text)
    out.append(pick(its, "impl", starts="impl Traits {").text)
    t = pick(its, "trait", "OpTraits").text
    # its doc tests are mlirformat's (`#[mlir::op]`): the doc comes without them
    t = t[: t.index("\n/// The traits of an op struct")] + OP_TRAITS_DOC + t[t.index("pub trait OpTraits {") + len("pub trait OpTraits {") :]
    out.append(t)
    return "".join(out).rstrip("\n") + "\n"


def main() -> None:
    args = sys.argv[1:]
    check = args[:1] == ["--check"]
    commit = args[-1]
    files = {
        "data.rs": data_rs(show(commit, "crates/mlirformat/src/ir.rs")),
        "traits.rs": traits_rs(show(commit, "crates/mlirformat/src/op.rs")),
    }
    bad = 0
    for name, text in files.items():
        path = os.path.join(OUT, name)
        if check:
            with open(path, encoding="utf-8") as f:
                same = f.read() == text
            print(f"{'ok' if same else 'FAIL'} {name}")
            bad += not same
        else:
            os.makedirs(OUT, exist_ok=True)
            with open(path, "w", encoding="utf-8") as f:
                f.write(text)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
