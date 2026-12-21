use super::*;

/// Elementwise maximum
#[mlir::op(
    "shape.max",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($rhs) `->` type($result)",
    traits(Pure, IsCommutative, AnyTypeOf<Shape_ShapeOrSizeType>(lhs, rhs, result))
)]
pub struct MaxOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
