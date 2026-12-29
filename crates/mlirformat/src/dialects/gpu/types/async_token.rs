use crate::mlir;

/// 异步操作的令牌
#[mlir::ty(
    "gpu.async.token",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AsyncToken;
