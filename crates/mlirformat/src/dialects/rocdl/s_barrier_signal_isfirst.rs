#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Available on gfx1200+.
///
/// Example:
/// ```mlir
/// // Signal barrier and check if this wave is first to arrive.
/// %0 = rocdl.s.barrier.signal.isfirst id = 1 -> i1
/// ```
#[mlir::op("rocdl.s.barrier.signal.isfirst", format = "`id` `=` $id attr-dict `->` type($res)", results(res), ods("id" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(results = [K::Integer]))]
pub struct BarrierSignalIsfirstOp<'a> {
    #[attr(int = "i32")]
    pub id: Attribute<'a>,
    #[dtype(is = i1)]
    pub res: Type<'a>,
}
