use super::*;

/// Determines if 2+ shapes can be successfully broadcasted
#[mlir::op(
    "shape.is_broadcastable",
    format = "$shapes attr-dict `:` type($shapes)",
    traits(IsCommutative, AnyTypeOf<Shape_ShapeOrExtentTensorType>(shapes), I1(result))
)]
pub struct IsBroadcastableOp {
    pub shapes: Vec<ValueId>,
    #[dtype(is = i1)]
    pub result: Type<'static>,
}
