use crate::mlir;

/// 上游 `ElementwiseKind`：`#linalg.elementwise_kind<exp>`
#[mlir::attr(
    "linalg.elementwise_kind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ElementwiseKind {
    exp,
    log,
    abs,
    ceil,
    floor,
    negf,
    reciprocal,
    round,
    sqrt,
    rsqrt,
    square,
    tanh,
    erf,
    sin,
    cos,
    tan,
    acos,
    acosh,
    asin,
    asinh,
    atan,
    atanh,
    log10,
    log1p,
    log2,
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
    select,
}
