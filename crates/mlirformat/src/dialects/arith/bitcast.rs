use super::*;

#[mlir::op(
    "arith.bitcast",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct Bitcast {
    #[name = "in"]
    pub input: ValueId,
    pub out: Type<'static>,
}
