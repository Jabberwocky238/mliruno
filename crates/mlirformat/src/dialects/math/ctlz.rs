use super::*;

#[mlir::op(
    "math.ctlz",
    format = "$operand attr-dict `:` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct CountLeadingZerosOp {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'static>,
}
