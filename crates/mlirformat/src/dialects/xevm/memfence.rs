use super::*;

/// Work-item's memory fence.
#[mlir::op(
    "xevm.memfence",
    format = "prop-dict attr-dict"
)]
pub struct MemfenceOp {
    #[attr(dialect = "xevm.mem_scope")]
    pub scope: Attribute<'static>,
    #[attr(dialect = "xevm.addr_space", default = "<GENERIC>")]
    pub addrspace: Option<Attribute<'static>>,
}
