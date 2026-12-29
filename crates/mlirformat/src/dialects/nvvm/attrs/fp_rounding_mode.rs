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
