use super::*;

/// Uni-directional proxy fence operation with acquire semantics
#[mlir::op(
    "nvvm.fence.proxy.acquire",
    format = "$scope $addr `,` $size (`from_proxy` `=` $fromProxy^)? (`to_proxy` `=` $toProxy^)? attr-dict",
    traits(LLVM_PointerInAddressSpace<0>(addr), I32(size), FenceProxyUni(from_proxy, to_proxy))
)]
pub struct FenceProxyAcquireOp {
    #[attr(dialect = "nvvm.mem_scope")]
    pub scope: Attribute<'static>,
    pub addr: ValueId,
    #[dtype(is = i32)]
    pub size: ValueId,
    #[name = "fromProxy"]
    #[attr(dialect = "nvvm.proxy_kind", default = "<GENERIC>")]
    pub from_proxy: Option<Attribute<'static>>,
    #[name = "toProxy"]
    #[attr(dialect = "nvvm.proxy_kind", default = "<TENSORMAP>")]
    pub to_proxy: Option<Attribute<'static>>,
}
