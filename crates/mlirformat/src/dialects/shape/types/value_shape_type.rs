use crate::mlir;

/// 值与它的形状
#[mlir::ty("shape.value_shape")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ValueShapeType;
