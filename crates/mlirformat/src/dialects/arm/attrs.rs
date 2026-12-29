//! arm 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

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

/// 上游 `TileSliceLayout`：`#arm.sme.layout<horizontal>`
#[mlir::attr(
    "arm.sme.layout",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TileSliceLayout {
    horizontal,
    vertical,
}

/// 上游 `TypeSize`：`#arm.sme.type_size<byte>`
#[mlir::attr(
    "arm.sme.type_size",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TypeSize {
    byte,
    half,
    word,
    double,
}
