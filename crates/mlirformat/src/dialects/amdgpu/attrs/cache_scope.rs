use crate::mlir;

/// 上游 `Scope`：`#amdgpu<cache_scope WGP>`
#[mlir::attr(
    "amdgpu.cache_scope",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum CacheScope {
    WGP,
    SE,
    DEV,
    SYS,
}
