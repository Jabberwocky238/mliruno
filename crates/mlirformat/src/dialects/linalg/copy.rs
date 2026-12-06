use super::*;

/// 逐元素复制（类型不同时按 `cast` 属性转换）
#[mlir::linalg_named("linalg.copy", body = "cast(arg0, arg1)", attrs(cast))]
pub struct Copy;
