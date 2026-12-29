use crate::mlir;

/// 任意参数
#[mlir::ty("transform.any_param")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnyParamType;
