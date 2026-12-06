use super::*;

#[mlir::op(
    "llvm.resume",
    format = "$value attr-dict `:` type($value)",
    traits(IsTerminator)
)]
pub struct ResumeOp {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'static>,
}
