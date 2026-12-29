use super::*;

#[mlir::op(
    "llvm.intr.vp.sitofp",
    traits(Pure, LLVM_VectorOf<AnySignlessInteger>(src), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPSIToFPOp {
    pub src: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPSIToFPOp {}

impl crate::IRPrint for VPSIToFPOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
