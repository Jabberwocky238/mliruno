use super::*;

#[mlir::op(
    "llvm.intr.vp.merge",
    traits(Pure, LLVM_VectorOf<I1>(cond), LLVM_AnyVector(true_val), LLVM_AnyVector(false_val), I32(evl), LLVM_Type(res))
)]
pub struct VPMergeMinOp {
    pub cond: ValueId,
    pub true_val: ValueId,
    pub false_val: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPMergeMinOp {}

impl crate::IRPrint for VPMergeMinOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
