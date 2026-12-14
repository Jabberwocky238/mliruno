use super::*;

#[mlir::op(
    "llvm.resume",
    format = "$value attr-dict `:` type($value)",
    traits(IsTerminator, LLVM_Type(value))
)]
pub struct ResumeOp {
    pub value: ValueId,
}
