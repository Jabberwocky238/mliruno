#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.ds_async_barrier_arrive`: Asynchronously arrive at an in-LDS barrier.
///
/// Add a arrival to the LDS barrier at `base[indices]` to the sequence of pending
/// asynchronous memory operations.
///
/// The indices must be non-negative and in-bounds for the corresponding
/// dimensions of `base`.
///
/// This will add an "asynchronous memory operation" to the in-order list of pending
/// asynchronous loads from global memory to LDS. When the queue of such operations
/// issued before this operation is complete, the specified barrier will be arrived at,
/// decrementing the pending count by 1 **per lane that executes it** and rolling
/// over the phase if applicable.
///
/// This operation does not return the old barrier state.
///
/// Example:
/// ```mlir
/// amdgpu.ds_async_barrier_arrive %barrier[] : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
/// ```
///
/// This operation is only available on gfx1250+.
#[mlir::op("amdgpu.ds_async_barrier_arrive", format = "$base `[` $indices `]` attr-dict `:` type($base)", effects(read(operand = 0), write(operand = 0)))]
pub struct DsAsyncBarrierArriveOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}
