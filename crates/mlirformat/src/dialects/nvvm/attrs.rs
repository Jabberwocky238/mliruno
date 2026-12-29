//! nvvm 方言的属性；参数、写法，取值的名字、数值与次序同上游 ODS。

use crate::mlir;

/// 上游 `FPRoundingMode`：`#nvvm.fp_rnd_mode<none>`
#[mlir::attr(
    "nvvm.fp_rnd_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum FPRoundingMode {
    none,
    rn,
    rm,
    rp,
    rz,
    rna,
    rs,
}

/// 上游 `SaturationMode`：`#nvvm.sat_mode<none>`
#[mlir::attr(
    "nvvm.sat_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum SaturationMode {
    none,
    satfinite,
    sat,
}

/// 上游 `BarrierReduction`：`#nvvm.reduction<popc>`
#[mlir::attr(
    "nvvm.reduction",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum BarrierReduction {
    popc,
    and,
    or,
}

/// 上游 `BlockScaleFormat`：`#nvvm.block_scale_format<ue8m0>`
#[mlir::attr(
    "nvvm.block_scale_format",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum BlockScaleFormat {
    ue8m0,
    ue4m3,
}

/// 上游 `CTAGroupKind`：`#nvvm.cta_group<cta_1>`
#[mlir::attr(
    "nvvm.cta_group",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum CTAGroupKind {
    cta_1,
    cta_2,
}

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

/// 上游 `ClusterLaunchControlQueryType`：`#nvvm<cluster_launch_control_query_type is_canceled>`
#[mlir::attr(
    "nvvm.cluster_launch_control_query_type",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ClusterLaunchControlQueryType {
    is_canceled,
    get_first_cta_id_x,
    get_first_cta_id_y,
    get_first_cta_id_z,
}

/// 上游 `DotAccumulateType`：`#nvvm.dot_accumulate_type<signed>`
#[mlir::attr(
    "nvvm.dot_accumulate_type",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum DotAccumulateType {
    signed = 1,
    unsigned = 0,
}

/// 上游 `GridDepActionKind`：`#nvvm<grid_dep_action wait>`
#[mlir::attr(
    "nvvm.grid_dep_action",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum GridDepActionKind {
    wait,
    launch_dependents,
}

/// 上游 `LdStMatrixEltType`：`#nvvm.ld_st_matrix_elt_type<b16>`
#[mlir::attr(
    "nvvm.ld_st_matrix_elt_type",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum LdStMatrixEltType {
    b16,
    b8,
    #[case = "b8x16.b6x16_p32"]
    b8x16_b6x16_p32,
    #[case = "b8x16.b4x16_p64"]
    b8x16_b4x16_p64,
}

/// 上游 `LoadCacheModifierKind`：`#nvvm<load_cache_modifier ca>`
#[mlir::attr(
    "nvvm.load_cache_modifier",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum LoadCacheModifierKind {
    ca,
    cg,
    cs,
    lu,
    cv,
}

/// 上游 `MMAB1Op`：`#nvvm.mma_b1op<none>`
#[mlir::attr(
    "nvvm.mma_b1op",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMAB1Op {
    none,
    xor_popc,
    and_popc,
}

/// 上游 `MMABlockScaleKind`：`#nvvm.block_scale_kind<mxf8f6f4>`
#[mlir::attr(
    "nvvm.block_scale_kind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMABlockScaleKind {
    mxf8f6f4,
    mxf4,
    mxf4nvf4,
}

/// 上游 `MMAFrag`：`#nvvm.mma_frag<a>`
#[mlir::attr(
    "nvvm.mma_frag",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMAFrag {
    a,
    b,
    c,
}

/// 上游 `MMAIntOverflow`：`#nvvm.mma_int_overflow<satfinite>`
#[mlir::attr(
    "nvvm.mma_int_overflow",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMAIntOverflow {
    satfinite = 1,
    wrapped = 0,
}

/// 上游 `MMAKind`：`#nvvm.mma_kind<f8f6f4>`
#[mlir::attr(
    "nvvm.mma_kind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMAKind {
    f8f6f4,
}

/// 上游 `MMALayout`：`#nvvm.mma_layout<row>`
#[mlir::attr(
    "nvvm.mma_layout",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMALayout {
    row,
    col,
}

/// 上游 `MMATypes`：`#nvvm.mma_type<f16>`
#[mlir::attr(
    "nvvm.mma_type",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMATypes {
    f16,
    f32,
    tf32,
    bf16 = 9,
    s8 = 4,
    u8 = 3,
    s32 = 5,
    s4 = 8,
    u4 = 7,
    b1 = 6,
    f64 = 10,
    e4m3,
    e5m2,
    e3m2,
    e2m3,
    e2m1,
}

/// 上游 `MatchSyncKind`：`#nvvm<match_sync_kind any>`
#[mlir::attr(
    "nvvm.match_sync_kind",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MatchSyncKind {
    any,
    all,
}

