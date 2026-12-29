use crate::mlir;

/// 标志
#[mlir::attr(
    "t.overflow",
    format = "`<` $value `>`",
    bits = ", "
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Overflow {
    none = 0,
    nsw = 1,
    nuw = 2,
}
