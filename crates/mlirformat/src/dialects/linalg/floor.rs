use super::*;

/// 逐元素向下取整
#[mlir::linalg_named("linalg.floor", body = "floor(arg0)")]
pub struct Floor;
