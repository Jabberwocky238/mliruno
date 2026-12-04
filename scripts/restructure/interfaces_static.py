#!/usr/bin/env python3
"""SPEC phase 4: mlirformat's interfaces become static traits read on the SSA.

In each `crates/mlirformat/src/interfaces/<x>.rs`:

    pub trait X<'a, C: Context>: OpInterface<'a> {
        fn f(&self, cx: &C::Ir<'a>, op: OpId, ..) -> T;
        fn g(&self, b: &mut C::Builder<'_, 'a>, ..) -> U;      // makes IR: a pass's
    }
    impl<C: Context> Interface for dyn X<'static, C> { .. }

becomes

    pub trait X<'a>: Op<'a> {
        fn f<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, ..) -> T;
    }

- the op struct `#[mlir::op]` makes implements it (`impl X<'a> for Br<'a>`): its base is
  mlirformat's `Op`, `&self` the op's properties, the rest read on the SSA; no `OpInterface`
  (`as_interface`), no `C: Context`, no `impl Interface for dyn ..` key;
- what an op is (read on the SSA) stays; what takes a builder, patterns, a type converter, a
  conversion target or a data layout is the IR's change, mlirpass's to define (SPEC phase 4,
  "interface"), and goes; an interface left with no method goes whole;
- mod.rs loses `OpInterface`, `Interface`, `Want`, `cast`, `implements`, `Context` (dynamic
  dispatch by `TypeId`), and the modules that went.

The source is read at a commit (`git show <commit>:<path>`), never from a copy of the repository.

    interfaces_static.py <commit>           rewrites
    interfaces_static.py --check <commit>   compares
"""

import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(__file__))
import rsitems  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
DIR = "crates/mlirformat/src/interfaces"
PASS = re.compile(r"C::(Builder|Patterns|ConversionPatterns|ConversionTarget|TypeConverter|DataLayout)\b")


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout


def method_items(body: str):
    """The trait's items: (leading text with docs, the item) pairs, split on `;` / `}` at depth 0"""
    _, its = rsitems.items(body)
    return its


def rewrite_trait(t: str) -> str | None:
    head_end = t.index("{\n", t.index("pub trait ")) + 2
    close = t.rindex("}")
    head, body, tail = t[:head_end], t[head_end:close], t[close:]
    # the base: `OpInterface<'a>` is the op's `Op<'a>`; a base interface `Y<'a, C>` is `Y<'a>`
    head = head.replace("<'a, C: Context>", "<'a>").replace("<'a, C>", "<'a>")
    head = re.sub(r"(?<!\w)OpInterface<'a>", "Op<'a>", head)
    assert "Context" not in head, head
    kept = []
    for it in method_items(body):
        if it.kind == "trailer":
            continue
        text = it.text
        if PASS.search(text):
            continue
        if "C::Ir<'a>" in text:
            text = re.sub(r"fn (\w+)(<[^>]*>)?\(", lambda m: f"fn {m.group(1)}<{(m.group(2)[1:-1] + ', ') if m.group(2) else ''}O: crate::Registry<'a>>(", text, count=1)
            text = re.sub(r"\bcx: &C::Ir<'a>", "ssa: &SSA<'a, O>", text)
        assert "C::" not in text, text
        kept.append(text)
    if not kept:
        return None
    return head + "".join(kept).rstrip("\n").lstrip("\n").join(["", "\n"]) + tail


def rewrite_file(src: str) -> str | None:
    header, its = rsitems.items(src)
    out = [header]
    any_trait = False
    for it in its:
        if it.kind == "impl" and re.match(r"impl<C: Context> Interface for dyn", it.body):
            continue
        if it.kind == "trait":
            new = rewrite_trait(it.text)
            if new is None:
                continue
            any_trait = True
            out.append(new)
            continue
        out.append(it.text)
    if not any_trait:
        return None
    return "".join(out)


def rewrite_mod(src: str, gone: set[str]) -> str:
    header, its = rsitems.items(src)
    out = [header]
    for it in its:
        if it.kind == "mod" and it.name in gone:
            continue
        if it.kind == "use" and any(re.search(rf"\b{g}::", it.body) for g in gone):
            continue
        if it.kind in ("trait", "struct") and it.name in ("OpInterface", "Interface", "Want", "Context"):
            continue
        if it.kind == "impl" and re.match(r"impl<'w, 's, 'a: 's> Want<'w, 's, 'a>", it.body):
            continue
        if it.kind == "fn" and it.name in ("cast", "implements"):
            continue
        out.append(it.text)
    text = "".join(out)
    text = text.replace("use core::any::TypeId;\n", "").replace("use core::ptr::NonNull;\n", "")
    if "use mlircontext::SSA;" not in text:
        text = text.replace("use crate::*;\n", "use crate::*;\nuse mlircontext::SSA;\n", 1)
    return text


def plan(commit: str) -> dict[str, str | None]:
    out: dict[str, str | None] = {}
    gone = set()
    for rel in git("ls-tree", "-r", "--name-only", commit, DIR).split():
        name = os.path.basename(rel)[:-3]
        if name == "mod":
            continue
        new = rewrite_file(git("show", f"{commit}:{rel}"))
        out[rel] = new
        if new is None:
            gone.add(name)
    out[f"{DIR}/mod.rs"] = rewrite_mod(git("show", f"{commit}:{DIR}/mod.rs"), gone)
    return out


def main() -> None:
    args = sys.argv[1:]
    check = args[:1] == ["--check"]
    commit = args[-1]
    bad = 0
    for rel, text in plan(commit).items():
        path = os.path.join(ROOT, rel)
        if check:
            same = (not os.path.exists(path)) if text is None else (os.path.exists(path) and open(path, encoding="utf-8").read() == text)
            bad += not same
            if not same:
                print(f"FAIL {rel}")
        elif text is None:
            if os.path.exists(path):
                os.remove(path)
        else:
            with open(path, "w", encoding="utf-8") as f:
                f.write(text)
    if check:
        print("ok" if not bad else f"{bad} FAIL")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
