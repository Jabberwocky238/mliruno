use crate::mlir;

/// 上游 `IntegerOverflowFlags`：`#arith.overflow<nsw>`
#[mlir::attr(
    "arith.overflow",
    format = "`<` $value `>`",
    bits = ", "
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum IntegerOverflowFlags {
    none = 0,
    nsw = 1,
    nuw = 2,
}
