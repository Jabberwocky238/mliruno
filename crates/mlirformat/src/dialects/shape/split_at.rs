#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.split_at`: Splits a shape at a given index
///
/// Splits a shape at a given dimension `index`, returning two shapes. If
/// `index` is negative, it is treated as indexing from the back of the shape.
/// This negative-handling behavior is important when handling unranked shapes,
/// where the positive index is not necessarily knowable due to a dynamic
/// number of leading dimensions. If the result is in extent tensor form out of
/// bounds indices result in undefined behavior.
///
/// Examples:
/// - split_at([4,5,6], index=0) -> [], [4,5,6]
/// - split_at([4,5,6], index=1) -> [4], [5,6]
/// - split_at([4,5,6], index=2) -> [4,5], [6]
/// - split_at([4,5,6], index=3) -> [4,5,6], []
/// - split_at([4,5,6], index=4) -> error
/// - split_at([4,5,6], index=-1) -> [4,5], [6]
/// - split_at([4,5,6], index=-2) -> [4], [5,6]
/// - split_at([4,5,6], index=-3) -> [], [4,5,6]
/// - split_at([4,5,6], index=-4) -> error
///
/// Requires:
/// - `index` is in the range [-rank(operand),rank(operand)]
///
/// Generic form only (no assembly format).
#[mlir::op("shape.split_at", results(head, tail), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct SplitAtOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub operand_ty: Type<'a>,
    pub index_ty: Type<'a>,
    pub head: Type<'a>,
    pub tail: Type<'a>,
}
