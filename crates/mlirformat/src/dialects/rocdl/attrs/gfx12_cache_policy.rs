use crate::mlir;

/// 上游 `Gfx12CachePolicy`：`#rocdl<gfx12_cache_policy nt>`
#[mlir::attr(
    "rocdl.gfx12_cache_policy",
    format = "$value",
    bits = "|"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Gfx12CachePolicy {
    none = 0,
    nt = 1,
    ht = 2,
    lu = 3,
    nt_rt = 4,
    rt_nt = 5,
    nt_ht = 6,
    nt_wb = 7,
    scope_se = 8,
    scope_dev = 16,
    scope_sys = 24,
    nv = 32,
    swz = 64,
    scal = 2048,
    volatile = 2147483648,
}
