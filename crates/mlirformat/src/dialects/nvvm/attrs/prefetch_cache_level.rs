use crate::mlir;

/// 上游 `PrefetchCacheLevel`：`#nvvm<prefetch_cache_level L1>`
#[mlir::attr(
    "nvvm.prefetch_cache_level",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum PrefetchCacheLevel {
    L1,
    L2,
}
