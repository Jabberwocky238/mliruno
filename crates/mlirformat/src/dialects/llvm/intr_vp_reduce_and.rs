use super::*;

#[mlir::op(
    "llvm.intr.vp.reduce.and",
    traits(Pure, AnySignlessInteger(satrt_value), LLVM_VectorOf<AnySignlessInteger>(val), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPReduceAndOp {
    pub satrt_value: ValueId,
    pub val: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPReduceAndOp {}

impl crate::IRPrint for VPReduceAndOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
