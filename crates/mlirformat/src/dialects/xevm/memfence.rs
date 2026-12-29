use super::*;

/// Work-item's memory fence.
#[mlir::op(
    "xevm.memfence",
    format = "prop-dict attr-dict"
)]
pub struct MemfenceOp {
    pub scope: MemScope,
    #[attr(default = "generic")]
    pub addrspace: Option<AddrSpace>,
}
