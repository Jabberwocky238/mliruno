use crate::mlir;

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