/// 上游 `MemOrderKind`：`#nvvm.mem_order<weak>`
#[mlir::attr(
    "nvvm.mem_order",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MemOrderKind {
    weak,
    relaxed,
    acquire,
    release,
    acq_rel,
    sc,
    mmio,
    volatile,
}

/// 上游 `MemScopeKind`：`#nvvm.mem_scope<cta>`
#[mlir::attr(
    "nvvm.mem_scope",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MemScopeKind {
    cta,
    cluster,
    gpu,
    sys,
}

/// 上游 `NVVMMemorySpace`：`#nvvm.memory_space<generic>`
#[mlir::attr(
    "nvvm.memory_space",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum NVVMMemorySpace {
    generic,
    global,
    shared = 3,
    constant,
    local,
    tensor,
    shared_cluster,
}

/// 上游 `PermuteMode`：`#nvvm.permute_mode<default>`
#[mlir::attr(
    "nvvm.permute_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum PermuteMode {
    default,
    f4e,
    b4e,
    rc8,
    ecl,
    ecr,
    rc16,
}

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

/// 上游 `ProxyKind`：`#nvvm.proxy_kind<alias>`
#[mlir::attr(
    "nvvm.proxy_kind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ProxyKind {
    alias,
    #[case = "async"]
    async_,
    #[case = "async.global"]
    async_global,
    #[case = "async.shared"]
    async_shared,
    tensormap,
    generic,
}

/// 上游 `ReductionKind`：`#nvvm<reduction_kind add>`
#[mlir::attr(
    "nvvm.reduction_kind",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ReductionKind {
    add = 1,
    and,
    max,
    min,
    or,
    umax,
    umin,
    xor,
    fmin,
    fmax,
}

/// 上游 `ScaleVecSize`：`#nvvm.scale_vec_size<x1>`
#[mlir::attr(
    "nvvm.scale_vec_size",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ScaleVecSize {
    x1,
    x2,
    x4,
}

/// 上游 `SetMaxRegisterAction`：`#nvvm<action decrease>`
#[mlir::attr(
    "nvvm.action",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum SetMaxRegisterAction {
    decrease = 1,
    increase = 0,
}

/// 上游 `SharedSpace`：`#nvvm.shared_space<cta>`
#[mlir::attr(
    "nvvm.shared_space",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum SharedSpace {
    cta,
    cluster,
}

/// 上游 `ShflKind`：`#nvvm<shfl_kind bfly>`
#[mlir::attr(
    "nvvm.shfl_kind",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ShflKind {
    bfly,
    up,
    down,
    idx,
}

/// 上游 `TMALoadMode`：`#nvvm.tma_load_mode<tile>`
#[mlir::attr(
    "nvvm.tma_load_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TMALoadMode {
    tile,
    im2col,
    im2col_w,
    im2col_w_128,
    tile_gather4,
}

/// 上游 `TMAReduxKind`：`#nvvm.tma_redux_kind<add>`
#[mlir::attr(
    "nvvm.tma_redux_kind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TMAReduxKind {
    add,
    max = 2,
    min = 1,
    inc = 3,
    dec,
    and,
    or,
    xor,
}

/// 上游 `TMAStoreMode`：`#nvvm.tma_store_mode<tile>`
#[mlir::attr(
    "nvvm.tma_store_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TMAStoreMode {
    tile,
    im2col,
    tile_scatter4,
}

/// 上游 `Tcgen05CpMulticast`：`#nvvm.tcgen05_cp_multicast<none>`
#[mlir::attr(
    "nvvm.tcgen05_cp_multicast",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05CpMulticast {
    none,
    warpx2_02_13,
    warpx2_01_23,
    warpx4,
}

/// 上游 `Tcgen05CpShape`：`#nvvm.tcgen05_cp_shape<shape_128x256b>`
#[mlir::attr(
    "nvvm.tcgen05_cp_shape",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05CpShape {
    shape_128x256b,
    shape_4x256b,
    shape_128x128b,
    shape_64x128b,
    shape_32x128b,
}

/// 上游 `Tcgen05CpSrcFormat`：`#nvvm.tcgen05_cp_src_fmt<b6x16_p32>`
#[mlir::attr(
    "nvvm.tcgen05_cp_src_fmt",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05CpSrcFormat {
    b6x16_p32,
    b4x16_p64,
}

/// 上游 `Tcgen05FenceKind`：`#nvvm.tcgen05_fence<before>`
#[mlir::attr(
    "nvvm.tcgen05_fence",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05FenceKind {
    before,
    after,
}

/// 上游 `Tcgen05LdStShape`：`#nvvm.tcgen05_ldst_shape<shape_16x64b>`
#[mlir::attr(
    "nvvm.tcgen05_ldst_shape",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05LdStShape {
    shape_16x64b,
    shape_16x128b,
    shape_16x256b,
    shape_32x32b,
    shape_16x32bx2,
}

