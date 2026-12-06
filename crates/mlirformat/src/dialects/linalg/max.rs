use super::*;

/// 逐元素最大值（有符号）
#[mlir::linalg_named("linalg.max", body = "max_signed(arg0, arg1)")]
pub struct Max;
