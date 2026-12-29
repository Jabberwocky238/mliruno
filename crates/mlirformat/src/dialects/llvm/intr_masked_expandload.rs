use super::*;

#[mlir::op(
    "llvm.intr.masked.expandload",
    traits(LLVM_AnyPointer(ptr), LLVM_VectorOf<I1>(mask), LLVM_AnyVector(passthru), LLVM_Type(res), DictArrayAttr(arg_attrs))
)]
pub struct MaskedExpandLoadOp {
    pub ptr: ValueId,
    pub mask: ValueId,
    pub passthru: ValueId,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for MaskedExpandLoadOp {}

impl crate::IRPrint for MaskedExpandLoadOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
