use super::*;

/// Extract the pending count of a barrier state.
#[mlir::op(
    "amdgpu.ds_barrier_state_pending_count",
    format = "$state attr-dict `:` type($state) `->` type($res)",
    traits(AnyTypeOf<AMDGPU_DsBarrierStateType>(state), I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct DsBarrierStatePendingCountOp {
    #[dtype(stripped = "!amdgpu.ds_barrier_state")]
    pub state: ValueId,
    pub res: Type<'static>,
}
