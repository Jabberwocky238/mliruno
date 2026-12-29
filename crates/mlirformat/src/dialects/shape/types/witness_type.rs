use crate::mlir;

/// 形状约束成立的凭证
#[mlir::ty(
    "shape.witness",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WitnessType;
