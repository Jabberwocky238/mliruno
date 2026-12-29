use crate::mlir;

/// 协程标识
#[mlir::ty("async.coro.id")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CoroIdType;
