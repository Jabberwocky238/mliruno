#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.fence`: It synchronizes memory accesses.
///
/// It synchronizes the memory access between
/// write and following read or write.
/// 1. `Memory_kind` describes the memory kind. "global" means the global memory,
///     "slm" means the share local memory.
/// 2. `Fence_scope` describes the scope of fence. "Workgroup" means that the scope would be
///     within each workgroup. "GPU" means the scope would be across workgroups within the GPU.
#[mlir::op("xegpu.fence", format = "`memory_kind` `=` $memory_kind `,` `fence_scope` `=` $fence_scope attr-dict", ods("memory_kind" = C::DialectCases("xegpu.memory_space", Pick::OneOf(&["global", "slm"])), "fence_scope" = C::DialectCases("xegpu.fence_scope", Pick::OneOf(&["workgroup", "gpu"]))))]
pub struct FenceOp<'a> {
    #[attr(dialect = "xegpu<memory_space")]
    pub memory_kind: Attribute<'a>,
    #[attr(dialect = "xegpu<fence_scope")]
    pub fence_scope: Attribute<'a>,
}
