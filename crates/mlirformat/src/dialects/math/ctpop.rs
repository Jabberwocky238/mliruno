use super::*;

#[mlir::op(
    "math.ctpop",
    format = "$operand attr-dict `:` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct CtPopOp {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'static>,
}
