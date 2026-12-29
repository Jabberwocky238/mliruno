use super::*;

#[mlir::op(
    "llvm.intr.vp.load",
    traits(LLVM_AnyPointer(ptr), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPLoadOp {
    pub ptr: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPLoadOp {}

impl crate::IRPrint for VPLoadOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
