use crate::mlir;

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
