use super::*;

#[mlir::op(
    "memref.atomic_yield",
    format = "$result attr-dict `:` type($result)",
    traits(Pure, IsTerminator, ReturnLike),
    verify(AtomicYieldType(result))
)]
pub struct AtomicYieldOp {
    pub result: ValueId,
}
