use crate::mlir;

/// 任意参数
#[mlir::ty(
    "transform.any_param",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnyParamType;
