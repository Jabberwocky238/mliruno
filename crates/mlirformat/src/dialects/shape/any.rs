use super::*;

/// Return any combination of the input shapes
#[mlir::op(
    "shape.any",
    format = "$inputs attr-dict `:` type($inputs) `->` type($result)",
    traits(Pure, IsCommutative, AnyTypeOf<Shape_ShapeOrExtentTensorType>(inputs, result))
)]
pub struct AnyOp {
    pub inputs: Vec<ValueId>,
    pub result: Ty,
}
