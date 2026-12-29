use crate::mlir;

/// 秩为 `rank` 的形状
#[mlir::ty(
    "tosa.shape",
    format = "`<` $rank `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShapeType {
    pub rank: i64,
}
