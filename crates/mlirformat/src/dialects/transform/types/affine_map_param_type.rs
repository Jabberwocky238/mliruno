use crate::mlir;

/// 仿射映射参数
#[mlir::ty("transform.affine_map")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AffineMapParamType;
