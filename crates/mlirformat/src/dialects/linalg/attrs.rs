//! linalg 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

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

/// 上游 `IteratorType`：`#linalg.iterator_type<parallel>`
#[mlir::attr(
    "linalg.iterator_type",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum IteratorType {
    parallel,
    reduction,
}

/// 上游 `TernaryFn`：`#linalg.ternary_fn<select>`
#[mlir::attr(
    "linalg.ternary_fn",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TernaryFn {
    select,
}

/// 上游 `TypeFn`：`#linalg.type_fn<cast_signed>`
#[mlir::attr(
    "linalg.type_fn",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TypeFn {
    cast_signed,
    cast_unsigned,
}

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
