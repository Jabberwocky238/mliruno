use super::*;

#[mlir::op(
    "arith.sitofp",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct SIToFP {
    #[name = "in"]
    pub input: ValueId,
    pub out: Type<'static>,
}
