use super::*;

#[mlir::op(
    "math.absi",
    format = "$operand attr-dict `:` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct AbsIOp {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'static>,
}
