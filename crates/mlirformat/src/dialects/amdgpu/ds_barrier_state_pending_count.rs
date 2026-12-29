use super::*;

/// Extract the pending count of a barrier state.
#[mlir::op(
    "amdgpu.ds_barrier_state_pending_count",
    format = "$state attr-dict `:` type($state) `->` type($res)",
    traits(AnyTypeOf<AMDGPU_DsBarrierStateType>(state), I32(res), Pure)
)]
pub struct DsBarrierStatePendingCountOp {
    #[dtype(stripped = DsBarrierStateType)]
    pub state: ValueId,
    pub res: Ty,
}
