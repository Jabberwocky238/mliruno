use super::*;

/// 逐元素双曲正切
#[mlir::linalg_named("linalg.tanh", body = "tanh(arg0)")]
pub struct Tanh;
