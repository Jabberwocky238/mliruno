use super::*;

/// Asynchronously arrive at an in-LDS barrier.
#[mlir::op(
    "amdgpu.ds_async_barrier_arrive",
    format = "$base `[` $indices `]` attr-dict `:` type($base)",
    traits(Index(indices), DsBarrier(base, indices), Reads(base), Writes(base))
)]
pub struct DsAsyncBarrierArriveOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
}
