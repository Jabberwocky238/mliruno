use super::*;

#[mlir::op(
    "llvm.intr.cttz",
    traits(Pure, SameOperandsAndResultType, I1Attr(is_zero_poison))
)]
pub struct CountTrailingZerosOp {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(int = "i1")]
    pub is_zero_poison: Attribute<'static>,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for CountTrailingZerosOp {}

impl crate::IRPrint for CountTrailingZerosOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
