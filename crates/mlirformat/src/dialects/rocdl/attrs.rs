//! rocdl 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

use crate::mlir;

/// 上游 `BufferOOBMode`：`#rocdl.buffer_oob_mode<any>`
#[mlir::attr(
    "rocdl.buffer_oob_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum BufferOOBMode {
    any,
    relaxed,
    strict,
}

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

/// 上游 `MFMANegModifier`：`#rocdl<mfma_neg_modifier neg_a>`
#[mlir::attr(
    "rocdl.mfma_neg_modifier",
    format = "$value",
    bits = "|",
    groups = false
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MFMANegModifier {
    none = 0,
    neg_a = 1,
    neg_b = 2,
    neg_c = 4,
}

/// 上游 `MFMAPermB`：`#rocdl<mfma_perm_b none>`
#[mlir::attr(
    "rocdl.mfma_perm_b",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MFMAPermB {
    none,
    bcast_first_32,
    bcast_second_32,
    rotate_16_right,
    bcast_first_16,
    bcast_second_16,
    bcast_third_16,
    bcast_fourth_16,
}

/// 上游 `MatrixFormat`：`#rocdl<matrix_format fp8_e4m3>`
#[mlir::attr(
    "rocdl.matrix_format",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MatrixFormat {
    fp8_e4m3,
    fp8_e5m2,
    fp6_e2m3,
    fp6_e3m2,
    fp4_e2m1,
}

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

/// 上游 `SchedGroupMask`：`#rocdl<sched_group_mask non_mem_non_sideeffect>`
#[mlir::attr(
    "rocdl.sched_group_mask",
    format = "$value",
    bits = "|"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum SchedGroupMask {
    none = 0,
    non_mem_non_sideeffect = 1,
    valu = 2,
    salu = 4,
    mfma_wmma = 8,
    all_vmem = 16,
    vmem_read = 32,
    vmem_write = 64,
    all_ds = 128,
    ds_read = 256,
    ds_write = 512,
    transcendental = 1024,
    ldsdma = 2048,
    all = 4095,
}

/// 上游 `WMMACModifier`：`#rocdl<wmma_c_modifier neg>`
#[mlir::attr(
    "rocdl.wmma_c_modifier",
    format = "$value",
    bits = "|"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum WMMACModifier {
    none = 0,
    neg = 1,
    abs = 2,
    neg_abs = 3,
}

/// 上游 `WMMAMatrixScale`：`#rocdl<wmma_matrix_scale row0>`
#[mlir::attr(
    "rocdl.wmma_matrix_scale",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum WMMAMatrixScale {
    row0,
    row1,
}

/// 上游 `WMMAMatrixScaleFormat`：`#rocdl<wmma_matrix_scale_format e8>`
#[mlir::attr(
    "rocdl.wmma_matrix_scale_format",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum WMMAMatrixScaleFormat {
    e8,
    e5m3,
    e4m3,
}

/// 模块标志 `amdgpu.buffer.oob.mode`：`#rocdl.buffer_oob_mode_flag<strict>`
#[mlir::attr(
    "rocdl.buffer_oob_mode_flag",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BufferOobModeFlag {
    #[param(word)]
    pub value: BufferOOBMode,
}

/// 模块标志 `amdgpu.tbuffer.oob.mode`：`#rocdl.tbuffer_oob_mode_flag<strict>`
#[mlir::attr(
    "rocdl.tbuffer_oob_mode_flag",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TBufferOobModeFlag {
    #[param(word)]
    pub value: BufferOOBMode,
}
