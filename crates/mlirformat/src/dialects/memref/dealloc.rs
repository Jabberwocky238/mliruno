use super::*;

#[mlir::op(
    "memref.dealloc",
    format = "$memref attr-dict `:` type($memref)",
    traits(Frees(memref))
)]
pub struct DeallocOp {
    pub memref: ValueId,
}
