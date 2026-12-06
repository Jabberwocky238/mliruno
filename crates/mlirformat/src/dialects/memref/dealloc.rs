use super::*;

#[mlir::op(
    "memref.dealloc",
    format = "$memref attr-dict `:` type($memref)",
    traits(MemRefsNormalizable)
)]
pub struct DeallocOp {
    #[slot(memref_ty)]
    pub memref: ValueId,
    pub memref_ty: Type<'static>,
}