/// 上游 `Tcgen05MMABlockScale`：`#nvvm.tcgen05_mma_block_scale<default>`
#[mlir::attr(
    "nvvm.tcgen05_mma_block_scale",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05MMABlockScale {
    default,
    block16,
    block32,
}

/// 上游 `Tcgen05MMACollectorBBuffer`：`#nvvm.tcgen05_mma_collectorb<b0>`
#[mlir::attr(
    "nvvm.tcgen05_mma_collectorb",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05MMACollectorBBuffer {
    b0,
    b1,
    b2,
    b3,
}

/// 上游 `Tcgen05MMACollectorOp`：`#nvvm.tcgen05_mma_collectorop<discard>`
#[mlir::attr(
    "nvvm.tcgen05_mma_collectorop",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05MMACollectorOp {
    discard,
    lastuse,
    fill,
    #[case = "use"]
    use_,
}

/// 上游 `Tcgen05MMAKind`：`#nvvm.tcgen05_mma_kind<f16>`
#[mlir::attr(
    "nvvm.tcgen05_mma_kind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05MMAKind {
    f16,
    tf32,
    f8f6f4,
    i8,
    mxf8f6f4,
    mxf4,
    mxf4nvf4,
}

/// 上游 `Tcgen05WaitKind`：`#nvvm.tcgen05_wait<load>`
#[mlir::attr(
    "nvvm.tcgen05_wait",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05WaitKind {
    load,
    store,
}

/// 上游 `TensormapElemtype`：`#nvvm.tensormap_elemtype<u8>`
#[mlir::attr(
    "nvvm.tensormap_elemtype",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensormapElemtype {
    u8,
    u16,
    u32,
    s32,
    u64,
    s64,
    f16,
    f32,
    #[case = "f32.ftz"]
    f32_ftz,
    f64,
    bf16,
    tf32,
    #[case = "tf32.ftz"]
    tf32_ftz,
    b4x16,
    b4x16_p64,
    b6x16_p32,
}

/// 上游 `TensormapField`：`#nvvm<tensormap_field global_address>`
#[mlir::attr(
    "nvvm.tensormap_field",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensormapField {
    global_address,
    rank,
    box_dim,
    global_dim,
    global_stride,
    element_stride,
    elemtype,
    interleave_layout,
    swizzle_mode,
    swizzle_atomicity,
    fill_mode,
}

/// 上游 `TensormapFillMode`：`#nvvm.tensormap_fill_mode<zero>`
#[mlir::attr(
    "nvvm.tensormap_fill_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensormapFillMode {
    zero,
    oob_nan,
}

/// 上游 `TensormapInterleaveLayout`：`#nvvm.tensormap_interleave_layout<no_interleave>`
#[mlir::attr(
    "nvvm.tensormap_interleave_layout",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensormapInterleaveLayout {
    no_interleave,
    b16,
    b32,
}

/// 上游 `TensormapSwizzleAtomicity`：`#nvvm.tensormap_swizzle_atomicity<b16>`
#[mlir::attr(
    "nvvm.tensormap_swizzle_atomicity",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensormapSwizzleAtomicity {
    b16,
    b32,
    b32_flip_b8,
    b64,
}

/// 上游 `TensormapSwizzleMode`：`#nvvm.tensormap_swizzle_mode<no_swizzling>`
#[mlir::attr(
    "nvvm.tensormap_swizzle_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensormapSwizzleMode {
    no_swizzling,
    b32,
    b64,
    b128,
    b96,
}

/// 上游 `VoteSyncKind`：`#nvvm<vote_sync_kind any>`
#[mlir::attr(
    "nvvm.vote_sync_kind",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum VoteSyncKind {
    any,
    all,
    ballot,
    uni,
}

/// 上游 `WGMMAScaleIn`：`#nvvm.wgmma_scale_in<one>`
#[mlir::attr(
    "nvvm.wgmma_scale_in",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum WGMMAScaleIn {
    one = 1,
    neg = -1,
}

/// 上游 `WGMMAScaleOut`：`#nvvm.wgmma_scale_out<zero>`
#[mlir::attr(
    "nvvm.wgmma_scale_out",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum WGMMAScaleOut {
    zero,
    one,
}

/// 上游 `WGMMATypes`：`#nvvm.wgmma_type<f16>`
#[mlir::attr(
    "nvvm.wgmma_type",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum WGMMATypes {
    f16,
    tf32,
    u8,
    s8,
    b1,
    bf16,
    e4m3,
    e5m2,
    f32,
    s32,
}

/// 矩阵乘的形状 `m x n x k`
#[mlir::attr(
    "nvvm.shape",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct MMAShape {
    pub m: i64,
    pub n: i64,
    pub k: i64,
}

/// `ldmatrix` / `stmatrix` 的形状 `m x n`
#[mlir::attr(
    "nvvm.ld_st_matrix_shape",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LdStMatrixShape {
    pub m: i64,
    pub n: i64,
}
