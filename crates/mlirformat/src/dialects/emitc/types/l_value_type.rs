use mlircontext::Ty;

use crate::mlir;

/// 可以赋值的左值
#[mlir::ty(
    "emitc.lvalue",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LValueType {
    pub value: Ty,
}
