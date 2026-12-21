use super::*;

/// Elementwise minimum
#[mlir::op(
    "shape.min",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($rhs) `->` type($result)",
    traits(Pure, IsCommutative, AnyTypeOf<Shape_ShapeOrSizeType>(lhs, rhs, result))
)]
pub struct MinOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
