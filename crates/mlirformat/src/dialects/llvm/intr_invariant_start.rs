use super::*;

#[mlir::op(
    "llvm.intr.invariant.start",
    format = "$size `,` $ptr attr-dict `:` qualified(type($ptr))",
    results(res)
)]
pub struct InvariantStartOp {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(int = "i64")]
    pub size: Attribute<'static>,
    pub ptr_ty: Type<'static>,
    #[dtype(is = "!llvm.ptr")]
    pub res: Type<'static>,
}
