use super::*;

#[mlir::op("arith.divui", format = "$lhs `,` $rhs (`exact` $isExact^)? attr-dict `:` type($result)", results(result), traits(ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects(), ods("isExact" = C::Unit))]
pub struct DivUI<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(name = "isExact")]
    pub is_exact: bool,
    pub result: Type<'a>,
}
