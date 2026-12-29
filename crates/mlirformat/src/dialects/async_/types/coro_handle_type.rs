use crate::mlir;

/// 协程句柄
#[mlir::ty(
    "async.coro.handle",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CoroHandleType;
