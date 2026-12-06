use super::*;

#[mlir::op(
    "llvm.intr.lifetime.end",
    format = "$ptr attr-dict `:` qualified(type($ptr))"
)]
pub struct LifetimeEndOp {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    pub ptr_ty: Type<'static>,
}
