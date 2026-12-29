use crate::mlir;

/// 协程标识
#[mlir::ty(
    "async.coro.id",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CoroIdType;
