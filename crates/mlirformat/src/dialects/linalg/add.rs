use super::*;

/// 逐元素加
#[mlir::linalg_named("linalg.add", body = "add(arg0, arg1)")]
pub struct Add;
