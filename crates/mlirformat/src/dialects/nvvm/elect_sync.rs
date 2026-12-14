use super::*;

/// Elect one leader thread
#[mlir::op(
    "nvvm.elect.sync",
    format = "($membermask^)? attr-dict `->` type(results)",
    traits(I32(membermask), I1(pred))
)]
pub struct ElectSyncOp {
    pub membermask: Option<ValueId>,
    pub pred: Type<'static>,
}
