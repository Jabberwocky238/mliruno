use super::*;

#[mlir::op(
    "llvm.intr.vp.ptrtoint",
    traits(Pure, LLVM_VectorOf<LLVM_AnyPointer>(src), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPPtrToIntOp {
    pub src: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPPtrToIntOp {}

impl crate::IRPrint for VPPtrToIntOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
