use super::*;

/// Extract the phase of a barrier state.
#[mlir::op(
    "amdgpu.ds_barrier_state_phase",
    format = "$state attr-dict `:` type($state) `->` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct DsBarrierStatePhaseOp {
    #[dtype(stripped = "!amdgpu.ds_barrier_state")]
    pub state: ValueId,
    pub res: Type<'static>,
}
