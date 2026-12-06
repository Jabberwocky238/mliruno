use super::*;

#[mlir::op(
    "memref.atomic_yield",
    format = "$result attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike)
)]
pub struct AtomicYieldOp {
    pub result: ValueId,
}
