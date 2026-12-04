#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.concat`: Concatenates two shapes
///
/// Creates a shape whose dimensions consist of first the dimensions from `lhs`
/// followed by the dimensions of `rhs`.
///
/// Example:
/// concat([2,3], [4,5]) -> [2,3,4,5]
/// concat([], []) -> []
/// concat([], [4,5,6]) -> [4,5,6]
#[mlir::op("shape.concat", format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($rhs) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ConcatOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}
