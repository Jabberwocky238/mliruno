use super::*;

#[mlir::op(
    "gpu.initialize_named_barrier",
    format = "$member_count attr-dict `:` type($member_count) `->` type($result)",
)]
pub struct InitializeNamedBarrierOp {
    #[dtype(is = i32)]
    pub member_count: ValueId,
    pub result: Type<'static>,
}
