use super::*;

#[mlir::op(
    "math.cttz",
    format = "$operand attr-dict `:` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct CountTrailingZerosOp {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'static>,
}
