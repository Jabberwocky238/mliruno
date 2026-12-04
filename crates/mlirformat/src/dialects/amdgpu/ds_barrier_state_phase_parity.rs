#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.ds_barrier_state_phase_parity`: Extract the phase parity of a barrier state.
///
/// Return the parity of the phase of the `!amdgpu.ds_barrier_state` `state`.
///
/// This is intended to simplify the case where the barrier is being used to repeatedly
/// track completion of a task where the precise value of the phase won't mater, only that
/// it changed since (or as a result of) the arrival.
///
/// Example:
/// ```mlir
/// %parity = amdgpu.ds_barrier_state_phase_parity %state : !amdgpu.ds_barrier_state -> i1
/// ```
#[mlir::op("amdgpu.ds_barrier_state_phase_parity", format = "$state attr-dict `:` type($state) `->` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Integer]))]
pub struct DsBarrierStatePhaseParity<'a> {
    #[slot(state_ty)]
    pub state: ValueId,
    #[dtype(is = "!amdgpu.ds_barrier_state")]
    pub state_ty: Type<'a>,
    #[dtype(is = i1)]
    pub res: Type<'a>,
}
