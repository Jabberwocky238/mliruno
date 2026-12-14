use super::*;

#[mlir::op(
    "gpu.initialize_named_barrier",
    format = "$member_count attr-dict `:` type($member_count) `->` type($result)",
    traits(I32(member_count), AnyTypeOf<GPU_NamedBarrier>(result))
)]
pub struct InitializeNamedBarrierOp {
    #[dtype(is = i32)]
    pub member_count: ValueId,
    pub result: Type<'static>,
}
