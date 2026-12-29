use crate::mlir;

/// 上游 `CacheEvictionPriority`：`#nvvm<cache_eviction_priority evict_normal>`
#[mlir::attr(
    "nvvm.cache_eviction_priority",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum CacheEvictionPriority {
    evict_normal,
    evict_first,
    evict_last,
    evict_unchanged,
    no_allocate,
}
