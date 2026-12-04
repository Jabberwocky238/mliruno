#!/usr/bin/env python3
"""SPEC phase 4, step 2a: the IR's values move from mlirformat into mlircontext.

mlircontext (0.1.1) takes, as they are:

    crates/mlirformat/src/values/{affine,constant,layout,loc,num,types}.rs -> crates/mlircontext/src/values/
        (quant.rs stays: it reads its types with mlirformat's Parser)
    from ir.rs     `Error` and its impls; `Extended::inner`, `Extended::mnemonic`
    from parse.rs  `Attribute::int`, `Attribute::text`, `Type::i1_like`
    from print.rs  `Sep`, the `Display` of the values (`NamedAttr`, `Signature`, `FunctionType`, `Dim`,
                   `Shaped`, `Extended`, `Type`, `Attribute`, `Untyped`), `IntoStatic` and `Reborrow`
                   with their impls for the values, `owned`, the attribute builders, `untyped`,
                   `NamedAttr::of`
        -> crates/mlircontext/src/values/{error,text,owned}.rs and the end of values/types.rs

and mlirformat drops them, with the data step 1 copied (`mlircontext_data.py`): the keywords, the
values' `ast!` entries (not `Item`, `Operation`, `BlockArg`), the ids, `Id`, `Str`. What reads text
stays in mlirformat as a trait of its own over mlircontext's type: `ParseExtended` (`smt_domain`,
`shaped_elem`), `ParseAttr` (`type_of`).

The source is read at a commit (`git show <commit>:<path>`), never from a copy of the repository.

    mlircontext_values.py <commit>           writes both sides
    mlircontext_values.py --check <commit>   regenerates them in memory, compares byte for byte
"""

import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(__file__))
import rsitems  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
FMT = "crates/mlirformat/src"
CTX = "crates/mlircontext/src"
MOVED_VALUES = ["affine", "constant", "layout", "loc", "num", "types"]


def show(commit: str, path: str) -> str:
    return subprocess.run(["git", "show", f"{commit}:{path}"], cwd=ROOT, check=True, capture_output=True, text=True).stdout


class File:
    """A file's top-level items, to take some out by kind, name or start"""

    def __init__(self, src: str):
        self.header, self.items = rsitems.items(src)

    def find(self, kind: str, name: str = "", starts: str = "") -> int:
        found = [k for k, i in enumerate(self.items) if i.kind == kind and i.name == name and i.body.startswith(starts)]
        assert len(found) == 1, (kind, name, starts, len(found))
        return found[0]

    def take(self, kind: str, name: str = "", starts: str = "") -> str:
        k = self.find(kind, name, starts)
        text = self.items[k].text
        self.items[k] = rsitems.Item("", "gone", "", "")
        return text

    def replace(self, kind: str, name: str, starts: str, text: str) -> None:
        k = self.find(kind, name, starts)
        self.items[k] = rsitems.Item(text, "kept", "", text)

    def text(self) -> str:
        return self.header + "".join(i.text for i in self.items)


def methods(impl: str) -> tuple[str, list[rsitems.Item], str]:
    """An impl's text before its body's first item, its items, and its closing"""
    open_ = impl.index("{\n") + 2
    close = impl.rindex("}")
    _, its = rsitems.items(impl[open_:close])
    return impl[:open_], its, impl[close:]


def split_impl(impl: str, names: list[str]) -> tuple[str, str]:
    """`impl` as two: the methods `names`, and the others (`""` where there are none)"""
    head, its, tail = methods(impl)
    picked = [i for i in its if i.kind == "fn" and i.name in names]
    rest = [i for i in its if not (i.kind == "fn" and i.name in names)]
    assert len(picked) == len(names), (names, [i.name for i in its])
    lead = impl[: len(impl) - len(impl.lstrip())]
    one = lambda xs: (head + "".join(i.text for i in xs).rstrip("\n").lstrip("\n") + "\n" + tail) if xs else ""
    return one(picked), one(rest)


