use super::*;

/// Uni-directional proxy fence operation with acquire semantics
#[mlir::op(
    "nvvm.fence.proxy.acquire",
    format = "$scope $addr `,` $size (`from_proxy` `=` $fromProxy^)? (`to_proxy` `=` $toProxy^)? attr-dict",
    traits(LLVM_PointerInAddressSpace<0>(addr), I32(size), FenceProxyUni(from_proxy, to_proxy))
)]
pub struct FenceProxyAcquireOp {
    pub scope: MemScopeKind,
    pub addr: ValueId,
    #[dtype(is = i32)]
    pub size: ValueId,
    #[name = "fromProxy"]
    #[attr(default = "generic")]
    pub from_proxy: Option<ProxyKind>,
    #[name = "toProxy"]
    #[attr(default = "tensormap")]
    pub to_proxy: Option<ProxyKind>,
}
