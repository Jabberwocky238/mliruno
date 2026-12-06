use super::*;

/// 逐元素指数
#[mlir::linalg_named("linalg.exp", body = "exp(arg0)")]
pub struct Exp;
