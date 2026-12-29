use crate::mlir;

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
