use super::*;

use mlircontext::Attr;

/// Uni-directional thread fence operation
#[mlir::op(
    "nvvm.fence.sync_restrict",
    format = "attr-dict"
)]
pub struct FenceSyncRestrictOp {
    #[attr(dialect = "nvvm.mem_order")]
    pub order: Attr,
}
