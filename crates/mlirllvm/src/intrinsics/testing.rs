//! What the intrinsics' unit tests share: targets, lowering a module's text, and the reference
//! (`tests/fixtures/intrinsics.txt`, `scripts/intrinsics.py ref`).

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::{Intrinsic, Intrinsics};
use crate::codegen::{Legal, Pairs, VaList};
use crate::ir;

/// x86-64 SysV: no FMA, no hardware math kept, `va_list` a struct.
pub fn x86_64() -> Legal {
    Legal { ptr_bits: 64, reg_bits: 64, soft_float: false, va_list: VaList::Struct { size: 24 }, pairs: Pairs::None, promote: true, pack_v2f32: true, fma: false, hw_math: false, vectors: false, strict_align: false }
}

/// Apple arm64: FMA and hardware math kept, `va_list` a pointer.
pub fn arm64() -> Legal {
    Legal { ptr_bits: 64, reg_bits: 64, soft_float: false, va_list: VaList::Pointer { slot: 8, max_align: 8 }, pairs: Pairs::None, promote: false, pack_v2f32: false, fma: true, hw_math: true, vectors: false, strict_align: false }
}

/// Apple arm64 with its NEON vectors kept whole (`-O1` and up).
pub fn arm64_neon() -> Legal {
    Legal { vectors: true, ..arm64() }
}

/// RV32I: 32-bit registers, soft float.
pub fn riscv32() -> Legal {
    Legal { ptr_bits: 32, reg_bits: 32, soft_float: true, va_list: VaList::Pointer { slot: 4, max_align: 8 }, pairs: Pairs::Variadic, promote: true, pack_v2f32: false, fma: false, hw_math: false, vectors: false, strict_align: false }
}

/// `src` read and checked, its intrinsic calls lowered for `legal`: the functions with bodies,
/// written.
pub fn lower(src: &str, legal: &Legal) -> String {
    let r = Intrinsics::builtin();
    let mut m = ir::parse(src).unwrap_or_else(|e| panic!("{e}\n{src}"));
    r.check(&mut m).unwrap_or_else(|e| panic!("{e}\n{src}"));
    r.lower(&mut m, legal).unwrap_or_else(|e| panic!("{e}\n{src}"));
    let text: Vec<String> = m.functions.iter().filter(|f| !f.is_declaration()).map(ToString::to_string).collect();
    let out = text.join("\n");
    // what is written reads back
    ir::parse(&out).unwrap_or_else(|e| panic!("{e}\n{out}"));
    out
}

/// The error lowering `src` for `legal` gives.
pub fn lower_err(src: &str, legal: &Legal) -> String {
    let r = Intrinsics::builtin();
    let mut m = ir::parse(src).unwrap_or_else(|e| panic!("{e}\n{src}"));
    r.check(&mut m).unwrap_or_else(|e| panic!("{e}\n{src}"));
    match r.lower(&mut m, legal) {
        Ok(()) => panic!("lowered:\n{m}"),
        Err(e) => e.0,
    }
}

/// The error reading `src` gives.
pub fn check_err(src: &str) -> String {
    let mut m = ir::parse(src).unwrap_or_else(|e| panic!("{e}\n{src}"));
    match Intrinsics::builtin().check(&mut m) {
        Ok(()) => panic!("accepted:\n{m}"),
        Err(e) => e.0,
    }
}

/// `src` read and checked, written.
pub fn checked(src: &str) -> String {
    let mut m = ir::parse(src).unwrap_or_else(|e| panic!("{e}\n{src}"));
    Intrinsics::builtin().check(&mut m).unwrap_or_else(|e| panic!("{e}\n{src}"));
    m.to_string()
}

/// The reference's entry of `name`: its `ret`, `params`, `props` and `target` lines.
fn reference(name: &str) -> Option<[String; 4]> {
    let text = include_str!("../../tests/fixtures/intrinsics.txt");
    let mut lines = text.lines();
    while let Some(l) = lines.next() {
        if l == name {
            let mut field = |key: &str| {
                let l = lines.next().unwrap_or("");
                String::from(l.trim_start().strip_prefix(key).unwrap_or_else(|| panic!("{name}: expected `{key}` in the reference, found {l:?}")).trim())
            };
            return Some([field("ret:"), field("params:"), field("props:"), field("target:")]);
        }
    }
    None
}

/// `i`'s signature, properties and target are the reference's.
pub fn matches_reference(i: &dyn Intrinsic) {
    let Some([ret, params, props, target]) = reference(i.name()) else { panic!("{} is not in tests/fixtures/intrinsics.txt (scripts/intrinsics.py ref)", i.name()) };
    let join = |v: Vec<String>| v.join(" ");
    assert_eq!(join(i.ret().iter().map(super::Sig::td).collect()), ret, "{}: ret", i.name());
    assert_eq!(join(i.params().iter().map(super::Sig::td).collect()), params, "{}: params", i.name());
    assert_eq!(join(i.props().iter().map(super::Prop::td).collect()), props, "{}: props", i.name());
    assert_eq!(i.target(), target, "{}: target", i.name());
}

/// `actual` is `expected`; otherwise the test fails, printing `actual` on one line marked with
/// `key` (what a reviewer reads, and copies once it is right).
pub fn expect(key: &str, actual: &str, expected: &str) {
    if actual != expected {
        std::println!("@@ACTUAL@@ {key:?} {actual:?}");
        panic!("{key}: got\n{actual}");
    }
}
