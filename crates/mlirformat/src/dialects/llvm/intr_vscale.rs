use super::*;

#[mlir::op(
    "llvm.intr.vscale",
    traits(LLVM_Type(res))
)]
pub struct VScaleOp {
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VScaleOp {}

impl crate::IRPrint for VScaleOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
