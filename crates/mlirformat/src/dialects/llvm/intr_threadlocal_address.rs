use super::*;

#[mlir::op(
    "llvm.intr.threadlocal.address",
    traits(Pure, LLVM_AnyPointer(global), LLVM_Type(res))
)]
pub struct ThreadlocalAddressOp {
    pub global: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for ThreadlocalAddressOp {}

impl crate::IRPrint for ThreadlocalAddressOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
