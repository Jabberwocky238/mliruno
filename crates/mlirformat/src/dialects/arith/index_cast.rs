use super::*;

#[mlir::op(
    "arith.index_cast",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct IndexCast {
    #[name = "in"]
    pub input: ValueId,
    pub out: Type<'static>,
}
