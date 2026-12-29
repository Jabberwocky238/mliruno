use super::*;

#[mlir::op(
    "llvm.intr.vp.fpext",
    traits(Pure, LLVM_VectorOf<AnyFloat>(src), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPFPExtOp {
    pub src: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPFPExtOp {}

impl crate::IRPrint for VPFPExtOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
