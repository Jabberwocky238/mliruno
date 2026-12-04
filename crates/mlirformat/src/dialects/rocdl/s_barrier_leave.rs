#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Leave a named barrier by id.
/// rocdl.s.barrier.leave id = 1
/// ```
#[mlir::op("rocdl.s.barrier.leave", format = "`id` `=` $id attr-dict", ods("id" = C::Int { width: 16, sign: Sign::Signless, min: None, cases: None }))]
pub struct BarrierLeaveOp<'a> {
    #[attr(int = "i16")]
    pub id: Attribute<'a>,
}
