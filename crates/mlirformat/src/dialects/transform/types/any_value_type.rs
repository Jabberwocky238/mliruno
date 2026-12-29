use crate::mlir;

/// 任意值的句柄
#[mlir::ty(
    "transform.any_value",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnyValueType;
