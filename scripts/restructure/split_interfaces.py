#!/usr/bin/env python3
"""Moves the op interfaces out of crates/mlirformat/src/op.rs into src/interfaces/ (SPEC phase 1, ④):

- `interfaces/mod.rs`: the base trait `OpInterface` and its `as_interface`, the interface key
  `Interface`, the `Want` an op offers itself to, `cast`, `Context`, and the types the
  interfaces share (the old `interfaces/types.rs` section); no interface;
- one file per interface: its trait and its `impl Interface for dyn X`, named the interface in
  snake case (`BranchOpInterface` -> `branch_op_interface.rs`).

The old registry (`Implementations`, `Cast`, `implement!`) and the blanket
`impl<T: Op> OpInterface for T` are dropped.

It also gives `Op` the `interfaces()` that reaches `as_interface` from `dyn Op`, drops the imports
only the registry used, and declares the module in lib.rs.

Usage: split_interfaces.py               (from anywhere; paths are taken from this file's place)
       split_interfaces.py --check <before>   (P1-3: rerun on commit <before> in memory, compare
                                               with the move commit; scripts/restructure/replay.py)
"""
import os
import re
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(__file__), "..", ".."))
SRC = os.path.join(ROOT, "crates", "mlirformat", "src")
OP = os.path.join(SRC, "op.rs")
OUT = os.path.join(SRC, "interfaces")

BEGIN = "// ---- interfaces/mod.rs ----\n"
END = "// ---- verifier/ods.rs ----\n"
SECTION = re.compile(r"^// ---- interfaces/(\w+)\.rs ----\n", re.M)

HEADER = """#[allow(unused_imports)]
use crate::ir::*;
#[allow(unused_imports)]
use crate::*;
#[allow(unused_imports)]
use alloc::{boxed::Box, collections::BTreeMap, string::String, sync::Arc, vec, vec::Vec};
use core::any::TypeId;
use core::marker::PhantomData;
use core::ptr::NonNull;
"""

