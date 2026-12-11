use super::*;

#[mlir::op(
    "nvvm.fence.proxy",
    format = "attr-dict"
)]
pub struct FenceProxyOp {
    #[attr(dialect = "nvvm.proxy_kind")]
    pub kind: Attribute<'static>,
    #[attr(dialect = "nvvm.shared_space")]
    pub space: Option<Attribute<'static>>,
}
