use crate::mlir;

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
