use super::*;

/// 用标量填满输出
#[mlir::linalg_named("linalg.fill", body = "cast(arg0, arg1)")]
pub struct Fill;
