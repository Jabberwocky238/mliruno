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
