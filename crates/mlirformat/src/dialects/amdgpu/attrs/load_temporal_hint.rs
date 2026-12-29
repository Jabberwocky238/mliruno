use crate::mlir;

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
