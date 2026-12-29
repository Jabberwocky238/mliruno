use super::*;

/// Division of sizes and indices
#[mlir::op(
    "shape.div",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($rhs) `->` type($result)",
    traits(Pure, AnyTypeOf<Shape_SizeOrIndexType>(lhs, rhs, result)),
    verify(SizeOrIndex(result))
)]
pub struct DivOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