BASE = """
/// The base of every op interface: each interface trait has it as its supertrait
/// (`trait BranchOpInterface<'a, C: Context>: OpInterface<'a>`), and every op struct implements
/// it (`#[mlir::op]` writes the impl, `interfaces(..)` names what it offers; with
/// `interfaces(hand)` the op file writes it).
///
/// An op is seen as an interface through [`as_interface`](Self::as_interface) alone, chosen by
/// the interface's type: no name, no table, no registry. An op that does not override it is no
/// interface at all, so a new interface (one of a downstream crate or a plugin too) is `None`
/// for every op that does not offer it.
///
/// An op that names an interface in `interfaces(..)` and does not implement it does not compile:
///
/// ```compile_fail
/// use mlirformat::{mlir, OpInterface, Interface};
///
/// trait Named<'a>: OpInterface<'a> {
///     fn label(&self) -> &'static str;
/// }
///
/// impl Interface for dyn Named<'static> {
///     type Dyn<'a> = dyn Named<'a> + 'a;
/// }
///
/// #[mlir::op("demo.nop", format = "attr-dict", interfaces(Named))]
/// pub struct Nop<'a> {}
/// ```
///
/// and with the `impl` it does:
///
/// ```
/// use mlirformat::{mlir, OpInterface, Interface};
///
/// trait Named<'a>: OpInterface<'a> {
///     fn label(&self) -> &'static str;
/// }
///
/// impl Interface for dyn Named<'static> {
///     type Dyn<'a> = dyn Named<'a> + 'a;
/// }
///
/// #[mlir::op("demo.nop", format = "attr-dict", interfaces(Named))]
/// pub struct Nop<'a> {}
///
/// impl<'a> Named<'a> for Nop<'a> {
///     fn label(&self) -> &'static str {
///         "nop"
///     }
/// }
/// ```
pub trait OpInterface<'a>: Op<'a> {
    /// Offers the op to `want` as each interface its struct implements
    /// (`want.offer::<dyn BranchOpInterface<'static, C>>(|| self as &dyn BranchOpInterface<'a, C>)`);
    /// by default as none. Use [`cast`].
    #[inline]
    fn as_interface<'s>(&'s self, want: &mut Want<'_, 's, 'a>) {
        let _ = want;
    }
}

/// An interface, as the key [`OpInterface::as_interface`] chooses by: implemented for its trait
/// object of `'static` (`dyn I<'static, C>`), with `Dyn<'a>` the trait object of any lifetime
pub trait Interface: 'static {
    type Dyn<'a>: ?Sized + 'a;
}

/// What [`cast`] asks an op for: one interface, by its key, and where the op puts itself seen
/// as it
pub struct Want<'w, 's, 'a: 's> {
    key: TypeId,
    /// An `Option<&'s I::Dyn<'a>>` of the `I` whose `TypeId` is `key`, borrowed for `'w`
    slot: NonNull<()>,
    _slot: PhantomData<&'w mut Option<&'s &'a ()>>,
}

impl<'w, 's, 'a: 's> Want<'w, 's, 'a> {
    /// Asks for the interface `I`, to be put in `slot`
    #[inline]
    pub fn new<I: Interface + ?Sized>(slot: &'w mut Option<&'s I::Dyn<'a>>) -> Self {
        Self { key: TypeId::of::<I>(), slot: NonNull::from(slot).cast(), _slot: PhantomData }
    }

    /// The key of the interface asked for
    #[inline]
    pub fn key(&self) -> TypeId {
        self.key
    }

    /// Whether the interface asked for is `I`
    #[inline]
    pub fn wants<I: Interface + ?Sized>(&self) -> bool {
        self.key == TypeId::of::<I>()
    }

    /// Gives the op as `I`, made by `get`, if `I` is the interface asked for
    #[inline]
    pub fn offer<I: Interface + ?Sized>(&mut self, get: impl FnOnce() -> &'s I::Dyn<'a>) -> &mut Self {
        if self.wants::<I>() {
            // SAFETY: `slot` is an `Option<&'s J::Dyn<'a>>` of the `J` whose `TypeId` is `key`
            // (`new`), and that is `I`'s: `I` is `J`, so `I::Dyn<'a>` is `J::Dyn<'a>`. `Want`
            // is invariant in `'s` and `'a` and holds the slot borrowed mutably for `'w`.
            unsafe { *self.slot.cast::<Option<&'s I::Dyn<'a>>>().as_ptr() = Some(get()) };
        }
        self
    }
}

/// `op` as the interface `I`, if its struct offers it ([`OpInterface::as_interface`]):
/// `cast::<dyn BranchOpInterface<'static, C>>(op)`
#[inline]
pub fn cast<'s, 'a: 's, I: Interface + ?Sized>(op: &'s (dyn Op<'a> + 'a)) -> Option<&'s I::Dyn<'a>> {
    let mut got = None;
    op.interfaces().as_interface(&mut Want::new::<I>(&mut got));
    got
}

/// Whether `op`'s struct offers the interface `I`
#[inline]
pub fn implements<'a, I: Interface + ?Sized>(op: &(dyn Op<'a> + 'a)) -> bool {
    cast::<I>(op).is_some()
}
"""

DROP = [
    # the blanket impl and the old base
    re.compile(r"/// What every op interface is: an op struct's\npub trait OpInterface<'a>: Op<'a> \{\}\n\nimpl<'a, T: Op<'a>> OpInterface<'a> for T \{\}\n\n"),
    # the old key, the registry, `implement!`
    re.compile(r"/// An interface trait, as a key of \[`Implementations`\].*?\n\}\n\n", re.S),
    re.compile(r"/// How an op struct, seen as `dyn Op`, is seen as the interface `I`\npub type Cast<I>[^\n]*\n\n"),
    re.compile(r"/// The interfaces each op struct implements:.*?\nimpl Implementations \{.*?\n\}\n\n", re.S),
    re.compile(r"/// Records in `\$reg`.*?macro_rules! implement \{.*?\n\}\n\n", re.S),
]


def snake(name):
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", name).lower()


