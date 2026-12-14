use super::*;

/// Uni-directional proxy fence operation with sync_restrict
#[mlir::op(
    "nvvm.fence.proxy.sync_restrict",
    format = "attr-dict",
    traits(FenceProxySyncRestrict(from_proxy, to_proxy))
)]
pub struct FenceProxySyncRestrictOp {
    #[attr(dialect = "nvvm.mem_order")]
    pub order: Attribute<'static>,
    #[name = "fromProxy"]
    #[attr(dialect = "nvvm.proxy_kind", default = "<GENERIC>")]
    pub from_proxy: Option<Attribute<'static>>,
    #[name = "toProxy"]
    #[attr(dialect = "nvvm.proxy_kind", default = "<async>")]
    pub to_proxy: Option<Attribute<'static>>,
}
