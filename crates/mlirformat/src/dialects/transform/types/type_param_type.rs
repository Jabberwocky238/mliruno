use crate::mlir;

/// 类型参数
#[mlir::ty(
    "transform.type",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TypeParamType;
