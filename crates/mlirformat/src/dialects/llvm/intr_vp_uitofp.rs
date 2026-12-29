use super::*;

#[mlir::op(
    "llvm.intr.vp.uitofp",
    traits(Pure, LLVM_VectorOf<AnySignlessInteger>(src), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPUIToFPOp {
    pub src: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPUIToFPOp {}

impl crate::IRPrint for VPUIToFPOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
