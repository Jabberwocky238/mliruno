use crate::mlir;

/// 上游 `BinaryFn`：`#linalg.binary_fn<add>`
#[mlir::attr(
    "linalg.binary_fn",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum BinaryFn {
    add,
    sub,
    mul,
    div,
    div_unsigned,
    max_signed,
    min_signed,
    max_unsigned,
    min_unsigned,
    powf,
}
