use crate::mlir;

/// 上游 `PreGfx12CachePolicy`：`#rocdl<pre_gfx12_cache_policy glc>`
#[mlir::attr(
    "rocdl.pre_gfx12_cache_policy",
    format = "$value",
    bits = "|"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum PreGfx12CachePolicy {
    none = 0,
    glc = 1,
    slc = 2,
    dlc = 4,
    swz = 8,
    scc = 16,
    all = 23,
    volatile = 2147483648,
}
