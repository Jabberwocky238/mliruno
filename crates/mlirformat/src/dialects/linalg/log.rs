use super::*;

/// 逐元素自然对数
#[mlir::linalg_named("linalg.log", body = "log(arg0)")]
pub struct Log;
