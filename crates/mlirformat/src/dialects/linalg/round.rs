use super::*;

/// 逐元素四舍五入
#[mlir::linalg_named("linalg.round", body = "round(arg0)")]
pub struct Round;
