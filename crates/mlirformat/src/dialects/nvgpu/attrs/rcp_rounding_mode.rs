use crate::mlir;

/// 上游 `RcpRoundingMode`：`#nvgpu<rcp_rounding_mode approx>`
#[mlir::attr(
    "nvgpu.rcp_rounding_mode",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RcpRoundingMode {
    approx,
    rn,
    rz,
    rm,
    rp,
}
