use super::*;

use mlircontext::Attr;

/// Uni-directional proxy fence operation with release semantics
#[mlir::op(
    "nvvm.fence.proxy.release",
    format = "$scope (`from_proxy` `=` $fromProxy^)? (`to_proxy` `=` $toProxy^)? attr-dict",
    traits(FenceProxyUni(from_proxy, to_proxy))
)]
pub struct FenceProxyReleaseOp {
    #[attr(dialect = "nvvm.mem_scope")]
    pub scope: Attr,
    #[name = "fromProxy"]
    #[attr(dialect = "nvvm.proxy_kind", default = "<GENERIC>")]
    pub from_proxy: Option<Attr>,
    #[name = "toProxy"]
    #[attr(dialect = "nvvm.proxy_kind", default = "<TENSORMAP>")]
    pub to_proxy: Option<Attr>,
}
