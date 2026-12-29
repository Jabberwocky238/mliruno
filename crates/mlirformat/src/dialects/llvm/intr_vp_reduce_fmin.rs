use super::*;

#[mlir::op(
    "llvm.intr.vp.reduce.fmin",
    traits(Pure, AnyFloat(satrt_value), LLVM_VectorOf<AnyFloat>(val), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPReduceFMinOp {
    pub satrt_value: ValueId,
    pub val: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPReduceFMinOp {}

impl crate::IRPrint for VPReduceFMinOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
