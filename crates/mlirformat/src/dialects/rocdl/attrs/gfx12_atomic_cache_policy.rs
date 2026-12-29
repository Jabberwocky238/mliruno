use crate::mlir;

/// 上游 `Gfx12AtomicCachePolicy`：`#rocdl<gfx12_atomic_cache_policy return>`
#[mlir::attr(
    "rocdl.gfx12_atomic_cache_policy",
    format = "$value",
    bits = "|"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Gfx12AtomicCachePolicy {
    none = 0,
    #[case = "return"]
    return_ = 1,
    nt = 2,
    cascade = 4,
    scope_se = 8,
    scope_dev = 16,
    scope_sys = 24,
    nv = 32,
    volatile = 2147483648,
}
