use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.abs",
    traits(Pure, LLVM_ScalarOrVectorOf<AnySignlessInteger>(in_), LLVM_Type(res), I1Attr(is_int_min_poison))
)]
pub struct AbsOp {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(int = "i1")]
    pub is_int_min_poison: Attr,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for AbsOp {}

impl crate::IRPrint for AbsOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
