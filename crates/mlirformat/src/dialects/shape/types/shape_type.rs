use crate::mlir;

/// 形状
#[mlir::ty(
    "shape.shape",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShapeType;
