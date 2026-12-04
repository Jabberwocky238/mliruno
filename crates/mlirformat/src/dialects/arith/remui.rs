use super::*;

#[mlir::op("arith.remui", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct RemUI<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
