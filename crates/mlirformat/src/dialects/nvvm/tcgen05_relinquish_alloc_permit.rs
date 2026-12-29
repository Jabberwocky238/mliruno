use super::*;

use mlircontext::Attr;

/// Tcgen05 Op to relinquish the right to allocate
#[mlir::op(
    "nvvm.tcgen05.relinquish_alloc_permit",
    format = "attr-dict"
)]
pub struct Tcgen05RelinquishAllocPermitOp {
    #[attr(dialect = "nvvm.cta_group", default = "<CTA_1>")]
    pub group: Option<Attr>,
}
