use super::*;

#[mlir::op(
    "llvm.intr.vp.reduce.fmax",
    traits(Pure, AnyFloat(satrt_value), LLVM_VectorOf<AnyFloat>(val), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPReduceFMaxOp {
    pub satrt_value: ValueId,
    pub val: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPReduceFMaxOp {}

impl crate::IRPrint for VPReduceFMaxOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
