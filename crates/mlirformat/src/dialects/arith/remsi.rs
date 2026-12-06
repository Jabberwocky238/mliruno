use super::*;

#[mlir::op(
    "arith.remsi",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct RemSI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
