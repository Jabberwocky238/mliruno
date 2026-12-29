use crate::mlir;

/// 任意 op 的句柄
#[mlir::ty(
    "transform.any_op",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnyOpType;