def as_trait(impl: str, trait: str, ty: str, doc: str) -> str:
    """The methods of `impl` as trait `trait` (each `pub fn` a method of it) and its impl for `ty`"""
    _, its, _ = methods(impl)
    sigs, bodies = [], []
    for i in its:
        assert i.kind == "fn", i.kind
        text = i.text.replace("    pub fn ", "    fn ", 1)
        bodies.append(text)
        sig = text[: text.index(" {\n", text.index("fn "))]
        sigs.append(sig.rstrip() + ";\n")
    gen = "<'a>" if "'a" in "".join(sigs) else ""
    return f"{doc}pub trait {trait}{gen} {{\n" + "\n".join(sigs) + "}\n\n" + f"impl{gen} {trait}{gen} for {ty} {{\n" + "".join(bodies).rstrip("\n") + "\n}\n"


def split_entries(invocation: str, keep: list[str]) -> tuple[str, str]:
    """A `static_fields! { .. }` (or `reborrow_fields!`) invocation as two: the entries naming
    `keep`, and the others"""
    open_ = invocation.index("{\n") + 2
    close = invocation.rindex("}")
    head, body, tail = invocation[:open_], invocation[open_:close], invocation[close:]
    entries, at, depth, start = [], 0, 0, 0
    lines = body.splitlines(keepends=True)
    lead = []
    while lines and (lines[0].strip() == "@enum"):
        lead.append(lines.pop(0))
    chunk = []
    for line in lines:
        chunk.append(line)
        depth += line.count("{") - line.count("}")
        if depth == 0:
            entries.append("".join(chunk))
            chunk = []
    assert not chunk, chunk
    name = lambda e: e.strip().split()[0]
    kept = [e for e in entries if name(e) in keep]
    moved = [e for e in entries if name(e) not in keep]
    make = lambda es: head + "".join(lead) + "".join(es) + tail if es else ""
    return make(moved), make(kept)


