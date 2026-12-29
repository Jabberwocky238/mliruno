use crate::mlir;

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
