use super::*;

/// Returns the broadcasted output shape of two or more inputs
#[mlir::op(
    "shape.broadcast",
    format = "$shapes attr-dict `:` type($shapes) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, ShapeOrExtentTensor(result), AnyTypeOf<Shape_ShapeOrExtentTensorType>(shapes, result))
)]
pub struct BroadcastOp {
    pub shapes: Vec<ValueId>,
    pub error: Option<String>,
    pub result: Type<'static>,
}
