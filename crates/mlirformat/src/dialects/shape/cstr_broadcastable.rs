use super::*;

/// Determines if 2+ shapes can be successfully broadcasted
#[mlir::op(
    "shape.cstr_broadcastable",
    format = "$shapes attr-dict `:` type($shapes)",
    traits(IsCommutative, CstrBroadcastableShapes(shapes), AnyTypeOf<Shape_ShapeOrExtentTensorType>(shapes), AnyTypeOf<Shape_WitnessType>(result))
)]
pub struct CstrBroadcastableOp {
    pub shapes: Vec<ValueId>,
    #[dtype(is = "!shape.witness")]
    pub result: Type<'static>,
}
