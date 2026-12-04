#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.ds_barrier_init`: Initialize an in-LDS barrier.
///
/// Given the location `!amdgpu.ds_barrier_state` in LDS (as specified by `base` and `indices`),
/// initialize the barrier structure so that the pending and init counts are equal to
/// `participants - 1`, which will have its high bits masked off, and its phase is equal to 0.
///
/// The indices must be non-negative and in-bounds for the corresponding
/// dimensions of `base`.
///
/// Note that we subtract 1 from `participants` when constructing the barrier state
/// to provide clearer high-level semantics.
///
/// The subtraction means that, when the `participant`th arrival occurs, the phase will change.
/// In practical terms, this means that you can use (for example) the number of subgroups or
/// waves per workgroup as `participants`, instead of manually needing to remove one.
///
/// While the write of the initial state will be performed atomically, no synchronization
/// between waves will be performed by this operation.
///
/// Example:
/// ```mlir
/// amdgpu.ds_barrier_init %barrier[], %c32 : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i32
/// ```
///
/// This operation is only available on gfx1250+.
#[mlir::op("amdgpu.ds_barrier_init", format = "$base `[` $indices `]` `,` $participants attr-dict `:` type($base) `,` type($participants)", effects(read(operand = 0), write(operand = 0)))]
pub struct DsBarrierInitOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(participants_ty)]
    pub participants: ValueId,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(is = i32)]
    pub participants_ty: Type<'a>,
}
