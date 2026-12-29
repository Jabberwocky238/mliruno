//! xegpu 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

use crate::mlir;

/// 上游 `CachePolicy`：`#xegpu.cache_hint<cached>`
#[mlir::attr(
    "xegpu.cache_hint",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum CachePolicy {
    cached,
    uncached,
    streaming,
    read_invalidate,
    write_back,
    write_through,
}

/// 上游 `FenceScope`：`#xegpu<fence_scope workgroup>`
#[mlir::attr(
    "xegpu.fence_scope",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum FenceScope {
    workgroup,
    gpu,
}

/// 上游 `MemorySpace`：`#xegpu<memory_space global>`
#[mlir::attr(
    "xegpu.memory_space",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MemorySpace {
    global,
    slm = 3,
}
