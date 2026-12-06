use super::*;

#[mlir::op(
    "llvm.intr.invariant.end",
    format = "$start `,` $size `,` $ptr attr-dict `:` qualified(type($ptr))"
)]
pub struct InvariantEndOp {
    #[slot(start_ty)]
    pub start: ValueId,
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(int = "i64")]
    pub size: Attribute<'static>,
    #[dtype(is = "!llvm.ptr")]
    pub start_ty: Type<'static>,
    pub ptr_ty: Type<'static>,
}
