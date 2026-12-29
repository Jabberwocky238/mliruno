use crate::mlir;

/// 一维的大小
#[mlir::ty(
    "shape.size",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SizeType;
