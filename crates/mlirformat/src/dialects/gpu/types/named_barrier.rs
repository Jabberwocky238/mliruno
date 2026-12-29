use crate::mlir;

/// 命名屏障
#[mlir::ty(
    "gpu.named_barrier",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NamedBarrier;
