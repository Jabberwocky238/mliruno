use super::*;

#[mlir::op(
    "nvvm.fence.proxy",
    format = "attr-dict",
    traits(FenceProxy(kind, space))
)]
pub struct FenceProxyOp {
    pub kind: ProxyKind,
    pub space: Option<SharedSpace>,
}
