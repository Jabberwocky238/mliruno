use crate::mlir;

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
