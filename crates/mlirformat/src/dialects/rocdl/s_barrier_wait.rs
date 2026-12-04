#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Wait on a barrier by id. Available on gfx1200+.
///
/// Example:
/// ```mlir
/// // Wait on barrier with id -1 (all barriers).
/// rocdl.s.barrier.wait id = -1
/// ```
#[mlir::op("rocdl.s.barrier.wait", format = "`id` `=` $id attr-dict", ods("id" = C::Int { width: 16, sign: Sign::Signless, min: None, cases: None }))]
pub struct BarrierWaitOp<'a> {
    #[attr(int = "i16")]
    pub id: Attribute<'a>,
}
