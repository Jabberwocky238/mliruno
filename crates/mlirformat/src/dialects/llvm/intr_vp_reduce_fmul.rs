use super::*;

#[mlir::op(
    "llvm.intr.vp.reduce.fmul",
    traits(Pure, AnyFloat(satrt_value), LLVM_VectorOf<AnyFloat>(val), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPReduceFMulOp {
    pub satrt_value: ValueId,
    pub val: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPReduceFMulOp {}

impl crate::IRPrint for VPReduceFMulOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
