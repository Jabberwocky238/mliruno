use mlircontext::Ty;

use crate::mlir;

/// 类型为 `ty` 的参数
#[mlir::ty(
    "transform.param",
    format = "`<` $ty `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParamType {
    pub ty: Ty,
}
