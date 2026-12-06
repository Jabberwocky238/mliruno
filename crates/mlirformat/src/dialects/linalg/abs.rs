use super::*;

/// 逐元素绝对值
#[mlir::linalg_named("linalg.abs", body = "abs(arg0)")]
pub struct Abs;
