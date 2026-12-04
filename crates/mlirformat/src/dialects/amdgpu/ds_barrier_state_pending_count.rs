#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.ds_barrier_state_pending_count`: Extract the pending count of a barrier state.
///
/// Extract the pending count of the `!amdgpu.ds_barrier_state` `state` as a 32-bit value.
///
/// Example:
/// ```mlir
/// %pending = amdgpu.ds_barrier_state_pending_count %state : !amdgpu.ds_barrier_state -> i32
/// ```
#[mlir::op("amdgpu.ds_barrier_state_pending_count", format = "$state attr-dict `:` type($state) `->` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Integer]))]
pub struct DsBarrierStatePendingCountOp<'a> {
    #[slot(state_ty)]
    pub state: ValueId,
    #[dtype(is = "!amdgpu.ds_barrier_state")]
    pub state_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
