use super::*;

#[mlir::op(
    "gpu.initialize_named_barrier",
    format = "$member_count attr-dict `:` type($member_count) `->` type($result)",
    results(result)
)]
pub struct InitializeNamedBarrierOp {
    #[slot(member_count_ty)]
    pub member_count: ValueId,
    #[dtype(is = i32)]
    pub member_count_ty: Type<'static>,
    pub result: Type<'static>,
}
