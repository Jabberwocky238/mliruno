use super::*;

/// 逐元素减
#[mlir::linalg_named("linalg.sub", body = "sub(arg0, arg1)")]
pub struct Sub;
