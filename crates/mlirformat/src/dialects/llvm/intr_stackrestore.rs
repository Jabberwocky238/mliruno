use super::*;

#[mlir::op(
    "llvm.intr.stackrestore",
    format = "$ptr attr-dict `:` qualified(type($ptr))"
)]
pub struct StackRestoreOp {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    pub ptr_ty: Type<'static>,
}
