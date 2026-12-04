#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Wait for outstanding memory operations to complete, as specified by a
/// bitfield whose semantics depend on the target chipset.
///
/// Example:
/// ```mlir
/// // Wait for all counters to reach zero.
/// rocdl.s.waitcnt 0
/// ```
#[mlir::op("rocdl.s.waitcnt", format = "attr-dict $bitfield", ods("bitfield" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct SWaitcntOp<'a> {
    #[attr(int = "i32")]
    pub bitfield: Attribute<'a>,
}
