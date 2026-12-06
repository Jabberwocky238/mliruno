use super::*;

#[mlir::op(
    "arith.ceildivui",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct CeilDivUI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
