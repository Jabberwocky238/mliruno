use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.masked.compressstore",
    traits(LLVM_AnyVector(value), LLVM_AnyPointer(ptr), LLVM_VectorOf<I1>(mask), DictArrayAttr(arg_attrs))
)]
pub struct MaskedCompressStoreOp {
    pub value: ValueId,
    pub ptr: ValueId,
    pub mask: ValueId,
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
}

// 没有 custom 形式
impl crate::IRParse<'_> for MaskedCompressStoreOp {}

impl crate::IRPrint for MaskedCompressStoreOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
