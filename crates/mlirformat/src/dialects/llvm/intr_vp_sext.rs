use super::*;

#[mlir::op(
    "llvm.intr.vp.sext",
    traits(Pure, LLVM_VectorOf<AnySignlessInteger>(src), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPSExtOp {
    pub src: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPSExtOp {}

impl crate::IRPrint for VPSExtOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