def run(commit: str) -> dict[str, str | None]:
    out: dict[str, str | None] = {}
    ir = File(show(commit, f"{FMT}/ir.rs"))
    parse = File(show(commit, f"{FMT}/parse.rs"))
    print_ = File(show(commit, f"{FMT}/print.rs"))

    # ---- mlirformat's ir.rs: the data step 1 copied goes, and what this step moves ----
    ir.take("macro", "keywords", "keywords! {\n    pub enum Signedness")
    k = ir.find("macro", "ast")
    ast = ir.items[k].text
    a, b = ast.index("    pub struct NamedAttr<'a> {"), ast.rindex("}")
    ir.items[k] = rsitems.Item(ast[:a].rstrip("\n") + "\n" + ast[b:], "kept", "", "")
    ir.take("impl", starts="impl Default for Type<'_>")
    ir.take("impl", starts="impl Default for Attribute<'_>")
    ir.take("impl", starts="impl Type<'_> {")
    ir.take("macro_rules", "ids")
    ir.take("macro", "ids")
    first = ir.find("const", "OWNED")
    last = ir.find("impl", starts="impl<'de> serde::Deserialize<'de> for Str<'_>")
    for j in range(first, last + 1):
        ir.items[j] = rsitems.Item("", "gone", "", "")
    ir.take("trait", "Id")
    error = [ir.take("struct", "Error")]
    for s in ["impl From<&str> for Error", "impl From<String> for Error", "impl serde::ser::Error for Error", "impl serde::de::Error for Error"]:
        error.append(ir.take("impl", starts=s))
    ext = ir.take("impl", starts="impl Extended<'_> {\n    #[inline]\n    pub fn inner")
    inner, reads = split_impl(ext, ["inner"])
    mnemonic = ir.take("impl", starts="impl Extended<'_> {\n    /// The name without")

    # ---- parse.rs ----
    attr = parse.take("impl", starts="impl Attribute<'_> {\n    pub fn int(")
    attr_pure, type_of = split_impl(attr, ["int", "text"])
    i1 = parse.take("impl", starts="impl<'a> Type<'a> {\n    pub fn i1_like")
    k = parse.find("impl", starts="impl Content {\n    #[inline]\n    pub fn to<")
    parse.items[k] = rsitems.Item(
        as_trait(reads, "ParseExtended", "Extended<'_>", "/// What reads the body of a dialect type or attribute with the parser\n")
        + "\n"
        + as_trait(type_of, "ParseAttr", "Attribute<'_>", "/// What reads an attribute's type out of its text with the parser\n")
        + "\n"
        + parse.items[k].text,
        "kept",
        "",
        "",
    )

    # ---- print.rs ----
    text = [print_.take("struct", "Sep"), print_.take("impl", starts="impl<T: Display> Display for Sep<'_, T>")]
    for kind, name, starts in [
        ("impl", "", "impl Display for NamedAttr<'_>"),
        ("struct", "Signature", ""),
        ("impl", "", "impl Display for Signature<'_, '_>"),
        ("impl", "", "impl Display for FunctionType<'_>"),
        ("impl", "", "impl Display for Dim"),
        ("impl", "", "impl Display for Shaped<'_>"),
        ("fn", "strided_body", ""),
        ("impl", "", "impl Display for Extended<'_>"),
        ("impl", "", "impl Display for Type<'_>"),
        ("struct", "TySuffix", ""),
        ("impl", "", "impl Display for TySuffix<'_, '_>"),
        ("impl", "", "impl Display for Attribute<'_>"),
        ("struct", "Untyped", ""),
        ("impl", "", "impl Display for Untyped<'_, '_>"),
    ]:
        text.append(print_.take(kind, name, starts))
    owned = [print_.take("fn", "own")]
    owned.append(print_.take("trait", "IntoStatic"))
    for s in ["impl IntoStatic for Str<'_>", "impl<T: IntoStatic> IntoStatic for Option<T>", "impl<T: IntoStatic> IntoStatic for Vec<T>", "impl<T: IntoStatic> IntoStatic for Box<[T]>", "impl<T: IntoStatic> IntoStatic for Box<T>"]:
        owned.append(print_.take("impl", starts=s))
    owned.append(print_.take("macro_rules", "static_as_is"))
    owned.append(print_.take("macro", "static_as_is"))
    sf = print_.find("macro_rules", "static_fields")
    owned.append(print_.items[sf].text)
    for starts in ["static_fields! {\n    Operation", "static_fields! {\n    @enum"]:
        moved, kept = split_entries(print_.items[print_.find("macro", "static_fields", starts)].text, ["Operation", "BlockArg", "Item"])
        owned.append(moved)
        print_.replace("macro", "static_fields", starts, kept)
    owned.append(print_.take("trait", "Reborrow"))
    for s in ["impl Reborrow for Str<'_>", "impl<T: Reborrow> Reborrow for Option<T>", "impl<T: Reborrow> Reborrow for Vec<T>", "impl<T: Reborrow> Reborrow for Box<[T]>", "impl<T: Reborrow> Reborrow for Box<T>"]:
        owned.append(print_.take("impl", starts=s))
    owned.append(print_.take("macro_rules", "reborrow_as_is"))
    owned.append(print_.take("macro", "reborrow_as_is"))
    rf = print_.find("macro_rules", "reborrow_fields")
    owned.append(print_.items[rf].text)
    for starts in ["reborrow_fields! {\n    Operation", "reborrow_fields! {\n    @enum"]:
        moved, kept = split_entries(print_.items[print_.find("macro", "reborrow_fields", starts)].text, ["Operation", "BlockArg", "Item"])
        owned.append(moved)
        if kept:
            print_.replace("macro", "reborrow_fields", starts, kept)
        else:
            print_.take("macro", "reborrow_fields", starts)
    if not any("reborrow_fields!" in i.text for i in print_.items if i.kind not in ("macro_rules", "gone")):
        print_.take("macro_rules", "reborrow_fields")
    owned.append(print_.take("impl", starts="impl Extended<'_> {\n    #[inline]\n    pub fn owned"))
    owned.append(print_.take("impl", starts="impl Type<'_> {\n    pub fn owned"))
    owned.append(print_.take("impl", starts="impl Attribute<'_> {\n    pub fn owned"))
    owned.append(print_.take("impl", starts="impl<'a> Attribute<'a> {\n    pub fn untyped"))
    owned.append(print_.take("impl", starts="impl<'a> NamedAttr<'a> {\n    #[inline]\n    pub fn of("))

    out[f"{FMT}/ir.rs"] = ir.text()
    out[f"{FMT}/parse.rs"] = parse.text()
    out[f"{FMT}/print.rs"] = print_.text()

    # ---- values ----
    for v in MOVED_VALUES:
        src = show(commit, f"{FMT}/values/{v}.rs")
        if v == "types":
            # what comes with the methods from ir.rs and parse.rs
            src = "use alloc::boxed::Box;\nuse alloc::string::String;\nuse crate::Error;\n" + src
            src = src.rstrip("\n") + "\n\n" + "\n".join(x.strip("\n") + "\n" for x in [inner, mnemonic, attr_pure, i1])
        out[f"{CTX}/values/{v}.rs"] = src
        out[f"{FMT}/values/{v}.rs"] = None
    mod = show(commit, f"{FMT}/values/mod.rs")
    out[f"{FMT}/values/mod.rs"] = "mod quant;\n\npub use quant::UniformQuantized;\n"
    ctx_mod = "".join(l for l in mod.splitlines(keepends=True) if "quant" not in l)
    ctx_mod = ctx_mod.replace("mod constant;\n", "mod constant;\nmod error;\n").replace("mod num;\n", "mod num;\nmod owned;\n").replace("mod types;\n", "mod text;\nmod types;\n")
    ctx_mod += "pub use error::Error;\npub use owned::{IntoStatic, Reborrow};\npub use text::{Sep, Signature, Untyped};\n"
    out[f"{CTX}/values/mod.rs"] = ctx_mod
    head = "//! {}, moved from mlirformat by `scripts/restructure/mlircontext_values.py`\n\n"
    out[f"{CTX}/values/error.rs"] = head.format("An error of the IR's values") + "use alloc::format;\nuse alloc::string::String;\nuse core::fmt;\n\n" + "\n".join(x.strip("\n") + "\n" for x in error)
    out[f"{CTX}/values/text.rs"] = (
        head.format("The IR's values as text (`Display`)")
        + "use alloc::format;\nuse alloc::string::{String, ToString};\nuse alloc::vec::Vec;\nuse core::fmt::{self, Display, Formatter, Write};\n\n"
        + "use crate::{Attribute, Dim, Extended, FunctionType, NamedAttr, Shaped, ShapedKind, Signedness, Type};\n\n"
        + "\n".join(x.strip("\n") + "\n" for x in text)
    )
    out[f"{CTX}/values/owned.rs"] = (
        head.format("The IR's values as `'static`, and borrowed again")
        + "use alloc::boxed::Box;\nuse alloc::format;\nuse alloc::string::{String, ToString};\nuse alloc::vec::Vec;\nuse core::fmt::Display;\n\n"
        + "use crate::{Attribute, Dim, Extended, FloatKind, FunctionType, NamedAttr, Shaped, ShapedKind, Signedness, Str, Type};\n\n"
        + "\n".join(x.strip("\n") + "\n" for x in owned if x)
    )
    return out


def main() -> None:
    args = sys.argv[1:]
    check = args[:1] == ["--check"]
    commit = args[-1]
    bad = 0
    for rel, text in run(commit).items():
        path = os.path.join(ROOT, rel)
        if check:
            if text is None:
                same = not os.path.exists(path)
            else:
                same = os.path.exists(path) and open(path, encoding="utf-8").read() == text
            print(f"{'ok' if same else 'FAIL'} {rel}")
            bad += not same
        elif text is None:
            if os.path.exists(path):
                os.remove(path)
        else:
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8") as f:
                f.write(text)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
