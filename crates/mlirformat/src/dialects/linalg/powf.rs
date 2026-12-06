use super::*;

/// 逐元素幂
#[mlir::linalg_named("linalg.powf", body = "powf(arg0, arg1)")]
pub struct Powf;
