use super::*;

/// Atomically read the state of an in-LDS barrier.
#[mlir::op(
    "amdgpu.ds_barrier_poll_state",
    format = "$base `[` $indices `]` attr-dict `:` type($base) `->` type($out)",
    traits(Index(indices), AnyTypeOf<AMDGPU_DsBarrierStateType>(out), DsBarrier(base, indices), Reads(base), Writes(base))
)]
pub struct DsBarrierPollStateOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[dtype(stripped = "!amdgpu.ds_barrier_state")]
    pub out: Type<'static>,
}
