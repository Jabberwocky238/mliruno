use super::*;

#[mlir::op(
    "llvm.intr.ctlz",
    traits(Pure, SameOperandsAndResultType, I1Attr(is_zero_poison))
)]
pub struct CountLeadingZerosOp {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(int = "i1")]
    pub is_zero_poison: Attribute<'static>,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for CountLeadingZerosOp {}

impl crate::IRPrint for CountLeadingZerosOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
