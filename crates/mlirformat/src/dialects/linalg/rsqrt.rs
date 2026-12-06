use super::*;

/// 逐元素平方根倒数
#[mlir::linalg_named("linalg.rsqrt", body = "rsqrt(arg0)")]
pub struct Rsqrt;
