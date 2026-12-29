use crate::mlir;

/// 排定全局变量访问次序的令牌
#[mlir::ty(
    "ml_program.token",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TokenType;
