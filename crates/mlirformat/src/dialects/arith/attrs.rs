//! arith 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

use crate::mlir;

/// 上游 `FastMathFlags`：`#arith.fastmath<reassoc>`
#[mlir::attr(
    "arith.fastmath",
    format = "`<` $value `>`",
    bits = ","
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum FastMathFlags {
    none = 0,
    reassoc = 1,
    nnan = 2,
    ninf = 4,
    nsz = 8,
    arcp = 16,
    contract = 32,
    afn = 64,
    fast = 127,
}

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
