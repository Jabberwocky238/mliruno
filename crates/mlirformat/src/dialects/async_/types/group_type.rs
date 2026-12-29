use crate::mlir;

/// 一组异步值
#[mlir::ty(
    "async.group",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GroupType;
