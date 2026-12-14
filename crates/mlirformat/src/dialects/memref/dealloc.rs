use super::*;

#[mlir::op(
    "memref.dealloc",
    format = "$memref attr-dict `:` type($memref)",
    traits(MemRefsNormalizable, Frees(memref))
)]
pub struct DeallocOp {
    pub memref: ValueId,
}
