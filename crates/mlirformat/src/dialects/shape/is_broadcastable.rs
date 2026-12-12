use super::*;

/// Determines if 2+ shapes can be successfully broadcasted
#[mlir::op(
    "shape.is_broadcastable",
    format = "$shapes attr-dict `:` type($shapes)",
    traits(IsCommutative)
)]
pub struct IsBroadcastableOp {
    pub shapes: Vec<ValueId>,
    #[dtype(is = i1)]
    pub result: Type<'static>,
}
