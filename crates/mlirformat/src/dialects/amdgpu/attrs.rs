//! amdgpu 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

use crate::mlir;

/// 上游 `AddressSpace`：`#amdgpu.address_space<fat_raw_buffer>`
#[mlir::attr(
    "amdgpu.address_space",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum AddressSpace {
    fat_raw_buffer,
    buffer_rsrc,
    fat_structured_buffer,
}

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

/// 上游 `DPPPerm`：`#amdgpu<dpp_perm quad_perm>`
#[mlir::attr(
    "amdgpu.dpp_perm",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum DPPPerm {
    quad_perm,
    row_shl,
    row_shr,
    row_ror,
    wave_shl,
    wave_shr,
    wave_ror,
    wave_rol,
    row_mirror,
    row_half_mirror,
    row_bcast_15,
    row_bcast_31,
}

/// 上游 `LoadTemporalHint`：`#amdgpu<load_temporal_hint RT>`
#[mlir::attr(
    "amdgpu.load_temporal_hint",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum LoadTemporalHint {
    RT,
    NT,
    HT,
    LU,
    NT_RT,
    RT_NT,
    NT_HT,
}
