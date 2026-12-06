use super::*;

/// 逐元素乘
#[mlir::linalg_named("linalg.mul", body = "mul(arg0, arg1)")]
pub struct Mul;
