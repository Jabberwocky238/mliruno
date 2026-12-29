use crate::mlir;

/// 协程挂起时存下的状态
#[mlir::ty(
    "async.coro.state",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CoroStateType;
