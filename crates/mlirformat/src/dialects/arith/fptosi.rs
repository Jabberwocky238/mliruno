use super::*;

#[mlir::op(
    "arith.fptosi",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct FPToSI {
    #[name = "in"]
    pub input: ValueId,
    pub out: Type<'static>,
}
