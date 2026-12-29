use super::*;

/// Extract the phase of a barrier state.
#[mlir::op(
    "amdgpu.ds_barrier_state_phase",
    format = "$state attr-dict `:` type($state) `->` type($res)",
    traits(AnyTypeOf<AMDGPU_DsBarrierStateType>(state), I32(res), Pure)
)]
pub struct DsBarrierStatePhaseOp {
    #[dtype(stripped = DsBarrierStateType)]
    pub state: ValueId,
    pub res: Ty,
}
