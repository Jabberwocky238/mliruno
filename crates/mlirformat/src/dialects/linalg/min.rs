use super::*;

/// 逐元素最小值（有符号）
#[mlir::linalg_named("linalg.min", body = "min_signed(arg0, arg1)")]
pub struct Min;
