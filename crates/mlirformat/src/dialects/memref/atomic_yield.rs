use super::*;

#[mlir::op(
    "memref.atomic_yield",
    format = "$result attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike)
)]
pub struct AtomicYieldOp {
    #[slot(result_ty)]
    pub result: ValueId,
    pub result_ty: Type<'static>,
}
