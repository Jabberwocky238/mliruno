use super::*;

#[mlir::op(
    "llvm.intr.vp.reduce.add",
    traits(Pure, AnySignlessInteger(satrt_value), LLVM_VectorOf<AnySignlessInteger>(val), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPReduceAddOp {
    pub satrt_value: ValueId,
    pub val: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPReduceAddOp {}

impl crate::IRPrint for VPReduceAddOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
