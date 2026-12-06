use super::*;

/// 逐元素倒数
#[mlir::linalg_named("linalg.reciprocal", body = "reciprocal(arg0)")]
pub struct Reciprocal;
