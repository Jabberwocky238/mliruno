use crate::mlir;

/// 上游 `CombiningKind`：`#arm.sme.kind<add>`
#[mlir::attr(
    "arm.sme.kind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum CombiningKind {
    add,
    sub,
}
