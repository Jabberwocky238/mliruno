#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Fence operation with proxy to establish an ordering between memory accesses
/// that may happen through different proxies.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-membar)
#[mlir::op("nvvm.fence.proxy", format = "attr-dict", ods("kind" = C::DialectCases("nvvm.proxy_kind", Pick::NoneOf(&["tensormap", "generic"])), "space" = C::DialectCases("nvvm.shared_space", Pick::OneOf(&["cta", "cluster"]))))]
pub struct FenceProxyOp<'a> {
    #[attr(dialect = "nvvm.proxy_kind")]
    pub kind: Attribute<'a>,
    #[attr(dialect = "nvvm.shared_space")]
    pub space: Option<Attribute<'a>>,
}
