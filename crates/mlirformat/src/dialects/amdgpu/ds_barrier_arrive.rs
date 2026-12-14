use super::*;

/// Arrive at an in-LDS barrier and return old state.
#[mlir::op(
    "amdgpu.ds_barrier_arrive",
    format = "$base `[` $indices `]` `,` $count attr-dict `:` type($base) `,` type($count) `->` type($out)",
    traits(Index(indices), I64(count), AnyTypeOf<AMDGPU_DsBarrierStateType>(out), DsBarrier(base, indices), Reads(base), Writes(base))
)]
pub struct DsBarrierArriveOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub count: ValueId,
    #[dtype(stripped = "!amdgpu.ds_barrier_state")]
    pub out: Type<'static>,
}
