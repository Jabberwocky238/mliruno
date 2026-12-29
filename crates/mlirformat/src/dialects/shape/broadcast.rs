use super::*;

/// Returns the broadcasted output shape of two or more inputs
#[mlir::op(
    "shape.broadcast",
    format = "$shapes attr-dict `:` type($shapes) `->` type($result)",
    traits(Pure, IsCommutative, AnyTypeOf<Shape_ShapeOrExtentTensorType>(shapes, result)),
    verify(ShapeOrExtentTensor(result))
)]
pub struct BroadcastOp {
    pub shapes: Vec<ValueId>,
    pub error: Option<String>,
    pub result: Ty,
}
