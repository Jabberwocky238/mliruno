use super::*;

/// 逐元素平方
#[mlir::linalg_named("linalg.square", body = "square(arg0)")]
pub struct Square;
