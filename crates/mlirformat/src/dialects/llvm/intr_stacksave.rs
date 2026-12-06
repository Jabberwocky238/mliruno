use super::*;

#[mlir::op(
    "llvm.intr.stacksave",
    format = "attr-dict `:` qualified(type($res))",
    results(res)
)]
pub struct StackSaveOp {
    pub res: Type<'static>,
}
