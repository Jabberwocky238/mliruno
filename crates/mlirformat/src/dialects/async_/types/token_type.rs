use crate::mlir;

/// 异步操作完成的令牌
#[mlir::ty(
    "async.token",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TokenType;
