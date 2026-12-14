use super::*;

/// Extract the phase parity of a barrier state.
#[mlir::op(
    "amdgpu.ds_barrier_state_phase_parity",
    format = "$state attr-dict `:` type($state) `->` type($res)",
    traits(AnyTypeOf<AMDGPU_DsBarrierStateType>(state), I1(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct DsBarrierStatePhaseParityOp {
    #[dtype(stripped = "!amdgpu.ds_barrier_state")]
    pub state: ValueId,
    pub res: Type<'static>,
}
