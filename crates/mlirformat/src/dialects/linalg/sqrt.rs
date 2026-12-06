use super::*;

/// 逐元素平方根
#[mlir::linalg_named("linalg.sqrt", body = "sqrt(arg0)")]
pub struct Sqrt;
