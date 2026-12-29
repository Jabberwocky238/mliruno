use super::*;

/// Uni-directional proxy fence operation with sync_restrict
#[mlir::op(
    "nvvm.fence.proxy.sync_restrict",
    format = "attr-dict",
    traits(FenceProxySyncRestrict(from_proxy, to_proxy))
)]
pub struct FenceProxySyncRestrictOp {
    pub order: MemOrderKind,
    #[name = "fromProxy"]
    #[attr(default = "generic")]
    pub from_proxy: Option<ProxyKind>,
    #[name = "toProxy"]
    #[attr(default = "async")]
    pub to_proxy: Option<ProxyKind>,
}
