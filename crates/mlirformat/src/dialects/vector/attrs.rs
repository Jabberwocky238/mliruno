//! vector 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

use crate::mlir;

/// 上游 `CombiningKind`：`#vector.kind<add>`
#[mlir::attr(
    "vector.kind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum CombiningKind {
    add,
    mul,
    minui,
    minsi,
    minnumf,
    maxui,
    maxsi,
    maxnumf,
    and,
    or,
    xor,
    maximumf = 12,
    minimumf = 11,
}

/// 上游 `IteratorType`：`#vector.iterator_type<parallel>`
#[mlir::attr(
    "vector.iterator_type",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum IteratorType {
    parallel,
    reduction,
}

/// 上游 `PrintPunctuation`：`#vector.punctuation<no_punctuation>`
#[mlir::attr(
    "vector.punctuation",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum PrintPunctuation {
    no_punctuation,
    newline,
    comma,
    open,
    close,
}
