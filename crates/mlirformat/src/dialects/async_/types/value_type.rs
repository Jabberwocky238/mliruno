use mlircontext::Ty;

use crate::mlir;

/// 异步算出的值
#[mlir::ty(
    "async.value",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValueType {
    pub value: Ty,
}
