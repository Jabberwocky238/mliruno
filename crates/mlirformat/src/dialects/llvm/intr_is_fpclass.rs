use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.is.fpclass",
    traits(Pure, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(in_), LLVM_Type(res), I32Attr(bit))
)]
pub struct IsFPClass {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(int = "i32")]
    pub bit: Attr,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for IsFPClass {}

impl crate::IRPrint for IsFPClass {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
