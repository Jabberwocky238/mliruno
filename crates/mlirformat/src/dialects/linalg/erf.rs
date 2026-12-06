use super::*;

/// 逐元素误差函数
#[mlir::linalg_named("linalg.erf", body = "erf(arg0)")]
pub struct Erf;
