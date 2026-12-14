use super::*;

/// Determines if 2+ shapes can be successfully broadcasted
#[mlir::op(
    "shape.cstr_broadcastable",
    format = "$shapes attr-dict `:` type($shapes)",
    traits(IsCommutative, CstrBroadcastableShapes(shapes))
)]
pub struct CstrBroadcastableOp {
    pub shapes: Vec<ValueId>,
    pub result: Type<'static>,
}
