use crate::mlir;

/// 命名屏障
#[mlir::ty(
    "xegpu.nbarrier",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NbarrierType;
