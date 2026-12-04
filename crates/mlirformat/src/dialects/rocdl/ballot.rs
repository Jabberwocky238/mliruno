#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.ballot`: Vote across thread group
///
/// Ballot provides a bit mask containing the 1-bit predicate value from each lane.
/// The nth bit of the result contains the 1 bit contributed by the nth warp lane.
///
/// Example:
/// ```mlir
/// // Ballot across thread group.
/// %0 = rocdl.ballot %pred : i64
/// ```
#[mlir::op("rocdl.ballot", format = "$pred attr-dict `:` type($res)", results(res), kinds(operands = [K::Integer]))]
pub struct BallotOp<'a> {
    #[slot(pred_ty)]
    pub pred: ValueId,
    #[dtype(is = i1)]
    pub pred_ty: Type<'a>,
    pub res: Type<'a>,
}
