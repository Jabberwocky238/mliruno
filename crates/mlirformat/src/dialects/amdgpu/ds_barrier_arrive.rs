#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.ds_barrier_arrive`: Arrive at an in-LDS barrier and return old state.
///
/// Atomically arrive at the LDS barrier at `base[indices]` and decrement it by `count`,
/// rolling over the phase if needed and returning the old barrier state.
///
/// The indices must be non-negative and in-bounds for the corresponding
/// dimensions of `base`.
///
/// `count` is the number of participants that should be subtracted from the barrier's
/// pending count **per lane that executes the operation**.
///
/// Example:
/// ```mlir
/// %old_state = amdgpu.ds_barrier_arrive %barrier[], %c1 : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i64 -> !amdgpu.ds_barrier_state
/// ```
///
/// This operation is only available on gfx1250+.
#[mlir::op("amdgpu.ds_barrier_arrive", format = "$base `[` $indices `]` `,` $count attr-dict `:` type($base) `,` type($count) `->` type($out)", results(out), effects(read(operand = 0), write(operand = 0)))]
pub struct DsBarrierArriveOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(count_ty)]
    pub count: ValueId,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(is = i64)]
    pub count_ty: Type<'a>,
    #[dtype(is = "!amdgpu.ds_barrier_state")]
    pub out: Type<'a>,
}
