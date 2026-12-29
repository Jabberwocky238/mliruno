use crate::mlir;

/// 数据共享屏障的状态
#[mlir::ty(
    "amdgpu.ds_barrier_state",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DsBarrierStateType;
