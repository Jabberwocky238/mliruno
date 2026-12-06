use super::*;

/// 逐元素无符号除
#[mlir::linalg_named("linalg.div_unsigned", body = "div_unsigned(arg0, arg1)")]
pub struct DivUnsigned;
