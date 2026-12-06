use super::*;

#[mlir::op(
    "llvm.intr.lifetime.start",
    format = "$ptr attr-dict `:` qualified(type($ptr))"
)]
pub struct LifetimeStartOp {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    pub ptr_ty: Type<'static>,
}
