use super::*;

use mlircontext::Attr;

#[mlir::op(
    "nvvm.fence.proxy",
    format = "attr-dict",
    traits(FenceProxy(kind, space))
)]
pub struct FenceProxyOp {
    #[attr(dialect = "nvvm.proxy_kind")]
    pub kind: Attr,
    #[attr(dialect = "nvvm.shared_space")]
    pub space: Option<Attr>,
}
