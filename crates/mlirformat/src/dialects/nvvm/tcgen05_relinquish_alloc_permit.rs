use super::*;

/// Tcgen05 Op to relinquish the right to allocate
#[mlir::op(
    "nvvm.tcgen05.relinquish_alloc_permit",
    format = "attr-dict"
)]
pub struct Tcgen05RelinquishAllocPermitOp {
    #[attr(default = "cta_1")]
    pub group: Option<CTAGroupKind>,
}
