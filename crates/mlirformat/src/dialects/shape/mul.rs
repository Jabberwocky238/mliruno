use super::*;

/// Multiplication of sizes and indices
#[mlir::op(
    "shape.mul",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($rhs) `->` type($result)",
    traits(Pure, IsCommutative, SizeOrIndex(result), AnyTypeOf<Shape_SizeOrIndexType>(lhs, rhs, result))
)]
pub struct MulOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
