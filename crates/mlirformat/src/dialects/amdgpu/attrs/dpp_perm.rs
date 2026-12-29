use crate::mlir;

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
