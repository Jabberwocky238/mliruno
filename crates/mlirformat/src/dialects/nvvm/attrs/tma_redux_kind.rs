use crate::mlir;

/// 上游 `TMAReduxKind`：`#nvvm.tma_redux_kind<add>`
#[mlir::attr(
    "nvvm.tma_redux_kind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TMAReduxKind {
    add,
    max = 2,
    min = 1,
    inc = 3,
    dec,
    and,
    or,
    xor,
}
