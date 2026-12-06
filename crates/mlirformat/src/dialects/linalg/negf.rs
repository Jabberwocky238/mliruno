use super::*;

/// 逐元素取负（浮点）
#[mlir::linalg_named("linalg.negf", body = "negf(arg0)")]
pub struct Negf;
