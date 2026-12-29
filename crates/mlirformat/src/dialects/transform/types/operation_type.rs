use alloc::string::String;

use crate::mlir;

/// 名为 `name` 的 op 的句柄
#[mlir::ty(
    "transform.op",
    format = "`<` $name `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationType {
    pub name: String,
}
