use super::*;

#[mlir::op(
    "arith.ceildivui",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    results(result),
    traits(ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct CeilDivUI {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'static>,
}
