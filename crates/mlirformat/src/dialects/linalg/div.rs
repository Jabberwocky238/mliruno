use super::*;

/// 逐元素除
#[mlir::linalg_named("linalg.div", body = "div(arg0, arg1)")]
pub struct Div;
