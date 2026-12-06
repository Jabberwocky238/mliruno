use super::*;

/// 逐元素选择
#[mlir::linalg_named("linalg.select", body = "select(arg0, arg1, arg2)")]
pub struct Select;