def items(text):
    """Top-level items of `text`, each with the comments and attributes before it"""
    out, cur, depth = [], [], 0
    for line in text.splitlines(keepends=True):
        if depth == 0 and not cur and not line.strip():
            continue
        cur.append(line)
        code = re.sub(r'"(?:\\.|[^"\\])*"|//.*', "", line)
        depth += code.count("{") - code.count("}")
        stripped = line.strip()
        if depth == 0 and stripped and not stripped.startswith(("//", "#[")) and (stripped.endswith(("}", ";"))):
            out.append("".join(cur))
            cur = []
    if "".join(cur).strip():
        raise SystemExit(f"split_interfaces: an unfinished item: {''.join(cur)[:200]!r}")
    return out


def owner(item):
    m = re.search(r"^pub trait (\w+)", item, re.M) or re.search(r"^impl<[^>]*> Interface for dyn (\w+)<", item, re.M)
    if not m:
        raise SystemExit(f"split_interfaces: an item of no interface: {item[:200]!r}")
    return m.group(1)


def plan(src):
    a, b = src.index(BEGIN), src.index(END)
    region, rest = src[a:b], src[:a] + src[b:]
    parts = SECTION.split(region)[1:]
    sections = dict(zip(parts[0::2], parts[1::2]))
    base = sections.pop("mod")
    for r in DROP:
        base, n = r.subn("", base, count=1)
        if n != 1:
            raise SystemExit(f"split_interfaces: not found in interfaces/mod.rs: {r.pattern[:60]!r}")
    shared = base.strip() + "\n\n" + sections.pop("types").strip() + "\n"
    files, order = {}, []
    for text in sections.values():
        for it in items(text):
            name = owner(it)
            if name not in files:
                files[name] = []
                order.append(name)
            files[name].append(it.strip("\n") + "\n")
    out = {}
    mods = "".join(f"mod {snake(n)};\n" for n in sorted(order, key=snake))
    uses = "".join(f"pub use {snake(n)}::{n};\n" for n in sorted(order, key=snake))
    out["mod.rs"] = "//! Op interfaces: the base [`OpInterface`], and one interface a file\n\n" + HEADER + "\n" + mods + "\n" + uses + BASE + "\n" + shared
    for n in order:
        out[snake(n) + ".rs"] = f"//! `{n}`\n\nuse super::*;\n\n" + "\n".join(files[n])
    return rest, out


OP_EDITS = [
    # `dyn Op` reaches `as_interface` through the op's `OpInterface`
    ("    fn type_key(&self) -> TypeId;\n", "    fn type_key(&self) -> TypeId;\n\n    /// The op as its [`OpInterface`](crate::OpInterface), to see it as an interface\n    /// ([`cast`](crate::cast)); `#[mlir::op]` writes it\n    fn interfaces(&self) -> &dyn crate::OpInterface<'a>;\n"),
    # what only the registry used
    ("use core::any::Any;\n", ""),
    ("use crate::ApInt;\n", ""),
    ("use crate::OpId;\n", ""),
    ("use crate::AffineMap;\n", ""),
]
LIB = os.path.join(SRC, "lib.rs")
LIB_EDITS = [("pub use op::*;\n", "pub use op::*;\npub use interfaces::*;\n"), ("mod op;\n", "mod op;\nmod interfaces;\n")]


def edited(text, edits, what):
    for old, new in edits:
        if text.count(old) != 1:
            raise SystemExit(f"split_interfaces: {what}: {old.strip()!r} is not there once")
        text = text.replace(old, new, 1)
    return text


def main():
    if "--check" in sys.argv[1:]:
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        import replay
        sys.exit(replay.check(__file__, sys.argv))
    src = open(OP).read()
    if BEGIN not in src:
        # already split: --check compares nothing, a rerun does nothing
        print("split_interfaces: op.rs has no interfaces section (already split)")
        return
    rest, out = plan(src)
    rest = edited(rest, OP_EDITS, "op.rs")
    lib = edited(open(LIB).read(), LIB_EDITS, "lib.rs")
    os.makedirs(OUT, exist_ok=True)
    for f, text in out.items():
        with open(os.path.join(OUT, f), "w") as h:
            h.write(text)
    with open(OP, "w") as h:
        h.write(rest)
    with open(LIB, "w") as h:
        h.write(lib)
    print(f"split_interfaces: wrote {len(out)} files")


if __name__ == "__main__":
    main()
