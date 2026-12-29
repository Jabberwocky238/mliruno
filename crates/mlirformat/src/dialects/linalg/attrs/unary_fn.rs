use crate::mlir;

/// 上游 `UnaryFn`：`#linalg.unary_fn<exp>`
#[mlir::attr(
    "linalg.unary_fn",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum UnaryFn {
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
}
