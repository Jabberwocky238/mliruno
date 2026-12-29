use crate::mlir;

/// 形状
#[mlir::ty("shape.shape")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShapeType;
