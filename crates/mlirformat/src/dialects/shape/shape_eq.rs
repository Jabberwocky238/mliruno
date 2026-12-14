use super::*;

/// Returns whether the input shapes or extent tensors are equal
#[mlir::op(
    "shape.shape_eq",
    format = "$shapes attr-dict `:` type($shapes)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, AnyTypeOf<Shape_ShapeOrExtentTensorType>(shapes), I1(result))
)]
pub struct ShapeEqOp {
    pub shapes: Vec<ValueId>,
    #[dtype(is = i1)]
    pub result: Type<'static>,
}
