use super::*;

/// Uni-directional proxy fence operation with release semantics
#[mlir::op(
    "nvvm.fence.proxy.release",
    format = "$scope (`from_proxy` `=` $fromProxy^)? (`to_proxy` `=` $toProxy^)? attr-dict",
    traits(FenceProxyUni(from_proxy, to_proxy))
)]
pub struct FenceProxyReleaseOp {
    pub scope: MemScopeKind,
    #[name = "fromProxy"]
    #[attr(default = "generic")]
    pub from_proxy: Option<ProxyKind>,
    #[name = "toProxy"]
    #[attr(default = "tensormap")]
    pub to_proxy: Option<ProxyKind>,
}
