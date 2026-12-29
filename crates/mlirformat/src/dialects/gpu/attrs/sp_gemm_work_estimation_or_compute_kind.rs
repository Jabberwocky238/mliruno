use crate::mlir;

/// SpGEMM 做到哪一步
#[mlir::attr(
    "gpu.spgemm_work_estimation_or_compute_kind",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum SpGEMMWorkEstimationOrComputeKind {
    WORK_ESTIMATION,
    COMPUTE,
}
