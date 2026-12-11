use super::*;

#[mlir::op(
    "nvvm.fence.mbarrier.init",
    format = "attr-dict"
)]
pub struct FenceMbarrierInitOp {
}
