use super::*;

/// Initialize an in-LDS barrier.
#[mlir::op(
    "amdgpu.ds_barrier_init",
    format = "$base `[` $indices `]` `,` $participants attr-dict `:` type($base) `,` type($participants)",
    traits(Index(indices), I32(participants), DsBarrier(base, indices), Reads(base), Writes(base))
)]
pub struct DsBarrierInitOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub participants: ValueId,
}
