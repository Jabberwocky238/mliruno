use super::*;

#[mlir::op(
    "llvm.intr.is.constant",
    traits(Pure, LLVM_Type(val), I1(res))
)]
pub struct IsConstantOp {
    pub val: ValueId,
    #[dtype(is = i1)]
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for IsConstantOp {}

impl crate::IRPrint for IsConstantOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
