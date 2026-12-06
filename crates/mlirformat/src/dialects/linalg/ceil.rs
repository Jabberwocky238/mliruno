use super::*;

/// 逐元素向上取整
#[mlir::linalg_named("linalg.ceil", body = "ceil(arg0)")]
pub struct Ceil;
