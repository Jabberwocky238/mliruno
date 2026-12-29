use crate::mlir;

/// 上游 `Gfx942CachePolicy`：`#rocdl<gfx942_cache_policy sc0>`
#[mlir::attr(
    "rocdl.gfx942_cache_policy",
    format = "$value",
    bits = "|",
    groups = false
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Gfx942CachePolicy {
    none = 0,
    sc0 = 1,
    nt = 2,
    swz = 8,
    sc1 = 16,
    volatile = 2147483648,
}
