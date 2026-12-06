use super::*;

#[mlir::op(
    "llvm.resume",
    format = "$value attr-dict `:` type($value)",
    traits(IsTerminator)
)]
pub struct ResumeOp {
    pub value: ValueId,
}
