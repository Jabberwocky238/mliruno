use crate::mlir;

/// mbarrier 的阶段令牌
#[mlir::ty(
    "nvgpu.mbarrier.token",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MBarrierTokenType;
